use crate::actions::CommandFeedback;
use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    log::{
        BoxedFmtLayer, BoxedLayer, Level, LogPlugin, info,
        tracing::{
            Event,
            field::{Field, Visit},
        },
        tracing_subscriber::{Layer, filter::LevelFilter, layer::Context, registry::Registry},
    },
    prelude::*,
};
use navpoint_simulation::{
    Activity, CargoHold, CombatEvent, CombatEvents, CommandResults, ControlInput, DockedTo,
    EnergyState, Heading, ModuleInventory, NpcShip, PlayerShip, Position, SectorBounds, ShipState,
    SimulationConfig, Station, StationDefense, StationHull, StationInventory,
    StationModuleInventory, TestSector, Velocity,
};
use std::{
    collections::VecDeque,
    fmt,
    fs::{self, OpenOptions},
    io::{self, Write as _},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard},
    time::{SystemTime, UNIX_EPOCH},
};

const MAX_LOG_ENTRIES: usize = 50_000;
const MAX_LOG_BYTES: usize = 16 * 1024 * 1024;

#[derive(Resource, Clone, Default)]
pub(crate) struct LogBuffer {
    shared: Arc<Mutex<LogState>>,
}

struct LogState {
    entries: VecDeque<LogEntry>,
    captured: u64,
    dropped: u64,
    bytes: usize,
    max_entries: usize,
    max_bytes: usize,
}

struct LogEntry {
    line: String,
    bytes: usize,
}

pub(crate) struct LogSnapshot {
    pub(crate) entries: Vec<String>,
    pub(crate) captured: u64,
    pub(crate) dropped: u64,
    pub(crate) bytes: usize,
}

impl LogBuffer {
    #[cfg(test)]
    fn with_limits(max_entries: usize, max_bytes: usize) -> Self {
        Self {
            shared: Arc::new(Mutex::new(LogState {
                max_entries,
                max_bytes,
                ..default()
            })),
        }
    }

    fn lock(&self) -> MutexGuard<'_, LogState> {
        self.shared
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }

    fn append(&self, line: String) {
        let mut state = self.lock();
        append_to_state(&mut state, line);
    }

    pub(crate) fn len(&self) -> usize {
        self.lock().entries.len()
    }

    pub(crate) fn dropped(&self) -> u64 {
        self.lock().dropped
    }

    pub(crate) fn snapshot(&self) -> LogSnapshot {
        let state = self.lock();
        LogSnapshot {
            entries: state
                .entries
                .iter()
                .map(|entry| entry.line.clone())
                .collect(),
            captured: state.captured,
            dropped: state.dropped,
            bytes: state.bytes,
        }
    }

    pub(crate) fn export(&self) -> io::Result<PathBuf> {
        self.export_to(&default_export_directory()?)
    }

    fn export_to(&self, directory: &Path) -> io::Result<PathBuf> {
        fs::create_dir_all(directory)?;
        let snapshot = self.snapshot();
        let timestamp = timestamp();
        let stem = format!(
            "navpoint-{}-{}-{}",
            timestamp.as_secs(),
            timestamp.subsec_micros(),
            std::process::id()
        );
        let mut attempt = 0_u32;
        let (path, mut file) = loop {
            let suffix = if attempt == 0 {
                String::new()
            } else {
                format!("-{attempt}")
            };
            let path = directory.join(format!("{stem}{suffix}.log"));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(file) => break (path, file),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    attempt += 1;
                    if attempt >= 100 {
                        return Err(io::Error::new(
                            io::ErrorKind::AlreadyExists,
                            "could not allocate a unique log export filename",
                        ));
                    }
                }
                Err(error) => return Err(error),
            }
        };

        let mut output = format!(
            "# Navpoint log export\n# version: {}\n# platform: {}/{}\n# exported_unix: {}.{:06}\n# captured: {}\n# retained: {}\n# dropped: {}\n# retained_bytes: {}\n",
            option_env!("NAVPOINT_BUILD_VERSION").unwrap_or(env!("CARGO_PKG_VERSION")),
            std::env::consts::OS,
            std::env::consts::ARCH,
            timestamp.as_secs(),
            timestamp.subsec_micros(),
            snapshot.captured,
            snapshot.entries.len(),
            snapshot.dropped,
            snapshot.bytes,
        );
        for line in snapshot.entries {
            output.push_str(&line);
            output.push('\n');
        }

        if let Err(error) = file
            .write_all(output.as_bytes())
            .and_then(|()| file.sync_all())
        {
            drop(file);
            let _ = fs::remove_file(&path);
            return Err(error);
        }
        Ok(path)
    }
}

impl Default for LogState {
    fn default() -> Self {
        Self {
            entries: VecDeque::new(),
            captured: 0,
            dropped: 0,
            bytes: 0,
            max_entries: MAX_LOG_ENTRIES,
            max_bytes: MAX_LOG_BYTES,
        }
    }
}

fn append_to_state(state: &mut LogState, mut line: String) {
    line = line.replace(['\r', '\n'], " ");
    if line.len() >= state.max_bytes {
        let mut boundary = state.max_bytes.saturating_sub(1);
        while !line.is_char_boundary(boundary) {
            boundary -= 1;
        }
        line.truncate(boundary);
    }
    let entry_bytes = line.len() + 1;
    while !state.entries.is_empty()
        && (state.entries.len() >= state.max_entries || state.bytes + entry_bytes > state.max_bytes)
    {
        if let Some(removed) = state.entries.pop_front() {
            state.bytes = state.bytes.saturating_sub(removed.bytes);
            state.dropped = state.dropped.saturating_add(1);
        }
    }
    state.bytes = state.bytes.saturating_add(entry_bytes);
    state.entries.push_back(LogEntry {
        line,
        bytes: entry_bytes,
    });
    state.captured = state.captured.saturating_add(1);
}

struct CaptureLayer {
    buffer: LogBuffer,
}

#[derive(Default)]
struct FieldVisitor {
    fields: String,
}

impl FieldVisitor {
    fn push(&mut self, field: &Field, value: String) {
        if !self.fields.is_empty() {
            self.fields.push(' ');
        }
        self.fields.push_str(field.name());
        self.fields.push('=');
        self.fields.push_str(&value);
    }
}

impl Visit for FieldVisitor {
    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        self.push(field, format!("{value:?}"));
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        self.push(field, format!("{value:?}"));
    }
}

impl Layer<Registry> for CaptureLayer {
    fn on_event(&self, event: &Event<'_>, context: Context<'_, Registry>) {
        let metadata = event.metadata();
        let mut visitor = FieldVisitor::default();
        event.record(&mut visitor);
        let spans = context
            .event_scope(event)
            .map(|scope| {
                scope
                    .from_root()
                    .map(|span| span.name())
                    .collect::<Vec<_>>()
                    .join(":")
            })
            .unwrap_or_default();
        let span_field = if spans.is_empty() {
            String::new()
        } else {
            format!(" span={spans}")
        };
        self.buffer.append(format!(
            "{} {:5} {} event={}{} {} [{}:{}]",
            format_timestamp(SystemTime::now()),
            metadata.level(),
            metadata.target(),
            metadata.name(),
            span_field,
            visitor.fields,
            metadata.file().unwrap_or("unknown"),
            metadata.line().unwrap_or(0),
        ));
    }
}

pub(crate) fn log_plugin() -> LogPlugin {
    #[cfg(target_os = "android")]
    let target_filter = "navpoint=info";
    #[cfg(not(target_os = "android"))]
    let target_filter = "navpoint=trace";
    LogPlugin {
        level: Level::INFO,
        filter: format!("{target_filter},{}", bevy::log::DEFAULT_FILTER),
        custom_layer: capture_layer,
        fmt_layer: console_layer,
    }
}

fn console_layer(_app: &mut App) -> Option<BoxedFmtLayer> {
    Some(Box::new(
        bevy::log::tracing_subscriber::fmt::Layer::default()
            .with_writer(std::io::stderr)
            .with_filter(LevelFilter::INFO),
    ))
}

fn capture_layer(app: &mut App) -> Option<BoxedLayer> {
    let buffer = LogBuffer::default();
    install_panic_hook(buffer.clone());
    app.insert_resource(buffer.clone());
    Some(Box::new(CaptureLayer { buffer }))
}

fn install_panic_hook(buffer: LogBuffer) {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        let message = panic
            .payload()
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| panic.payload().downcast_ref::<String>().map(String::as_str))
            .unwrap_or("unknown panic payload");
        let location = panic
            .location()
            .map(|location| {
                format!(
                    "{}:{}:{}",
                    location.file(),
                    location.line(),
                    location.column()
                )
            })
            .unwrap_or_else(|| "unknown location".to_string());
        buffer.append(format!(
            "{} PANIC navpoint::panic {} [{}]",
            format_timestamp(SystemTime::now()),
            message,
            location,
        ));
        previous(panic);
    }));
}

fn timestamp() -> std::time::Duration {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
}

fn format_timestamp(time: SystemTime) -> String {
    let duration = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    format!("{}.{:06}", duration.as_secs(), duration.subsec_micros())
}

fn default_export_directory() -> io::Result<PathBuf> {
    if let Some(directory) = std::env::var_os("NAVPOINT_LOG_DIR") {
        return Ok(PathBuf::from(directory));
    }
    platform_export_directory()
}

#[cfg(target_os = "android")]
fn platform_export_directory() -> io::Result<PathBuf> {
    let app = bevy::android::ANDROID_APP.get().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "Android application is not initialized",
        )
    })?;
    app.external_data_path()
        .or_else(|| app.internal_data_path())
        .map(|path| path.join("logs"))
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "Android application data directory is unavailable",
            )
        })
}

#[cfg(all(not(target_os = "android"), target_os = "windows"))]
fn platform_export_directory() -> io::Result<PathBuf> {
    Ok(std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Navpoint")
        .join("logs"))
}

#[cfg(all(not(target_os = "android"), not(target_os = "windows")))]
fn platform_export_directory() -> io::Result<PathBuf> {
    if let Some(directory) = std::env::var_os("XDG_STATE_HOME") {
        return Ok(PathBuf::from(directory).join("navpoint").join("logs"));
    }
    if let Some(home) = std::env::var_os("HOME") {
        return Ok(PathBuf::from(home)
            .join(".local")
            .join("state")
            .join("navpoint")
            .join("logs"));
    }
    Ok(std::env::temp_dir().join("navpoint-logs"))
}

pub(crate) fn log_startup(
    buffer: Res<LogBuffer>,
    bounds: Option<Res<SectorBounds>>,
    config: Option<Res<SimulationConfig>>,
    stations: Query<(Entity, &Position, &Station)>,
) {
    info!(
        target: "navpoint::lifecycle",
        version = option_env!("NAVPOINT_BUILD_VERSION").unwrap_or(env!("CARGO_PKG_VERSION")),
        os = std::env::consts::OS,
        arch = std::env::consts::ARCH,
        "Navpoint started"
    );
    if let (Some(bounds), Some(config)) = (bounds, config) {
        info!(
            target: "navpoint::simulation",
            bounds = ?bounds.half_extents,
            config = ?*config,
            "Simulation configuration"
        );
    } else {
        info!(
            target: "navpoint::lifecycle",
            "Main menu started; sector initialization is lazy"
        );
    }
    for (entity, position, station) in &stations {
        info!(
            target: "navpoint::simulation",
            entity = ?entity,
            position = ?position.0,
            station_id = station.id,
            docking_radius = station.docking_radius,
            "Station spawned"
        );
    }
    info!(
        target: "navpoint::logging",
        retained = buffer.len() as u64,
        max_entries = MAX_LOG_ENTRIES as u64,
        max_bytes = MAX_LOG_BYTES as u64,
        "Log capture initialized"
    );
}

/// Record the configuration and station hierarchy when lazy sector creation
/// actually happens, rather than incorrectly logging them at menu startup.
pub(crate) fn log_sector_initialized(world: &mut World) {
    let sector = world
        .get_resource::<TestSector>()
        .expect("sector initialized before logging")
        .clone();
    let bounds = *world
        .get_resource::<SectorBounds>()
        .expect("sector bounds initialized before logging");
    let config = *world
        .get_resource::<SimulationConfig>()
        .expect("simulation config initialized before logging");
    info!(
        target: "navpoint::lifecycle",
        player = ?sector.player,
        stations = ?sector.stations,
        npcs = ?sector.npcs,
        "Sector initialized"
    );
    info!(
        target: "navpoint::simulation",
        bounds = ?bounds.half_extents,
        config = ?config,
        "Simulation configuration"
    );
    let mut stations = world.query::<(Entity, &Position, &Station)>();
    for (entity, position, station) in stations.iter(world) {
        info!(
            target: "navpoint::simulation",
            entity = ?entity,
            position = ?position.0,
            station_id = station.id,
            docking_radius = station.docking_radius,
            "Station spawned"
        );
    }
}

type PlayerLogData = (
    Entity,
    &'static Position,
    &'static Velocity,
    &'static Heading,
    Option<&'static DockedTo>,
    &'static ShipState,
    &'static EnergyState,
    &'static CargoHold,
    &'static ModuleInventory,
);
type NpcLogData = (
    Entity,
    &'static Position,
    &'static Velocity,
    &'static Activity,
    &'static NpcShip,
    &'static ShipState,
    &'static EnergyState,
    &'static CargoHold,
    &'static ModuleInventory,
);
type StationLogData = (
    Entity,
    &'static StationHull,
    &'static EnergyState,
    &'static StationInventory,
    &'static StationModuleInventory,
    &'static StationDefense,
);

fn log_m2_ship_state(
    entity: Entity,
    state: &ShipState,
    energy: &EnergyState,
    cargo: &CargoHold,
    inventory: &ModuleInventory,
) {
    // This helper is called only after the 1 Hz gate above.  Hardpoint Vec
    // order is retained in the Debug representation for deterministic logs.
    bevy::log::trace!(
        target: "navpoint::simulation",
        entity = ?entity,
        hull = state.hull,
        hull_max = state.hull_max,
        mass_total = state.total_mass,
        mass_reference = state.reference_mass,
        mass_module = state.module_mass,
        mass_factor = state.mass_factor,
        energy_stored = energy.stored,
        energy_capacity = energy.capacity,
        energy_generation = energy.generation_rate,
        propulsion_ratio = state.propulsion_supply_ratio,
        cargo_volume = cargo.used_volume(),
        cargo_volume_capacity = cargo.volume_capacity,
        cargo_mass = cargo.used_mass(),
        cargo_mass_capacity = cargo.mass_capacity,
        hardpoints = ?&inventory.hardpoints,
        "M2 ship aggregate"
    );
}

pub(crate) fn log_simulation_state(
    time: Res<Time>,
    mut last_snapshot: Local<Option<f64>>,
    control: Res<ControlInput>,
    players: Query<PlayerLogData, With<PlayerShip>>,
    npcs: Query<NpcLogData>,
    stations: Query<StationLogData>,
) {
    let now = time.elapsed_secs_f64();
    if last_snapshot.is_some_and(|last| now - last < 1.0) {
        return;
    }
    *last_snapshot = Some(now);

    for (entity, position, velocity, heading, docked, state, energy, cargo, inventory) in &players {
        bevy::log::trace!(
            target: "navpoint::simulation",
            entity = ?entity,
            position = ?position.0,
            velocity = ?velocity.0,
            heading = ?*heading,
            throttle = control.throttle,
            turn = control.turn,
            pitch_input = control.pitch,
            docked = docked.is_some(),
            "Player state"
        );
        log_m2_ship_state(entity, state, energy, cargo, inventory);
    }
    for (entity, position, velocity, activity, npc, state, energy, cargo, inventory) in &npcs {
        bevy::log::trace!(
            target: "navpoint::simulation",
            entity = ?entity,
            position = ?position.0,
            velocity = ?velocity.0,
            activity = ?*activity,
            target_index = npc.target_index,
            waypoint = ?npc.waypoints[npc.target_index],
            "NPC state"
        );
        log_m2_ship_state(entity, state, energy, cargo, inventory);
    }
    for (entity, hull, energy, inventory, modules, defense) in &stations {
        bevy::log::trace!(
            target: "navpoint::simulation",
            entity = ?entity,
            hull = hull.hull,
            hull_max = hull.hull_max,
            energy_stored = energy.stored,
            energy_capacity = energy.capacity,
            energy_generation = energy.generation_rate,
            cargo_volume = inventory.cargo.used_volume(),
            cargo_volume_capacity = inventory.cargo.volume_capacity,
            cargo_mass = inventory.cargo.used_mass(),
            cargo_mass_capacity = inventory.cargo.mass_capacity,
            modules = ?&modules.modules,
            defense = ?defense,
            "M2 station aggregate"
        );
    }
}

/// Drain command results in FIFO order, updating HUD feedback and logging
/// each outcome.  Successful results clear `last_error` so a recovered
/// command removes the stale red ERR; an error from a later command in the
/// same batch is preserved because results are drained in order.
fn drain_command_results(results: &mut CommandResults, feedback: &mut CommandFeedback) {
    for result in results.items.drain(..) {
        let command = result.command;
        // Building, changing ships and orders speak for themselves.
        if let Some(line) = crate::build_panel::message(&command, &result.result)
            .or_else(|| crate::order_panel::message(&command, &result.result))
        {
            match line {
                Ok(line) => {
                    feedback.last_error = None;
                    feedback.last_result = Some(line);
                    bevy::log::info!(
                        target: "navpoint::commands",
                        command = ?command,
                        "Command succeeded"
                    );
                }
                Err(line) => {
                    feedback.last_error = Some(line.clone());
                    feedback.last_result = Some(line);
                    bevy::log::error!(
                        target: "navpoint::commands",
                        command = ?command,
                        error = ?result.result,
                        "Command failed"
                    );
                }
            }
            continue;
        }
        match result.result {
            Ok(success) => {
                feedback.last_error = None;
                feedback.last_result = Some(format!("{command:?} => {success:?}"));
                bevy::log::info!(
                    target: "navpoint::commands",
                    command = ?command,
                    success = ?success,
                    "Command succeeded"
                );
            }
            Err(error) => {
                let message = format!("{command:?} => {error:?}");
                feedback.last_error = Some(message.clone());
                feedback.last_result = Some(message);
                bevy::log::error!(
                    target: "navpoint::commands",
                    command = ?command,
                    error = ?error,
                    "Command failed"
                );
            }
        }
    }
}

/// Log one combat event to the appropriate target stream.
fn log_combat_event(event: CombatEvent) {
    match event {
        CombatEvent::WeaponFired { shot } => {
            bevy::log::info!(
                target: "navpoint::combat",
                owner = ?shot.owner,
                target = ?shot.target,
                hardpoint_index = shot.hardpoint_index,
                weapon_id = shot.weapon_id,
                damage = shot.damage,
                "Weapon fired"
            );
        }
        CombatEvent::ShotMissed {
            owner,
            target,
            weapon,
            ..
        } => {
            bevy::log::info!(
                target: "navpoint::combat",
                ?owner,
                ?target,
                weapon_id = weapon.id,
                "Shot missed"
            );
        }
        CombatEvent::ShieldDamaged {
            target,
            requested_damage,
            absorbed_damage,
            shield_remaining,
            collapsed,
        } => {
            bevy::log::info!(
                target: "navpoint::combat",
                target = ?target,
                requested_damage,
                absorbed_damage,
                shield_remaining,
                collapsed,
                "Shield damaged"
            );
        }
        CombatEvent::StationHostile { station, ship } => {
            bevy::log::info!(
                target: "navpoint::combat",
                ?station,
                ?ship,
                "Station turns hostile"
            );
        }
        CombatEvent::HullDamaged {
            target,
            requested_damage,
            applied_damage,
            hull_remaining,
        } => {
            bevy::log::info!(
                target: "navpoint::combat",
                target = ?target,
                requested_damage,
                applied_damage,
                hull_remaining,
                "Hull damaged"
            );
        }
        CombatEvent::RepairApplied {
            station,
            ship,
            hull_repaired,
            module_hull_repaired,
        } => {
            bevy::log::info!(
                target: "navpoint::station",
                station = ?station,
                ship = ?ship,
                hull_repaired,
                module_hull_repaired,
                "Repair applied"
            );
        }
        CombatEvent::ProductionStarted {
            station,
            module_instance_id,
            recipe,
        } => {
            bevy::log::info!(
                target: "navpoint::station",
                station = ?station,
                module_instance_id,
                recipe,
                "Production started"
            );
        }
        CombatEvent::ProductionCompleted {
            station,
            module_instance_id,
            recipe,
        } => {
            bevy::log::info!(
                target: "navpoint::station",
                station = ?station,
                module_instance_id,
                recipe,
                "Production completed"
            );
        }
        CombatEvent::ProductionOutputPending {
            station,
            module_instance_id,
            recipe,
        } => {
            bevy::log::warn!(
                target: "navpoint::station",
                station = ?station,
                module_instance_id,
                recipe,
                "Production output pending"
            );
        }
        CombatEvent::ProductionOutputDelivered {
            station,
            module_instance_id,
            recipe,
        } => {
            bevy::log::info!(
                target: "navpoint::station",
                station = ?station,
                module_instance_id,
                recipe,
                "Production output delivered"
            );
        }
        CombatEvent::MineLaid { owner, weapon, .. } => {
            bevy::log::info!(
                target: "navpoint::combat",
                ?owner,
                weapon_id = weapon.id,
                "Mine laid"
            );
        }
        CombatEvent::ProjectileImpact {
            weapon,
            owner,
            target,
            ..
        } => {
            bevy::log::info!(
                target: "navpoint::combat",
                ?owner,
                ?target,
                weapon_id = weapon.id,
                "Projectile impact"
            );
        }
        CombatEvent::ProjectileIntercepted { weapon, by, .. } => {
            bevy::log::info!(
                target: "navpoint::combat",
                ?by,
                weapon_id = weapon.id,
                "Projectile intercepted"
            );
        }
        CombatEvent::ProjectileDecoyed { weapon, .. } => {
            bevy::log::info!(
                target: "navpoint::combat",
                weapon_id = weapon.id,
                "Projectile drawn off by a decoy"
            );
        }
        CombatEvent::PointDefenseFired { owner, weapon, .. } => {
            bevy::log::debug!(
                target: "navpoint::combat",
                ?owner,
                weapon_id = weapon.id,
                "Point defense fired"
            );
        }
        CombatEvent::EffectApplied {
            target,
            effect,
            seconds,
        } => {
            bevy::log::info!(
                target: "navpoint::combat",
                ?target,
                ?effect,
                seconds,
                "Weapon effect started"
            );
        }
    }
}

/// Drain the append-only M2 streams every Update and retain only the latest
/// compact feedback strings for the HUD.  No fixed-tick logger is involved.
pub(crate) fn drain_m2_events(
    mut results: ResMut<CommandResults>,
    mut events: ResMut<CombatEvents>,
    mut feedback: ResMut<CommandFeedback>,
    mut beams: Option<ResMut<crate::combat_beams::PendingWeaponBeams>>,
    mut shield_hits: Option<ResMut<crate::shield_view::PendingShieldHits>>,
    mut ordnance: Option<ResMut<crate::ordnance::PendingOrdnanceEvents>>,
) {
    drain_command_results(&mut results, &mut feedback);
    for event in events.items.drain(..) {
        if let CombatEvent::WeaponFired { shot } = &event
            && crate::combat_beams::draws_pulse(shot.weapon)
            && let Some(queue) = beams.as_deref_mut()
        {
            queue.shots.push((*shot, None));
        }
        if let CombatEvent::ShotMissed {
            owner,
            hardpoint_index,
            end,
            ..
        } = &event
            && let Some(queue) = beams.as_deref_mut()
        {
            queue.miss(*owner, *hardpoint_index, *end);
        }
        if let Some(queue) = ordnance.as_deref_mut()
            && crate::ordnance::has_visual(&event)
        {
            queue.0.push(event.clone());
        }
        if let CombatEvent::ShieldDamaged {
            target, collapsed, ..
        } = &event
            && let Some(queue) = shield_hits.as_deref_mut()
        {
            queue.hits.push(crate::shield_view::ShieldHitNotice {
                target: *target,
                collapsed: *collapsed,
            });
        }
        log_combat_event(event);
    }
}

pub(crate) fn fps_smoothed(diagnostics: &DiagnosticsStore) -> Option<f64> {
    diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|diagnostic| diagnostic.smoothed().or_else(|| diagnostic.value()))
}

pub(crate) fn log_fps(
    time: Res<Time>,
    diagnostics: Res<DiagnosticsStore>,
    mut last_log: Local<Option<f64>>,
) {
    let now = time.elapsed_secs_f64();
    if last_log.is_some_and(|last| now - last < 1.0) {
        return;
    }
    let Some(fps) = diagnostics.get(&FrameTimeDiagnosticsPlugin::FPS) else {
        return;
    };
    let Some(current_fps) = fps.value() else {
        return;
    };
    let Some(frame_time_ms) = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FRAME_TIME)
        .and_then(|diagnostic| diagnostic.value())
    else {
        return;
    };
    *last_log = Some(now);
    bevy::log::trace!(
        target: "navpoint::performance",
        fps = current_fps,
        smoothed_fps = fps_smoothed(&diagnostics).unwrap_or(current_fps),
        frame_time_ms,
        "FPS measurement"
    );
}

/// Installs a permissive no-op global default tracing subscriber once per
/// test process.
///
/// tracing caches each callsite's `Interest` in a process-global atomic and
/// recomputes it on every `Dispatch::new` from the set of *live registered*
/// subscribers.  The cache entry becomes `Interest::never()` when a callsite
/// is first registered (or rebuilt) while no permissive subscriber is live —
/// for example when another parallel test emits the same product log callsite
/// with no subscriber installed, or on a task-pool worker thread where a
/// thread-local `with_default` subscriber does not apply.  A `never` entry
/// skips the event before it reaches any subscriber, which made log-capture
/// tests flaky under the parallel test harness.  Because `Interest::and`
/// yields `sometimes` whenever opinions differ, a permanently live permissive
/// global subscriber takes part in every rebuild and makes a `never` entry
/// impossible; thread-local `with_default` subscribers still override it on
/// their own thread, so capture behavior is unchanged.  Before the first
/// subscriber exists the global max-level gate is OFF, so earlier emissions
/// are skipped without registering callsites.
#[cfg(test)]
pub(crate) fn ensure_global_log_subscriber() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let _ = bevy::log::tracing::subscriber::set_global_default(
            bevy::log::tracing_subscriber::Registry::default(),
        );
    });
}

#[cfg(test)]
mod tests {
    use super::{
        CaptureLayer, LogBuffer, append_to_state, drain_m2_events, ensure_global_log_subscriber,
        fps_smoothed, log_fps, log_plugin,
    };
    use crate::actions::CommandFeedback;
    use bevy::{
        diagnostic::{
            Diagnostic, DiagnosticMeasurement, DiagnosticsStore, FrameTimeDiagnosticsPlugin,
        },
        ecs::schedule::SingleThreadedExecutor,
        log::{
            info,
            tracing_subscriber::{EnvFilter, prelude::*, registry::Registry},
        },
        platform::time::Instant,
        prelude::*,
    };
    use navpoint_simulation::{
        CombatEvent, CombatEvents, CommandError, CommandResult, CommandResults, CommandSuccess,
        SimulationCommand, WeaponError,
    };
    use std::time::Duration;

    fn diagnostics() -> DiagnosticsStore {
        let mut store = DiagnosticsStore::default();
        let mut fps = Diagnostic::new(FrameTimeDiagnosticsPlugin::FPS);
        fps.add_measurement(DiagnosticMeasurement {
            time: Instant::now(),
            value: 60.0,
        });
        store.add(fps);
        let mut frame_time = Diagnostic::new(FrameTimeDiagnosticsPlugin::FRAME_TIME);
        frame_time.add_measurement(DiagnosticMeasurement {
            time: Instant::now(),
            value: 16.5,
        });
        store.add(frame_time);
        store
    }

    fn update_with_capture(app: &mut App, buffer: &LogBuffer) {
        ensure_global_log_subscriber();
        let filter = EnvFilter::builder().parse_lossy("navpoint=trace");
        let subscriber = Registry::default()
            .with(CaptureLayer {
                buffer: buffer.clone(),
            })
            .with(filter);
        bevy::log::tracing::subscriber::with_default(subscriber, || app.update());
    }

    #[test]
    fn capture_layer_records_structured_events() {
        ensure_global_log_subscriber();
        let buffer = LogBuffer::default();
        let subscriber = Registry::default().with(CaptureLayer {
            buffer: buffer.clone(),
        });
        bevy::log::tracing::subscriber::with_default(subscriber, || {
            info!(target: "navpoint::test", answer = 42, "structured message");
        });
        let snapshot = buffer.snapshot();
        assert_eq!(snapshot.entries.len(), 1);
        assert!(snapshot.entries[0].contains("navpoint::test"));
        assert!(snapshot.entries[0].contains("answer=42"));
        assert!(snapshot.entries[0].contains("structured message"));
    }

    #[test]
    fn log_filter_keeps_navpoint_trace_without_external_trace() {
        ensure_global_log_subscriber();
        let plugin = log_plugin();
        let filter =
            EnvFilter::builder().parse_lossy(format!("{},{}", plugin.level, plugin.filter));
        let buffer = LogBuffer::default();
        let subscriber = Registry::default()
            .with(CaptureLayer {
                buffer: buffer.clone(),
            })
            .with(filter);
        bevy::log::tracing::subscriber::with_default(subscriber, || {
            bevy::log::trace!(target: "navpoint::test", "navpoint trace");
            bevy::log::trace!(target: "external::test", "external trace");
            bevy::log::debug!(target: "external::test", "external debug");
            info!(target: "external::test", "external info");
        });

        let snapshot = buffer.snapshot();
        assert_eq!(snapshot.entries.len(), 2);
        assert!(snapshot.entries[0].contains("navpoint trace"));
        assert!(snapshot.entries[1].contains("external info"));
    }

    #[test]
    fn fps_logging_is_limited_to_one_entry_per_second() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .insert_resource(diagnostics())
            .add_systems(Update, log_fps);
        app.get_schedule_mut(Update)
            .expect("update schedule should exist")
            .set_executor(SingleThreadedExecutor::new());
        let buffer = LogBuffer::default();

        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs(1));
        assert_eq!(app.world().resource::<Time>().elapsed_secs_f64(), 1.0);
        let store = app.world().resource::<DiagnosticsStore>();
        assert_eq!(
            store
                .get(&FrameTimeDiagnosticsPlugin::FPS)
                .and_then(|diagnostic| diagnostic.value()),
            Some(60.0)
        );
        assert_eq!(
            store
                .get(&FrameTimeDiagnosticsPlugin::FRAME_TIME)
                .and_then(|diagnostic| diagnostic.value()),
            Some(16.5)
        );
        update_with_capture(&mut app, &buffer);
        assert_eq!(buffer.len(), 1);
        assert_eq!(fps_smoothed(app.world().resource()), Some(60.0));
        let snapshot = buffer.snapshot();
        assert!(snapshot.entries[0].contains("navpoint::performance"));
        assert!(snapshot.entries[0].contains("fps=60.0"));
        assert!(snapshot.entries[0].contains("smoothed_fps=60.0"));
        assert!(snapshot.entries[0].contains("frame_time_ms=16.5"));

        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(500));
        update_with_capture(&mut app, &buffer);
        assert_eq!(buffer.len(), 1);

        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(500));
        update_with_capture(&mut app, &buffer);
        assert_eq!(buffer.len(), 2);
    }

    #[test]
    fn m2_command_and_combat_streams_are_drained_and_logged() {
        let mut app = App::new();
        app.init_resource::<CommandResults>()
            .init_resource::<CombatEvents>()
            .init_resource::<CommandFeedback>()
            .add_systems(Update, drain_m2_events);
        app.get_schedule_mut(Update)
            .expect("update schedule should exist")
            .set_executor(SingleThreadedExecutor::new());
        let entity = app.world_mut().spawn_empty().id();
        app.world_mut()
            .resource_mut::<CommandResults>()
            .items
            .extend([
                CommandResult {
                    command: SimulationCommand::AssignTarget {
                        owner: entity,
                        hardpoint_index: 0,
                        target: None,
                    },
                    result: Ok(CommandSuccess::TargetAssigned),
                },
                CommandResult {
                    command: SimulationCommand::SetWeaponTrigger {
                        ship: entity,
                        hardpoint_index: 99,
                        triggered: true,
                    },
                    result: Err(CommandError::Weapon(WeaponError::UnknownHardpoint)),
                },
            ]);
        app.world_mut()
            .resource_mut::<CombatEvents>()
            .items
            .extend([
                CombatEvent::HullDamaged {
                    target: entity,
                    requested_damage: 12.0,
                    applied_damage: 12.0,
                    hull_remaining: 88.0,
                },
                CombatEvent::ProductionStarted {
                    station: entity,
                    module_instance_id: 7,
                    recipe: "test_recipe",
                },
            ]);
        let buffer = LogBuffer::default();
        update_with_capture(&mut app, &buffer);

        assert!(app.world().resource::<CommandResults>().items.is_empty());
        assert!(app.world().resource::<CombatEvents>().items.is_empty());
        assert!(
            app.world()
                .resource::<CommandFeedback>()
                .last_error
                .as_deref()
                .is_some_and(|error| error.contains("UnknownHardpoint"))
        );
        let snapshot = buffer.snapshot();
        assert!(
            snapshot.entries.iter().any(|entry| {
                entry.contains("navpoint::commands") && entry.contains("Command succeeded")
            }),
            "{:?}",
            snapshot.entries
        );
        assert!(snapshot.entries.iter().any(|entry| {
            entry.contains("navpoint::commands") && entry.contains("Command failed")
        }));
        assert!(
            snapshot.entries.iter().any(|entry| {
                entry.contains("navpoint::combat") && entry.contains("Hull damaged")
            })
        );
        assert!(snapshot.entries.iter().any(|entry| {
            entry.contains("navpoint::station") && entry.contains("Production started")
        }));
    }

    #[test]
    fn successful_results_clear_last_error_and_later_failures_are_preserved() {
        ensure_global_log_subscriber();
        let mut app = App::new();
        app.init_resource::<CommandResults>()
            .init_resource::<CombatEvents>()
            .init_resource::<CommandFeedback>()
            .add_systems(Update, drain_m2_events);
        let entity = app.world_mut().spawn_empty().id();
        let ok_result = |hardpoint_index| CommandResult {
            command: SimulationCommand::AssignTarget {
                owner: entity,
                hardpoint_index,
                target: None,
            },
            result: Ok(CommandSuccess::TargetAssigned),
        };
        let err_result = || CommandResult {
            command: SimulationCommand::SetWeaponTrigger {
                ship: entity,
                hardpoint_index: 99,
                triggered: true,
            },
            result: Err(CommandError::Weapon(WeaponError::UnknownHardpoint)),
        };

        // A successful result clears a stale error.
        app.world_mut().resource_mut::<CommandFeedback>().last_error =
            Some("stale error".to_string());
        app.world_mut()
            .resource_mut::<CommandResults>()
            .items
            .push(ok_result(0));
        app.update();
        assert_eq!(app.world().resource::<CommandFeedback>().last_error, None);
        assert!(
            app.world()
                .resource::<CommandFeedback>()
                .last_result
                .is_some()
        );

        // FIFO order: a failure after a success in the same batch is preserved.
        app.world_mut()
            .resource_mut::<CommandResults>()
            .items
            .extend([ok_result(1), err_result()]);
        app.update();
        assert!(
            app.world()
                .resource::<CommandFeedback>()
                .last_error
                .as_deref()
                .is_some_and(|error| error.contains("UnknownHardpoint"))
        );

        // A later success clears the error again.
        app.world_mut()
            .resource_mut::<CommandResults>()
            .items
            .extend([err_result(), ok_result(2)]);
        app.update();
        assert_eq!(app.world().resource::<CommandFeedback>().last_error, None);
    }

    #[test]
    fn ring_buffer_evicts_the_oldest_entries() {
        let buffer = LogBuffer::with_limits(2, 1024);
        buffer.append("one".to_string());
        buffer.append("two".to_string());
        buffer.append("three".to_string());
        let snapshot = buffer.snapshot();
        assert_eq!(snapshot.entries, ["two", "three"]);
        assert_eq!(snapshot.captured, 3);
        assert_eq!(snapshot.dropped, 1);
    }

    #[test]
    fn ring_buffer_enforces_its_byte_limit() {
        let buffer = LogBuffer::with_limits(10, 16);
        for _ in 0..10 {
            buffer.append("0123456789abcdef".to_string());
        }
        let snapshot = buffer.snapshot();
        assert!(snapshot.bytes <= 16);
        assert!(!snapshot.entries.is_empty());
        assert!(snapshot.dropped > 0);
    }

    #[test]
    fn export_writes_header_and_retained_entries() {
        let buffer = LogBuffer::with_limits(10, 1024);
        buffer.append("test log entry".to_string());
        let directory = std::env::temp_dir().join(format!(
            "navpoint-log-test-{}-{}",
            std::process::id(),
            super::timestamp().as_nanos()
        ));
        let path = buffer
            .export_to(&directory)
            .expect("log export should succeed");
        let contents = std::fs::read_to_string(&path).expect("export should be readable");
        assert!(contents.contains("# Navpoint log export"));
        assert!(contents.contains("# captured: 1"));
        assert!(contents.contains("test log entry"));
        std::fs::remove_dir_all(directory).expect("test directory should be removable");
    }

    #[test]
    fn oversized_lines_are_truncated_at_utf8_boundaries() {
        let mut state = super::LogState {
            max_entries: 1,
            max_bytes: 5,
            ..Default::default()
        };
        append_to_state(&mut state, "aäöü".to_string());
        let entry = state.entries.front().expect("entry should be retained");
        assert!(entry.line.is_char_boundary(entry.line.len()));
        assert!(entry.bytes <= 5);
    }
}

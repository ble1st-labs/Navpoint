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
    Activity, ControlInput, DockedTo, Heading, NpcShip, PlayerShip, Position, SectorBounds,
    SimulationConfig, Station, Velocity,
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
    LogPlugin {
        level: Level::INFO,
        filter: format!("navpoint=trace,{}", bevy::log::DEFAULT_FILTER),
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
    bounds: Res<SectorBounds>,
    config: Res<SimulationConfig>,
    stations: Query<(Entity, &Position, &Station)>,
) {
    info!(
        target: "navpoint::lifecycle",
        version = option_env!("NAVPOINT_BUILD_VERSION").unwrap_or(env!("CARGO_PKG_VERSION")),
        os = std::env::consts::OS,
        arch = std::env::consts::ARCH,
        "Navpoint started"
    );
    info!(
        target: "navpoint::simulation",
        bounds = ?bounds.half_extents,
        config = ?*config,
        "Simulation configuration"
    );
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

type PlayerLogData = (
    Entity,
    &'static Position,
    &'static Velocity,
    &'static Heading,
    Option<&'static DockedTo>,
);
type NpcLogData = (
    Entity,
    &'static Position,
    &'static Velocity,
    &'static Activity,
    &'static NpcShip,
);

pub(crate) fn log_simulation_state(
    time: Res<Time>,
    mut last_snapshot: Local<Option<f64>>,
    control: Res<ControlInput>,
    players: Query<PlayerLogData, With<PlayerShip>>,
    npcs: Query<NpcLogData>,
) {
    let now = time.elapsed_secs_f64();
    if last_snapshot.is_some_and(|last| now - last < 1.0) {
        return;
    }
    *last_snapshot = Some(now);

    for (entity, position, velocity, heading, docked) in &players {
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
    }
    for (entity, position, velocity, activity, npc) in &npcs {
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

#[cfg(test)]
mod tests {
    use super::{CaptureLayer, LogBuffer, append_to_state, fps_smoothed, log_fps, log_plugin};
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

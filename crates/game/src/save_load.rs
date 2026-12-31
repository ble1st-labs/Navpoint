//! Save and reload integration between the live Bevy game world and
//! `navpoint-persistence` (SQLite).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::{env, io};

use bevy::prelude::*;
use navpoint_persistence::{
    PersistenceError, SaveMetadata, SqlitePaths, SqlitePersistence, StableIdRegistry,
};
use navpoint_simulation::{
    ActiveSector, Activity, Aim, Asteroid, Attackers, CargoHold, CombatEffects, CombatEvents,
    CommandQueue, CommandResults, Construction, ControlInput, DockedTo, EnergyState,
    EscapePodDrift, EscapePodEjected, FleetCounter, FreightContainer, FreightLink, Freighter,
    GameStockMode, HOME_SECTOR, Haulers, Heading, HitRandom, Industry, Installation, MainDriveOff,
    MiningBeams, ModuleInventory, Moored, NpcMiner, NpcShip, NpcTrader, OrderBook, OrdnanceRef,
    OrdnanceStore, PlayerShip, Position, ProjectileCounter, SectorBounds, SectorGeneration,
    SectorRegistry, SectorStore, ShieldState, ShipControlInput, ShipOrders, ShipState,
    SimulationConfig, SimulationEvents, Station, StationBufferCapacity, StationDefense,
    StationHull, StationInventory, StationModuleInventory, StationTrade, SustainedBeams,
    TerminalStocks, TestSector, ThrusterState, TurretMode, Velocity, apply_installation_state,
    ensure_installations, installation_states, resident_ordnance, spawn_home_fleet,
    spawn_installation, spawn_ordnance, stations_in, sync_moorings,
};

const SAVE_SLOT: &str = "slot1";

/// Default local save directory (`$XDG_DATA_HOME/navpoint/saves` or
/// `$HOME/.local/share/navpoint/saves`).
pub(crate) fn default_save_directory() -> io::Result<PathBuf> {
    if let Some(xdg) = env::var_os("XDG_DATA_HOME")
        && !xdg.is_empty()
    {
        return Ok(PathBuf::from(xdg).join("navpoint").join("saves"));
    }
    if let Some(home) = env::var_os("HOME")
        && !home.is_empty()
    {
        return Ok(PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("navpoint")
            .join("saves"));
    }
    Ok(PathBuf::from(".navpoint_saves"))
}

/// Assign deterministic stable IDs to every entity and installed/stowed module
/// in the currently resident sector.
fn register_sector_ids(world: &World) -> Result<StableIdRegistry, String> {
    let sector = world
        .get_resource::<TestSector>()
        .ok_or_else(|| "no active sector to save".to_string())?;
    let mut ids = StableIdRegistry::new();
    let prefix = format!("s{}", sector.id);

    ids.register_entity(sector.player, format!("ship.player.{prefix}"))
        .map_err(|e| format!("{e:?}"))?;
    register_ship_modules(
        world,
        &mut ids,
        sector.player,
        &format!("ship.player.{prefix}"),
    )?;

    for (index, &station) in sector.stations.iter().enumerate() {
        let sid = format!("station.{prefix}.{index}");
        ids.register_entity(station, sid.clone())
            .map_err(|e| format!("{e:?}"))?;
        if let Some(modules) = world.get::<StationModuleInventory>(station) {
            for module in &modules.modules {
                ids.register_station_module(
                    station,
                    module.instance_id,
                    format!("{sid}.mod.{}", module.instance_id),
                )
                .map_err(|e| format!("{e:?}"))?;
            }
        }
    }

    for (index, ship) in further_ships(world, sector).into_iter().enumerate() {
        let id = format!("ship.moored.{prefix}.{index}");
        ids.register_entity(ship, id.clone())
            .map_err(|e| format!("{e:?}"))?;
        register_ship_modules(world, &mut ids, ship, &id)?;
    }

    for (index, &npc) in sector.npcs.iter().enumerate() {
        let nid = format!("npc.{prefix}.{index}");
        ids.register_entity(npc, nid.clone())
            .map_err(|e| format!("{e:?}"))?;
        register_ship_modules(world, &mut ids, npc, &nid)?;
    }

    for (index, ship) in free_npcs(world, sector).into_iter().enumerate() {
        let id = format!("ship.free.{prefix}.{index}");
        ids.register_entity(ship, id.clone())
            .map_err(|e| format!("{e:?}"))?;
        register_ship_modules(world, &mut ids, ship, &id)?;
    }

    Ok(ids)
}

/// NPC ships which belong to no sector's content: the freighters.
fn free_npcs(world: &World, sector: &TestSector) -> Vec<Entity> {
    world
        .get_resource::<SectorRegistry>()
        .map_or_else(Vec::new, |registry| {
            registry
                .npcs
                .iter()
                .copied()
                .filter(|npc| !sector.npcs.contains(npc))
                .filter(|&npc| world.get::<ShipState>(npc).is_some())
                .collect()
        })
}

/// The player's other ships: all of the registry besides the flown one and
/// the NPCs.
fn further_ships(world: &World, sector: &TestSector) -> Vec<Entity> {
    world
        .get_resource::<SectorRegistry>()
        .map_or_else(Vec::new, |registry| {
            registry
                .ships
                .iter()
                .copied()
                .filter(|&ship| ship != sector.player && !sector.npcs.contains(&ship))
                .filter(|&ship| world.get::<ShipState>(ship).is_some())
                .collect()
        })
}

fn register_ship_modules(
    world: &World,
    ids: &mut StableIdRegistry,
    ship: Entity,
    owner_id: &str,
) -> Result<(), String> {
    let Some(inventory) = world.get::<ModuleInventory>(ship) else {
        return Ok(());
    };
    for module in &inventory.modules {
        ids.register_ship_module(
            ship,
            module.instance_id,
            format!("{owner_id}.mod.{}", module.instance_id),
        )
        .map_err(|e| format!("{e:?}"))?;
    }
    for stowed in &inventory.stowed_modules {
        ids.register_ship_module(
            ship,
            stowed.module.instance_id,
            format!("{owner_id}.stowed.{}", stowed.module.instance_id),
        )
        .map_err(|e| format!("{e:?}"))?;
    }
    Ok(())
}

fn remove_sqlite_bundle(paths: &SqlitePaths) {
    for base in [&paths.content, &paths.save, &paths.infrastructure] {
        let _ = std::fs::remove_file(base);
        for suffix in ["-wal", "-shm", "-journal"] {
            let mut sidecar = base.as_os_str().to_os_string();
            sidecar.push(suffix);
            let _ = std::fs::remove_file(PathBuf::from(sidecar));
        }
    }
}

/// Save the active sector and all inactive sectors in [`SectorStore`] to
/// SQLite inside `directory`.
pub(crate) fn save_game_to(world: &mut World, directory: &Path) -> Result<u32, String> {
    std::fs::create_dir_all(directory).map_err(|e| format!("create save dir: {e}"))?;
    let paths = SqlitePaths::in_directory(directory, SAVE_SLOT).map_err(|e| format!("{e:?}"))?;
    let mut store = match SqlitePersistence::open(paths.clone()) {
        Ok(store) => store,
        Err(PersistenceError::Migration(reason)) => {
            warn!("alter Spielstand wird wegen geändertem Datenbank-Schema ersetzt: {reason}");
            remove_sqlite_bundle(&paths);
            SqlitePersistence::open(paths).map_err(|e| format!("{e:?}"))?
        }
        Err(err) => return Err(format!("{err:?}")),
    };

    let sector_id = world
        .get_resource::<TestSector>()
        .ok_or_else(|| "no active sector".to_string())?
        .id;
    let tick = world
        .get_resource::<SectorStore>()
        .and_then(|s| s.sectors.values().map(|st| st.tick).max())
        .unwrap_or(0);
    let ids = register_sector_ids(world)?;

    // Temporarily drain transient streams so capture_m2_snapshot accepts the
    // live world without discarding pending UI/log events.
    let saved_sim_events = world
        .get_resource_mut::<SimulationEvents>()
        .map(|mut e| std::mem::take(&mut e.items))
        .unwrap_or_default();
    let saved_combat_events = world
        .get_resource_mut::<CombatEvents>()
        .map(|mut e| std::mem::take(&mut e.items))
        .unwrap_or_default();
    let saved_cmd_results = world
        .get_resource_mut::<CommandResults>()
        .map(|mut r| std::mem::take(&mut r.items))
        .unwrap_or_default();

    let metadata = SaveMetadata::new(
        "save.slot.01",
        "world.local",
        format!("sector.s{sector_id}"),
        tick,
        env!("CARGO_PKG_VERSION"),
        store.content_manifest(),
    );
    let result = store
        .save_m2(world, &ids, &metadata)
        .map(|_| sector_id)
        .map_err(|e| format!("{e:?}"));

    if let Some(mut e) = world.get_resource_mut::<SimulationEvents>() {
        e.items = saved_sim_events;
    }
    if let Some(mut e) = world.get_resource_mut::<CombatEvents>() {
        e.items = saved_combat_events;
    }
    if let Some(mut r) = world.get_resource_mut::<CommandResults>() {
        r.items = saved_cmd_results;
    }
    result
}

/// Targets, attackers, effects and beams, once every ship and station of the
/// loaded world has its counterpart in the live one.  Modelled stations are
/// matched by their place.
fn remap_combat_state(live: &mut World, loaded: &World, mut remap: HashMap<Entity, Entity>) {
    for entity in loaded.iter_entities() {
        let (Some(station), Some(position), Some(heading)) = (
            entity.get::<Installation>(),
            entity.get::<Position>(),
            entity.get::<Heading>(),
        ) else {
            continue;
        };
        let new = spawn_installation(live, station.kind, station.sector, position.0, heading.yaw);
        remap.insert(entity.id(), new);
    }
    for (&old, &new) in &remap {
        if let Some(mut inventory) = live.get_mut::<ModuleInventory>(new) {
            let inventory = &mut *inventory;
            let stowed = inventory
                .stowed_modules
                .iter_mut()
                .filter_map(|stowed| stowed.hardpoint.as_mut());
            for hardpoint in inventory.hardpoints.iter_mut().chain(stowed) {
                hardpoint.target = hardpoint.target.and_then(|t| remap.get(&t).copied());
            }
        }
        if let Some(effects) = loaded.get::<CombatEffects>(old) {
            live.entity_mut(new).insert(*effects);
        }
        if let Some(attackers) = loaded.get::<Attackers>(old) {
            let mut attackers = attackers.clone();
            attackers.0.retain_mut(|attacker| {
                let mapped = remap.get(&attacker.entity);
                mapped.map(|&new| attacker.entity = new).is_some()
            });
            live.entity_mut(new).insert(attackers);
        }
        if let Some(beams) = loaded.get::<SustainedBeams>(old) {
            let mut beams = beams.clone();
            beams.beams.retain_mut(|beam| {
                let mapped = remap.get(&beam.target);
                mapped.map(|&new| beam.target = new).is_some()
            });
            live.entity_mut(new).insert(beams);
        }
    }
    remap_ordnance(live, loaded, &remap);
}

/// Projectiles, mines and decoys of the loaded game, in flight and stored.
/// Whatever has no counterpart in the live world is gone.
fn remap_ordnance(live: &mut World, loaded: &World, remap: &HashMap<Entity, Entity>) {
    let counterpart = |entity: Entity| remap.get(&entity).copied();
    let mut resident =
        resident_ordnance(loaded).map(|&entity| counterpart(entity).unwrap_or(Entity::PLACEHOLDER));
    for projectile in &mut resident.projectiles {
        if projectile.target == Some(Aim::Body(Entity::PLACEHOLDER)) {
            projectile.target = None;
        }
    }
    spawn_ordnance(live, &resident);
    let mut store = loaded
        .get_resource::<OrdnanceStore>()
        .cloned()
        .unwrap_or_default();
    for ordnance in store.sectors.values_mut() {
        *ordnance = ordnance.map(|&reference| match reference {
            OrdnanceRef::Kept(entity) => {
                counterpart(entity).map_or(OrdnanceRef::Gone, OrdnanceRef::Kept)
            }
            other => other,
        });
    }
    live.insert_resource(store);
    live.insert_resource(
        loaded
            .get_resource::<ProjectileCounter>()
            .copied()
            .unwrap_or_default(),
    );
    live.insert_resource(
        loaded
            .get_resource::<HitRandom>()
            .copied()
            .unwrap_or_default(),
    );
}

/// Load the saved active sector and all inactive sectors from SQLite inside
/// `directory` into the live Bevy `World`, replacing current sector entities
/// and triggering a clean visual re-presentation.
pub(crate) fn load_game_from(world: &mut World, directory: &Path) -> Result<u32, String> {
    let paths = SqlitePaths::in_directory(directory, SAVE_SLOT).map_err(|e| format!("{e:?}"))?;
    if !paths.content.is_file() || !paths.save.is_file() || !paths.infrastructure.is_file() {
        return Err("kein Spielstand vorhanden (zuerst SAVE F5 drücken)".to_string());
    }
    let mut store = match SqlitePersistence::open(paths) {
        Ok(store) => store,
        Err(PersistenceError::Migration(_)) => {
            return Err(
                "alter Spielstand passt nicht zum aktuellen Schema (mit SAVE F5 neu speichern)"
                    .to_string(),
            );
        }
        Err(err) => return Err(format!("{err:?}")),
    };
    let mut loaded = World::new();
    let mut loaded_ids = StableIdRegistry::new();
    store
        .load_m2(&mut loaded, &mut loaded_ids)
        .map_err(|error| match error {
            // Saves from before containers had their own entries count them
            // as part of the ship's hold.
            PersistenceError::DerivedStateMismatch(_) => {
                "alter Spielstand passt nicht zum aktuellen Stand (mit SAVE F5 neu speichern)"
                    .to_string()
            }
            error => format!("{error:?}"),
        })?;

    let sector_id = apply_loaded_simulation(world, &loaded);
    Ok(sector_id)
}

fn despawn_live_sector_entities(world: &mut World) {
    let mut to_despawn = Vec::new();
    if let Some(sector) = world.get_resource::<TestSector>().cloned() {
        to_despawn.push(sector.player);
        to_despawn.extend(sector.stations);
        to_despawn.extend(sector.npcs);
        to_despawn.extend(sector.gates);
    }
    if let Some(registry) = world.get_resource::<SectorRegistry>().cloned() {
        to_despawn.extend(registry.ships);
        to_despawn.extend(registry.stations);
        to_despawn.extend(registry.npcs);
    }
    {
        let mut query = world.query_filtered::<Entity, With<Asteroid>>();
        to_despawn.extend(query.iter(world));
    }
    {
        let mut query = world.query_filtered::<Entity, With<FreightContainer>>();
        to_despawn.extend(query.iter(world));
    }
    {
        let mut query = world.query_filtered::<Entity, With<Installation>>();
        to_despawn.extend(query.iter(world));
    }
    to_despawn.sort_by_key(|e| e.to_bits());
    to_despawn.dedup();
    for entity in to_despawn {
        crate::hardpoint_view::despawn_hardpoint_views_for_owner(world, entity);
        if let Ok(entity_mut) = world.get_entity_mut(entity) {
            entity_mut.despawn();
        }
    }
}

fn apply_loaded_simulation(live: &mut World, loaded: &World) -> u32 {
    let old_generation = live.get_resource::<SectorGeneration>().map_or(0, |g| g.0);
    despawn_live_sector_entities(live);
    // What is in flight belongs to the game being replaced.
    navpoint_simulation::reset_ordnance(live);

    let loaded_sector = loaded.resource::<TestSector>().clone();
    let mut remap: HashMap<Entity, Entity> = HashMap::new();

    let mut clone_entity = |old: Entity| -> Entity {
        if let Some(&mapped) = remap.get(&old) {
            return mapped;
        }
        let new = live.spawn_empty().id();
        if let Some(c) = loaded.get::<Position>(old) {
            live.entity_mut(new).insert(*c);
        }
        if let Some(c) = loaded.get::<Velocity>(old) {
            live.entity_mut(new).insert(*c);
        }
        if let Some(c) = loaded.get::<Heading>(old) {
            live.entity_mut(new).insert(*c);
        }
        if let Some(c) = loaded.get::<Activity>(old) {
            live.entity_mut(new).insert(*c);
        }
        if loaded.get::<PlayerShip>(old).is_some() {
            live.entity_mut(new).insert(PlayerShip);
        }
        if let Some(c) = loaded.get::<NpcShip>(old) {
            live.entity_mut(new).insert(*c);
        }
        if let Some(c) = loaded.get::<NpcTrader>(old) {
            live.entity_mut(new).insert(*c);
        }
        if let Some(c) = loaded.get::<NpcMiner>(old) {
            live.entity_mut(new).insert(*c);
        }
        if let Some(c) = loaded.get::<MiningBeams>(old) {
            live.entity_mut(new).insert(c.clone());
        }
        if let Some(c) = loaded.get::<Asteroid>(old) {
            live.entity_mut(new).insert(*c);
        }
        if let Some(c) = loaded.get::<ThrusterState>(old) {
            live.entity_mut(new).insert(*c);
        }
        if let Some(c) = loaded.get::<navpoint_simulation::Docks>(old) {
            live.entity_mut(new).insert(c.clone());
        }
        if let Some(c) = loaded.get::<navpoint_simulation::SalvagePod>(old) {
            live.entity_mut(new).insert(c.clone());
        }
        if loaded.get::<MainDriveOff>(old).is_some() {
            live.entity_mut(new).insert(MainDriveOff);
        }
        if let Some(c) = loaded.get::<EscapePodDrift>(old) {
            live.entity_mut(new).insert(*c);
        }
        if loaded.get::<EscapePodEjected>(old).is_some() {
            live.entity_mut(new).insert(EscapePodEjected);
        }
        if let Some(c) = loaded.get::<Station>(old) {
            live.entity_mut(new).insert(*c);
        }
        if let Some(c) = loaded.get::<StationInventory>(old) {
            live.entity_mut(new).insert(c.clone());
        }
        if let Some(c) = loaded.get::<StationBufferCapacity>(old) {
            live.entity_mut(new).insert(*c);
        }
        if let Some(c) = loaded.get::<StationModuleInventory>(old) {
            live.entity_mut(new).insert(c.clone());
        }
        if let Some(c) = loaded.get::<StationDefense>(old) {
            live.entity_mut(new).insert(c.clone());
        }
        if let Some(c) = loaded.get::<StationTrade>(old) {
            live.entity_mut(new).insert(c.clone());
        }
        if let Some(c) = loaded.get::<StationHull>(old) {
            live.entity_mut(new).insert(*c);
        }
        if let Some(c) = loaded.get::<EnergyState>(old) {
            live.entity_mut(new).insert(c.clone());
        }
        if let Some(c) = loaded.get::<ShipState>(old) {
            live.entity_mut(new).insert(c.clone());
        }
        if let Some(c) = loaded.get::<navpoint_simulation::ShipEquipment>(old) {
            live.entity_mut(new).insert(c.clone());
        }
        if let Some(c) = loaded.get::<ShieldState>(old) {
            live.entity_mut(new).insert(*c);
        }
        if let Some(c) = loaded.get::<ModuleInventory>(old) {
            live.entity_mut(new).insert(c.clone());
        }
        if let Some(c) = loaded.get::<CargoHold>(old) {
            live.entity_mut(new).insert(c.clone());
        }
        if let Some(c) = loaded.get::<ShipControlInput>(old) {
            live.entity_mut(new).insert(*c);
        }
        if let Some(c) = loaded.get::<TurretMode>(old) {
            live.entity_mut(new).insert(*c);
        }
        if let Some(c) = loaded.get::<Moored>(old) {
            live.entity_mut(new).insert(*c);
        }
        if let Some(c) = loaded.get::<Freighter>(old) {
            live.entity_mut(new).insert(*c);
        }
        if let Some(c) = loaded.get::<ShipOrders>(old) {
            live.entity_mut(new).insert(c.clone());
        }
        remap.insert(old, new);
        new
    };

    let player = clone_entity(loaded_sector.player);
    let stations = loaded_sector
        .stations
        .iter()
        .map(|&e| clone_entity(e))
        .collect::<Vec<_>>();
    let npcs = loaded_sector
        .npcs
        .iter()
        .map(|&e| clone_entity(e))
        .collect::<Vec<_>>();
    // The ships left behind, and further ones of the player.
    let further = further_ships(loaded, &loaded_sector)
        .into_iter()
        .map(&mut clone_entity)
        .collect::<Vec<_>>();
    let free = free_npcs(loaded, &loaded_sector)
        .into_iter()
        .map(&mut clone_entity)
        .collect::<Vec<_>>();
    let gates = navpoint_simulation::spawn_gates_for_sector(live, loaded_sector.id);

    // Remap Entity references stored inside components.
    for (&old, &new) in &remap {
        if let Some(coupling) = loaded.get::<navpoint_simulation::Coupling>(old)
            && let Some(&partner) = remap.get(&coupling.partner)
        {
            live.entity_mut(new).insert(navpoint_simulation::Coupling {
                partner,
                ..*coupling
            });
        }
        if let Some(docked) = loaded.get::<DockedTo>(old)
            && let Some(&new_station) = remap.get(&docked.station)
        {
            live.entity_mut(new).insert(DockedTo {
                station: new_station,
            });
        }
        if let Some(mut def) = live.get_mut::<StationDefense>(new) {
            def.target = def.target.and_then(|t| remap.get(&t).copied());
        }
    }

    // Containers keep their own entry; only their ship gets a new handle.
    for container in loaded
        .iter_entities()
        .filter_map(|entity| entity.get::<FreightContainer>())
    {
        let mut container = container.clone();
        container.link = match container.link {
            FreightLink::Mounted(ship) => remap
                .get(&ship)
                .map_or(FreightLink::Free, |&ship| FreightLink::Mounted(ship)),
            FreightLink::Fetching(ship) => remap
                .get(&ship)
                .map_or(FreightLink::Free, |&ship| FreightLink::Fetching(ship)),
            FreightLink::HandingOut { slot, to } => FreightLink::HandingOut {
                slot,
                to: to.and_then(|ship| remap.get(&ship).copied()),
            },
            // Free, or in a terminal's care without a ship.
            link => link,
        };
        live.spawn(container);
    }
    live.insert_resource(
        loaded
            .get_resource::<TerminalStocks>()
            .cloned()
            .unwrap_or_default(),
    );

    live.insert_resource(
        loaded
            .get_resource::<Construction>()
            .cloned()
            .unwrap_or_default(),
    );
    // A save from before the station economy starts it anew.
    live.insert_resource(
        loaded
            .get_resource::<Industry>()
            .cloned()
            .unwrap_or_default(),
    );

    // Orders name their targets by these numbers, not by entities.
    match loaded.get_resource::<FleetCounter>() {
        Some(counter) => live.insert_resource(*counter),
        None => {
            live.remove_resource::<FleetCounter>();
        }
    }

    let sector_id = loaded_sector.id;
    live.insert_resource(TestSector {
        id: sector_id,
        player,
        stations: stations.clone(),
        npcs: npcs.clone(),
        gates,
    });
    // The stations of the loaded docks, with their damage and grudges.
    ensure_installations(live);
    for mut state in installation_states(loaded) {
        state.grievances.retain_mut(|grievance| {
            let mapped = remap.get(&grievance.ship).copied();
            grievance.ship = mapped.unwrap_or(grievance.ship);
            mapped.is_some()
        });
        apply_installation_state(live, &state);
    }
    navpoint_simulation::adopt_gas_state(live, loaded, remap.iter().map(|(&a, &b)| (a, b)));
    remap_combat_state(live, loaded, remap.clone());
    live.insert_resource(ActiveSector(sector_id));
    live.insert_resource(*loaded.resource::<SectorBounds>());
    live.insert_resource(*loaded.resource::<SimulationConfig>());
    live.insert_resource(*loaded.resource::<ControlInput>());
    live.insert_resource(*loaded.resource::<GameStockMode>());
    live.insert_resource(loaded.resource::<SectorStore>().clone());
    live.insert_resource(SectorRegistry {
        ships: std::iter::once(player).chain(further).collect(),
        stations,
        npcs: npcs.into_iter().chain(free).collect(),
    });
    live.insert_resource(CommandQueue::default());
    live.insert_resource(CommandResults::default());
    live.insert_resource(SimulationEvents::default());
    live.insert_resource(CombatEvents::default());
    live.insert_resource(SectorGeneration(old_generation + 1));
    live.insert_resource(crate::PresentedSectorGeneration(0));
    apply_flights(live, loaded, &remap);
    crate::screens::prepare_freighters();
    // Ships moored elsewhere and freighters there are hidden again.
    sync_moorings(live, sector_id);
    if let Some(mut targets) = live.get_resource_mut::<crate::actions::TargetControlState>() {
        targets.selected = None;
    }
    sector_id
}

/// The order board and the freighters of the loaded game.  A save from before
/// them starts both anew in the home sector.
fn apply_flights(live: &mut World, loaded: &World, remap: &HashMap<Entity, Entity>) {
    live.remove_resource::<OrderBook>();
    live.remove_resource::<Haulers>();
    if let Some(book) = loaded.get_resource::<OrderBook>() {
        live.insert_resource(book.clone());
    } else {
        live.insert_resource(OrderBook::default());
    }
    if let Some(haulers) = loaded.get_resource::<Haulers>() {
        let mut haulers = haulers.clone();
        for hauler in &mut haulers.list {
            hauler.ship = hauler.ship.and_then(|ship| remap.get(&ship).copied());
        }
        live.insert_resource(haulers);
    } else if !stations_in(live, HOME_SECTOR).is_empty() {
        spawn_home_fleet(live);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use navpoint_simulation::{
        BLUE_SECTOR, HOME_SECTOR, ORE_CARGO, position, set_motion, spawn_game_sector, step,
    };

    #[test]
    fn loading_without_save_returns_friendly_error() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut live = World::new();
        spawn_game_sector(&mut live);
        let err = load_game_from(&mut live, dir.path()).expect_err("must fail without save");
        assert!(err.contains("kein Spielstand vorhanden"), "got: {err}");
    }

    #[test]
    fn game_save_and_reload_keeps_orders_and_worn_shields() {
        use navpoint_simulation::{
            FleetOrder, OrderMode, issue_order, spawn_stationary_target_npc,
        };

        let dir = tempfile::tempdir().expect("tempdir");
        let mut live = World::new();
        spawn_game_sector(&mut live);
        let at = Vec3::new(300.0, 100.0, -300.0);
        let ship =
            spawn_stationary_target_npc(&mut live, &navpoint_simulation::STANDARD_SHIP_CLASS, at);
        issue_order(&mut live, ship, FleetOrder::Wait, OrderMode::Replace).expect("order");
        let worn = {
            let mut shield = live.get_mut::<ShieldState>(ship).expect("shield");
            shield.current = shield.max * 0.5;
            *shield
        };
        let orders = live.get::<ShipOrders>(ship).expect("orders").clone();
        let counter = *live.resource::<FleetCounter>();

        save_game_to(&mut live, dir.path()).expect("save game");
        live.remove_resource::<FleetCounter>();
        load_game_from(&mut live, dir.path()).expect("load game");

        assert_eq!(live.resource::<FleetCounter>(), &counter);
        let found = live
            .query::<(&ShipOrders, &ShieldState)>()
            .iter(&live)
            .map(|(orders, shield)| (orders.clone(), *shield))
            .collect::<Vec<_>>();
        assert_eq!(found, [(orders, worn)]);
    }

    #[test]
    fn game_save_and_reload_roundtrip_preserves_blue_and_inactive_home_sector() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut live = World::new();
        spawn_game_sector(&mut live);

        // Reduce home station 0 ore before leaving.
        let home = live.resource::<TestSector>().clone();
        {
            let mut inv = live
                .get::<StationInventory>(home.stations[0])
                .unwrap()
                .clone();
            inv.cargo.remove(&ORE_CARGO, 5.0).expect("remove ore");
            live.entity_mut(home.stations[0]).insert(inv);
        }

        // Jump to BLUE_SECTOR and step so inactive HOME_SECTOR ticks advance.
        let gate_pos = position(&live, home.gates[0]);
        set_motion(&mut live, home.player, gate_pos, Vec3::ZERO);
        step(&mut live);
        for _ in 0..5 {
            step(&mut live);
        }
        assert_eq!(live.resource::<TestSector>().id, BLUE_SECTOR);

        let saved_sector = save_game_to(&mut live, dir.path()).expect("save game");
        assert_eq!(saved_sector, BLUE_SECTOR);

        // Jump back to HOME_SECTOR to prove reload actually restores BLUE_SECTOR.
        let blue_gate = live.resource::<TestSector>().gates[0];
        let blue_gate_pos = position(&live, blue_gate);
        let player = live.resource::<TestSector>().player;
        set_motion(&mut live, player, blue_gate_pos, Vec3::ZERO);
        for _ in 0..200 {
            step(&mut live);
            if live.resource::<TestSector>().id == HOME_SECTOR {
                break;
            }
        }
        assert_eq!(live.resource::<TestSector>().id, HOME_SECTOR);

        let loaded_sector = load_game_from(&mut live, dir.path()).expect("load game");
        assert_eq!(loaded_sector, BLUE_SECTOR);
        assert_eq!(live.resource::<TestSector>().id, BLUE_SECTOR);
        assert_eq!(live.resource::<ActiveSector>().0, BLUE_SECTOR);
        assert!(live.resource::<GameStockMode>().0);

        // Inactive HOME_SECTOR preserved its reduced ore and tick!
        let home_store = live.resource::<SectorStore>();
        let stored_home = home_store.sectors.get(&HOME_SECTOR).expect("home stored");
        assert!(stored_home.tick >= 5);
        assert_eq!(
            stored_home.stations[0].inventory.cargo.quantity(&ORE_CARGO),
            15.0
        );
    }

    #[test]
    fn a_station_grudge_follows_the_loaded_player() {
        use navpoint_simulation::{
            DockKind, PendingShot, WeaponSource, apply_volley, hostile_stations, spawn_dock,
        };
        let dir = tempfile::tempdir().expect("tempdir");
        let mut live = World::new();
        spawn_game_sector(&mut live);
        let player = live.resource::<TestSector>().player;
        spawn_dock(
            &mut live,
            player,
            DockKind::PlatformMedium,
            Vec3::X * 2_000.0,
        );
        let station = live
            .query_filtered::<Entity, With<Installation>>()
            .single(&live)
            .expect("one station");
        apply_volley(
            &mut live,
            &[PendingShot {
                source: WeaponSource::Ship,
                owner: player,
                hardpoint_index: 0,
                target: station,
                weapon_id: "turret_pulse",
                weapon: &navpoint_simulation::WeaponDefinition::PLAIN,
                damage: 100.0,
                muzzle_position: Vec3::ZERO,
                direction: Vec3::X,
            }],
        );
        live.resource_mut::<CombatEvents>().clear();
        save_game_to(&mut live, dir.path()).expect("save game");
        load_game_from(&mut live, dir.path()).expect("load game");

        let loaded_player = live.resource::<TestSector>().player;
        assert_ne!(loaded_player, player);
        let hostile = hostile_stations(&mut live, loaded_player);
        assert_eq!(hostile.len(), 1);
        assert_eq!(hostile[0].1, DockKind::PlatformMedium);
        assert!(live.get::<StationHull>(hostile[0].0).unwrap().hull < 1_680.0);
    }

    #[test]
    fn a_running_fight_follows_the_loaded_ships_and_stations() {
        use navpoint_simulation::{
            Attacker, DockKind, GRIEVANCE_SECONDS, PendingShot, SustainedBeam, WeaponEffect,
            WeaponSource, apply_effect, combat_effects, record_attack, resolve_volley,
            set_turret_mode, spawn_dock, turret_mode, weapon_by_id,
        };
        let dir = tempfile::tempdir().expect("tempdir");
        let mut live = World::new();
        spawn_game_sector(&mut live);
        let sector = live.resource::<TestSector>().clone();
        let (player, npc) = (sector.player, sector.npcs[0]);
        spawn_dock(
            &mut live,
            player,
            DockKind::PlatformMedium,
            Vec3::X * 2_000.0,
        );
        let platform = installation_of(&mut live, DockKind::PlatformMedium);

        set_turret_mode(&mut live, player, TurretMode::MyTarget);
        record_attack(&mut live, player, npc);
        record_attack(&mut live, player, platform);
        apply_effect(&mut live, player, WeaponEffect::Emp { seconds: 5.0 });
        apply_effect(&mut live, platform, WeaponEffect::Emp { seconds: 4.0 });
        live.get_mut::<ModuleInventory>(player).unwrap().hardpoints[0].target = Some(platform);
        // A torpedo on its way to the NPC and a mine behind the player.
        let flying = ["weapon.torpedo.base.l", "weapon.mine.base.s"].map(|id| {
            let weapon = weapon_by_id(id).unwrap();
            PendingShot {
                source: WeaponSource::Ship,
                owner: player,
                hardpoint_index: 0,
                target: npc,
                weapon_id: weapon.id,
                weapon,
                damage: weapon.damage,
                muzzle_position: position(&live, player),
                direction: Vec3::NEG_Z,
            }
        });
        resolve_volley(&mut live, &flying);
        live.entity_mut(player).insert(SustainedBeams {
            beams: vec![SustainedBeam {
                hardpoint_index: 0,
                weapon: weapon_by_id("weapon.heavy_laser.cutter.s").unwrap(),
                target: npc,
                elapsed_ticks: 3,
                total_ticks: 90,
                luck: 0.0,
                from: Vec3::X,
                to: Vec3::Y,
            }],
        });
        live.resource_mut::<SimulationEvents>().items.clear();
        live.resource_mut::<CombatEvents>().items.clear();

        save_game_to(&mut live, dir.path()).expect("save game");
        set_turret_mode(&mut live, player, TurretMode::Off);
        load_game_from(&mut live, dir.path()).expect("load game");

        let sector = live.resource::<TestSector>().clone();
        let (player, npc) = (sector.player, sector.npcs[0]);
        let platform = installation_of(&mut live, DockKind::PlatformMedium);
        assert_eq!(turret_mode(&live, player), TurretMode::MyTarget);
        assert_eq!(
            live.get::<Attackers>(player).unwrap().0,
            [npc, platform].map(|entity| Attacker {
                entity,
                seconds: GRIEVANCE_SECONDS
            })
        );
        assert_eq!(combat_effects(&live, player).drive_off, 5.0);
        assert_eq!(combat_effects(&live, platform).turrets_off, 4.0);
        let inventory = live.get::<ModuleInventory>(player).unwrap();
        assert_eq!(inventory.hardpoints[0].target, Some(platform));
        assert_eq!(
            live.get::<SustainedBeams>(player).unwrap().beams[0].target,
            npc
        );
        let flying = resident_ordnance(&live).projectiles;
        assert_eq!(flying.len(), 2);
        assert!(flying.iter().all(|p| p.owner == player));
        assert_eq!(flying[0].target, Some(Aim::Body(npc)));
    }

    fn installation_of(world: &mut World, kind: navpoint_simulation::DockKind) -> Entity {
        world
            .query::<(Entity, &Installation)>()
            .iter(world)
            .find(|(_, station)| station.kind == kind)
            .map(|(entity, _)| entity)
            .expect("installation")
    }

    #[test]
    fn outdated_migration_checksum_warns_on_load_and_replaces_on_save() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut live = World::new();
        spawn_game_sector(&mut live);
        save_game_to(&mut live, dir.path()).expect("initial save");

        // Flip one byte of the stored migration schema_hash inside save.sqlite
        // to simulate a pre-upgrade save without adding a rusqlite dependency to navpoint.
        let paths = SqlitePaths::in_directory(dir.path(), SAVE_SLOT).expect("paths");
        let mut bytes = std::fs::read(&paths.save).expect("read save sqlite");
        let marker = navpoint_persistence::MIGRATION_ID.as_bytes();
        let pos = bytes
            .windows(marker.len())
            .position(|w| w == marker)
            .expect("migration id present in save db");
        let hash_pos = pos + marker.len();
        bytes[hash_pos] = if bytes[hash_pos] == b'0' { b'1' } else { b'0' };
        std::fs::write(&paths.save, bytes).expect("write tampered save sqlite");

        let load_err = load_game_from(&mut live, dir.path()).expect_err("load must reject old db");
        assert!(load_err.contains("alter Spielstand"), "got: {load_err}");

        // Explicit SAVE replaces the obsolete bundle cleanly and makes LOAD work again.
        save_game_to(&mut live, dir.path()).expect("save replaces obsolete db");
        let loaded_sector = load_game_from(&mut live, dir.path()).expect("reload works");
        assert_eq!(loaded_sector, HOME_SECTOR);
    }

    /// Order, deliver, build, take over, save and load in the real game start,
    /// with the Holk left behind in this and in another sector.
    #[test]
    fn a_ship_taken_over_and_the_one_left_behind_survive_save_and_load() {
        use crate::actions::M2Action;
        use bevy::ecs::entity_disabling::Disabled;
        use bevy::ecs::query::Allow;
        use navpoint_simulation::{
            BuildPhase, Construction, DockKind, SimulationEvents, cargo_aboard, stations_in,
        };

        let dir = tempfile::tempdir().expect("tempdir");
        let mut live = World::new();
        crate::screens::initialize_sector(&mut live);
        let holk = live.resource::<TestSector>().player;
        let yard = stations_in(&mut live, HOME_SECTOR)
            .into_iter()
            .find(|station| station.kind == DockKind::Shipyard)
            .expect("shipyard");
        let at = yard.position + Vec3::Y * 200.0;
        set_motion(&mut live, holk, at, Vec3::ZERO);
        let drain = |live: &mut World| {
            live.resource_mut::<SimulationEvents>().items.clear();
            if let Some(mut combat) = live.get_resource_mut::<navpoint_simulation::CombatEvents>() {
                combat.items.clear();
            }
        };
        let press = |live: &mut World, action| {
            crate::build_panel::perform(live, action);
            step(live);
            for result in &live.resource::<CommandResults>().items {
                assert!(result.result.is_ok(), "{result:?}");
            }
            live.resource_mut::<CommandResults>().clear();
        };
        // The Lotse, first of the shipyard, from the stock of its terminal.
        press(&mut live, M2Action::BuildOrder);
        press(&mut live, M2Action::BuildDeliver);
        for _ in 0..60 * 200 {
            step(&mut live);
            if matches!(
                live.resource::<Construction>().sites[0].phase,
                BuildPhase::Parked { .. }
            ) {
                break;
            }
        }
        drain(&mut live);
        let left_at = position(&live, holk);
        let cargo = cargo_aboard(&mut live, holk).expect("cargo");
        press(&mut live, M2Action::ShipConfirm);
        drain(&mut live);
        let lotse = live.resource::<TestSector>().player;
        assert_ne!(lotse, holk);

        let moored = |world: &mut World| {
            let ships = world
                .query_filtered::<Entity, (With<Moored>, Allow<Disabled>)>()
                .iter(world)
                .collect::<Vec<_>>();
            assert_eq!(ships.len(), 1);
            ships[0]
        };
        let check = |world: &mut World, away: bool| {
            let player = world.resource::<TestSector>().player;
            assert_eq!(
                world.get::<ShipState>(player).expect("state").class.id,
                navpoint_simulation::ShipClassId::Scout
            );
            let old = moored(world);
            assert!(world.get::<PlayerShip>(old).is_none());
            assert_eq!(world.get::<Disabled>(old).is_some(), away);
            assert_eq!(position(world, old), left_at);
            assert_eq!(cargo_aboard(world, old).expect("cargo"), cargo);
            let ships = &world.resource::<SectorRegistry>().ships;
            assert!(ships.len() == 2 && ships.contains(&player) && ships.contains(&old));
            assert!(
                stations_in(world, BLUE_SECTOR)
                    .iter()
                    .any(|station| station.kind == DockKind::Polier)
            );
        };
        check(&mut live, false);
        save_game_to(&mut live, dir.path()).expect("save at home");
        load_game_from(&mut live, dir.path()).expect("load at home");
        check(&mut live, false);

        navpoint_simulation::load_sector(&mut live, BLUE_SECTOR);
        step(&mut live);
        drain(&mut live);
        check(&mut live, true);
        save_game_to(&mut live, dir.path()).expect("save away");
        load_game_from(&mut live, dir.path()).expect("load away");
        check(&mut live, true);

        navpoint_simulation::load_sector(&mut live, HOME_SECTOR);
        step(&mut live);
        drain(&mut live);
        check(&mut live, false);
    }
}

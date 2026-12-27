//! Sektor-Definitionen, Jumpgates und der atomare Sektorwechsel für den
//! Prototyp.
//!
//! Es ist immer genau ein Sektor resident: [`load_sector`] verwirft zuerst den
//! kompletten Inhalt des aktuell geladenen Sektors und erzeugt danach den
//! Inhalt des Zielsektors. Der Spieler ist kein Sektorinhalt und überlebt
//! jeden Wechsel mit vollständigem Zustand (Rumpf, Fracht, Module, Energie);
//! nur Position und Kurs werden am Ankunftspunkt neu gesetzt. Das folgt dem
//! Transaktionsmodell aus `docs/jumpgates.md`: es bleibt keine Kopie des
//! Schiffs im Ausgangssektor und kein Zustand geht durch den Wechsel verloren.
//!
//! Dieser Slice ist bewusst minimal: Nur der Spieler löst Übergänge aus,
//! Gates haben keine Ladung, Abklingzeit, Maut oder Richtlinien. Die physische
//! Darstellung (lila Raute) gehört zu `crates/game`.

use crate::{
    Activity, Heading, NpcShip, Position, STANDARD_SHIP_CLASS, TestSector, Velocity,
    initialize_ship_runtime, register_npc_entity, spawn_station,
};
use bevy_ecs::prelude::*;
use bevy_math::Vec3;

/// Sector id of the three-station start sector (M2 test sector content).
pub const HOME_SECTOR: u32 = 0;
/// Sector id of the second sector with a single blue station.
pub const BLUE_SECTOR: u32 = 1;

/// Default trigger radius of a prototype jumpgate.
pub const GATE_TRIGGER_RADIUS: f32 = 60.0;
/// Distance between a gate and the arrival point of ships jumping in.  It is
/// deliberately larger than [`GATE_TRIGGER_RADIUS`] so an arrival cannot
/// trigger the return jump in the same step.
pub const GATE_ARRIVAL_OFFSET: f32 = 140.0;

/// One jumpgate endpoint.  `arrival_offset` is applied to this gate's own
/// position when a ship arrives at this gate from the linked sector.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct JumpGate {
    pub target_sector: u32,
    pub trigger_radius: f32,
    pub arrival_offset: Vec3,
}

/// The one resident sector.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ActiveSector(pub u32);

/// Monotonic counter that is bumped by every [`load_sector`].  The
/// presentation layer compares it to detect sector changes without inspecting
/// simulation internals.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SectorGeneration(pub u64);

/// Game content mode: sectors loaded after [`crate::spawn_game_sector`] seed
/// their stations with the small finite stock; bare test sectors stay empty.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GameStockMode(pub bool);

struct StationSpec {
    color_id: usize,
    position: Vec3,
}

struct NpcSpec {
    position: Vec3,
    velocity: Vec3,
    waypoints: [Vec3; 2],
    target_index: usize,
    arrival_radius: f32,
    active: bool,
}

struct GateSpec {
    position: Vec3,
    target_sector: u32,
}

const GATE_ARRIVAL_OFFSET_VEC: Vec3 = Vec3::new(0.0, 0.0, -GATE_ARRIVAL_OFFSET);

const HOME_STATIONS: [StationSpec; 3] = [
    StationSpec {
        color_id: 0,
        position: Vec3::new(-180.0, 0.0, 0.0),
    },
    StationSpec {
        color_id: 1,
        position: Vec3::new(220.0, 120.0, -160.0),
    },
    StationSpec {
        color_id: 2,
        position: Vec3::new(-260.0, -100.0, -280.0),
    },
];

const HOME_NPCS: [NpcSpec; 2] = [
    NpcSpec {
        position: Vec3::new(0.0, 40.0, 140.0),
        velocity: Vec3::new(-42.0, 0.0, 0.0),
        waypoints: [Vec3::new(0.0, 40.0, 140.0), Vec3::new(-360.0, 40.0, 140.0)],
        target_index: 1,
        arrival_radius: 12.0,
        active: true,
    },
    NpcSpec {
        position: Vec3::new(360.0, -80.0, -220.0),
        velocity: Vec3::new(0.0, 0.0, 32.0),
        waypoints: [
            Vec3::new(360.0, -80.0, -220.0),
            Vec3::new(360.0, -80.0, 220.0),
        ],
        target_index: 1,
        arrival_radius: 12.0,
        active: false,
    },
];

const HOME_GATES: [GateSpec; 1] = [GateSpec {
    position: Vec3::new(420.0, 0.0, 420.0),
    target_sector: BLUE_SECTOR,
}];

/// The second sector: exactly one blue station and the gate back home.
const BLUE_STATIONS: [StationSpec; 1] = [StationSpec {
    color_id: 2,
    position: Vec3::new(-180.0, 0.0, 0.0),
}];

const BLUE_GATES: [GateSpec; 1] = [GateSpec {
    position: Vec3::new(420.0, 0.0, 420.0),
    target_sector: HOME_SECTOR,
}];

/// Heading that points the ship nose along `direction`, using the same
/// convention as the NPC heading sync.
pub fn heading_along(direction: Vec3) -> Heading {
    let direction = direction.normalize_or_zero();
    let horizontal = direction.x.hypot(direction.z);
    Heading::new(
        (-direction.x).atan2(-direction.z),
        direction.y.atan2(horizontal),
    )
}

/// Despawn the complete content of the currently loaded sector (stations,
/// NPCs, gates).  The player and helper-spawned dynamic ships are not sector
/// content and survive; their registry membership is retained.
fn despawn_sector_content(world: &mut World) {
    let content = world
        .get_resource::<TestSector>()
        .map(|sector| {
            sector
                .stations
                .iter()
                .chain(&sector.npcs)
                .chain(&sector.gates)
                .copied()
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    for entity in content.iter().copied() {
        if let Ok(entity_mut) = world.get_entity_mut(entity) {
            entity_mut.despawn();
        }
    }
    if let Some(mut registry) = world.get_resource_mut::<crate::SectorRegistry>() {
        registry.stations.retain(|entity| !content.contains(entity));
        registry.npcs.retain(|entity| !content.contains(entity));
    }
}

/// Load exactly one sector as the resident sector.  Requires the player to
/// already exist in [`TestSector`]; the player entity is carried over
/// unchanged.  Bumps [`SectorGeneration`] so the presentation layer can
/// react.  Idempotent for the already loaded sector: loading the current id
/// reloads it from scratch.
pub fn load_sector(world: &mut World, id: u32) {
    despawn_sector_content(world);
    let player = world
        .get_resource::<TestSector>()
        .expect("player must exist before loading a sector")
        .player;
    let game_stock = world
        .get_resource::<GameStockMode>()
        .is_some_and(|mode| mode.0);

    let stations = station_specs(id)
        .iter()
        .map(|spec| spawn_station(world, spec.color_id, spec.position))
        .collect::<Vec<_>>();
    if game_stock {
        for station in &stations {
            apply_game_stock(world, *station);
        }
    }
    let npcs = npc_specs(id)
        .iter()
        .map(|spec| spawn_sector_npc(world, spec))
        .collect::<Vec<_>>();
    let gates = spawn_gates_for_sector(world, id);

    world.insert_resource(TestSector {
        id,
        player,
        stations,
        npcs,
        gates,
    });
    world.insert_resource(ActiveSector(id));
    let generation = world
        .get_resource::<SectorGeneration>()
        .map_or(0, |counter| counter.0);
    world.insert_resource(SectorGeneration(generation + 1));
}

/// Spawn the deterministic prototype jumpgates of sector `id` and return
/// their entities.  Gates are static infrastructure without mutable state,
/// so consumers like the persistence restore may re-derive them at any time
/// instead of snapshotting them.
pub fn spawn_gates_for_sector(world: &mut World, id: u32) -> Vec<Entity> {
    gate_specs(id)
        .iter()
        .map(|spec| {
            world
                .spawn((
                    Position(spec.position),
                    Velocity(Vec3::ZERO),
                    Heading::new(0.0, 0.0),
                    JumpGate {
                        target_sector: spec.target_sector,
                        trigger_radius: GATE_TRIGGER_RADIUS,
                        arrival_offset: GATE_ARRIVAL_OFFSET_VEC,
                    },
                    Activity::Active,
                ))
                .id()
        })
        .collect()
}

/// Atomically move the persistent player into the sector `target` through one
/// of its gates.  Only the player triggers prototype transitions and a docked
/// player never jumps.  The player is placed at the arrival point of the gate
/// in the target sector that links back to the current sector, with zero
/// velocity and the nose pointing at the sector center.  Hardpoint targets
/// that pointed into the previous sector are cleared deliberately.
///
/// Returns `true` when a transition happened.
pub fn transition_to_sector(world: &mut World, target: u32) -> bool {
    let Some(current) = world.get_resource::<TestSector>().cloned() else {
        return false;
    };
    if target == current.id {
        return false;
    }
    let player = current.player;
    if world.get::<crate::DockedTo>(player).is_some() {
        return false;
    }
    let from = current.id;
    load_sector(world, target);

    let sector = world.resource::<TestSector>().clone();
    let arrival = sector
        .gates
        .iter()
        .filter(|gate| {
            world
                .get::<JumpGate>(**gate)
                .is_some_and(|g| g.target_sector == from)
        })
        .map(|gate| {
            let gate_component = *world
                .get::<JumpGate>(*gate)
                .expect("gate component checked");
            crate::position(world, *gate) + gate_component.arrival_offset
        })
        .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
        .unwrap_or(Vec3::ZERO);
    crate::set_motion(world, player, arrival, Vec3::ZERO);
    if let Some(mut heading) = world.get_mut::<Heading>(player) {
        *heading = heading_along(-arrival);
    }
    if let Some(mut inventory) = world.get_mut::<crate::ModuleInventory>(player) {
        for hardpoint in &mut inventory.hardpoints {
            hardpoint.target = None;
        }
    }
    world
        .resource_mut::<crate::SimulationEvents>()
        .items
        .push(crate::SimulationEvent::SectorTransition { from, to: target });
    true
}

/// The small finite starting stock of game stations (see `spawn_game_sector`).
pub fn apply_game_stock(world: &mut World, station: Entity) {
    let mut inventory = world
        .get::<crate::StationInventory>(station)
        .cloned()
        .expect("game station inventory missing");
    inventory
        .cargo
        .add(&crate::ORE_CARGO, 20.0)
        .expect("initial ore fits finite station capacity");
    inventory
        .cargo
        .add(&crate::FOOD_CARGO, 8.0)
        .expect("initial food fits finite station capacity");
    inventory
        .cargo
        .add(&crate::ALLOY_CARGO, 4.0)
        .expect("initial alloy fits finite station capacity");
    world.entity_mut(station).insert(inventory);
}

fn station_specs(id: u32) -> &'static [StationSpec] {
    match id {
        HOME_SECTOR => &HOME_STATIONS,
        BLUE_SECTOR => &BLUE_STATIONS,
        _ => &[],
    }
}

fn npc_specs(id: u32) -> &'static [NpcSpec] {
    match id {
        HOME_SECTOR => &HOME_NPCS,
        _ => &[],
    }
}

fn gate_specs(id: u32) -> &'static [GateSpec] {
    match id {
        HOME_SECTOR => &HOME_GATES,
        BLUE_SECTOR => &BLUE_GATES,
        _ => &[],
    }
}

fn spawn_sector_npc(world: &mut World, spec: &NpcSpec) -> Entity {
    let entity = world
        .spawn((
            Position(spec.position),
            Velocity(spec.velocity),
            Heading::new(
                (-spec.velocity.x).atan2(-spec.velocity.z),
                spec.velocity
                    .y
                    .atan2(spec.velocity.x.hypot(spec.velocity.z)),
            ),
            NpcShip {
                waypoints: spec.waypoints,
                target_index: spec.target_index,
                arrival_radius: spec.arrival_radius,
            },
            if spec.active {
                Activity::Active
            } else {
                Activity::Inactive
            },
        ))
        .id();
    initialize_ship_runtime(world, entity, &STANDARD_SHIP_CLASS);
    register_npc_entity(world, entity);
    entity
}

//! Headless runtime-parity checks for the turret coverage work package.
//!
//! The real-class cases compare the public weapon solver with the public
//! 60 Hz `step` boundary.  A small, independent geometry oracle describes the
//! expected gates before either path runs.  Static coverage is deliberately
//! only a second opinion: its direction union has no concrete muzzle, weapon,
//! range, or loadout, so a difference is reported as a definition difference
//! rather than silently called a runtime defect.  The same distinction is
//! made for the alternative muzzle-origin occlusion hypothesis and for PD
//! target acquisition: those probes are logged for review, never used to
//! weaken the production no-fire rules.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::turret_coverage::{
    TurretCoverageSampleResult, TurretDirectionStatus, combined_turret_direction_status,
    measure_combined_turret_coverage,
};
use navpoint_simulation::*;

const DT: f32 = FIXED_DELTA_SECONDS;
const ANGLE_EPSILON: f32 = 0.001;
const RANGE_EPSILON: f32 = 0.01;
const AABB_EPSILON: f32 = 0.01;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    Ship,
    PointDefense,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FitMode {
    RotatingUnion,
    AllMounts,
}

#[derive(Debug, Clone, Copy)]
enum TargetSpec {
    Direction(Vec3, f32),
    LocalPoint(Vec3),
}

#[derive(Debug, Clone)]
struct Scenario {
    name: String,
    class: &'static ShipClassDefinition,
    heading: Heading,
    role: Role,
    fit: FitMode,
    target: TargetSpec,
    static_direction: Option<Vec3>,
    require_free: bool,
    expected_gate: Option<Gate>,
}

impl Scenario {
    #[allow(clippy::too_many_arguments)] // Explicit scenario-matrix inputs stay visible at each call site.
    fn direction(
        name: impl Into<String>,
        class: &'static ShipClassDefinition,
        heading: Heading,
        role: Role,
        fit: FitMode,
        direction: Vec3,
        distance: f32,
        require_free: bool,
    ) -> Self {
        let direction = direction.normalize_or_zero();
        Self {
            name: name.into(),
            class,
            heading,
            role,
            fit,
            target: TargetSpec::Direction(direction, distance),
            static_direction: (fit == FitMode::RotatingUnion).then_some(direction),
            require_free,
            expected_gate: None,
        }
    }

    fn local_point(
        name: impl Into<String>,
        class: &'static ShipClassDefinition,
        heading: Heading,
        role: Role,
        fit: FitMode,
        point: Vec3,
        require_free: bool,
    ) -> Self {
        Self {
            name: name.into(),
            class,
            heading,
            role,
            fit,
            target: TargetSpec::LocalPoint(point),
            static_direction: None,
            require_free,
            expected_gate: None,
        }
    }

    fn target_position(&self) -> Vec3 {
        match self.target {
            TargetSpec::Direction(direction, distance) => {
                local_to_world_direction(direction, self.heading) * distance
            }
            TargetSpec::LocalPoint(point) => local_to_world_direction(point, self.heading),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Gate {
    Free,
    OutsideArc,
    SelfOccluded,
    OutOfRange,
    AimTolerance,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Classification {
    Match,
    DefinitionDifference,
    Defect,
}

impl Classification {
    fn label(self) -> &'static str {
        match self {
            Self::Match => "Match",
            Self::DefinitionDifference => "Definitionsdifferenz",
            Self::Defect => "Defekt",
        }
    }
}

#[derive(Clone)]
struct MountSnapshot {
    index: usize,
    definition: &'static HardpointDefinition,
    weapon: &'static WeaponDefinition,
    state: HardpointInstance,
    module_active: bool,
}

struct Fixture {
    world: World,
    owner: Entity,
    class: &'static ShipClassDefinition,
    heading: Heading,
    role: Role,
    mount_indices: Vec<usize>,
    target_position: Vec3,
}

struct DirectRun {
    fired: BTreeSet<usize>,
    detail_fired: BTreeSet<usize>,
    details: Vec<(usize, Option<FireBlockReason>, bool)>,
}

struct StepRun {
    fired: BTreeSet<usize>,
    auto_targets: BTreeSet<usize>,
    hull_before: f32,
    hull_after: f32,
    shield_before: f32,
    shield_after: f32,
    damage_events: usize,
    heading_after: Heading,
}

struct Report {
    case: String,
    classification: Classification,
    defects: Vec<String>,
    origin_differences: Vec<(usize, Gate, Gate)>,
}

// Test-local definitions for exact boundaries.  These are not game content
// and never alter a production mount, arc, loadout, or firing rule.
static ZERO_ENGINE: EngineDefinition = EngineDefinition {
    idle_demand: 0.0,
    thrust_demand: 0.0,
    maneuver_demand: 0.0,
};

static ARC_MOUNT: HardpointDefinition = HardpointDefinition {
    id: "runtime_parity_arc_fixed",
    hardpoint_type: HardpointType::FixedForward,
    local_position: Vec3::ZERO,
    local_direction: Vec3::NEG_Z,
    local_up: Vec3::Y,
    accepted_module_types: WEAPON_TYPES,
    accepted_sizes: SMALL_MEDIUM,
    accepted_weapon_ids: NO_WEAPON_IDS,
    firing_arc: FiringArc {
        min_range: 10.0,
        max_range: 500.0,
        yaw_half_angle: 0.4,
        pitch_half_angle: 0.3,
        min_pitch: None,
    },
    rotation_speed: 0.0,
    aim_tolerance: 0.0,
    weapon: Some(&FIXED_PULSE_WEAPON),
};

static ARC_LOADOUT: &[StandardLoadoutEntry] = &[StandardLoadoutEntry {
    module: &FIXED_WEAPON_MODULE,
    slot: ModuleSlot::Hardpoint(0),
    active: false,
}];

static AABB_MOUNT: HardpointDefinition = HardpointDefinition {
    id: "runtime_parity_aabb_turret",
    hardpoint_type: HardpointType::RotatingTurret,
    local_position: Vec3::ZERO,
    local_direction: Vec3::NEG_Z,
    local_up: Vec3::Y,
    accepted_module_types: WEAPON_OR_DEFENSE_TYPES,
    accepted_sizes: SMALL_MEDIUM,
    accepted_weapon_ids: NO_WEAPON_IDS,
    firing_arc: FiringArc {
        min_range: 0.0,
        max_range: 500.0,
        yaw_half_angle: core::f32::consts::PI,
        pitch_half_angle: core::f32::consts::FRAC_PI_2,
        min_pitch: Some(-core::f32::consts::FRAC_PI_2),
    },
    rotation_speed: 8.0,
    aim_tolerance: 0.035,
    weapon: Some(&TURRET_PULSE_WEAPON),
};

static AABB_LOADOUT: &[StandardLoadoutEntry] = &[StandardLoadoutEntry {
    module: &TURRET_WEAPON_MODULE,
    slot: ModuleSlot::Hardpoint(0),
    active: false,
}];

// With the runtime inflation of 0.25, this box has max.x == 0.  The barrel
// origin is (0, 1.5, 0), so the exact -Z ray touches the inflated side.
static AABB_BOXES: &[LocalAabb] = &[LocalAabb::new(
    Vec3::new(-2.0, 0.0, -10.0),
    Vec3::new(-0.25, 3.0, -5.0),
)];

const fn synthetic_class(
    name: &'static str,
    mounts: &'static [HardpointDefinition],
    boxes: &'static [LocalAabb],
    loadout: &'static [StandardLoadoutEntry],
) -> ShipClassDefinition {
    ShipClassDefinition {
        id: ShipClassId::Standard,
        name,
        hull_max: 500.0,
        mass_dry: 1_000.0,
        reference_mass: 1_000.0,
        cargo_capacity: CargoCapacity {
            volume: 0.0,
            mass: 0.0,
        },
        energy_capacity: 100.0,
        energy_production: 100.0,
        flight: FlightDefinition::STANDARD,
        engine_definition: ZERO_ENGINE,
        shield: ShieldDefinition::NONE,
        self_occlusion_boxes: boxes,
        hardpoint_definitions: mounts,
        internal_slots: &[],
        standard_loadout: loadout,
    }
}

static ARC_MOUNTS: &[HardpointDefinition] = &[ARC_MOUNT];
static AABB_MOUNTS: &[HardpointDefinition] = &[AABB_MOUNT];
static NO_BOXES: &[LocalAabb] = &[];
static ARC_CLASS: ShipClassDefinition =
    synthetic_class("runtime-parity-arc", ARC_MOUNTS, NO_BOXES, ARC_LOADOUT);
static AABB_CLASS: ShipClassDefinition =
    synthetic_class("runtime-parity-aabb", AABB_MOUNTS, AABB_BOXES, AABB_LOADOUT);

fn synthetic(class: &ShipClassDefinition) -> bool {
    class.name.starts_with("runtime-parity-")
}

fn class_label(class: &ShipClassDefinition) -> &'static str {
    match class.id {
        ShipClassId::Scout => "Lotse",
        ShipClassId::Hauler => "Holk",
        ShipClassId::Polier => "Polier",
        _ => class.name,
    }
}

fn selected_indices(class: &'static ShipClassDefinition, fit: FitMode) -> Vec<usize> {
    class
        .hardpoint_definitions
        .iter()
        .enumerate()
        .filter(|(_, mount)| fit == FitMode::AllMounts || mount.is_rotating())
        .map(|(index, _)| index)
        .collect()
}

fn reference_weapon(
    class: &ShipClassDefinition,
    mount: &HardpointDefinition,
) -> &'static WeaponDefinition {
    if synthetic(class) {
        return mount.weapon.expect("test mount weapon");
    }
    match class.id {
        ShipClassId::Scout => &TURRET_PULSE_WEAPON,
        ShipClassId::Hauler => {
            if mount.accepted_sizes.contains(&ModuleSize::Large)
                && !mount.accepted_sizes.contains(&ModuleSize::Medium)
            {
                &TURRET_PULSE_L_WEAPON
            } else {
                &TURRET_PULSE_M_WEAPON
            }
        }
        ShipClassId::Polier => weapon_by_id("weapon.point_defense.base.m").unwrap(),
        _ => panic!("no reference weapon for {}", class.name),
    }
}

fn reference_module(
    class: &ShipClassDefinition,
    mount: &HardpointDefinition,
) -> &'static ModuleDefinition {
    let weapon = reference_weapon(class, mount);
    match weapon.id {
        "fixed_pulse" => &FIXED_WEAPON_MODULE,
        "turret_pulse" => &TURRET_WEAPON_MODULE,
        "turret_pulse_m" => &TURRET_PULSE_M_MODULE,
        "turret_pulse_l" => &TURRET_PULSE_L_MODULE,
        _ => weapon_module_for(weapon.id).expect("reference weapon module"),
    }
}

fn owner_world(class: &'static ShipClassDefinition, heading: Heading) -> (World, Entity) {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    let old_entities = sector
        .npcs
        .iter()
        .chain(&sector.stations)
        .copied()
        .collect::<Vec<_>>();
    for entity in old_entities {
        world.despawn(entity);
    }
    let containers = world
        .query::<(Entity, &FreightContainer)>()
        .iter(&world)
        .map(|(entity, _)| entity)
        .collect::<Vec<_>>();
    for entity in containers {
        world.despawn(entity);
    }
    {
        let mut live = world.resource_mut::<TestSector>();
        live.npcs.clear();
        live.stations.clear();
    }
    world.insert_resource(SectorRegistry {
        ships: vec![sector.player],
        ..Default::default()
    });

    // Keep the legacy player far away.  The actual owner is an inactive NPC
    // with PlayerShip: it reaches the modular weapon phases, but not the
    // player-flight phase which could otherwise alter a nonzero roll.
    world.get_mut::<Position>(sector.player).unwrap().0 = Vec3::new(600.0, 250.0, 600.0);
    world.get_mut::<Velocity>(sector.player).unwrap().0 = Vec3::ZERO;
    if let Some(mut inventory) = world.get_mut::<ModuleInventory>(sector.player) {
        for module in &mut inventory.modules {
            if module.definition.weapon.is_some() {
                module.active = false;
            }
        }
        for hardpoint in &mut inventory.hardpoints {
            hardpoint.enabled = false;
            hardpoint.triggered = false;
            hardpoint.target = None;
            hardpoint.auto_target = None;
        }
    }

    let owner = world
        .spawn((
            Position(Vec3::ZERO),
            Velocity(Vec3::ZERO),
            heading,
            PlayerShip,
            Activity::Inactive,
        ))
        .id();
    initialize_ship_runtime(&mut world, owner, class);
    register_npc_entity(&mut world, owner);
    world.resource_mut::<TestSector>().npcs.push(owner);
    world.resource_mut::<SimulationConfig>().fixed_delta_seconds = DT;
    world.resource_mut::<CombatEvents>().clear();
    (world, owner)
}

fn fit_reference_loadout(
    world: &mut World,
    owner: Entity,
    class: &'static ShipClassDefinition,
    fit: FitMode,
) -> Vec<usize> {
    let selected = selected_indices(class, fit);
    let dock = world.spawn(Position(Vec3::new(0.0, -1_000.0, 0.0))).id();
    world.entity_mut(owner).insert(DockedTo { station: dock });
    for &index in &selected {
        let mount = &class.hardpoint_definitions[index];
        let module = reference_module(class, mount);
        swap_weapon(world, owner, index, Some(module))
            .unwrap_or_else(|error| panic!("fit {} on {}: {error:?}", module.id, mount.id));
    }
    let modules = world
        .get::<ModuleInventory>(owner)
        .unwrap()
        .hardpoints
        .iter()
        .enumerate()
        .filter_map(|(index, hardpoint)| {
            hardpoint
                .module_instance_id
                .map(|instance| (index, instance))
        })
        .collect::<Vec<_>>();
    for (index, instance) in modules {
        let active = selected.contains(&index);
        set_module_active(world, owner, instance, active).unwrap_or_else(|error| {
            panic!("activate hardpoint {index} on {}: {error:?}", class.name)
        });
    }
    world.entity_mut(owner).remove::<DockedTo>();
    world.despawn(dock);
    recompute_ship_derived(world, owner);
    selected
}

fn minimal_vessel(world: &mut World, at: Vec3) -> Entity {
    let inventory = ModuleInventory::empty(&STANDARD_SHIP_CLASS);
    let cargo = CargoHold::new(0.0, 0.0);
    let state = ShipState::new(&STANDARD_SHIP_CLASS, &inventory, &cargo);
    world
        .spawn((
            Position(at),
            Velocity(Vec3::ZERO),
            Heading::new(0.0, 0.0),
            Activity::Inactive,
            state,
            Hostile,
        ))
        .id()
}

fn incoming_missile(world: &mut World, owner: Entity, at: Vec3) -> Entity {
    let shooter = minimal_vessel(world, at);
    let weapon = weapon_by_id("weapon.missile.base.s").unwrap();
    let owner_position = world.get::<Position>(owner).unwrap().0;
    resolve_volley(
        world,
        &[PendingShot {
            source: WeaponSource::Ship,
            owner: shooter,
            hardpoint_index: 0,
            target: owner,
            weapon_id: weapon.id,
            weapon,
            damage: weapon.damage,
            muzzle_position: at,
            direction: (owner_position - at).normalize_or_zero(),
        }],
    );
    let projectile = world
        .query::<(Entity, &Projectile)>()
        .iter(world)
        .map(|(entity, _)| entity)
        .collect::<Vec<_>>();
    assert_eq!(projectile.len(), 1, "one controlled incoming missile");
    let projectile = projectile[0];
    {
        let mut live = world.get_mut::<Projectile>(projectile).unwrap();
        live.target = Some(owner);
        live.position = at;
        live.direction = (owner_position - at).normalize_or_zero();
        live.remaining_seconds = 100.0;
    }
    world.entity_mut(owner).remove::<Attackers>();
    world.resource_mut::<CombatEvents>().clear();
    projectile
}

fn make_fixture(scenario: &Scenario) -> Fixture {
    let (mut world, owner) = owner_world(scenario.class, scenario.heading);
    let mount_indices = fit_reference_loadout(&mut world, owner, scenario.class, scenario.fit);
    let target_position = scenario.target_position();
    let target = match scenario.role {
        Role::Ship => minimal_vessel(&mut world, target_position),
        Role::PointDefense => incoming_missile(&mut world, owner, target_position),
    };
    let target_position = match scenario.role {
        Role::Ship => world.get::<Position>(target).unwrap().0,
        Role::PointDefense => world.get::<Projectile>(target).unwrap().position,
    };
    let owner_position = world.get::<Position>(owner).unwrap().0;
    let heading = *world.get::<Heading>(owner).unwrap();

    let setup = mount_indices
        .iter()
        .map(|&index| {
            let definition = &scenario.class.hardpoint_definitions[index];
            let muzzle = muzzle_world_position(owner_position, heading, definition);
            let aim =
                world_to_local_direction((target_position - muzzle).normalize_or_zero(), heading)
                    .normalize_or_zero();
            (index, aim)
        })
        .collect::<Vec<_>>();
    let weapons = {
        let inventory = world.get::<ModuleInventory>(owner).unwrap();
        inventory
            .hardpoints
            .iter()
            .map(|hardpoint| {
                hardpoint
                    .module_instance_id
                    .and_then(|instance| inventory.module(instance))
                    .and_then(|module| module.definition.weapon)
            })
            .collect::<Vec<_>>()
    };
    {
        let mut inventory = world.get_mut::<ModuleInventory>(owner).unwrap();
        for (index, hardpoint) in inventory.hardpoints.iter_mut().enumerate() {
            let selected = mount_indices.contains(&index);
            let weapon = weapons[index];
            hardpoint.enabled = selected;
            hardpoint.triggered = selected;
            hardpoint.target = (selected && scenario.role == Role::Ship).then_some(target);
            hardpoint.auto_target =
                (selected && scenario.role == Role::PointDefense).then_some(target);
            hardpoint.charge = if selected {
                weapon.map_or(0.0, |weapon| weapon.required_charge_energy())
            } else {
                0.0
            };
            hardpoint.ammo = if selected {
                weapon.map_or(0, |weapon| weapon.ammo_capacity)
            } else {
                0
            };
            hardpoint.cooldown_remaining = 0.0;
            if let Some((_, aim)) = setup.iter().find(|(wanted, _)| *wanted == index) {
                hardpoint.aim_direction = *aim;
            }
        }
    }
    set_turret_mode(&mut world, owner, TurretMode::MyTarget);
    world.resource_mut::<CombatEvents>().clear();
    Fixture {
        world,
        owner,
        class: scenario.class,
        heading,
        role: scenario.role,
        mount_indices,
        target_position,
    }
}

fn snapshots(fixture: &Fixture) -> Vec<MountSnapshot> {
    let inventory = fixture.world.get::<ModuleInventory>(fixture.owner).unwrap();
    fixture
        .mount_indices
        .iter()
        .map(|&index| {
            let hardpoint = &inventory.hardpoints[index];
            let instance = hardpoint.module_instance_id.unwrap();
            let module = inventory.module(instance).unwrap();
            MountSnapshot {
                index,
                definition: &fixture.class.hardpoint_definitions[index],
                weapon: module.definition.weapon.unwrap(),
                state: hardpoint.clone(),
                module_active: module.active,
            }
        })
        .collect()
}

fn pure_snapshots(scenario: &Scenario) -> Vec<MountSnapshot> {
    let target_position = scenario.target_position();
    selected_indices(scenario.class, scenario.fit)
        .into_iter()
        .map(|index| {
            let definition = &scenario.class.hardpoint_definitions[index];
            let weapon = reference_weapon(scenario.class, definition);
            let muzzle = muzzle_world_position(Vec3::ZERO, scenario.heading, definition);
            let aim = world_to_local_direction(
                (target_position - muzzle).normalize_or_zero(),
                scenario.heading,
            )
            .normalize_or_zero();
            let mut state = HardpointInstance::new(index, definition);
            state.aim_direction = aim;
            state.enabled = true;
            state.triggered = true;
            state.charge = weapon.required_charge_energy();
            state.ammo = weapon.ammo_capacity;
            MountSnapshot {
                index,
                definition,
                weapon,
                state,
                module_active: true,
            }
        })
        .collect()
}

fn gate_for(
    snapshot: &MountSnapshot,
    owner_position: Vec3,
    heading: Heading,
    target_position: Vec3,
    boxes: &[LocalAabb],
) -> Gate {
    gate_for_from_origin(
        snapshot,
        owner_position,
        heading,
        target_position,
        boxes,
        None,
    )
}

fn gate_for_from_origin(
    snapshot: &MountSnapshot,
    owner_position: Vec3,
    heading: Heading,
    target_position: Vec3,
    boxes: &[LocalAabb],
    origin_override: Option<Vec3>,
) -> Gate {
    let definition = snapshot.definition;
    let weapon = snapshot.weapon;
    let muzzle = muzzle_world_position(owner_position, heading, definition);
    let offset = target_position - muzzle;
    let distance = offset.length();
    if !distance.is_finite() || distance <= 0.0 {
        return Gate::Other;
    }
    let desired_world = offset / distance;
    let desired_ship = world_to_local_direction(desired_world, heading).normalize_or_zero();
    let desired_local = ship_to_hardpoint_direction(desired_ship, definition);
    let arc = definition.arc_for(weapon);
    let mut firing_local = Vec3::NEG_Z;
    let mut aim_error = None;
    let mut aim_recovering = false;
    if definition.is_rotating() {
        let current = snapshot.state.aim_direction.normalize_or_zero();
        let current_local = ship_to_hardpoint_direction(current, definition);
        let clamped = clamp_direction_to_arc(desired_local, &arc);
        aim_recovering = !arc.contains_direction(current_local);
        let hint_ship = hardpoint_frame_basis(definition).0;
        let hint = ship_to_hardpoint_direction(hint_ship, definition);
        let next_local = rotate_towards_in_arc(
            current_local,
            clamped,
            definition.turn_rate(weapon) * DT,
            &arc,
            hint,
        );
        let next = hardpoint_to_ship_direction(next_local, definition);
        aim_error = Some(angle_between(next, desired_ship));
        firing_local = next;
    }
    if aim_recovering {
        return Gate::OutsideArc;
    }
    if !range_within_arc(&arc, distance) {
        return Gate::OutOfRange;
    }
    if !arc.contains_local_direction(desired_local, distance) {
        return Gate::OutsideArc;
    }
    if definition.is_rotating()
        && aim_error.is_some_and(|error| error > definition.aim_tolerance + 1e-5)
    {
        return Gate::AimTolerance;
    }
    if direction_occluded_by_self(
        origin_override.unwrap_or_else(|| occlusion_origin_local(definition)),
        firing_local,
        distance,
        boxes,
    ) {
        return Gate::SelfOccluded;
    }
    Gate::Free
}

fn expected_gates(fixture: &Fixture, snapshots: &[MountSnapshot]) -> Vec<Gate> {
    let owner_position = fixture.world.get::<Position>(fixture.owner).unwrap().0;
    snapshots
        .iter()
        .map(|snapshot| {
            gate_for(
                snapshot,
                owner_position,
                fixture.heading,
                fixture.target_position,
                fixture.class.self_occlusion_boxes,
            )
        })
        .collect()
}

fn pure_gates(scenario: &Scenario) -> Vec<Gate> {
    pure_snapshots(scenario)
        .iter()
        .map(|snapshot| {
            gate_for(
                snapshot,
                Vec3::ZERO,
                scenario.heading,
                scenario.target_position(),
                scenario.class.self_occlusion_boxes,
            )
        })
        .collect()
}

/// Compare the defined barrel origin with the alternative muzzle-origin
/// hypothesis.  This is a review probe, not an assertion that the alternative
/// is correct or that a difference is a productive defect.
fn origin_sensitivity(
    fixture: &Fixture,
    snapshots: &[MountSnapshot],
    runtime_gates: &[Gate],
) -> Vec<(usize, Gate, Gate)> {
    let owner_position = fixture.world.get::<Position>(fixture.owner).unwrap().0;
    snapshots
        .iter()
        .zip(runtime_gates)
        .filter_map(|(snapshot, runtime_gate)| {
            let muzzle_gate = gate_for_from_origin(
                snapshot,
                owner_position,
                fixture.heading,
                fixture.target_position,
                fixture.class.self_occlusion_boxes,
                Some(snapshot.definition.local_position),
            );
            (muzzle_gate != *runtime_gate).then_some((snapshot.index, *runtime_gate, muzzle_gate))
        })
        .collect()
}

fn free_indices(snapshots: &[MountSnapshot], gates: &[Gate]) -> BTreeSet<usize> {
    snapshots
        .iter()
        .zip(gates)
        .filter(|(_, gate)| **gate == Gate::Free)
        .map(|(snapshot, _)| snapshot.index)
        .collect()
}

fn blocked_indices(snapshots: &[MountSnapshot], gates: &[Gate]) -> BTreeSet<usize> {
    snapshots
        .iter()
        .zip(gates)
        .filter(|(_, gate)| matches!(gate, Gate::OutsideArc | Gate::SelfOccluded))
        .map(|(snapshot, _)| snapshot.index)
        .collect()
}

fn run_direct(fixture: &mut Fixture) -> DirectRun {
    let snapshots = snapshots(fixture);
    let owner_position = fixture.world.get::<Position>(fixture.owner).unwrap().0;
    let mut details = Vec::new();
    let mut detail_fired = BTreeSet::new();
    if fixture.role == Role::Ship {
        for snapshot in &snapshots {
            let mut state = snapshot.state.clone();
            let context = WeaponContext {
                source: WeaponSource::Ship,
                owner: fixture.owner,
                hardpoint_index: snapshot.index,
                owner_position,
                heading: fixture.heading,
                definition: snapshot.definition,
                weapon: snapshot.weapon,
                module_active: snapshot.module_active,
                owner_docked: false,
                target_position: Some(fixture.target_position),
                target_damageable: true,
                self_occlusion_boxes: fixture.class.self_occlusion_boxes,
                fixed_delta_seconds: DT,
            };
            let result = solve_weapon(&mut state, &context);
            let fired = result.shot.is_some();
            if fired {
                detail_fired.insert(snapshot.index);
            }
            details.push((snapshot.index, result.blocked, fired));
        }
    }
    let mut shots = Vec::new();
    solve_ship_weapons(&mut fixture.world, fixture.owner, DT, &mut shots);
    let fired = shots
        .iter()
        .filter(|shot| shot.owner == fixture.owner)
        .map(|shot| shot.hardpoint_index)
        .collect();
    DirectRun {
        fired,
        detail_fired,
        details,
    }
}

fn fired_by_owner(world: &World, owner: Entity) -> BTreeSet<usize> {
    world
        .resource::<CombatEvents>()
        .items
        .iter()
        .filter_map(|event| match event {
            CombatEvent::WeaponFired { shot } if shot.owner == owner => Some(shot.hardpoint_index),
            CombatEvent::PointDefenseFired {
                owner: shooter,
                hardpoint_index,
                ..
            } if *shooter == owner => Some(*hardpoint_index),
            _ => None,
        })
        .collect()
}

fn run_step(fixture: &mut Fixture) -> StepRun {
    assert!((DT - 1.0 / 60.0).abs() <= f32::EPSILON);
    assert_eq!(
        fixture
            .world
            .resource::<SimulationConfig>()
            .fixed_delta_seconds,
        DT
    );
    let hull_before = fixture.world.get::<ShipState>(fixture.owner).unwrap().hull;
    let shield_before = fixture
        .world
        .get::<ShieldState>(fixture.owner)
        .map_or(0.0, |shield| shield.current);
    step(&mut fixture.world);
    let hull_after = fixture.world.get::<ShipState>(fixture.owner).unwrap().hull;
    let shield_after = fixture
        .world
        .get::<ShieldState>(fixture.owner)
        .map_or(0.0, |shield| shield.current);
    let damage_events = fixture
        .world
        .resource::<CombatEvents>()
        .items
        .iter()
        .filter(|event| match event {
            CombatEvent::HullDamaged { target, .. } | CombatEvent::ShieldDamaged { target, .. } => {
                *target == fixture.owner
            }
            _ => false,
        })
        .count();
    let auto_targets = fixture
        .world
        .get::<ModuleInventory>(fixture.owner)
        .unwrap()
        .hardpoints
        .iter()
        .enumerate()
        .filter(|(_, hardpoint)| hardpoint.auto_target.is_some())
        .map(|(index, _)| index)
        .collect();
    StepRun {
        fired: fired_by_owner(&fixture.world, fixture.owner),
        auto_targets,
        hull_before,
        hull_after,
        shield_before,
        shield_after,
        damage_events,
        heading_after: *fixture.world.get::<Heading>(fixture.owner).unwrap(),
    }
}

fn runtime_category(gates: &[Gate]) -> &'static str {
    if gates.contains(&Gate::Free) {
        "Covered"
    } else if gates.iter().all(|gate| *gate == Gate::OutsideArc) {
        "OutsideAllArcs"
    } else if gates.contains(&Gate::SelfOccluded) {
        "SelfOccluded"
    } else {
        "Other"
    }
}

fn static_category(status: TurretDirectionStatus) -> &'static str {
    match status {
        TurretDirectionStatus::Covered(_) => "Covered",
        TurretDirectionStatus::OutsideAllArcs => "OutsideAllArcs",
        TurretDirectionStatus::SelfOccluded => "SelfOccluded",
    }
}

fn standard_weapons(class: &ShipClassDefinition) -> String {
    let mut result = String::new();
    for entry in class.standard_loadout {
        if let Some(weapon) = entry.module.weapon {
            if !result.is_empty() {
                result.push(',');
            }
            let _ = write!(result, "{:?}={}", entry.slot, weapon.id);
        }
    }
    if result.is_empty() {
        result.push_str("[]");
    }
    result
}

#[allow(clippy::too_many_arguments)] // The log is an explicit audit record of one parity observation.
fn print_report(
    scenario: &Scenario,
    fixture: &Fixture,
    snapshots: &[MountSnapshot],
    gates: &[Gate],
    direct: &DirectRun,
    step: &StepRun,
    expected: &BTreeSet<usize>,
    blocked: &BTreeSet<usize>,
    static_status: Option<TurretDirectionStatus>,
    report: &Report,
) {
    let mut line = String::new();
    let target_ship_local =
        world_to_local_direction(fixture.target_position, scenario.heading).normalize_or_zero();
    let _ = write!(
        line,
        "PARITY|case={}|class={}|classification={}|heading=(yaw={:.6},pitch={:.6},roll={:.6})|step_heading=(yaw={:.6},pitch={:.6},roll={:.6})|target={:?}|target_ship_local={:?}|direct={:?}|step={:?}|expected_free={:?}|expected_blocked={:?}|gates={:?}|self_hull={:.6}->{:.6}|self_shield={:.6}->{:.6}|self_damage_events={}",
        scenario.name,
        class_label(scenario.class),
        report.classification.label(),
        scenario.heading.yaw,
        scenario.heading.pitch,
        scenario.heading.roll,
        step.heading_after.yaw,
        step.heading_after.pitch,
        step.heading_after.roll,
        fixture.target_position,
        target_ship_local,
        direct.fired,
        step.fired,
        expected,
        blocked,
        gates,
        step.hull_before,
        step.hull_after,
        step.shield_before,
        step.shield_after,
        step.damage_events,
    );
    println!("{line}");
    println!(
        "LOADOUT|case={}|standard={}|installed={}",
        scenario.name,
        standard_weapons(scenario.class),
        snapshots
            .iter()
            .map(|snapshot| format!("{}:{}", snapshot.definition.id, snapshot.weapon.id))
            .collect::<Vec<_>>()
            .join(",")
    );
    let direct_auto_targets = snapshots
        .iter()
        .filter(|snapshot| snapshot.state.auto_target.is_some())
        .map(|snapshot| snapshot.index)
        .collect::<BTreeSet<_>>();
    let step_auto_targets = step
        .auto_targets
        .iter()
        .filter(|index| fixture.mount_indices.contains(index))
        .copied()
        .collect::<BTreeSet<_>>();
    println!(
        "ACQUISITION|case={}|role={:?}|direct_auto={:?}|step_auto={:?}|pd_prefilter_difference={}",
        scenario.name,
        scenario.role,
        direct_auto_targets,
        step_auto_targets,
        scenario.role == Role::PointDefense && direct_auto_targets != step_auto_targets
    );
    for (snapshot, gate) in snapshots.iter().zip(gates) {
        let muzzle = muzzle_world_position(Vec3::ZERO, scenario.heading, snapshot.definition);
        let distance = fixture.target_position.distance(muzzle);
        println!(
            "MOUNT|case={}|index={}|mount={}|weapon={}|weapon_range={:.6}|target_distance={:.6}|aim={:?}|desired_mount_local={:?}|ammo={}|charge={:.6}|module_active={}|gate={:?}|muzzle_local={:?}|occlusion_origin_local={:?}|origin_delta={:?}|direct_detail={:?}",
            scenario.name,
            snapshot.index,
            snapshot.definition.id,
            snapshot.weapon.id,
            snapshot.weapon.range,
            distance,
            snapshot.state.aim_direction,
            ship_to_hardpoint_direction(snapshot.state.aim_direction, snapshot.definition),
            snapshot.state.ammo,
            snapshot.state.charge,
            snapshot.module_active,
            gate,
            snapshot.definition.local_position,
            occlusion_origin_local(snapshot.definition),
            occlusion_origin_local(snapshot.definition) - snapshot.definition.local_position,
            direct
                .details
                .iter()
                .find(|(index, _, _)| *index == snapshot.index)
                .map(|(_, blocked, fired)| (blocked, fired)),
        );
    }
    for (index, runtime_gate, muzzle_gate) in &report.origin_differences {
        println!(
            "ORIGIN_SENSITIVITY|case={}|mount_index={}|runtime_barrel_gate={:?}|alternative_muzzle_gate={:?}|classification=Definitionsdifferenz|review=open|note=hypothesis only, not a proven productive bug",
            scenario.name, index, runtime_gate, muzzle_gate
        );
    }
    if let Some(status) = static_status {
        println!(
            "ORIGIN_CHECK|case={}|static={:?}|static_direction={:?}|target_ship_local={:?}|static_category={}|runtime_category={}|note=muzzle/occlusion/range/loadout are concrete runtime inputs",
            scenario.name,
            status,
            scenario.static_direction,
            target_ship_local,
            static_category(status),
            runtime_category(gates)
        );
    }
    for defect in &report.defects {
        println!("DEFECT|case={}|{}", scenario.name, defect);
    }
}

fn run_parity(scenario: &Scenario) -> Report {
    let mut direct_fixture = make_fixture(scenario);
    let initial_snapshots = snapshots(&direct_fixture);
    let gates = expected_gates(&direct_fixture, &initial_snapshots);
    let origin_differences = origin_sensitivity(&direct_fixture, &initial_snapshots, &gates);
    let expected = free_indices(&initial_snapshots, &gates);
    let blocked = blocked_indices(&initial_snapshots, &gates);
    let static_status = scenario.static_direction.map(|direction| {
        combined_turret_direction_status(
            scenario.class.hardpoint_definitions,
            direction,
            scenario.class.self_occlusion_boxes,
        )
    });
    let direct = run_direct(&mut direct_fixture);
    let mut step_fixture = make_fixture(scenario);
    assert!(
        step_fixture
            .target_position
            .distance(direct_fixture.target_position)
            < 1e-4,
        "fixture target mismatch in {}",
        scenario.name
    );
    let step = run_step(&mut step_fixture);
    let mut defects = Vec::new();
    if let Some(expected_gate) = scenario.expected_gate
        && gates.as_slice() != [expected_gate]
    {
        defects.push(format!(
            "boundary oracle produced {:?}, expected {:?}",
            gates, expected_gate
        ));
    }
    if scenario.require_free && expected.is_empty() {
        defects.push("free neighbor has no runtime-free mount".to_string());
    }
    if direct_fixture.role == Role::Ship && direct.fired != direct.detail_fired {
        defects.push(format!(
            "direct solve_weapon {:?} and solve_ship_weapons {:?} disagree",
            direct.detail_fired, direct.fired
        ));
    }
    if direct.fired != step.fired {
        defects.push(format!(
            "direct/step fired sets differ: {:?} versus {:?}",
            direct.fired, step.fired
        ));
    }
    if direct.fired != expected {
        defects.push(format!(
            "direct fired set {:?} differs from independent oracle {:?}",
            direct.fired, expected
        ));
    }
    if step.fired != expected {
        defects.push(format!(
            "step fired set {:?} differs from independent oracle {:?}",
            step.fired, expected
        ));
    }
    if (step.heading_after.yaw - scenario.heading.yaw).abs() > 1e-5
        || (step.heading_after.pitch - scenario.heading.pitch).abs() > 1e-5
        || (step.heading_after.roll - scenario.heading.roll).abs() > 1e-5
    {
        defects.push(format!(
            "step changed the controlled heading: {:?} -> {:?}",
            scenario.heading, step.heading_after
        ));
    }
    for index in &blocked {
        if direct.fired.contains(index) || step.fired.contains(index) {
            defects.push(format!("expected blocked mount {index} fired"));
        }
    }
    if step.damage_events != 0
        || step.hull_after < step.hull_before
        || step.shield_after + 1e-5 < step.shield_before
    {
        defects.push(format!(
            "own ship damaged: hull {} -> {}, shield {} -> {}, events {}",
            step.hull_before,
            step.hull_after,
            step.shield_before,
            step.shield_after,
            step.damage_events
        ));
    }
    let direct_auto_targets = initial_snapshots
        .iter()
        .filter(|snapshot| snapshot.state.auto_target.is_some())
        .map(|snapshot| snapshot.index)
        .collect::<BTreeSet<_>>();
    let step_auto_targets = step
        .auto_targets
        .iter()
        .filter(|index| direct_fixture.mount_indices.contains(index))
        .copied()
        .collect::<BTreeSet<_>>();
    let acquisition_difference =
        scenario.role == Role::PointDefense && direct_auto_targets != step_auto_targets;
    let definition_difference = acquisition_difference
        || !origin_differences.is_empty()
        || static_status.is_some_and(|status| static_category(status) != runtime_category(&gates));
    let classification = if defects.is_empty() {
        if definition_difference {
            Classification::DefinitionDifference
        } else {
            Classification::Match
        }
    } else {
        Classification::Defect
    };
    let report = Report {
        case: scenario.name.clone(),
        classification,
        defects,
        origin_differences,
    };
    print_report(
        scenario,
        &direct_fixture,
        &initial_snapshots,
        &gates,
        &direct,
        &step,
        &expected,
        &blocked,
        static_status,
        &report,
    );
    report
}

fn is_status(sample: &TurretCoverageSampleResult, status: TurretDirectionStatus) -> bool {
    match (sample.status, status) {
        (TurretDirectionStatus::Covered(_), TurretDirectionStatus::Covered(_)) => true,
        (left, right) => left == right,
    }
}

fn circular_runs(
    samples: &[TurretCoverageSampleResult],
    status: TurretDirectionStatus,
) -> Vec<(usize, usize)> {
    let count = samples.len();
    if count == 0 {
        return Vec::new();
    }
    let start = (0..count)
        .find(|&index| !is_status(&samples[index], status))
        .map_or(0, |index| (index + 1) % count);
    let mut runs = Vec::new();
    let mut current: Option<(usize, usize)> = None;
    for offset in 0..count {
        let index = (start + offset) % count;
        if is_status(&samples[index], status) {
            if let Some((_, length)) = &mut current {
                *length += 1;
            } else {
                current = Some((index, 1));
            }
        } else if let Some(run) = current.take() {
            runs.push(run);
        }
    }
    if let Some(run) = current {
        runs.push(run);
    }
    runs
}

fn best_run(
    samples: &[TurretCoverageSampleResult],
    status: TurretDirectionStatus,
) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    for run in circular_runs(samples, status) {
        if best.is_none_or(|(_, best_length)| run.1 > best_length)
            || best
                .is_some_and(|(best_start, best_length)| run.1 == best_length && run.0 < best_start)
        {
            best = Some(run);
        }
    }
    best
}

fn has_runtime_free(scenario: &Scenario) -> bool {
    pure_gates(scenario).contains(&Gate::Free)
}

fn real_heading() -> Heading {
    Heading {
        yaw: 0.37,
        pitch: -0.19,
        roll: 0.23,
    }
}

fn real_role(class: &ShipClassDefinition) -> Role {
    if class.id == ShipClassId::Polier {
        Role::PointDefense
    } else {
        Role::Ship
    }
}

fn real_distance(class: &ShipClassDefinition) -> f32 {
    if class.id == ShipClassId::Polier {
        180.0
    } else {
        240.0
    }
}

fn real_scenarios(class: &'static ShipClassDefinition) -> Vec<Scenario> {
    let heading = real_heading();
    let role = real_role(class);
    let distance = real_distance(class);
    let report = measure_combined_turret_coverage(class);
    let horizontal = report
        .samples
        .iter()
        .copied()
        .filter(|sample| sample.sample.elevation_degrees == 0)
        .collect::<Vec<_>>();
    let mut scenarios = Vec::new();
    if let Some((start, length)) = best_run(&horizontal, TurretDirectionStatus::SelfOccluded) {
        let count = horizontal.len();
        let first_azimuth = horizontal[start].sample.azimuth_degrees as f32;
        let last_azimuth = horizontal[(start + length - 1) % count]
            .sample
            .azimuth_degrees as f32;
        let span = if length == count {
            0.0
        } else {
            (last_azimuth - first_azimuth).rem_euclid(360.0)
        };
        let center_azimuth = (first_azimuth + span * 0.5).rem_euclid(360.0);
        let direction = direction_from_local_yaw_pitch(center_azimuth.to_radians(), 0.0);
        scenarios.push(Scenario::direction(
            format!(
                "{}-self-gap-center-az{center_azimuth:.1}",
                class_label(class)
            ),
            class,
            heading,
            role,
            FitMode::RotatingUnion,
            direction,
            distance,
            false,
        ));
        for (side, mut index) in [
            ("before", (start + count - 1) % count),
            ("after", (start + length) % count),
        ] {
            for _ in 0..count {
                let sample = horizontal[index];
                if is_status(&sample, TurretDirectionStatus::Covered(0)) {
                    let candidate = Scenario::direction(
                        format!(
                            "{}-free-neighbor-{side}-az{}",
                            class_label(class),
                            sample.sample.azimuth_degrees
                        ),
                        class,
                        heading,
                        role,
                        FitMode::RotatingUnion,
                        sample.sample.direction,
                        distance,
                        true,
                    );
                    if has_runtime_free(&candidate) {
                        scenarios.push(candidate);
                        break;
                    }
                }
                index = if side == "before" {
                    (index + count - 1) % count
                } else {
                    (index + 1) % count
                };
            }
        }
    }

    // Add an OutsideAllArcs counterexample and its nearest runtime-free
    // covered neighbor.  The self-occluded case above supplies the gap center;
    // this pair deliberately checks the other blocked gate as well.
    let covered = report
        .samples
        .iter()
        .copied()
        .filter(|sample| is_status(sample, TurretDirectionStatus::Covered(0)))
        .collect::<Vec<_>>();
    let mut pair: Option<(f32, Vec3, Vec3)> = None;
    for outside in report
        .samples
        .iter()
        .filter(|sample| is_status(sample, TurretDirectionStatus::OutsideAllArcs))
    {
        for free in &covered {
            let angle = angle_between(outside.sample.direction, free.sample.direction);
            if angle > 15f32.to_radians() {
                continue;
            }
            let candidate = Scenario::direction(
                "outside-neighbor-probe",
                class,
                heading,
                role,
                FitMode::RotatingUnion,
                free.sample.direction,
                distance,
                true,
            );
            if !has_runtime_free(&candidate) {
                continue;
            }
            if pair.is_none_or(|(best_angle, _, _)| angle > best_angle) {
                pair = Some((angle, outside.sample.direction, free.sample.direction));
            }
        }
    }
    if let Some((_, outside, free)) = pair {
        scenarios.push(Scenario::direction(
            format!("{}-outside-arc-counterexample", class_label(class)),
            class,
            heading,
            role,
            FitMode::RotatingUnion,
            outside,
            distance,
            false,
        ));
        scenarios.push(Scenario::direction(
            format!("{}-outside-free-neighbor", class_label(class)),
            class,
            heading,
            role,
            FitMode::RotatingUnion,
            free,
            distance,
            true,
        ));
    }
    scenarios
}

#[test]
fn real_class_gap_centers_and_free_neighbors_match_direct_solver_and_step() {
    let mut reports = Vec::new();
    for class in [
        &SCOUT_SHIP_CLASS,
        &HAULER_SHIP_CLASS,
        ship_class_by_id(ShipClassId::Polier),
    ] {
        let scenarios = real_scenarios(class);
        assert!(
            scenarios
                .iter()
                .any(|scenario| scenario.name.contains("self-gap-center")),
            "no self-occluded gap center for {}",
            class_label(class)
        );
        assert!(
            scenarios.iter().any(|scenario| scenario.require_free),
            "no free neighbor for {}",
            class_label(class)
        );
        assert!(
            scenarios
                .iter()
                .any(|scenario| scenario.name.contains("outside-arc")),
            "no outside-arc counterexample for {}",
            class_label(class)
        );
        for scenario in scenarios {
            reports.push(run_parity(&scenario));
        }
    }
    print_summary(&reports);
    assert_no_defects(&reports);
}

fn boundary_scenario(
    name: impl Into<String>,
    class: &'static ShipClassDefinition,
    target: TargetSpec,
    expected_gate: Gate,
) -> Scenario {
    let require_free = expected_gate == Gate::Free;
    let mut scenario = match target {
        TargetSpec::Direction(direction, distance) => Scenario::direction(
            name,
            class,
            Heading::new(0.0, 0.0),
            Role::Ship,
            FitMode::AllMounts,
            direction,
            distance,
            require_free,
        ),
        TargetSpec::LocalPoint(point) => Scenario::local_point(
            name,
            class,
            Heading::new(0.0, 0.0),
            Role::Ship,
            FitMode::AllMounts,
            point,
            require_free,
        ),
    };
    scenario.static_direction = None;
    scenario.expected_gate = Some(expected_gate);
    scenario
}

#[test]
fn arc_and_range_boundaries_are_inclusive_and_epsilon_sides_match_step() {
    let mut reports = Vec::new();
    for (axis, boundary) in [
        ("yaw", 0.4),
        ("negative_yaw", -0.4),
        ("pitch", 0.3),
        ("lower_pitch", -0.3),
    ] {
        for (suffix, offset, free) in [
            ("minus-epsilon", -ANGLE_EPSILON, boundary > 0.0),
            ("exact", 0.0, true),
            ("plus-epsilon", ANGLE_EPSILON, boundary < 0.0),
        ] {
            let angle = boundary + offset;
            let direction = if axis.contains("yaw") {
                direction_from_local_yaw_pitch(angle, 0.0)
            } else {
                direction_from_local_yaw_pitch(0.0, angle)
            };
            reports.push(run_parity(&boundary_scenario(
                format!("arc-{axis}-{suffix}"),
                &ARC_CLASS,
                TargetSpec::Direction(direction, 100.0),
                if free { Gate::Free } else { Gate::OutsideArc },
            )));
        }
    }
    for (name, distance, free) in [
        ("min-minus-epsilon", 10.0 - RANGE_EPSILON, false),
        ("min-exact", 10.0, true),
        ("min-plus-epsilon", 10.0 + RANGE_EPSILON, true),
        ("max-minus-epsilon", 500.0 - RANGE_EPSILON, true),
        ("max-exact", 500.0, true),
        ("max-plus-epsilon", 500.0 + RANGE_EPSILON, false),
    ] {
        reports.push(run_parity(&boundary_scenario(
            format!("range-{name}"),
            &ARC_CLASS,
            TargetSpec::Direction(Vec3::NEG_Z, distance),
            if free { Gate::Free } else { Gate::OutOfRange },
        )));
    }
    print_summary(&reports);
    assert_no_defects(&reports);
}

#[test]
fn aabb_boundary_and_epsilon_sides_match_direct_solver_and_step() {
    let mut reports = Vec::new();
    for (name, x, free) in [
        ("inside-minus-epsilon", -AABB_EPSILON, false),
        ("exact-inclusive", 0.0, false),
        ("outside-plus-epsilon", AABB_EPSILON, true),
    ] {
        reports.push(run_parity(&boundary_scenario(
            format!("aabb-{name}"),
            &AABB_CLASS,
            TargetSpec::LocalPoint(Vec3::new(x, 0.0, -20.0)),
            if free { Gate::Free } else { Gate::SelfOccluded },
        )));
    }
    print_summary(&reports);
    assert_no_defects(&reports);
}

fn print_summary(reports: &[Report]) {
    let matches = reports
        .iter()
        .filter(|report| report.classification == Classification::Match)
        .count();
    let differences = reports
        .iter()
        .filter(|report| report.classification == Classification::DefinitionDifference)
        .count();
    let defects = reports
        .iter()
        .filter(|report| report.classification == Classification::Defect)
        .count();
    println!(
        "SUMMARY|total={}|Match={}|Definitionsdifferenz={}|Defekt={}",
        reports.len(),
        matches,
        differences,
        defects
    );
}

fn assert_no_defects(reports: &[Report]) {
    let defects = reports
        .iter()
        .filter(|report| report.classification == Classification::Defect)
        .flat_map(|report| {
            report
                .defects
                .iter()
                .map(|defect| format!("{}: {defect}", report.case))
        })
        .collect::<Vec<_>>();
    assert!(defects.is_empty(), "runtime parity defects: {defects:?}");
}

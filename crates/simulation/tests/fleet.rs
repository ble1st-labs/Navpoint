//! Every ship class is complete and works as the player ship.

use std::collections::BTreeSet;

use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::docking::DockKind;
use navpoint_simulation::*;

/// The test sector with the player in a ship of `class`, alone in open space.
fn open_space(class: &'static ShipClassDefinition) -> (World, Entity) {
    let mut world = World::new();
    spawn_test_sector(&mut world);
    let sector = world.resource::<TestSector>().clone();
    let player = sector.player;
    initialize_ship_runtime(&mut world, player, class);
    for entity in sector.npcs.iter().chain(&sector.stations) {
        world.despawn(*entity);
    }
    {
        let mut live = world.resource_mut::<TestSector>();
        live.npcs.clear();
        live.stations.clear();
    }
    world.insert_resource(SectorRegistry {
        ships: vec![player],
        ..Default::default()
    });
    world.get_mut::<Position>(player).unwrap().0 = Vec3::ZERO;
    world.get_mut::<Velocity>(player).unwrap().0 = Vec3::ZERO;
    *world.get_mut::<Heading>(player).unwrap() = Heading::new(0.0, 0.0);
    world.resource_mut::<CombatEvents>().clear();
    (world, player)
}

fn run(world: &mut World, seconds: f32) {
    for _ in 0..(seconds * 60.0).round() as usize {
        step(world);
    }
}

fn shots(world: &World, ship: Entity) -> usize {
    world
        .resource::<CombatEvents>()
        .items
        .iter()
        .filter(|event| matches!(event, CombatEvent::WeaponFired { shot } if shot.owner == ship))
        .count()
}

/// The magazine size of the weapon in `mount` of `ship`.
fn weapon_ammo(mount: &HardpointInstance, world: &World, ship: Entity) -> u32 {
    let inventory = world.get::<ModuleInventory>(ship).unwrap();
    let module = inventory.module(mount.module_instance_id.unwrap()).unwrap();
    module.definition.weapon.unwrap().ammo_capacity
}

/// A resting hostile NPC.
fn enemy(world: &mut World, position: Vec3) -> Entity {
    let npc = spawn_stationary_target_npc(world, &STANDARD_SHIP_CLASS, position);
    world.entity_mut(npc).insert(Hostile);
    npc
}

/// Switch a mount on with a full magazine and charge; its weapon.
fn ready(world: &mut World, ship: Entity, index: usize) -> &'static WeaponDefinition {
    let inventory = world.get::<ModuleInventory>(ship).unwrap();
    let instance = inventory.hardpoints[index].module_instance_id.unwrap();
    let weapon = inventory
        .module(instance)
        .unwrap()
        .definition
        .weapon
        .unwrap();
    set_module_active(world, ship, instance, true).unwrap();
    let mut inventory = world.get_mut::<ModuleInventory>(ship).unwrap();
    let hardpoint = &mut inventory.hardpoints[index];
    hardpoint.enabled = true;
    hardpoint.ammo = weapon.ammo_capacity;
    hardpoint.charge = weapon.required_charge_energy();
    weapon
}

#[test]
fn there_is_a_class_for_every_ship() {
    assert_eq!(SHIP_CLASSES.len(), 26);
    assert_eq!(SHIP_STATS.len(), SHIP_CLASSES.len());
    let mut names = BTreeSet::new();
    let mut hardpoints = BTreeSet::new();
    let mut slots = BTreeSet::new();
    for stats in SHIP_STATS {
        let id = stats.class.unwrap_or_else(|| panic!("{}", stats.name));
        let class = ship_class_by_id(id);
        assert_eq!(class.id, id);
        assert!(names.insert(id.as_str()), "{}", stats.name);
        assert!(SHIP_CLASSES.iter().any(|listed| listed.id == id));
        for mount in class.hardpoint_definitions {
            assert!(hardpoints.insert(mount.id), "{} twice", mount.id);
            assert_eq!(validate_hardpoint_rest(mount), Ok(()), "{}", mount.id);
        }
        for slot in class.internal_slots {
            assert!(slots.insert(slot.id), "{} twice", slot.id);
        }
        // The standard loadout is mountable as written.
        let inventory = ModuleInventory::new(class);
        assert_eq!(
            inventory.modules.len(),
            class.standard_loadout.len(),
            "{}",
            stats.name
        );
        for entry in class.standard_loadout {
            let fits = match entry.slot {
                ModuleSlot::Internal(index) => class.internal_slots[index].accepts(entry.module),
                ModuleSlot::Hardpoint(index) => {
                    class.hardpoint_definitions[index].accepts(entry.module)
                }
            };
            assert!(fits, "{}: {}", stats.name, entry.module.id);
        }
    }
}

#[test]
fn every_class_has_the_reactors_of_the_table() {
    for stats in SHIP_STATS {
        let class = ship_class_by_id(stats.class.unwrap());
        let reactor = ship_reactor(stats.asset_id).unwrap();
        let fitted = class
            .standard_loadout
            .iter()
            .filter_map(|entry| reactor_of(entry.module))
            .collect::<Vec<_>>();
        assert_eq!(fitted.len(), reactor.count as usize, "{}", stats.name);
        assert!(
            fitted.iter().all(|fitted| fitted.level == reactor.level),
            "{}",
            stats.name
        );
    }
}

#[test]
fn every_class_flies_with_a_full_hull_and_shield() {
    for class in SHIP_CLASSES {
        let (mut world, player) = open_space(class);
        let state = world.get::<ShipState>(player).unwrap();
        assert!(state.hull >= class.hull_max, "{}", class.name);
        let shield = world.get::<ShieldState>(player).unwrap();
        assert_eq!(shield.current, class.shield.max_shield, "{}", class.name);

        world.resource_mut::<ControlInput>().throttle = 1.0;
        run(&mut world, 1.5);
        let speed = world.get::<Velocity>(player).unwrap().0.length();
        // Full standard equipment: close to the top speed of the class.
        assert!(
            speed > class.flight.max_speed * 0.6 && speed <= class.flight.max_speed * 1.01,
            "{}: {speed} of {}",
            class.name,
            class.flight.max_speed
        );
        assert!(world.get::<Position>(player).unwrap().0.z < -10.0);
        world.resource_mut::<ControlInput>().turn = 1.0;
        run(&mut world, 1.0);
        assert_ne!(
            world.get::<Heading>(player).unwrap().yaw,
            0.0,
            "{}",
            class.name
        );
    }
}

/// Every weapon of the standard equipment can be fired at a ship it can see.
#[test]
fn every_mount_of_every_class_fires() {
    let mut silent = Vec::new();
    for class in SHIP_CLASSES {
        for (index, mount) in class.hardpoint_definitions.iter().enumerate() {
            let (mut world, player) = open_space(class);
            let instance =
                world.get::<ModuleInventory>(player).unwrap().hardpoints[index].module_instance_id;
            let weapon = instance.and_then(|id| {
                let inventory = world.get::<ModuleInventory>(player).unwrap();
                inventory.module(id).unwrap().definition.weapon
            });
            let Some(weapon) = weapon else {
                // The first ships keep mounts empty; the others are all armed.
                assert!(
                    model_of(class.id).is_none(),
                    "{}: {} has no weapon",
                    class.name,
                    mount.id
                );
                continue;
            };
            // Point defence and mining beams do not shoot at ships.
            if !weapon.targets_ships() {
                continue;
            }
            ready(&mut world, player, index);
            set_turret_mode(&mut world, player, TurretMode::FireAtWill);
            let directions: &[Vec3] = if mount.is_rotating() {
                &[
                    Vec3::new(0.0, 0.3, -1.0),
                    Vec3::new(1.0, 0.3, 0.0),
                    Vec3::new(-1.0, 0.3, 0.0),
                    Vec3::new(0.0, 0.3, 1.0),
                ]
            } else {
                &[Vec3::NEG_Z]
            };
            let muzzle = muzzle_world_position(Vec3::ZERO, Heading::new(0.0, 0.0), mount);
            let fired = directions.iter().any(|direction| {
                let target = enemy(&mut world, muzzle + direction.normalize() * 250.0);
                assign_target(&mut world, player, index, Some(target)).unwrap();
                set_weapon_triggered(&mut world, player, index, true).unwrap();
                run(&mut world, 6.0);
                world.despawn(target);
                shots(&world, player) > 0
            });
            if !fired {
                silent.push(mount.id);
            }
        }
    }
    assert!(silent.is_empty(), "{silent:?}");
}

/// The hull of a ship does not hide its own mounts.
#[test]
fn no_mount_lies_inside_its_own_hull() {
    let mut blind = Vec::new();
    for class in SHIP_CLASSES {
        for mount in class.hardpoint_definitions {
            let origin = occlusion_origin_local(mount);
            let clear = |direction: Vec3| {
                !direction_occluded_by_self(
                    origin,
                    direction.normalize(),
                    400.0,
                    class.self_occlusion_boxes,
                )
            };
            let good = if mount.is_rotating() {
                // Forward, aft and both sides, 30 degrees up.
                [Vec3::NEG_Z, Vec3::Z, Vec3::X, Vec3::NEG_X]
                    .iter()
                    .filter(|side| clear(**side + Vec3::Y * 0.6))
                    .count()
                    >= 2
            } else {
                clear(mount.local_direction)
            };
            if !good {
                blind.push(mount.id);
            }
        }
    }
    assert!(blind.is_empty(), "{blind:?}");
}

#[test]
fn point_defence_of_the_polier_shoots_missiles_down() {
    let (mut world, player) = open_space(ship_class_by_id(ShipClassId::Polier));
    for index in 0..2 {
        ready(&mut world, player, index);
    }
    let shooter = enemy(&mut world, Vec3::new(0.0, 60.0, -700.0));
    let weapon = weapon_by_id("weapon.missile.base.s").unwrap();
    // Nose towards the player, so the launcher can point there.
    *world.get_mut::<Heading>(shooter).unwrap() = Heading::new(core::f32::consts::PI, 0.0);
    resolve_volley(
        &mut world,
        &[PendingShot {
            source: WeaponSource::Ship,
            owner: shooter,
            hardpoint_index: 0,
            target: player,
            weapon_id: weapon.id,
            weapon,
            damage: weapon.damage,
            muzzle_position: Vec3::new(0.0, 60.0, -700.0),
            direction: Vec3::Z,
        }],
    );
    run(&mut world, 8.0);
    // Stopped before it reached the shield, with a round of the defence.
    let shield = world.get::<ShieldState>(player).unwrap().current;
    assert_eq!(
        shield,
        ship_class_by_id(ShipClassId::Polier).shield.max_shield
    );
    let mounts = &world.get::<ModuleInventory>(player).unwrap().hardpoints;
    assert!(
        mounts
            .iter()
            .any(|mount| mount.ammo < weapon_ammo(mount, &world, player))
    );
}

/// Where the containers of a class sit, and that the whole hold adds up.
#[test]
fn every_class_carries_its_containers_and_hull_hold() {
    for stats in SHIP_STATS {
        let id = stats.class.unwrap();
        let class = ship_class_by_id(id);
        let total = class.standard_cargo_capacity();
        let (hold, _) = hull_capacity(id, total.volume, total.mass);
        assert_eq!(hold, stats.cargo_hull_volume, "{}", stats.name);
        let rig = container_rig(id);
        assert_eq!(rig.berths.len(), places(id), "{}", stats.name);
        assert!(!rig.berths.is_empty(), "{}", stats.name);
        let large = freight_rig(id, FreightSize::Large);
        assert!(large.volume >= LARGE_CONTAINER_VOLUME, "{}", stats.name);
        let (mut world, _) = open_space(class);
        let player = world.resource::<TestSector>().player;
        let carried = containers_of(&mut world, player).len();
        assert_eq!(carried, rig.berths.len(), "{}", stats.name);
    }
}

/// Released containers come back onto a ship that stands still.
#[test]
fn every_class_releases_and_fetches_its_containers() {
    let mut stuck = Vec::new();
    for class in SHIP_CLASSES {
        let (mut world, player) = open_space(class);
        let mounted = |world: &mut World| {
            containers_of(world, player)
                .iter()
                .filter(|(_, container)| container.link == FreightLink::Mounted(player))
                .count()
        };
        let before = mounted(&mut world);
        queue_container_toggle(&mut world, player);
        run(&mut world, 12.0);
        let kept = mounted(&mut world);
        queue_container_toggle(&mut world, player);
        run(&mut world, 90.0);
        let after = mounted(&mut world);
        if kept != 0 || after != before {
            stuck.push((class.name, before, kept, after));
        }
    }
    assert!(stuck.is_empty(), "{stuck:?}");
}

#[test]
fn every_class_has_equipment_and_a_way_out() {
    for stats in SHIP_STATS {
        let id = stats.class.unwrap();
        let class = ship_class_by_id(id);
        let (mut world, player) = open_space(class);
        let equipment = world.get::<ShipEquipment>(player).unwrap();
        assert!(equipment.is_valid_for(id), "{}", stats.name);
        assert!(equipment.decoys > 0, "{}", stats.name);
        // Only NPCs leave their ship on request.
        let npc = spawn_stationary_target_npc(&mut world, class, Vec3::new(0.0, 0.0, -500.0));
        queue_escape_pod_ejection(&mut world, npc);
        run(&mut world, 0.5);
        assert!(
            world.get::<EscapePodEjected>(npc).is_some(),
            "{}",
            stats.name
        );
    }
}

/// Small ships use the bays of the docks, larger ones their quays.
#[test]
fn every_class_has_a_place_at_the_docks() {
    let mut homeless = Vec::new();
    for class in SHIP_CLASSES {
        let places = DockKind::ALL
            .iter()
            .flat_map(|kind| {
                (0..kind.berth_slots()).filter_map(|index| kind.berth(index, class.id))
            })
            .count();
        if places == 0 {
            homeless.push(class.name);
        }
    }
    println!("without a berth: {homeless:?}");
    assert!(homeless.is_empty(), "{homeless:?}");
}

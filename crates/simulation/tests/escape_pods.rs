use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use navpoint_simulation::*;

fn game_world() -> World {
    let mut world = World::new();
    spawn_game_sector(&mut world);
    world
}

fn has_event(world: &World, expected: SimulationEvent) -> bool {
    world
        .resource::<SimulationEvents>()
        .items
        .contains(&expected)
}

#[test]
fn game_player_is_scout_while_legacy_fixture_and_npcs_stay_standard() {
    let game = game_world();
    let sector = game.resource::<TestSector>().clone();
    let player = game.get::<ShipState>(sector.player).unwrap();
    assert!(std::ptr::eq(player.class, &SCOUT_SHIP_CLASS));
    assert_eq!(player.class.id, ShipClassId::Scout);
    let inventory = game.get::<ModuleInventory>(sector.player).unwrap();
    assert_eq!(inventory.hardpoints.len(), SCOUT_HARDPOINTS.len());
    assert_eq!(inventory.modules.len(), SCOUT_LOADOUT.len());
    assert_eq!(inventory.hardpoints[0].definition_index, 0);
    assert_eq!(SCOUT_HARDPOINTS[0].id, "scout_fixed_forward");
    assert_eq!(SCOUT_HARDPOINTS[1].id, "scout_external_turret");
    for &npc in &sector.npcs {
        let expected_class = if game.get::<NpcMiner>(npc).is_some() {
            &MINER_SHIP_CLASS
        } else {
            &STANDARD_SHIP_CLASS
        };
        assert!(std::ptr::eq(
            game.get::<ShipState>(npc).unwrap().class,
            expected_class
        ));
    }

    let mut legacy = World::new();
    spawn_test_sector(&mut legacy);
    let legacy_sector = legacy.resource::<TestSector>().clone();
    assert!(std::ptr::eq(
        legacy.get::<ShipState>(legacy_sector.player).unwrap().class,
        &STANDARD_SHIP_CLASS
    ));
}

#[test]
fn ejection_runs_on_fixed_step_and_disables_hull_weapons_and_commands() {
    let mut world = game_world();
    let sector = world.resource::<TestSector>().clone();
    let npc = sector.npcs[0];
    let other_npc = sector.npcs[1];
    let initial = position(&world, npc);
    {
        let mut inventory = world.get_mut::<ModuleInventory>(npc).unwrap();
        inventory.hardpoints[0].enabled = true;
        inventory.hardpoints[0].triggered = true;
        inventory.hardpoints[0].target = Some(sector.player);
        let module_id = inventory.hardpoints[0].module_instance_id.unwrap();
        inventory.module_mut(module_id).unwrap().active = true;
    }

    queue_escape_pod_ejection(&mut world, npc);
    queue_command(
        &mut world,
        SimulationCommand::SetWeaponTrigger {
            ship: npc,
            hardpoint_index: 0,
            triggered: true,
        },
    );
    step(&mut world);

    assert!(world.get::<EscapePodEjected>(npc).is_some());
    assert!(has_event(
        &world,
        SimulationEvent::EscapePodEjected { ship: npc }
    ));
    assert!(
        world
            .resource::<CommandResults>()
            .items
            .iter()
            .any(|result| {
                result.result == Err(CommandError::EscapePod(EscapePodError::CommandsDisabled))
            })
    );
    assert_eq!(world.get::<Activity>(npc), Some(&Activity::Inactive));
    assert_eq!(world.get::<ShipState>(npc).unwrap().hull, 0.0);
    let inventory = world.get::<ModuleInventory>(npc).unwrap();
    assert!(inventory.modules.iter().all(|module| !module.active));
    assert!(
        inventory
            .hardpoints
            .iter()
            .all(|hardpoint| !hardpoint.enabled
                && !hardpoint.triggered
                && hardpoint.target.is_none()
                && hardpoint.charge == 0.0)
    );
    assert_eq!(
        velocity(&world, npc),
        Vec3::Y * ESCAPE_POD_SPEED,
        "the old waypoint velocity must be replaced"
    );
    assert_eq!(
        position(&world, npc),
        initial + Vec3::Y * (ESCAPE_POD_SPEED * FIXED_DELTA_SECONDS)
    );
    assert!(world.get::<EscapePodEjected>(other_npc).is_none());
    assert!(world.get::<ShipState>(other_npc).unwrap().hull > 0.0);

    let before = position(&world, npc);
    step(&mut world);
    assert_eq!(
        position(&world, npc),
        before + Vec3::Y * (ESCAPE_POD_SPEED * FIXED_DELTA_SECONDS)
    );
    assert_eq!(world.resource::<SectorRegistry>().npcs, sector.npcs);
}

#[test]
fn dual_registered_pod_skips_flight_and_docking_and_integrates_exactly_once() {
    let mut world = game_world();
    let sector = world.resource::<TestSector>().clone();
    let npc = sector.npcs[0];
    let other_npc = sector.npcs[1];
    let player = sector.player;
    let station = sector.stations[0];
    register_ship_entity(&mut world, npc);
    assert!(world.resource::<SectorRegistry>().ships.contains(&npc));
    assert!(world.resource::<SectorRegistry>().npcs.contains(&npc));

    let station_position = position(&world, station);
    world.get_mut::<Position>(npc).unwrap().0 = station_position;
    world.get_mut::<Velocity>(npc).unwrap().0 = Vec3::ZERO;
    queue_escape_pod_ejection(&mut world, npc);
    step(&mut world);

    let expected = station_position + Vec3::Y * (ESCAPE_POD_SPEED * FIXED_DELTA_SECONDS);
    assert_eq!(position(&world, npc), expected);
    assert_eq!(velocity(&world, npc), Vec3::Y * ESCAPE_POD_SPEED);
    assert!(world.get::<DockedTo>(npc).is_none());

    // Stale per-ship input must not re-enter either player flight or docking.
    // The player and the other NPC still move under their own control/AI.
    let player_before = position(&world, player);
    let other_before = position(&world, other_npc);
    world.resource_mut::<ControlInput>().throttle = 1.0;
    world.entity_mut(npc).insert(ShipControlInput(ControlInput {
        throttle: 1.0,
        dock_requested: true,
        ..ControlInput::default()
    }));
    let pod_before = position(&world, npc);
    step(&mut world);

    assert_eq!(
        position(&world, npc),
        pod_before + Vec3::Y * (ESCAPE_POD_SPEED * FIXED_DELTA_SECONDS)
    );
    assert_eq!(velocity(&world, npc), Vec3::Y * ESCAPE_POD_SPEED);
    assert!(world.get::<DockedTo>(npc).is_none());
    assert_ne!(position(&world, player), player_before);
    assert_ne!(position(&world, other_npc), other_before);
    assert!(world.get::<EscapePodEjected>(other_npc).is_none());
}

#[test]
fn invalid_and_repeat_requests_are_atomic_and_reported() {
    let mut world = game_world();
    let sector = world.resource::<TestSector>().clone();
    let npc = sector.npcs[0];
    let player_hull = world.get::<ShipState>(sector.player).unwrap().hull;

    for target in [sector.player, sector.stations[0], npc, npc] {
        queue_escape_pod_ejection(&mut world, target);
    }
    step(&mut world);

    assert!(has_event(
        &world,
        SimulationEvent::EscapePodEjected { ship: npc }
    ));
    assert!(has_event(
        &world,
        SimulationEvent::EscapePodEjectionFailed {
            ship: sector.player,
            error: EscapePodError::NotNpc,
        }
    ));
    assert!(has_event(
        &world,
        SimulationEvent::EscapePodEjectionFailed {
            ship: sector.stations[0],
            error: EscapePodError::NotNpc,
        }
    ));
    assert!(has_event(
        &world,
        SimulationEvent::EscapePodEjectionFailed {
            ship: npc,
            error: EscapePodError::AlreadyEjected,
        }
    ));
    assert!(world.get::<EscapePodEjected>(sector.player).is_none());
    assert!(world.get::<EscapePodEjected>(sector.stations[0]).is_none());
    assert_eq!(
        world.get::<ShipState>(sector.player).unwrap().hull,
        player_hull
    );
    assert_eq!(
        world
            .resource::<SimulationEvents>()
            .items
            .iter()
            .filter(|event| matches!(event, SimulationEvent::EscapePodEjected { .. }))
            .count(),
        1
    );
}

#[test]
fn every_command_path_rejects_the_ejected_npc_but_not_other_ships() {
    let mut world = game_world();
    let sector = world.resource::<TestSector>().clone();
    let npc = sector.npcs[0];
    let other_npc = sector.npcs[1];
    let player = sector.player;
    let station = sector.stations[0];
    queue_escape_pod_ejection(&mut world, npc);
    step(&mut world);
    world.resource_mut::<CommandResults>().clear();

    let cargo = CargoTransferCommand {
        ship: npc,
        station,
        class: &ORE_CARGO,
        quantity: 1.0,
        direction: CargoTransferDirection::Load,
    };
    let commands = [
        SimulationCommand::CargoTransfer(cargo),
        SimulationCommand::CargoTransferBeforeStation(cargo),
        SimulationCommand::MountModule {
            ship: npc,
            definition: &FIXED_WEAPON_MODULE,
            slot: ModuleSlot::Hardpoint(0),
        },
        SimulationCommand::UnmountModule {
            ship: npc,
            instance_id: 0,
        },
        SimulationCommand::SetModuleActive {
            ship: npc,
            instance_id: 0,
            active: true,
        },
        SimulationCommand::AssignTarget {
            owner: npc,
            hardpoint_index: 0,
            target: Some(player),
        },
        SimulationCommand::AssignTarget {
            owner: player,
            hardpoint_index: 0,
            target: Some(npc),
        },
        SimulationCommand::SetWeaponEnabled {
            ship: npc,
            hardpoint_index: 0,
            enabled: true,
        },
        SimulationCommand::SetWeaponTrigger {
            ship: npc,
            hardpoint_index: 0,
            triggered: true,
        },
        SimulationCommand::SetStationDefenseTarget {
            station,
            target: Some(npc),
        },
        SimulationCommand::RequestRepair(RepairRequestCommand::new(station, npc)),
    ];
    for command in commands {
        assert_eq!(
            execute_command(&mut world, command),
            Err(CommandError::EscapePod(EscapePodError::CommandsDisabled)),
            "command was not locked down: {command:?}"
        );
    }

    // The same guard also covers the deferred post-station queue path.
    queue_cargo_transfer(&mut world, cargo);
    step(&mut world);
    assert!(
        world
            .resource::<CommandResults>()
            .items
            .iter()
            .any(|result| {
                result.result == Err(CommandError::EscapePod(EscapePodError::CommandsDisabled))
            })
    );

    assert_eq!(
        execute_command(
            &mut world,
            SimulationCommand::SetWeaponEnabled {
                ship: player,
                hardpoint_index: 0,
                enabled: true,
            },
        ),
        Ok(CommandSuccess::WeaponEnableChanged)
    );
    assert_eq!(
        execute_command(
            &mut world,
            SimulationCommand::SetWeaponEnabled {
                ship: other_npc,
                hardpoint_index: 0,
                enabled: true,
            },
        ),
        Ok(CommandSuccess::WeaponEnableChanged)
    );
}

#[test]
fn ejection_clears_all_target_references_and_prevents_fire() {
    let mut world = game_world();
    let sector = world.resource::<TestSector>().clone();
    let npc = sector.npcs[0];
    let other_npc = sector.npcs[1];
    let player = sector.player;
    let station = sector.stations[0];
    {
        let mut inventory = world.get_mut::<ModuleInventory>(player).unwrap();
        let hardpoint = &mut inventory.hardpoints[0];
        hardpoint.target = Some(npc);
        hardpoint.enabled = true;
        hardpoint.triggered = true;
        hardpoint.charge = FIXED_PULSE_WEAPON.required_charge_energy();
        hardpoint.cooldown_remaining = 0.0;
        let module_id = hardpoint.module_instance_id.unwrap();
        inventory.module_mut(module_id).unwrap().active = true;
    }
    world
        .get_mut::<ModuleInventory>(other_npc)
        .unwrap()
        .hardpoints[0]
        .target = Some(npc);
    world.get_mut::<StationDefense>(station).unwrap().target = Some(npc);

    queue_escape_pod_ejection(&mut world, npc);
    step(&mut world);

    // Cleanup is immediate and covers every owner, not only the app player.
    assert_eq!(
        world.get::<ModuleInventory>(player).unwrap().hardpoints[0].target,
        None
    );
    assert_eq!(
        world.get::<ModuleInventory>(other_npc).unwrap().hardpoints[0].target,
        None
    );
    assert_eq!(world.get::<StationDefense>(station).unwrap().target, None);

    world.resource_mut::<CombatEvents>().clear();
    let ammo = world.get::<ModuleInventory>(player).unwrap().hardpoints[0].ammo;
    step(&mut world);

    assert_eq!(
        world.get::<ModuleInventory>(player).unwrap().hardpoints[0].ammo,
        ammo
    );
    assert_eq!(world.get::<ShipState>(npc).unwrap().hull, 0.0);
    assert!(
        !world
            .resource::<CombatEvents>()
            .items
            .iter()
            .any(|event| matches!(event, CombatEvent::WeaponFired { shot } if shot.target == npc))
    );
}

#[test]
fn ejection_clears_stowed_targets_before_remount() {
    let mut world = game_world();
    let sector = world.resource::<TestSector>().clone();
    let player = sector.player;
    let npc = sector.npcs[0];
    let station = sector.stations[0];
    world.entity_mut(player).insert(DockedTo { station });
    let (instance_id, definition) = {
        let inventory = world.get::<ModuleInventory>(player).unwrap();
        let instance_id = inventory.hardpoints[0].module_instance_id.unwrap();
        let definition = inventory.module(instance_id).unwrap().definition;
        (instance_id, definition)
    };
    world.get_mut::<ModuleInventory>(player).unwrap().hardpoints[0].target = Some(npc);

    assert!(
        execute_command(
            &mut world,
            SimulationCommand::UnmountModule {
                ship: player,
                instance_id,
            },
        )
        .is_ok()
    );
    {
        let inventory = world.get::<ModuleInventory>(player).unwrap();
        assert_eq!(inventory.stowed_modules.len(), 1);
        assert_eq!(
            inventory.stowed_modules[0]
                .hardpoint
                .as_ref()
                .unwrap()
                .target,
            Some(npc),
            "the fixture must really contain a stowed stale target"
        );
    }

    queue_escape_pod_ejection(&mut world, npc);
    step(&mut world);
    assert_eq!(
        world.get::<ModuleInventory>(player).unwrap().stowed_modules[0]
            .hardpoint
            .as_ref()
            .unwrap()
            .target,
        None,
        "ejection must clean the independent stowed snapshot"
    );

    assert!(
        execute_command(
            &mut world,
            SimulationCommand::MountModule {
                ship: player,
                definition,
                slot: ModuleSlot::Hardpoint(0),
            },
        )
        .is_ok()
    );
    let inventory = world.get::<ModuleInventory>(player).unwrap();
    assert!(inventory.stowed_modules.is_empty());
    assert_eq!(inventory.hardpoints[0].target, None);
}

fn capsule_state_after(ticks: usize) -> (Vec3, Vec3, Heading) {
    let mut world = game_world();
    let sector = world.resource::<TestSector>().clone();
    let npc = sector.npcs[0];
    queue_escape_pod_ejection(&mut world, npc);
    for _ in 0..ticks {
        step(&mut world);
    }
    (
        position(&world, npc),
        velocity(&world, npc),
        *world.get::<Heading>(npc).unwrap(),
    )
}

#[test]
fn identical_ejection_sequences_are_deterministic() {
    assert_eq!(capsule_state_after(120), capsule_state_after(120));
}

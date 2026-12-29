//! Manöverdüsen jedes Schiffs in alle sechs Richtungen (design.md §4.10).  Im
//! Sektor zünden sie nach dem Flugzustand der Simulation, im Modellviewer
//! auf Knopfdruck alle gleichzeitig.

use bevy::prelude::*;
use navpoint_simulation::{
    ControlInput, EscapePodEjected, MainDriveOff, PlayerShip, ThrusterState,
};

use crate::fleet_assets::FleetShipLodState;
use crate::miner_asset::MinerRuntimeAttached;
use crate::model_catalog::{CatalogModelRoot, GeometryParameters, catalog_entries};
use crate::scout_asset::ScoutRuntimeAttached;
use crate::ship_layouts::{ViewerShip, shown_asset_id};
use crate::thrusters::{PuffAssets, spawn_puff};

const BURST_SECONDS: f32 = 3.0;
const PUFF_INTERVAL: f32 = 0.05;

/// One exhaust opening in ship-local coordinates (-Z is the bow).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Nozzle {
    pub(crate) position: Vec3,
    pub(crate) exhaust: Vec3,
    pub(crate) size: f32,
    main: bool,
    /// Front or rear block; `None` for main engines.
    bow: Option<bool>,
}

/// Four flank blocks `(half width, height, z)` plus main engines.  Mirrors the
/// `rcs` calls in `scripts/blender/v3/build_ships.py`.
struct Layout {
    front: Vec3,
    rear: Vec3,
    size: f32,
    mains: &'static [Vec3],
}

fn layout(asset_id: &str) -> Option<Layout> {
    let built = |front, rear, size, mains| {
        Some(Layout {
            front,
            rear,
            size,
            mains,
        })
    };
    match asset_id {
        "ship.m2.scout" => built(
            Vec3::new(10.8, 0.0, 4.0),
            Vec3::new(10.8, 0.0, 11.0),
            0.5,
            const { &[Vec3::new(-1.15, 0.0, 12.6), Vec3::new(1.15, 0.0, 12.6)] },
        ),
        "ship.concept.11.schuerfer" => built(
            Vec3::new(15.7, 1.0, -28.0),
            Vec3::new(14.6, -0.5, 30.0),
            1.1,
            const { &[Vec3::new(-9.4, -0.8, 58.5), Vec3::new(9.4, -0.8, 58.5)] },
        ),
        "ship.m2.hauler" => built(
            Vec3::new(15.2, -2.0, -58.0),
            Vec3::new(14.2, -2.0, 70.0),
            1.6,
            const {
                &[
                    Vec3::new(-6.0, 0.0, 86.8),
                    Vec3::new(6.0, 0.0, 86.8),
                    Vec3::new(-25.0, 10.0, 84.5),
                    Vec3::new(25.0, 10.0, 84.5),
                ]
            },
        ),
        "ship.concept.01.werft" => built(
            Vec3::new(26.9, -4.0, -51.0),
            Vec3::new(27.4, -4.0, 40.0),
            1.4,
            const {
                &[
                    Vec3::new(-5.0, 0.0, 78.8),
                    Vec3::new(5.0, 0.0, 78.8),
                    Vec3::new(-25.0, -4.0, 82.5),
                    Vec3::new(25.0, -4.0, 82.5),
                ]
            },
        ),
        // Ships built from their own module carry their blocks in the layout;
        // the rest get blocks derived from the catalog dimensions.
        _ => {
            if let Some((ship, rcs)) =
                crate::ship_layouts::layout(asset_id).and_then(|ship| Some((ship, ship.rcs?)))
            {
                return built(rcs.front, rcs.rear, rcs.size, ship.mains);
            }
            let GeometryParameters::Ship(ship) = catalog_entries()
                .iter()
                .find(|entry| entry.id == asset_id)?
                .geometry
            else {
                return None;
            };
            let x = ship.body_width * 0.5;
            built(
                Vec3::new(x, 0.0, -ship.length * 0.3),
                Vec3::new(x, 0.0, ship.length * 0.3),
                ship.length / 120.0 + 0.3,
                &[],
            )
        }
    }
}

/// Every nozzle of a ship: each of the six directions is covered.
pub(crate) fn nozzles(asset_id: &str) -> Vec<Nozzle> {
    let Some(layout) = layout(asset_id) else {
        return Vec::new();
    };
    let size = layout.size;
    let mut out = Vec::new();
    for (block, along) in [(layout.front, Vec3::NEG_Z), (layout.rear, Vec3::Z)] {
        for side in [-1.0_f32, 1.0] {
            let centre = Vec3::new(block.x * side, block.y, block.z);
            for exhaust in [Vec3::X * side, Vec3::Y, Vec3::NEG_Y, along] {
                out.push(Nozzle {
                    position: centre + exhaust * size,
                    exhaust,
                    size,
                    main: false,
                    bow: Some(along == Vec3::NEG_Z),
                });
            }
        }
    }
    out.extend(layout.mains.iter().map(|&position| Nozzle {
        position,
        exhaust: Vec3::Z,
        size: size * 1.4,
        main: true,
        bow: None,
    }));
    out
}

/// Which nozzles fire for a flight state: `thrust` is the wanted acceleration
/// (x right, y up, z forwards), `throttle` the main engine command.
fn fires(nozzle: &Nozzle, thrust: Vec3, throttle: f32) -> bool {
    if nozzle.main {
        return throttle > 0.0;
    }
    // The gas leaves opposite to the wanted acceleration.
    let push = Vec3::new(thrust.x, thrust.y, -thrust.z - throttle.min(0.0));
    nozzle.exhaust.dot(push) < -0.3
}

/// How long the counter pulse lasts that stops a turn.
const COUNTER_SECONDS: f32 = 0.3;

/// Whether a flank nozzle fires for a `(turn, pitch, roll)` command: turning
/// and pitching push bow and stern in opposite directions (turn > 0 moves the
/// nose to port), rolling pushes the two flanks up and down (roll > 0 lifts the
/// starboard side).
fn fires_to_turn(nozzle: &Nozzle, rotation: Vec3) -> bool {
    let Some(bow) = nozzle.bow else {
        return false;
    };
    let end = if bow { 1.0 } else { -1.0 };
    let lift = rotation.y * end + rotation.z * nozzle.position.x.signum();
    let push = Vec3::new(-rotation.x * end, lift, 0.0);
    nozzle.exhaust.dot(push) < -0.3
}

/// Command to show: the live one, or briefly the opposite one after release.
#[derive(Default)]
struct TurnPulse {
    last: Vec3,
    counter: f32,
}

impl TurnPulse {
    fn advance(&mut self, command: Vec3, delta: f32) -> Vec3 {
        if command != Vec3::ZERO {
            self.last = command;
            self.counter = COUNTER_SECONDS;
            command
        } else if self.counter > 0.0 {
            self.counter -= delta;
            -self.last
        } else {
            Vec3::ZERO
        }
    }
}

#[derive(Component)]
pub(crate) struct ShipNozzles {
    turn: TurnPulse,
    nozzles: Vec<Nozzle>,
    since_puff: f32,
    count: u32,
}

/// Viewer test: all nozzles fire for a few seconds.
#[derive(Component)]
pub(crate) struct RcsBurst {
    remaining: f32,
}

pub(crate) fn fire_all(world: &mut World, ship: Entity) {
    if let Ok(mut ship) = world.get_entity_mut(ship) {
        ship.insert(RcsBurst {
            remaining: BURST_SECONDS,
        });
    }
}

type Unequipped<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        Option<&'static FleetShipLodState>,
        Option<&'static CatalogModelRoot>,
        Option<&'static ViewerShip>,
        Has<ScoutRuntimeAttached>,
        Has<MinerRuntimeAttached>,
    ),
    Without<ShipNozzles>,
>;

pub(crate) fn attach_nozzles(mut commands: Commands, ships: Unequipped) {
    for (ship, fleet, catalog, viewer, scout, miner) in &ships {
        let Some(asset_id) = shown_asset_id(catalog, viewer, fleet)
            .or(scout.then_some("ship.m2.scout"))
            .or(miner.then_some("ship.concept.11.schuerfer"))
        else {
            continue;
        };
        let nozzles = nozzles(asset_id);
        if !nozzles.is_empty() {
            commands.entity(ship).insert(ShipNozzles {
                nozzles,
                turn: TurnPulse::default(),
                since_puff: 0.0,
                count: 0,
            });
        }
    }
}

type Equipped<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut ShipNozzles,
        Option<&'static mut RcsBurst>,
        Option<&'static ThrusterState>,
        Has<PlayerShip>,
        Has<MainDriveOff>,
    ),
    Without<EscapePodEjected>,
>;

pub(crate) fn emit_rcs_puffs(
    mut commands: Commands,
    time: Res<Time>,
    assets: Option<Res<PuffAssets>>,
    control: Option<Res<ControlInput>>,
    mut ships: Equipped,
) {
    let Some(assets) = assets else {
        return;
    };
    for (ship, mut equipped, burst, state, player, drive_off) in &mut ships {
        let thrust = state.map_or(Vec3::ZERO, |state| state.thrust);
        let throttle = match &control {
            Some(control) if player && !drive_off => control.throttle,
            _ => 0.0,
        };
        let all = if let Some(mut burst) = burst {
            burst.remaining -= time.delta_secs();
            if burst.remaining <= 0.0 {
                commands.entity(ship).remove::<RcsBurst>();
            }
            true
        } else {
            false
        };
        let command = state.map_or(Vec3::ZERO, |state| {
            Vec3::new(state.turn, state.pitch, state.roll)
        });
        let rotation = equipped.turn.advance(command, time.delta_secs());
        equipped.since_puff += time.delta_secs();
        if equipped.since_puff < PUFF_INTERVAL {
            continue;
        }
        equipped.since_puff = 0.0;
        equipped.count += 1;
        let count = equipped.count;
        for nozzle in &equipped.nozzles {
            if all || fires(nozzle, thrust, throttle) || fires_to_turn(nozzle, rotation) {
                spawn_puff(
                    &mut commands,
                    &assets,
                    ship,
                    nozzle.position,
                    nozzle.exhaust,
                    nozzle.size * 0.7,
                    count,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_catalog::ModelCategory;

    #[test]
    fn every_catalog_ship_can_thrust_in_all_six_directions() {
        for entry in catalog_entries()
            .iter()
            .filter(|entry| entry.category == ModelCategory::Ship)
        {
            let all = nozzles(entry.id);
            for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
                for direction in [axis, -axis] {
                    assert!(
                        all.iter().any(|nozzle| nozzle.exhaust == direction),
                        "{} lacks {direction}",
                        entry.id
                    );
                }
            }
        }
    }

    #[test]
    fn every_built_ship_has_its_own_blocks_in_all_six_directions() {
        for ship in crate::ship_layouts::SHIP_LAYOUTS {
            let all = nozzles(ship.asset_id);
            for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
                for direction in [axis, -axis] {
                    assert!(
                        all.iter().any(|nozzle| nozzle.exhaust == direction),
                        "{} lacks {direction}",
                        ship.asset_id
                    );
                }
            }
        }
    }

    #[test]
    fn turning_fires_bow_and_stern_in_opposite_directions_then_counters() {
        let all = nozzles("ship.m2.scout");
        let firing = |rotation: Vec3| {
            all.iter()
                .filter(|nozzle| fires_to_turn(nozzle, rotation))
                .map(|nozzle| (nozzle.bow.unwrap(), nozzle.exhaust))
                .collect::<Vec<_>>()
        };
        // Nose to port: bow blows to starboard, stern to port.
        assert!(
            firing(Vec3::X)
                .iter()
                .all(|&(bow, e)| e == if bow { Vec3::X } else { Vec3::NEG_X })
        );
        assert!(
            firing(Vec3::Y)
                .iter()
                .all(|&(bow, e)| e == if bow { Vec3::NEG_Y } else { Vec3::Y })
        );
        assert!(!firing(Vec3::X).is_empty() && !firing(Vec3::Y).is_empty());

        let mut pulse = TurnPulse::default();
        assert_eq!(pulse.advance(Vec3::X, 0.1), Vec3::X);
        assert_eq!(pulse.advance(Vec3::ZERO, 0.2), -Vec3::X);
        assert_eq!(pulse.advance(Vec3::ZERO, 0.2), -Vec3::X);
        assert_eq!(pulse.advance(Vec3::ZERO, 0.2), Vec3::ZERO);
    }

    #[test]
    fn exhaust_points_against_the_wanted_acceleration() {
        let all = nozzles("ship.m2.scout");
        let firing = |thrust: Vec3, throttle: f32| {
            all.iter()
                .filter(|nozzle| fires(nozzle, thrust, throttle))
                .map(|nozzle| nozzle.exhaust)
                .collect::<Vec<_>>()
        };
        assert!(firing(Vec3::ZERO, 0.0).is_empty());
        assert!(firing(Vec3::Y, 0.0).iter().all(|e| *e == Vec3::NEG_Y));
        assert!(firing(Vec3::X, 0.0).iter().all(|e| *e == Vec3::NEG_X));
        // Forward thrust and main engines blow aft, braking blows forwards.
        assert!(firing(Vec3::Z, 0.0).iter().all(|e| *e == Vec3::Z));
        assert!(firing(Vec3::ZERO, 1.0).iter().all(|e| *e == Vec3::Z));
        assert!(firing(Vec3::ZERO, -1.0).iter().all(|e| *e == Vec3::NEG_Z));
        for case in [
            firing(Vec3::Y, 0.0),
            firing(Vec3::X, 0.0),
            firing(Vec3::Z, 0.0),
            firing(Vec3::ZERO, -1.0),
        ] {
            assert!(!case.is_empty());
        }
    }
}

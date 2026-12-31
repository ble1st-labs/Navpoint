//! The finished ships which the shipyard and the Amboss hold
//! (`docs/station-design.md` §11.7).  They are no simulation entities: their
//! hull model is placed where the building site says.  The beams on them are
//! the simulation's [`navpoint_simulation::TractorHolds`], drawn with all
//! other beams.

use bevy::prelude::*;
use navpoint_simulation::{Construction, ShipClassId, TestSector};

use crate::AppScreen;
use crate::fleet_assets::{FleetShipModelRequest, ship_asset_id_for_class};

/// One finished, not yet collected ship.  It carries no containers.
#[derive(Component, Debug)]
pub(crate) struct YardShip(ShipClassId);

/// Show every finished ship of the loaded sector at its place.  A model is
/// kept for a ship of its class which is closest, so it survives the move from
/// its dock into a berth.
pub(crate) fn sync_yard_ships(
    mut commands: Commands,
    screen: Option<Res<AppScreen>>,
    sector: Option<Res<TestSector>>,
    construction: Option<Res<Construction>>,
    mut models: Query<(Entity, &YardShip, &mut Transform, &mut Visibility)>,
) {
    let shown = if screen.is_none_or(|screen| *screen == AppScreen::Sector) {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    let mut wanted = sector
        .zip(construction)
        .map_or_else(Vec::new, |(sector, construction)| {
            construction
                .sites
                .iter()
                .filter(|site| site.sector == sector.id)
                .filter_map(|site| {
                    let place = Transform::from_translation(site.model_origin())
                        .with_rotation(Quat::from_rotation_y(site.yaw));
                    Some((site.finished_ship()?, place))
                })
                .collect()
        });
    for (entity, ship, mut transform, mut visibility) in &mut models {
        let closest = wanted
            .iter()
            .enumerate()
            .filter(|(_, (class, _))| *class == ship.0)
            .min_by(|a, b| {
                let distance =
                    |place: &Transform| place.translation.distance_squared(transform.translation);
                distance(&a.1.1).total_cmp(&distance(&b.1.1))
            })
            .map(|(index, _)| index);
        let Some(index) = closest else {
            commands.entity(entity).despawn();
            continue;
        };
        let (_, place) = wanted.remove(index);
        transform.set_if_neq(place);
        visibility.set_if_neq(shown);
    }
    for (class, place) in wanted {
        commands.spawn((
            YardShip(class),
            place,
            shown,
            FleetShipModelRequest {
                asset_id: ship_asset_id_for_class(class),
                use_lods: true,
            },
        ));
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use navpoint_simulation::{
        BuildPhase, BuildProduct, BuildSite, DockKind, SHIP_STATS, ship_bounds,
    };

    use super::*;

    #[test]
    fn every_ship_has_a_model_with_the_bounds_of_the_simulation() {
        for class in SHIP_STATS.iter().filter_map(|stats| stats.class) {
            let asset_id = ship_asset_id_for_class(class);
            assert!(
                crate::fleet_assets::fleet_ship_asset(asset_id).is_some(),
                "{asset_id}"
            );
            let layout = crate::ship_layouts::layout(asset_id).unwrap();
            let bounds = ship_bounds(class);
            assert!(bounds.min.distance(layout.min) < 0.01, "{asset_id}");
            assert!(bounds.max.distance(layout.max) < 0.01, "{asset_id}");
        }
    }

    #[test]
    fn a_finished_ship_is_shown_where_it_is_held() {
        let mut world = World::new();
        world.insert_resource(TestSector {
            id: 0,
            player: Entity::PLACEHOLDER,
            stations: Vec::new(),
            npcs: Vec::new(),
            gates: Vec::new(),
        });
        let mut site = BuildSite {
            builder: DockKind::Shipyard,
            sector: 0,
            builder_position: Vec3::ZERO,
            slot: 0,
            product: BuildProduct::Ship(ShipClassId::Horst),
            delivered: [0; 4],
            phase: BuildPhase::Holding,
            position: Vec3::new(0.0, 15.0, 171.0),
            yaw: 0.0,
        };
        world.insert_resource(Construction { sites: vec![site] });
        world.run_system_once(sync_yard_ships).unwrap();
        world.flush();
        let mut models = world.query::<(Entity, &YardShip, &Transform)>();
        let (entity, _, place) = models.single(&world).unwrap();
        assert_eq!(place.translation, site.model_origin());

        // It moves with its site and keeps its model.
        site.position.z += 3.0;
        world.resource_mut::<Construction>().sites[0] = site;
        world.run_system_once(sync_yard_ships).unwrap();
        let (moved, _, place) = models.single(&world).unwrap();
        assert_eq!((moved, place.translation), (entity, site.model_origin()));

        // Collected, or still being built: nothing to show.
        site.phase = BuildPhase::Collecting;
        world.resource_mut::<Construction>().sites[0] = site;
        world.run_system_once(sync_yard_ships).unwrap();
        world.flush();
        assert!(models.single(&world).is_err());
    }
}

//! Bauanimation im Sektor (`docs/station-design.md` §11.8): jeder Auftrag im
//! Bau bekommt einen Rohbau mit Drohnen, die aus den Klappen des Erbauers
//! kommen.  Der Zustand folgt allein aus dem Fortschritt der Simulation, gilt
//! also auch nach Laden und Sektorwechsel.  Amboss-Schiffe entstehen in der
//! Bucht ohne Animation; das fertige Schiff zeigt `yard_view`.

use bevy::{asset::AssetServer, gltf::GltfAssetLabel, prelude::*};
use navpoint_simulation::{
    BUILD_TICKS_PER_SECOND, BuildPhase, BuildProduct, BuildSite, Construction, DockKind, Docks,
    PlayerShip, TestSector,
};

use crate::{
    AppScreen,
    build_crew::{Bounds, Crew, Hatch, Surroundings},
    build_plan::Plan,
    build_view::{Rig, collect, spawn_rig},
    docks::{BuilderCover, closed_leaves},
    drones::leaf_transform,
    fleet_assets::{FleetShipModelRequest, ship_asset_id_for_class},
    hangar,
};

/// The hidden finished model which a site is read from.
#[derive(Component)]
pub(crate) struct SiteSource;

/// Frames the source keeps its meshes unchanged before it is read, so that
/// everything which is fitted to it is there.
pub(crate) const SETTLED: u8 = 3;

enum Stage {
    Loading {
        source: Entity,
        meshes: usize,
        settled: u8,
    },
    Built(Box<Rig>),
}

struct SiteView {
    /// The order as it was when its view was made.
    site: BuildSite,
    stage: Stage,
}

impl SiteView {
    fn is(&self, site: &BuildSite) -> bool {
        self.site.key() == site.key()
            && self.site.product == site.product
            && self.site.position == site.position
    }

    fn despawn(&self, world: &mut World) {
        match &self.stage {
            Stage::Loading { source, .. } => {
                if world.get_entity(*source).is_ok() {
                    world.despawn(*source);
                }
            }
            Stage::Built(rig) => rig.despawn(world),
        }
    }
}

/// The sites of the loaded sector which are being built.
#[derive(Resource, Default)]
pub(crate) struct SiteViews(Vec<SiteView>);

/// Whether a site is shown as an unfinished product.
fn animated(site: &BuildSite) -> bool {
    matches!(site.phase, BuildPhase::Building { .. })
        && !(site.builder.is_ship() && matches!(site.product, BuildProduct::Ship(_)))
}

/// The box around `boxes` of a station at `position` turned by `yaw`, in the
/// frame at `origin` turned by `frame`.
fn seen(
    boxes: impl Iterator<Item = Bounds>,
    position: Vec3,
    yaw: f32,
    origin: Vec3,
    frame: f32,
) -> Option<Bounds> {
    let turn = Quat::from_rotation_y(yaw);
    let back = Quat::from_rotation_y(-frame);
    let points = boxes.flat_map(move |(low, high)| {
        (0..8).map(move |corner| {
            let p = Vec3::new(
                if corner & 1 == 0 { low.x } else { high.x },
                if corner & 2 == 0 { low.y } else { high.y },
                if corner & 4 == 0 { low.z } else { high.z },
            );
            back * (position + turn * p - origin)
        })
    });
    points.fold(None, |found, p| {
        Some(found.map_or((p, p), |(low, high): Bounds| (low.min(p), high.max(p))))
    })
}

/// The builder of `site` as seen from its product; `others` are the further
/// stations of the sector.
pub(crate) fn surroundings(site: &BuildSite, others: &[(DockKind, Vec3, f32)]) -> Surroundings {
    let origin = site.model_origin();
    // The builder stands as the product does: its frame only has to be moved.
    let offset = Quat::from_rotation_y(-site.yaw) * (site.builder_position - origin);
    let spec = site.builder.spec();
    let Some(dock) = site.dock() else {
        return Surroundings::default();
    };
    let hatches = dock
        .hatches
        .iter()
        .map(|hatch| Hatch {
            at: offset + hatch.at,
            out: hatch.out,
            heavy: hatch.heavy,
        })
        .collect();
    // Only a ship in the shipyard is built inside a dock.
    let in_dock = !site.builder.is_ship() && matches!(site.product, BuildProduct::Ship(_));
    let clear = in_dock.then(|| (offset + dock.clear.min, offset + dock.clear.max));
    let mut obstacles: Vec<Bounds> = spec
        .hull
        .iter()
        .map(|b| (offset + b.min, offset + b.max))
        // Inside a dock nothing further out is ever in the way.
        .filter(|b| {
            clear.is_none_or(|(low, high): Bounds| {
                b.0.cmplt(high + 12.0).all() && b.1.cmpgt(low - 12.0).all()
            })
        })
        .collect();
    obstacles.extend(
        spec.docks
            .iter()
            .filter(|other| other.name != dock.name)
            .map(|other| (offset + other.clear.min, offset + other.clear.max)),
    );
    if clear.is_none() {
        obstacles.extend(others.iter().filter_map(|&(kind, position, yaw)| {
            let hull = kind.spec().hull.iter().map(|b| (b.min, b.max));
            seen(hull, position, yaw, origin, site.yaw)
        }));
    }
    Surroundings {
        hatches,
        obstacles,
        clear,
    }
}

/// The finished model of `product`, hidden, at the origin.
pub(crate) fn spawn_source(world: &mut World, product: BuildProduct) -> Entity {
    let source = world
        .spawn((SiteSource, Transform::default(), Visibility::Hidden))
        .id();
    match product {
        BuildProduct::Ship(class) => {
            world.entity_mut(source).insert(FleetShipModelRequest {
                asset_id: ship_asset_id_for_class(class),
                use_lods: false,
            });
        }
        BuildProduct::Station(kind) => {
            let Some(server) = world.get_resource::<AssetServer>().cloned() else {
                return source;
            };
            let mut part = |path: String, place: Transform| {
                let scene = server.load(GltfAssetLabel::Scene(0).from_asset(path));
                world.spawn((
                    ChildOf(source),
                    WorldAssetRoot(scene),
                    place,
                    Visibility::Inherited,
                ));
            };
            if let Some(key) = kind.asset_key() {
                part(
                    format!("stations/station.{key}.lod0.glb"),
                    Transform::default(),
                );
            }
            for leaf in closed_leaves(kind) {
                part(hangar::DOOR.to_string(), leaf);
            }
        }
    }
    source
}

/// The number of meshes below `entity`, or `None` while something is still
/// being loaded.
pub(crate) fn loaded(world: &World, entity: Entity) -> Option<usize> {
    if world.get::<FleetShipModelRequest>(entity).is_some() {
        return None;
    }
    let children = world.get::<Children>(entity);
    if let Some(scene) = world.get::<WorldAssetRoot>(entity) {
        let ready = world
            .get_resource::<AssetServer>()
            .is_none_or(|server| server.is_loaded_with_dependencies(scene.0.id()));
        if !ready || children.is_none() {
            return None;
        }
    }
    let mut meshes = usize::from(world.get::<Mesh3d>(entity).is_some());
    for child in children.into_iter().flatten() {
        meshes += loaded(world, *child)?;
    }
    Some(meshes)
}

/// Read the source of `site` and set up its rig with the simulation's build time.
fn build(
    world: &mut World,
    source: Entity,
    site: &BuildSite,
    others: &[(DockKind, Vec3, f32)],
) -> Option<Rig> {
    let seconds = site.total_ticks() as f32 / BUILD_TICKS_PER_SECOND as f32;
    build_with_seconds(world, source, site, others, seconds)
}

/// Read a source and set up its rig with an explicit time line. The model
/// viewer uses the same construction geometry with its shorter demo duration.
pub(crate) fn build_with_seconds(
    world: &mut World,
    source: Entity,
    site: &BuildSite,
    others: &[(DockKind, Vec3, f32)],
    seconds: f32,
) -> Option<Rig> {
    let collected = collect(world, source);
    let ship = matches!(site.product, BuildProduct::Ship(_));
    let plan = Plan::new(&collected.sources, ship)?;
    let around = surroundings(site, others);
    let crew = Crew::new(&plan, &around, seconds);
    let place = Transform::from_translation(site.model_origin())
        .with_rotation(Quat::from_rotation_y(site.yaw));
    Some(spawn_rig(world, &collected, plan, crew, place))
}

/// The building time which has passed.
fn elapsed(site: &BuildSite) -> f32 {
    match site.phase {
        BuildPhase::Building { ticks } => ticks as f32 / BUILD_TICKS_PER_SECOND as f32,
        _ => 0.0,
    }
}

pub(crate) fn sync_construction(world: &mut World) {
    let sector = world.get_resource::<TestSector>().map(|sector| sector.id);
    let wanted: Vec<BuildSite> = world
        .get_resource::<Construction>()
        .into_iter()
        .flat_map(|construction| &construction.sites)
        .filter(|site| Some(site.sector) == sector && animated(site))
        .copied()
        .collect();
    let mut views = std::mem::take(&mut world.get_resource_or_init::<SiteViews>().0);
    views.retain(|view| {
        let keep = wanted.iter().any(|site| view.is(site));
        if !keep {
            view.despawn(world);
        }
        keep
    });
    for site in &wanted {
        if !views.iter().any(|view| view.is(site)) {
            let source = spawn_source(world, site.product);
            views.push(SiteView {
                site: *site,
                stage: Stage::Loading {
                    source,
                    meshes: 0,
                    settled: 0,
                },
            });
        }
    }

    // The stations of the sector, to keep the drones out of them.
    let stations: Vec<(DockKind, Vec3, f32)> = world
        .query_filtered::<&Docks, With<PlayerShip>>()
        .iter(world)
        .next()
        .map(|docks| {
            docks
                .sites
                .iter()
                .filter(|dock| Some(dock.sector) == sector)
                .map(|dock| (dock.kind, dock.position, dock.yaw))
                .collect()
        })
        .unwrap_or_default();
    let in_sector = world
        .get_resource::<AppScreen>()
        .is_none_or(|screen| *screen == AppScreen::Sector);
    for view in &mut views {
        let Some(site) = wanted.iter().find(|site| view.is(site)).copied() else {
            continue;
        };
        if let Stage::Loading {
            source,
            meshes,
            settled,
        } = &mut view.stage
        {
            let found = loaded(world, *source).filter(|&n| n > 0);
            *settled = if found == Some(*meshes) {
                *settled + 1
            } else {
                0
            };
            *meshes = found.unwrap_or(0);
            if *settled < SETTLED {
                continue;
            }
            let source = *source;
            let others: Vec<_> = stations
                .iter()
                .copied()
                .filter(|&(_, position, _)| position != site.builder_position)
                .collect();
            let Some(rig) = build(world, source, &site, &others) else {
                continue;
            };
            world.despawn(source);
            view.stage = Stage::Built(Box::new(rig));
        }
        if let Stage::Built(rig) = &view.stage {
            rig.show(world, elapsed(&site));
            if let Some(mut visibility) = world.get_mut::<Visibility>(rig.holder) {
                visibility.set_if_neq(if in_sector {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
    }

    // The hatches of the builders open while their drones are about.
    let mut covers = world.query::<(&BuilderCover, &mut Transform)>();
    for (cover, mut transform) in covers.iter_mut(world) {
        let open = views
            .iter()
            .filter(|view| {
                view.site.builder == cover.kind
                    && view.site.sector == cover.sector
                    && view.site.builder_position == cover.position
                    && view.site.dock().is_some_and(|dock| {
                        dock.hatches
                            .iter()
                            .any(|hatch| hatch.at.distance(cover.hatch.at) < 0.5)
                    })
            })
            .filter_map(
                |view| match (&view.stage, wanted.iter().find(|s| view.is(s))) {
                    (Stage::Built(rig), Some(site)) => Some(rig.crew.open(elapsed(site))),
                    _ => None,
                },
            )
            .fold(0.0, f32::max);
        let eased = open * open * (3.0 - 2.0 * open);
        transform.set_if_neq(leaf_transform(&cover.hatch, cover.side, eased));
    }
    world.resource_mut::<SiteViews>().0 = views;
}

#[cfg(test)]
mod tests {
    use navpoint_simulation::ShipClassId;

    use super::*;
    use crate::build_view::{SiteDrone, SitePiece};
    use crate::drones::builder_hatch;

    const YARD: DockKind = DockKind::Shipyard;

    fn site(builder: DockKind, slot: u8, class: ShipClassId, ticks: u32) -> BuildSite {
        BuildSite {
            builder,
            sector: 0,
            builder_position: Vec3::ZERO,
            slot,
            product: BuildProduct::Ship(class),
            delivered: [0; 4],
            phase: BuildPhase::Building { ticks },
            position: builder.spec().docks[usize::from(slot)].centre,
            yaw: 0.0,
        }
    }

    fn sector(world: &mut World, id: u32) {
        world.insert_resource(TestSector {
            id,
            player: Entity::PLACEHOLDER,
            stations: Vec::new(),
            npcs: Vec::new(),
            gates: Vec::new(),
        });
    }

    /// Sync until the view of every source is built; a box stands in for the
    /// model, which is not loaded without an asset server.
    fn sync(world: &mut World) {
        for _ in 0..8 {
            sync_construction(world);
            let waiting: Vec<Entity> = world
                .query_filtered::<Entity, (With<SiteSource>, With<FleetShipModelRequest>)>()
                .iter(world)
                .collect();
            for source in waiting {
                let mesh = world
                    .resource_mut::<Assets<Mesh>>()
                    .add(Cuboid::new(10.0, 4.0, 30.0));
                let material = world
                    .resource_mut::<Assets<StandardMaterial>>()
                    .add(StandardMaterial::default());
                world
                    .entity_mut(source)
                    .remove::<FleetShipModelRequest>()
                    .with_child((Mesh3d(mesh), MeshMaterial3d(material), Transform::default()));
            }
        }
    }

    fn count<T: Component>(world: &mut World) -> usize {
        world.query::<&T>().iter(world).count()
    }

    /// What is seen: every piece and drone with its visibility and place.
    fn picture(world: &mut World) -> Vec<String> {
        let mut seen: Vec<String> = world
            .query_filtered::<(&Visibility, &Transform), Or<(With<SitePiece>, With<SiteDrone>)>>()
            .iter(world)
            .map(|(visibility, place)| format!("{visibility:?} {:?}", place.translation))
            .collect();
        seen.sort();
        seen
    }

    #[test]
    fn a_site_follows_the_simulation_through_sectors_and_phases() {
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        sector(&mut world, 0);
        let building = site(YARD, 1, ShipClassId::Scout, 900);
        // In the bay of the Amboss a ship is built unseen.
        let unseen = site(DockKind::Amboss, 0, ShipClassId::Scout, 900);
        world.insert_resource(Construction {
            sites: vec![building, unseen],
        });
        let hatch = builder_hatch(YARD, &YARD.spec().docks[1].hatches[0]);
        let cover = world
            .spawn((
                BuilderCover {
                    kind: YARD,
                    sector: 0,
                    position: Vec3::ZERO,
                    hatch,
                    side: 1.0,
                },
                Transform::default(),
            ))
            .id();
        let shut = leaf_transform(&hatch, 1.0, 0.0);

        sync(&mut world);
        assert_eq!(count::<SiteSource>(&mut world), 0);
        assert!(count::<SitePiece>(&mut world) > 0);
        assert_eq!(count::<SiteDrone>(&mut world), 5);
        assert_ne!(world.get::<Transform>(cover), Some(&shut), "hatch open");
        let halfway = picture(&mut world);

        // Another sector: nothing of it is left, and it comes back as it was.
        sector(&mut world, 1);
        sync(&mut world);
        assert_eq!(count::<SitePiece>(&mut world), 0);
        assert_eq!(count::<SiteDrone>(&mut world), 0);
        sector(&mut world, 0);
        sync(&mut world);
        assert_eq!(picture(&mut world), halfway);

        // Just before the end the drones are home and the hatches shut.
        let total = building.total_ticks();
        world.resource_mut::<Construction>().sites[0].phase =
            BuildPhase::Building { ticks: total - 1 };
        sync(&mut world);
        assert_eq!(world.get::<Transform>(cover), Some(&shut));
        let hidden = world
            .query_filtered::<&Visibility, With<SiteDrone>>()
            .iter(&world)
            .filter(|v| **v == Visibility::Hidden)
            .count();
        assert_eq!(hidden, 5);

        // Finished: `yard_view` takes over.
        world.resource_mut::<Construction>().sites[0].phase = BuildPhase::Holding;
        sync(&mut world);
        assert_eq!(count::<SitePiece>(&mut world), 0);
        assert_eq!(count::<SiteDrone>(&mut world), 0);
        assert_eq!(world.get::<Transform>(cover), Some(&shut));
    }
}

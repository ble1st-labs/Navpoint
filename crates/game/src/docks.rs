//! Darstellung der Docks im Sektor und HUD-Anzeige der Leitführung
//! (design.md §4.14, §4.15).

use bevy::{asset::AssetServer, ecs::system::SystemParam, prelude::*};
use navpoint_simulation::{
    AMBOSS_RIG, Berth, DockGate, DockKind, DockPhase, DockSite, Docks, FreightContainer,
    GUIDE_REQUEST_RANGE, POD_DOOR, POD_MOUTH, POD_MOUTH_SIZE, PlayerShip, Position, Quay, QuayShip,
    ShipClassId, ShipState, TestSector, airlocks,
};

use crate::{
    AppScreen, hangar,
    lod::{LARGE_PART_RADIUS, LodModel, attach_lods},
    settings_store::UserSettings,
    ship_layouts::DroneHatch,
};

const AMBOSS_HULL: &str = "construction_ships/ship.concept.01.werft";
const POLIER_HULL: &str = "fleet_v3/ship.concept.39.polier";
const CONTAINERS: [&str; 4] = [
    "m2_ships/cargo.container.m2.rust.lod0.glb",
    "m2_ships/cargo.container.m2.light.lod0.glb",
    "m2_ships/cargo.container.m2.light.lod0.glb",
    "m2_ships/cargo.container.m2.rust.lod0.glb",
];
#[derive(Component)]
pub(crate) struct DockModel {
    site: usize,
    /// A model left over from another list of docks, after loading, is
    /// replaced.
    kind: DockKind,
}

/// One sliding deck leaf.
#[derive(Component)]
pub(crate) struct DockDoor {
    site: usize,
    bay: usize,
    closed: Vec3,
    slide: Vec3,
    /// Away from the hull.
    out: Vec3,
    /// Narrower openings use squeezed leaves: factor on the sideways slide.
    stretch: f32,
}

/// A clamp or the airlock tube reaching from the rear edge of a quay to a
/// docked ship.  Its shape depends on the class of the ship.
#[derive(Component)]
pub(crate) struct DockReach {
    site: usize,
    berth: usize,
    /// Index into [`reaching_parts`].
    part: usize,
}

type Players<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Position,
        Option<&'static Docks>,
        Option<&'static ShipState>,
    ),
    With<PlayerShip>,
>;

type Hulls<'w, 's> = Query<'w, 's, &'static mut Visibility, (With<PlayerShip>, Without<DockModel>)>;

/// Whether the ship is in a bay with the doors shut: then it is not drawn.
fn stowed(docks: &Docks, class: ShipClassId) -> bool {
    docks.active().is_some_and(|site| {
        site.phase == DockPhase::Docked
            && site
                .assigned_berth(class)
                .and_then(|berth| berth.door)
                .is_some_and(|door| site.doors[door] <= 0.0)
    })
}

type Models<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static DockModel,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    (Without<DockDoor>, Without<DockReach>),
>;

/// Leaves of one bay door.
const BAY_LEAVES: usize = 3;
/// Half width of the post between the two bays of a gate (stations/common.py).
const GATE_POST: f32 = 1.5;
/// The leaves slide this far behind the face of a gate, one behind the other.
const LEAF_RECESS: f32 = 0.4;
const LEAF_STEP: f32 = 0.75;
/// Width of the leaf model (`part.v3.blast_door`).
const LEAF_WIDTH: f32 = 9.0;

/// One leaf of a gate: its bay door, where it rests closed and by how much it
/// slides.
struct GateLeaf {
    door: usize,
    closed: Vec3,
    slide: f32,
    width: f32,
}

/// The leaves of both bay doors of a gate.  They telescope outwards into the
/// shoulder of the gate block, so that one bay opens without covering the
/// other.
fn gate_leaves(gate: &DockGate) -> impl Iterator<Item = GateLeaf> + '_ {
    let edge = gate.size.x / 2.0;
    let width = (edge - GATE_POST) / BAY_LEAVES as f32;
    // Lane `+x` is the first of the two.
    [1.0_f32, -1.0]
        .into_iter()
        .enumerate()
        .flat_map(move |(lane, side)| {
            (0..BAY_LEAVES).map(move |leaf| {
                let inner = GATE_POST + width * leaf as f32;
                GateLeaf {
                    door: gate.door + lane,
                    closed: gate.centre
                        + Vec3::new(
                            side * (inner + width / 2.0),
                            0.0,
                            LEAF_RECESS + LEAF_STEP * leaf as f32,
                        ),
                    slide: side * (edge - inner),
                    width,
                }
            })
        })
}

/// One cover leaf of a hatch of a builder; `construction_view` opens it for
/// the build drones.
#[derive(Component)]
pub(crate) struct BuilderCover {
    pub(crate) kind: DockKind,
    pub(crate) sector: u32,
    pub(crate) position: Vec3,
    pub(crate) hatch: DroneHatch,
    pub(crate) side: f32,
}

/// Where the closed door leaves of a station of `kind` sit, for the model of
/// one which is still being built.
pub(crate) fn closed_leaves(kind: DockKind) -> Vec<Transform> {
    let turn = Quat::from_rotation_x(-core::f32::consts::FRAC_PI_2);
    let mut leaves = Vec::new();
    for gate in kind.spec().gates {
        leaves.extend(gate_leaves(gate).map(|leaf| {
            Transform::from_translation(leaf.closed)
                .with_rotation(turn)
                .with_scale(Vec3::new(
                    leaf.width / LEAF_WIDTH,
                    1.0,
                    gate.size.y / LEAF_DEPTH,
                ))
        }));
    }
    for (_, x, z) in deck_bays(kind) {
        leaves
            .extend(hangar::bay_doors(x, z).map(|(closed, _)| Transform::from_translation(closed)));
    }
    leaves
}

/// Width covered by four closed leaves.
const LEAF_SPAN: f32 = 36.0;
/// Depth of a deck leaf (`part.v3.blast_door`).
const LEAF_DEPTH: f32 = 70.4;

/// Paths of the three levels of a dock's model, relative to `assets/runtime`.
fn hull_models(kind: DockKind) -> [String; 3] {
    let stem = match kind.asset_key() {
        Some(key) => format!("stations/station.{key}"),
        None if kind == DockKind::Polier => POLIER_HULL.to_string(),
        None => AMBOSS_HULL.to_string(),
    };
    [0, 1, 2].map(|level| format!("{stem}.lod{level}.glb"))
}

/// Radius around the origin of a dock that holds its hull.
fn hull_radius(kind: DockKind) -> f32 {
    kind.spec()
        .hull
        .iter()
        .map(|b| b.min.abs().max(b.max.abs()).length())
        .fold(0.0, f32::max)
}

/// One clamp or the airlock: where it starts, its cross section and the
/// station Z where it meets the ship.
struct Reaching3d {
    base: Vec3,
    section: Vec2,
    tip: f32,
}

/// Clamps and airlock from the rear edge of a quay to the hull, sized by the
/// ship.
fn quay_parts(quay: &Quay, berth: &Berth) -> Option<[Reaching3d; 3]> {
    let ship = QuayShip::of(berth.class)?;
    let girth = match berth.class {
        ShipClassId::Hauler => 1.0,
        ShipClassId::Miner => 0.8,
        ShipClassId::Scout | ShipClassId::Standard => 0.5,
        // The broad hulls take the Holk's clamps.
        _ if ship.half_width > 25.0 => 1.0,
        _ => 0.8,
    };
    let part = |along: f32, drop: f32, section: Vec2| Reaching3d {
        base: Vec3::new(
            berth.rest.x + quay.side() * along,
            berth.rest.y - drop * girth,
            quay.z,
        ),
        section: section * girth,
        tip: berth.rest.z - ship.flank,
    };
    // The airlock meets the ship's forward hatch.
    let hatch = airlocks(berth.class)[0];
    Some([
        part(-0.75 * ship.stern, 0.0, Vec2::new(2.0, 3.0)),
        part(0.6 * ship.bow, 0.0, Vec2::new(2.0, 3.0)),
        Reaching3d {
            base: Vec3::new(
                berth.rest.x - quay.side() * hatch.z,
                berth.rest.y + hatch.y,
                quay.z,
            ),
            section: Vec2::splat(4.0 * girth),
            tip: berth.rest.z - hatch.x.abs(),
        },
    ])
}

/// Clamps and airlock of berth `index` as a ship of `class` uses it.  Only the
/// berths at the quays have them.
fn reaching_parts(kind: DockKind, index: usize, class: ShipClassId) -> Option<[Reaching3d; 3]> {
    let quay = &kind.spec().quays[kind.quay_number(index)?];
    quay_parts(quay, &quay.berth(class)?)
}

/// Transform of a reaching part stretched to `reach` (`0..=1`).
fn reach_transform(part: &Reaching3d, reach: f32) -> Transform {
    let length = 0.2 + (part.tip - part.base.z) * reach;
    Transform::from_translation(part.base + Vec3::Z * length / 2.0).with_scale(Vec3::new(
        part.section.x,
        part.section.y,
        length,
    ))
}

/// Door index and middle of every deck bay of a dock without gates.
fn deck_bays(kind: DockKind) -> Vec<(usize, f32, f32)> {
    if !kind.spec().gates.is_empty() {
        return Vec::new();
    }
    let berths = kind.berths();
    (0..kind.bays())
        .filter_map(|door| {
            let rests = berths.iter().filter(|berth| berth.door == Some(door));
            let count = rests.clone().count();
            let sum: Vec3 = rests.map(|berth| berth.rest).sum();
            let middle = sum / count as f32;
            (count > 0).then_some((door, middle.x, middle.z))
        })
        .collect()
}

fn spawn_site(
    commands: &mut Commands,
    server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    index: usize,
    site: &DockSite,
) {
    let scene =
        |path: &'static str| WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path)));
    commands
        .spawn((
            DockModel {
                site: index,
                kind: site.kind,
            },
            Transform::from_translation(site.position).with_rotation(site.rotation()),
            Visibility::Inherited,
            LodModel::new(hull_models(site.kind), hull_radius(site.kind)),
        ))
        .with_children(|dock| {
            // The two ship hulls have open drone mouths.
            let drone_ship = match site.kind {
                DockKind::Amboss => Some("ship.concept.01.werft"),
                DockKind::Polier => Some("ship.concept.39.polier"),
                _ => None,
            };
            let building: Vec<_> = site
                .kind
                .spec()
                .docks
                .iter()
                .flat_map(|dock| dock.hatches)
                .collect();
            if let Some(asset_id) = drone_ship {
                let skip: Vec<_> = building.iter().map(|&&hatch| hatch).collect();
                crate::drones::spawn_closed_covers(dock, server, asset_id, &skip);
            }
            for hatch in building {
                let hatch = crate::drones::builder_hatch(site.kind, hatch);
                for side in [-1.0, 1.0] {
                    dock.spawn((
                        BuilderCover {
                            kind: site.kind,
                            sector: site.sector,
                            position: site.position,
                            hatch,
                            side,
                        },
                        crate::drones::leaf_transform(&hatch, side, 0.0),
                        Visibility::Inherited,
                        scene(crate::drones::HATCH_MODEL),
                    ));
                }
            }
            // Every bay has a door of its own, two to a gate.
            for gate in site.kind.spec().gates {
                for leaf in gate_leaves(gate) {
                    let turn = Transform::from_rotation(Quat::from_rotation_x(
                        -core::f32::consts::FRAC_PI_2,
                    ))
                    .with_scale(Vec3::new(
                        leaf.width / LEAF_WIDTH,
                        1.0,
                        gate.size.y / LEAF_DEPTH,
                    ));
                    dock.spawn((
                        DockDoor {
                            site: index,
                            bay: leaf.door,
                            closed: leaf.closed,
                            slide: Vec3::X * leaf.slide,
                            // In a flat plane: the leaves never step out.
                            out: Vec3::ZERO,
                            stretch: 1.0,
                        },
                        turn.with_translation(leaf.closed),
                        Visibility::Inherited,
                        scene(hangar::DOOR),
                    ));
                }
            }
            // Without a gate the bays lie in a deck; berths sharing a door
            // share one bay.
            for (bay, x, z) in deck_bays(site.kind) {
                for (closed, slide) in hangar::bay_doors(x, z) {
                    let door = DockDoor {
                        site: index,
                        bay,
                        closed,
                        slide,
                        out: Vec3::Y,
                        stretch: 1.0,
                    };
                    dock.spawn((
                        door,
                        Transform::from_translation(closed),
                        Visibility::Inherited,
                        scene(hangar::DOOR),
                    ));
                }
            }
            let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
            let steel = materials.add(Color::srgb(0.16, 0.19, 0.22));
            let lock = materials.add(Color::srgb(0.25, 0.62, 0.42));
            for berth in (0..site.kind.spec().quays.len()).map(|n| site.kind.quay_index(n)) {
                for part in 0..3 {
                    // The last part is the airlock; its shape follows the ship.
                    let material = if part == 2 { &lock } else { &steel };
                    dock.spawn((
                        DockReach {
                            site: index,
                            berth,
                            part,
                        },
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(material.clone()),
                        Transform::default(),
                        Visibility::Hidden,
                    ));
                }
            }
            match site.kind {
                DockKind::Amboss => {
                    for (&berth, path) in AMBOSS_RIG.berths.iter().zip(CONTAINERS) {
                        let model = dock
                            .spawn((Transform::from_translation(berth), Visibility::Inherited))
                            .id();
                        attach_lods(dock.commands_mut(), server, model, path, LARGE_PART_RADIUS);
                    }
                }
                DockKind::Salvage => {
                    // The pod bay uses the same leaves, squeezed to its opening.
                    let (width, height) = POD_MOUTH_SIZE;
                    let stretch = width / LEAF_SPAN;
                    for (closed, slide) in hangar::bay_doors(0.0, 0.0) {
                        let place = Vec3::new(
                            POD_MOUTH.x + closed.x * stretch,
                            POD_MOUTH.y,
                            POD_MOUTH.z - (closed.y - hangar::AMBOSS_DECK),
                        );
                        let turn = Transform::from_rotation(Quat::from_rotation_x(
                            -core::f32::consts::FRAC_PI_2,
                        ));
                        let scale = Vec3::new(stretch, 1.0, height / LEAF_DEPTH);
                        dock.spawn((
                            DockDoor {
                                site: index,
                                bay: POD_DOOR,
                                closed: place,
                                slide,
                                out: turn.rotation * Vec3::Y,
                                stretch,
                            },
                            turn.with_translation(place).with_scale(scale),
                            Visibility::Inherited,
                            scene(hangar::DOOR),
                        ));
                    }
                }
                _ => {}
            }
        });
}

#[derive(SystemParam)]
pub(crate) struct DockParts<'w, 's> {
    models: Models<'w, 's>,
    doors: Doors<'w, 's>,
    reaching: Reaching<'w, 's>,
}

type Doors<'w, 's> = Query<
    'w,
    's,
    (&'static DockDoor, &'static mut Transform),
    (Without<DockModel>, Without<DockReach>),
>;

type Reaching<'w, 's> = Query<
    'w,
    's,
    (
        &'static DockReach,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    (Without<DockModel>, Without<DockDoor>, Without<PlayerShip>),
>;

#[derive(SystemParam)]
pub(crate) struct DockAssets<'w> {
    server: Option<Res<'w, AssetServer>>,
    meshes: Option<ResMut<'w, Assets<Mesh>>>,
    materials: Option<ResMut<'w, Assets<StandardMaterial>>>,
}

pub(crate) fn sync_docks(
    mut commands: Commands,
    assets: DockAssets,
    screen: Option<Res<AppScreen>>,
    sector: Option<Res<TestSector>>,
    players: Players,
    mut hulls: Hulls,
    mut parts: DockParts,
) {
    let Some((docks, class)) = players.iter().find_map(|(_, _, docks, state)| {
        let class = state.map_or(ShipClassId::Hauler, |state| state.class.id);
        Some((docks?, class))
    }) else {
        return;
    };
    for mut visibility in &mut hulls {
        visibility.set_if_neq(if stowed(docks, class) {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    let in_sector = screen.is_none_or(|screen| *screen == AppScreen::Sector);
    let mut shown = vec![false; docks.sites.len()];
    for (entity, model, mut transform, mut visibility) in &mut parts.models {
        let Some(site) = docks
            .sites
            .get(model.site)
            .filter(|site| site.kind == model.kind)
        else {
            commands.entity(entity).despawn();
            continue;
        };
        shown[model.site] = true;
        transform
            .set_if_neq(Transform::from_translation(site.position).with_rotation(site.rotation()));
        visibility.set_if_neq(
            if in_sector && sector.as_ref().is_some_and(|s| s.id == site.sector) {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
        );
    }
    // A station built during the game has no model yet.
    if shown.contains(&false)
        && let (Some(server), Some(mut meshes), Some(mut materials)) =
            (assets.server, assets.meshes, assets.materials)
    {
        for (index, site) in docks.sites.iter().enumerate() {
            if !shown[index] {
                spawn_site(
                    &mut commands,
                    &server,
                    &mut meshes,
                    &mut materials,
                    index,
                    site,
                );
            }
        }
    }
    for (door, mut transform) in &mut parts.doors {
        let open = docks
            .sites
            .get(door.site)
            .map_or(0.0, |s| s.doors[door.bay]);
        let eased = open * open * (3.0 - 2.0 * open);
        let mut shift = hangar::leaf_shift(door.slide, eased, door.out);
        shift.x *= door.stretch;
        transform.translation = door.closed + shift;
    }
    for (part, mut transform, mut visibility) in &mut parts.reaching {
        let Some(site) = docks.sites.get(part.site) else {
            continue;
        };
        // Berths this ship cannot use show nothing.
        let Some(parts) = reaching_parts(site.kind, part.berth, class) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let reach = if site.berth == part.berth {
            site.reach
        } else {
            0.0
        };
        visibility.set_if_neq(Visibility::Inherited);
        transform.set_if_neq(reach_transform(&parts[part.part], reach));
    }
}

/// Marks the approach point while the pilot has to fly there.
pub(crate) fn draw_approach_point(mut gizmos: Gizmos, players: Players) {
    for (_, _, docks, state) in &players {
        let Some(site) = docks
            .and_then(Docks::active)
            .filter(|site| site.phase == DockPhase::Assigned)
        else {
            continue;
        };
        let Some(berth) = state.and_then(|state| site.assigned_berth(state.class.id)) else {
            continue;
        };
        let point = site.world(berth.approach);
        let colour = Color::srgb(0.35, 0.95, 0.55);
        gizmos.sphere(point, 4.0, colour);
        gizmos.line(point, site.world(berth.rest), colour.with_alpha(0.5));
    }
}

/// The guidance line of the HUD; empty hides it.  ASCII like the other HUD
/// text.  `containers` says whether the ship carries or fetches any.
pub(crate) fn guidance_text(
    docks: &Docks,
    class: ShipClassId,
    sector: u32,
    position: Vec3,
    containers: bool,
) -> String {
    let Some(site) = docks.active().filter(|site| site.sector == sector) else {
        return match docks.nearest(class, sector, position) {
            Some((site, index, distance)) if distance <= GUIDE_REQUEST_RANGE => {
                let kind = docks.sites[site].kind;
                let name = kind.name().to_uppercase();
                let bay = kind
                    .berth(index, class)
                    .is_some_and(|berth| berth.door.is_some());
                if bay && containers {
                    format!("{name} in Reichweite - erst Container abwerfen (C), dann E")
                } else {
                    format!("{name} in Reichweite - E: Andocken anfragen")
                }
            }
            _ => String::new(),
        };
    };
    let Some(assigned) = site.assigned_berth(class) else {
        return String::new();
    };
    let dock = site.kind.name();
    let berth = assigned.name;
    match site.phase {
        DockPhase::Free => String::new(),
        DockPhase::Assigned => format!(
            "LEITSTRAHL {dock}, {berth} - Anflugpunkt {:.0} u - E: Abbrechen",
            site.world(assigned.approach).distance(position)
        ),
        DockPhase::Aligning => "LEITFUEHRUNG AKTIV - Ausrichten".to_string(),
        DockPhase::Entering => "LEITFUEHRUNG AKTIV - Einfahren".to_string(),
        DockPhase::Docked => format!("ANGEDOCKT: {dock}, {berth} - E: Ablegen"),
        DockPhase::Leaving => "LEITFUEHRUNG AKTIV - Ablegen".to_string(),
    }
}

#[derive(Component)]
pub(crate) struct GuidancePanel;

#[derive(Component)]
pub(crate) struct GuidanceText;

pub(crate) fn spawn_guidance_panel(mut commands: Commands) {
    commands.spawn((
        GuidancePanel,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100.0),
            bottom: px(28.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
        children![(
            GuidanceText,
            Text::new(""),
            TextColor(Color::srgb(0.45, 1.0, 0.65)),
            BackgroundColor(Color::srgba(0.02, 0.08, 0.05, 0.8)),
            Node {
                padding: UiRect::axes(px(14.0), px(8.0)),
                ..default()
            },
            Pickable::IGNORE,
        )],
    ));
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn update_guidance_panel(
    user: Option<Res<UserSettings>>,
    screen: Option<Res<AppScreen>>,
    sector: Option<Res<TestSector>>,
    players: Players,
    containers: Query<&FreightContainer>,
    coupling: Option<Res<crate::coupling::CouplingHint>>,
    mut panels: Query<&mut Visibility, With<GuidancePanel>>,
    mut texts: Query<(&mut Text, &mut TextFont), With<GuidanceText>>,
) {
    let in_sector = screen.is_none_or(|screen| *screen == AppScreen::Sector);
    let label = players
        .iter()
        .find_map(|(ship, position, docks, state)| {
            Some(guidance_text(
                docks?,
                state?.class.id,
                sector.as_ref()?.id,
                position.0,
                containers.iter().any(|c| c.link.ship() == Some(ship)),
            ))
        })
        // A dock speaks for itself unless a coupling is under way.
        .filter(|line| {
            !line.is_empty()
                && coupling
                    .as_ref()
                    .is_none_or(|hint| hint.0.is_empty() || hint.0 == crate::coupling::OFFER)
        })
        .or_else(|| coupling.as_ref().map(|hint| hint.0.clone()))
        .filter(|_| in_sector)
        .unwrap_or_default();
    for mut visibility in &mut panels {
        visibility.set_if_neq(if label.is_empty() {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    let size = 20.0 * user.map_or(1.0, |user| user.ui_scale);
    for (mut text, mut font) in &mut texts {
        if text.as_str() != label {
            **text = label.clone();
        }
        font.set_if_neq(TextFont {
            font_size: FontSize::Px(size),
            ..font.clone()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dock_has_all_levels_of_its_model() {
        let runtime = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/runtime");
        for kind in DockKind::ALL {
            for path in hull_models(kind) {
                assert!(runtime.join(&path).is_file(), "{path}");
            }
            assert!(hull_radius(kind) > 0.0, "{kind:?}");
        }
    }

    #[test]
    fn each_bay_has_its_own_door_which_stays_on_its_side() {
        for kind in DockKind::ALL {
            for gate in kind.spec().gates {
                let edge = gate.size.x / 2.0;
                for (lane, side) in [(0, 1.0), (1, -1.0)] {
                    let leaves: Vec<_> = gate_leaves(gate)
                        .filter(|leaf| leaf.door == gate.door + lane)
                        .collect();
                    // Closed they cover the mouth from the post to its edge.
                    let covered: f32 = leaves.iter().map(|leaf| leaf.width).sum();
                    assert!((covered - (edge - GATE_POST)).abs() < 0.01, "{kind:?}");
                    for leaf in &leaves {
                        let shut = side * (leaf.closed.x - gate.centre.x);
                        let open = shut + side * leaf.slide;
                        assert!(shut - leaf.width / 2.0 >= GATE_POST - 0.01, "{kind:?}");
                        assert!(shut + leaf.width / 2.0 <= edge + 0.01, "{kind:?}");
                        assert!(open - leaf.width / 2.0 >= edge - 0.01, "{kind:?}");
                        // Inside the gate block, which is 51 to each side.
                        assert!(open + leaf.width / 2.0 <= 51.0, "{kind:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_drone_hatches_of_the_building_ships_are_those_of_their_models() {
        for (kind, asset_id) in [
            (DockKind::Amboss, "ship.concept.01.werft"),
            (DockKind::Polier, "ship.concept.39.polier"),
        ] {
            let drones = crate::ship_layouts::layout(asset_id).unwrap().drones;
            for hatch in kind.spec().docks[0].hatches {
                assert!(
                    drones.iter().any(|drone| {
                        drone.at.distance(hatch.at) < 0.01
                            && drone.out == hatch.out
                            && (drone.kind == crate::ship_layouts::DroneKind::Carry) == hatch.heavy
                    }),
                    "{kind:?} {}",
                    hatch.at
                );
            }
        }
    }

    #[test]
    fn the_amboss_has_one_deck_bay_for_both_of_its_places() {
        assert_eq!(deck_bays(DockKind::Amboss), [(0, 0.0, -5.0)]);
    }

    #[test]
    fn clamps_reach_from_the_quay_edge_to_the_hull() {
        let kind = DockKind::Chemistry;
        let index = kind.quay_index(0);
        let quay = &kind.spec().quays[0];
        assert!(reaching_parts(kind, index, ShipClassId::Scout).is_none());
        for class in navpoint_simulation::SHIP_CLASSES
            .iter()
            .map(|class| class.id)
            .filter(|&class| QuayShip::of(class).is_some())
        {
            let berth = kind.berth(index, class).unwrap();
            let flank = QuayShip::of(class).unwrap().flank;
            // Two clamps meet the flank, the tube meets the hatch.
            let hatch = airlocks(class)[0].x.abs();
            let parts = reaching_parts(kind, index, class).unwrap();
            for (part, face) in parts.into_iter().zip([flank, flank, hatch]) {
                let out = reach_transform(&part, 1.0);
                let near = out.translation.z - out.scale.z / 2.0;
                let far = out.translation.z + out.scale.z / 2.0;
                assert!((near - quay.z).abs() < 1e-3, "{class:?} {near}");
                assert!((far - (berth.rest.z - face + 0.2)).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn the_hud_asks_for_containers_to_be_released_before_a_bay() {
        let docks = Docks {
            sites: vec![DockSite::new(DockKind::Chemistry, 0, Vec3::ZERO)],
        };
        let approach = DockKind::Chemistry.berths()[0].approach;
        let text = |containers| guidance_text(&docks, ShipClassId::Scout, 0, approach, containers);
        assert!(text(true).contains("erst Container abwerfen"));
        assert!(text(false).contains("E: Andocken anfragen"));
    }
}

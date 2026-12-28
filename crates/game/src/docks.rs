//! Darstellung der Docks im Sektor und HUD-Anzeige der Leitführung
//! (design.md §4.14, §4.15).

use bevy::{asset::AssetServer, ecs::system::SystemParam, prelude::*};
use navpoint_simulation::{
    AMBOSS_RIG, DockKind, DockPhase, DockSite, Docks, GUIDE_REQUEST_RANGE, POD_DOOR, POD_MOUTH,
    POD_MOUTH_SIZE, PlayerShip, PodBeams, Position, ShipClassId, ShipState, TestSector,
};

use crate::{AppScreen, hangar, settings_store::UserSettings};

const AMBOSS_HULL: &str = "construction_ships/ship.concept.01.werft.lod0.glb";
const STATION_HULL: &str = "stations/station.salvage.lod0.glb";
const CONTAINERS: [&str; 2] = [
    "m2_ships/cargo.container.m2.rust.lod0.glb",
    "m2_ships/cargo.container.m2.light.lod0.glb",
];
/// Arm face and ship hull at the outside berth, along the station's Z.
const ARM_FACE: f32 = 15.0;
const SHIP_FLANK: f32 = 31.0;
/// The Holk's engine block is narrower than its command block.
const STERN_FLANK: f32 = 32.0;

#[derive(Component)]
pub(crate) struct DockModel {
    site: usize,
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

/// A clamp or the airlock tube reaching from the arm to a docked ship.
#[derive(Component)]
pub(crate) struct DockReach {
    site: usize,
    base: Vec3,
    section: Vec2,
    /// Station Z where it meets the ship.
    tip: f32,
}

type Players<'w, 's> = Query<
    'w,
    's,
    (
        &'static Position,
        Option<&'static Docks>,
        Option<&'static ShipState>,
    ),
    With<PlayerShip>,
>;

type Models<'w, 's> = Query<
    'w,
    's,
    (
        &'static DockModel,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    (Without<DockDoor>, Without<DockReach>),
>;

/// Front face of the station and the opening of a horizontal bay.
const MOUTH_Z: f32 = -70.0;
const MOUTH_HEIGHT: f32 = 11.0;
/// Width covered by four closed leaves.
const LEAF_SPAN: f32 = 31.0;
/// Depth of a deck leaf and the height of the deck it was made for.
const LEAF_DEPTH: f32 = 38.0;
const DECK_Y: f32 = 5.0;

/// Stand a deck leaf up in the front face of a horizontal bay.
fn upright(rest: Vec3, closed: Vec3) -> (Vec3, Transform) {
    let place = Vec3::new(closed.x, rest.y + 1.2, MOUTH_Z - (closed.y - DECK_Y));
    let turn = Transform::from_rotation(Quat::from_rotation_x(-core::f32::consts::FRAC_PI_2))
        .with_scale(Vec3::new(1.0, 1.0, MOUTH_HEIGHT / LEAF_DEPTH));
    (place, turn)
}

/// Transform of a reaching part stretched to `reach` (`0..=1`).
fn reach_transform(base: Vec3, section: Vec2, tip: f32, reach: f32) -> Transform {
    let length = 0.2 + (tip - ARM_FACE) * reach;
    Transform::from_translation(base + Vec3::Z * length / 2.0)
        .with_scale(Vec3::new(section.x, section.y, length))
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
    let hull = match site.kind {
        DockKind::Amboss => AMBOSS_HULL,
        DockKind::Salvage => STATION_HULL,
    };
    commands
        .spawn((
            DockModel { site: index },
            Transform::from_translation(site.position).with_rotation(site.rotation()),
            Visibility::Inherited,
            scene(hull),
        ))
        .with_children(|dock| {
            for berth in site.kind.berths() {
                let Some(bay) = berth.door else {
                    continue;
                };
                // A bay approached level has its doors upright in the front face.
                let front = berth.approach.y == berth.rest.y;
                for (closed, slide) in hangar::bay_doors(berth.rest.x, berth.rest.z) {
                    let (closed, turn) = if front {
                        upright(berth.rest, closed)
                    } else {
                        (closed, Transform::IDENTITY)
                    };
                    dock.spawn((
                        DockDoor {
                            site: index,
                            bay,
                            closed,
                            slide,
                            out: turn.rotation * Vec3::Y,
                            stretch: 1.0,
                        },
                        turn.with_translation(closed),
                        Visibility::Inherited,
                        scene(hangar::DOOR),
                    ));
                }
            }
            match site.kind {
                DockKind::Amboss => {
                    for (&berth, path) in AMBOSS_RIG.berths.iter().zip(CONTAINERS) {
                        dock.spawn((
                            Transform::from_translation(berth),
                            Visibility::Inherited,
                            scene(path),
                        ));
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
                            POD_MOUTH.z - (closed.y - DECK_Y),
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
                    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
                    let steel = materials.add(Color::srgb(0.16, 0.19, 0.22));
                    let lock = materials.add(Color::srgb(0.25, 0.62, 0.42));
                    for (x, y, section, tip, material) in [
                        (46.0, 0.0, Vec2::new(2.0, 3.0), STERN_FLANK, &steel),
                        (164.0, 0.0, Vec2::new(2.0, 3.0), SHIP_FLANK, &steel),
                        (156.0, -2.0, Vec2::new(4.0, 4.0), SHIP_FLANK, &lock),
                    ] {
                        let base = Vec3::new(x, y, ARM_FACE);
                        dock.spawn((
                            DockReach {
                                site: index,
                                base,
                                section,
                                tip,
                            },
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(material.clone()),
                            reach_transform(base, section, tip, 0.0),
                            Visibility::Inherited,
                        ));
                    }
                }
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
    (&'static DockReach, &'static mut Transform),
    (Without<DockModel>, Without<DockDoor>),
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
    mut parts: DockParts,
) {
    let Some(docks) = players.iter().find_map(|(_, docks, _)| docks) else {
        return;
    };
    if parts.models.is_empty() {
        let (Some(server), Some(mut meshes), Some(mut materials)) =
            (assets.server, assets.meshes, assets.materials)
        else {
            return;
        };
        for (index, site) in docks.sites.iter().enumerate() {
            spawn_site(
                &mut commands,
                &server,
                &mut meshes,
                &mut materials,
                index,
                site,
            );
        }
        return;
    }
    let in_sector = screen.is_none_or(|screen| *screen == AppScreen::Sector);
    for (model, mut transform, mut visibility) in &mut parts.models {
        let Some(site) = docks.sites.get(model.site) else {
            continue;
        };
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
    for (part, mut transform) in &mut parts.reaching {
        let reach = docks.sites.get(part.site).map_or(0.0, |s| s.reach);
        *transform = reach_transform(part.base, part.section, part.tip, reach);
    }
}

/// The tractor beams that are pulling pods into the station.
pub(crate) fn draw_pod_beams(mut gizmos: Gizmos, beams: Option<Res<PodBeams>>, time: Res<Time>) {
    let colour = Color::srgb(0.4, 0.9, 1.0);
    for &(from, to) in beams.iter().flat_map(|beams| &beams.0) {
        gizmos.line(from, to, colour.with_alpha(0.8));
        for ring in 0..5 {
            // Rings travel from the pod towards the projector.
            let along = (time.elapsed_secs() * 0.7 + ring as f32 * 0.2).fract();
            let centre = to.lerp(from, along);
            let facing = Quat::from_rotation_arc(Vec3::Z, (from - to).normalize_or(Vec3::Z));
            gizmos.circle(
                Isometry3d::new(centre, facing),
                2.6 - 1.4 * along,
                colour.with_alpha(0.5),
            );
        }
    }
}

/// Marks the approach point while the pilot has to fly there.
pub(crate) fn draw_approach_point(mut gizmos: Gizmos, players: Players) {
    for (_, docks, _) in &players {
        let Some(site) = docks
            .and_then(Docks::active)
            .filter(|site| site.phase == DockPhase::Assigned)
        else {
            continue;
        };
        let point = site.approach(site.berth);
        let colour = Color::srgb(0.35, 0.95, 0.55);
        gizmos.sphere(point, 4.0, colour);
        gizmos.line(point, site.rest(site.berth), colour.with_alpha(0.5));
    }
}

/// The guidance line of the HUD; empty hides it.  ASCII like the other HUD text.
pub(crate) fn guidance_text(
    docks: &Docks,
    class: ShipClassId,
    sector: u32,
    position: Vec3,
) -> String {
    let Some(site) = docks.active().filter(|site| site.sector == sector) else {
        return match docks.nearest(class, sector, position) {
            Some((site, _, distance)) if distance <= GUIDE_REQUEST_RANGE => format!(
                "{} in Reichweite - E: Andocken anfragen",
                docks.sites[site].kind.name().to_uppercase()
            ),
            _ => String::new(),
        };
    };
    let dock = site.kind.name();
    let berth = site.assigned_berth().name;
    match site.phase {
        DockPhase::Free => String::new(),
        DockPhase::Assigned => format!(
            "LEITSTRAHL {dock}, {berth} - Anflugpunkt {:.0} u - E: Abbrechen",
            site.approach(site.berth).distance(position)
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

pub(crate) fn update_guidance_panel(
    user: Option<Res<UserSettings>>,
    screen: Option<Res<AppScreen>>,
    sector: Option<Res<TestSector>>,
    players: Players,
    mut panels: Query<&mut Visibility, With<GuidancePanel>>,
    mut texts: Query<(&mut Text, &mut TextFont), With<GuidanceText>>,
) {
    let in_sector = screen.is_none_or(|screen| *screen == AppScreen::Sector);
    let label = players
        .iter()
        .find_map(|(position, docks, state)| {
            Some(guidance_text(
                docks?,
                state?.class.id,
                sector.as_ref()?.id,
                position.0,
            ))
        })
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

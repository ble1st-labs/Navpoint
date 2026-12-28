//! Darstellung des Amboss im Sektor und HUD-Anzeige der Leitführung
//! (design.md §4.14).

use bevy::{asset::AssetServer, prelude::*};
use navpoint_simulation::{
    AMBOSS_RIG, CarrierDock, DockPhase, GUIDE_REQUEST_RANGE, PlayerShip, Position, TestSector,
};

use crate::{AppScreen, hangar, settings_store::UserSettings};

const HULL: &str = "construction_ships/ship.concept.01.werft.lod0.glb";
const CONTAINERS: [&str; 2] = [
    "m2_ships/cargo.container.m2.rust.lod0.glb",
    "m2_ships/cargo.container.m2.light.lod0.glb",
];

#[derive(Component)]
pub(crate) struct CarrierModel;

/// One sliding deck leaf of bay `bay`.
#[derive(Component)]
pub(crate) struct CarrierDoor {
    bay: usize,
    closed: Vec3,
    slide: Vec3,
}

type Players<'w, 's> =
    Query<'w, 's, (&'static Position, Option<&'static CarrierDock>), With<PlayerShip>>;

type Models<'w, 's> = Query<
    'w,
    's,
    (&'static mut Transform, &'static mut Visibility),
    (With<CarrierModel>, Without<CarrierDoor>),
>;

pub(crate) fn sync_carrier(
    mut commands: Commands,
    server: Option<Res<AssetServer>>,
    screen: Option<Res<AppScreen>>,
    sector: Option<Res<TestSector>>,
    players: Players,
    mut models: Models,
    mut doors: Query<(&CarrierDoor, &mut Transform), Without<CarrierModel>>,
) {
    let Some(dock) = players.iter().find_map(|(_, dock)| dock) else {
        return;
    };
    let shown = screen.is_none_or(|screen| *screen == AppScreen::Sector)
        && sector.is_some_and(|sector| sector.id == dock.sector);
    let visibility = if shown {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    let place = Transform::from_translation(dock.position).with_rotation(dock.rotation());
    if models.is_empty() {
        let Some(server) = server else {
            return;
        };
        let scene = |path: &'static str| {
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(path)))
        };
        commands
            .spawn((CarrierModel, place, visibility, scene(HULL)))
            .with_children(|carrier| {
                for (bay, (closed, slide)) in hangar::amboss_doors() {
                    carrier.spawn((
                        CarrierDoor { bay, closed, slide },
                        Transform::from_translation(closed),
                        Visibility::Inherited,
                        scene(hangar::DOOR),
                    ));
                }
                for (&berth, path) in AMBOSS_RIG.berths.iter().zip(CONTAINERS) {
                    carrier.spawn((
                        Transform::from_translation(berth),
                        Visibility::Inherited,
                        scene(path),
                    ));
                }
            });
        return;
    }
    for (mut transform, mut current) in &mut models {
        transform.set_if_neq(place);
        current.set_if_neq(visibility);
    }
    for (door, mut transform) in &mut doors {
        let open = dock.doors[door.bay];
        let eased = open * open * (3.0 - 2.0 * open);
        transform.translation = door.closed + door.slide * eased;
    }
}

/// Marks the approach point while the pilot has to fly there.
pub(crate) fn draw_approach_point(mut gizmos: Gizmos, players: Players) {
    for (_, dock) in &players {
        let Some(dock) = dock.filter(|dock| dock.phase == DockPhase::Assigned) else {
            continue;
        };
        let point = dock.approach(dock.bay);
        let colour = Color::srgb(0.35, 0.95, 0.55);
        gizmos.sphere(point, 4.0, colour);
        gizmos.line(point, dock.cradle(dock.bay), colour.with_alpha(0.5));
    }
}

/// The guidance line of the HUD; empty hides it.  ASCII like the other HUD text.
pub(crate) fn guidance_text(dock: &CarrierDock, position: Vec3) -> String {
    let bay = dock.bay + 1;
    let distance = dock.approach(dock.nearest_bay(position)).distance(position);
    match dock.phase {
        DockPhase::Free if distance <= GUIDE_REQUEST_RANGE => {
            "AMBOSS in Reichweite - E: Andocken anfragen".to_string()
        }
        DockPhase::Free => String::new(),
        DockPhase::Assigned => format!(
            "LEITSTRAHL Bucht {bay} - Anflugpunkt {:.0} u - E: Abbrechen",
            dock.approach(dock.bay).distance(position)
        ),
        DockPhase::Aligning => "LEITFUEHRUNG AKTIV - Ausrichten".to_string(),
        DockPhase::Descending => "LEITFUEHRUNG AKTIV - Absenken".to_string(),
        DockPhase::Docked => format!("ANGEDOCKT an Amboss, Bucht {bay} - E: Ablegen"),
        DockPhase::Rising => "LEITFUEHRUNG AKTIV - Ablegen".to_string(),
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
        .find_map(|(position, dock)| {
            dock.filter(|dock| sector.as_ref().is_some_and(|s| s.id == dock.sector))
                .map(|dock| guidance_text(dock, position.0))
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

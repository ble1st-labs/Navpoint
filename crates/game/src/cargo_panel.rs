//! HUD-Anzeige der Frachtregel: ein Feld für den Rumpf und eines je Container.
//! Jedes Containerfeld zeigt dessen eigene Ladung, nach Warenart gefärbt.

use bevy::prelude::*;
use navpoint_simulation::{
    ALLOY_CARGO, CargoHold, CargoStack, ContainerPhase, FOOD_CARGO, FreightContainer, FreightLink,
    FreightSize, ORE_CARGO, PlayerShip, ShipState, TestSector, container_rig, native_size, places,
    places_taken,
};

use crate::{
    AppScreen,
    freight_terminal::{TerminalView, update_terminal_view},
    settings_store::UserSettings,
};

// Below the HUD summary panel (top 76, height 160 at scale 1).
const TOP: f32 = 76.0;
const HUD_HEIGHT: f32 = 166.0;
const WIDTH: f32 = 480.0;

pub(crate) struct CargoPanelPlugin;

impl Plugin for CargoPanelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TerminalView>()
            .add_systems(Update, (update_terminal_view, update_cargo_panel).chain());
    }
}

#[derive(Component)]
struct CargoPanel;

/// One field of the bar: capacity and the cargo pieces `(volume, colour)` in it.
#[derive(Debug, Clone, PartialEq)]
struct Field {
    capacity: f32,
    /// No container clamped here: an empty place, or one still on its way.
    detached: bool,
    pieces: Vec<(f32, [f32; 3])>,
}

fn colour(stack: &CargoStack) -> [f32; 3] {
    match stack.class.id {
        id if id == ORE_CARGO.id => [0.85, 0.55, 0.2],
        id if id == FOOD_CARGO.id => [0.35, 0.75, 0.35],
        id if id == ALLOY_CARGO.id => [0.55, 0.7, 0.85],
        _ => [0.8, 0.8, 0.8],
    }
}

fn field(capacity: f32, detached: bool, stacks: &[CargoStack]) -> Field {
    Field {
        capacity,
        detached,
        pieces: stacks
            .iter()
            .filter(|stack| stack.volume() > 1e-3)
            .map(|stack| (stack.volume(), colour(stack)))
            .collect(),
    }
}

/// Hull field followed by the places in order: each held container with its
/// own load, then one field per place still empty.
fn fields(hull: &CargoHold, ship: &ShipState, held: &[&FreightContainer]) -> Vec<Field> {
    let class = ship.class.id;
    let mut out = Vec::new();
    if hull.volume_capacity > 0.0 {
        out.push(field(hull.volume_capacity, false, &hull.stacks));
    }
    let mut taken = 0;
    for container in held {
        let away = !matches!(container.link, FreightLink::Mounted(_));
        out.push(field(container.size.volume(), away, &container.unit.cargo));
        taken += places_taken(class, container.size);
    }
    let empty = places(class).saturating_sub(taken);
    out.extend((0..empty).map(|_| field(native_size(class).volume(), true, &[])));
    out
}

/// Caption above the bar.
fn caption(
    ship: &ShipState,
    hull: &CargoHold,
    held: &[&FreightContainer],
    nearest_free: Option<f32>,
) -> String {
    let mounted = held
        .iter()
        .filter(|c| matches!(c.link, FreightLink::Mounted(_)));
    let (used, capacity) = mounted.clone().fold(
        (hull.used_volume(), hull.volume_capacity),
        |(used, capacity), c| (used + c.load_volume(), capacity + c.size.volume()),
    );
    // An empty hold adds up to minus zero.
    let used = used + 0.0;
    let mut label = format!(
        "FRACHT {used:.0}/{capacity:.0} | Container {}",
        mounted.count()
    );
    let large = held.iter().filter(|c| c.size == FreightSize::Large).count();
    if large > 0 && native_size(ship.class.id) == FreightSize::Small {
        label += " (gross)";
    }
    let taken: usize = held
        .iter()
        .map(|c| places_taken(ship.class.id, c.size))
        .sum();
    let free = places(ship.class.id).saturating_sub(taken);
    if free > 0 {
        label += &format!(" | {free} Platz frei");
        if let Some(distance) = nearest_free {
            label += &format!(", naechster Container {distance:.0} u");
        }
    }
    let fetching = held
        .iter()
        .filter(|c| matches!(c.link, FreightLink::Fetching(_)));
    if fetching.clone().count() > 0 {
        let beams = container_rig(ship.class.id).holds;
        let on = fetching
            .filter(|c| matches!(c.unit.phase, ContainerPhase::Towed { beam: Some(_) }))
            .count();
        label += &format!(" | Strahl {on}/{beams}");
    }
    label
}

/// What the panel last showed: caption, bar, UI scale and terminal text.
type Shown = (String, Vec<Field>, f32, Option<String>);

type Player<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static ShipState,
        &'static CargoHold,
        &'static Transform,
    ),
    With<PlayerShip>,
>;

#[allow(clippy::too_many_arguments)]
fn update_cargo_panel(
    mut commands: Commands,
    screen: Option<Res<AppScreen>>,
    user: Res<UserSettings>,
    sector: Option<Res<TestSector>>,
    players: Player,
    containers: Query<&FreightContainer>,
    panels: Query<Entity, With<CargoPanel>>,
    terminal: Res<TerminalView>,
    mut shown: Local<Option<Shown>>,
) {
    let in_sector = screen.is_none_or(|screen| *screen == AppScreen::Sector);
    // Ships set by code carry the marker too: the sector names the flown one.
    let flown = sector
        .as_ref()
        .and_then(|sector| players.get(sector.player).ok());
    let state = flown
        .or_else(|| players.iter().next())
        .filter(|_| in_sector)
        .map(|player| {
            let (entity, ship, cargo, transform) = player;
            let mut held = containers
                .iter()
                .filter(|c| c.link.ship() == Some(entity))
                .collect::<Vec<_>>();
            held.sort_by_key(|c| (c.unit.berth, c.id));
            let nearest_free = containers
                .iter()
                .filter(|c| c.link.is_free() && sector.as_ref().is_some_and(|s| s.id == c.sector))
                .map(|c| transform.translation.distance(c.unit.position))
                .min_by(f32::total_cmp);
            let label = caption(ship, cargo, &held, nearest_free);
            let held = fields(cargo, ship, &held);
            (label, held, user.ui_scale, terminal.0.clone())
        });
    if *shown == state && state.is_some() == !panels.is_empty() {
        return;
    }
    for panel in &panels {
        commands.entity(panel).despawn();
    }
    shown.clone_from(&state);
    let Some((label, fields, scale, terminal)) = state else {
        return;
    };
    let panel = commands
        .spawn((
            CargoPanel,
            Node {
                position_type: PositionType::Absolute,
                top: px(TOP + HUD_HEIGHT * scale),
                left: px(16.0 * scale),
                width: px(WIDTH * scale),
                flex_direction: FlexDirection::Column,
                row_gap: px(4.0 * scale),
                padding: UiRect::all(px(8.0 * scale)),
                border_radius: BorderRadius::all(px(8.0 * scale)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.09, 0.16, 0.82)),
            Pickable::IGNORE,
            ZIndex(5),
        ))
        .with_child((
            Text::new(label),
            TextFont {
                font_size: FontSize::Px(11.0 * scale),
                ..default()
            },
            TextColor(Color::WHITE),
            Pickable::IGNORE,
        ))
        .id();
    let bar = commands
        .spawn((
            ChildOf(panel),
            Node {
                width: percent(100),
                height: px(14.0 * scale),
                column_gap: px(3.0 * scale),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for field in fields {
        let background = if field.detached { 0.08 } else { 0.22 };
        let border = if field.detached {
            Color::srgb(0.45, 0.45, 0.45)
        } else {
            Color::srgb(0.4, 0.8, 1.0)
        };
        let cell = commands
            .spawn((
                ChildOf(bar),
                Node {
                    flex_grow: field.capacity,
                    flex_basis: px(0),
                    border: UiRect::all(px(1.0)),
                    ..default()
                },
                BorderColor::all(border),
                BackgroundColor(Color::srgb(background, background, background)),
                Pickable::IGNORE,
            ))
            .id();
        for (volume, [r, g, b]) in field.pieces {
            let alpha = if field.detached { 0.35 } else { 1.0 };
            commands.spawn((
                ChildOf(cell),
                Node {
                    width: percent(volume / field.capacity * 100.0),
                    height: percent(100),
                    ..default()
                },
                BackgroundColor(Color::srgba(r, g, b, alpha)),
                Pickable::IGNORE,
            ));
        }
    }
    if let Some(terminal) = terminal {
        commands.spawn((
            ChildOf(panel),
            Text::new(terminal),
            TextFont {
                font_size: FontSize::Px(11.0 * scale),
                ..default()
            },
            TextColor(Color::WHITE),
            Pickable::IGNORE,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::world::World;
    use navpoint_simulation::{
        HAULER_SHIP_CLASS, cargo_aboard, containers_of, initialize_ship_runtime, spawn_game_sector,
        stow_cargo,
    };

    fn bar(world: &mut World, ship: Entity) -> Vec<Field> {
        let held = containers_of(world, ship);
        let held = held.iter().map(|(_, c)| c).collect::<Vec<_>>();
        fields(
            world.get::<CargoHold>(ship).unwrap(),
            world.get::<ShipState>(ship).unwrap(),
            &held,
        )
    }

    fn filled(bar: &[Field]) -> Vec<f32> {
        bar.iter()
            .map(|field| field.pieces.iter().map(|piece| piece.0).sum())
            .collect()
    }

    #[test]
    fn the_hull_and_every_container_show_their_own_load() {
        let mut world = World::new();
        spawn_game_sector(&mut world);
        let ship = world.resource::<TestSector>().player;
        initialize_ship_runtime(&mut world, ship, &HAULER_SHIP_CLASS);
        let mut aboard = cargo_aboard(&mut world, ship).unwrap();
        aboard.stacks.clear();
        aboard.add(&FOOD_CARGO, 350.0).unwrap();
        stow_cargo(&mut world, ship, &aboard);
        let shown = bar(&mut world, ship);
        assert_eq!(filled(&shown), [200.0, 100.0, 50.0, 0.0, 0.0, 0.0, 0.0]);
        assert!(shown.iter().all(|field| !field.detached));
    }

    #[test]
    fn places_without_a_container_are_shown_empty() {
        let mut world = World::new();
        spawn_game_sector(&mut world);
        let ship = world.resource::<TestSector>().player;
        let (entity, _) = containers_of(&mut world, ship)[0].clone();
        world.despawn(entity);
        let shown = bar(&mut world, ship);
        assert_eq!(shown.len(), 2);
        assert!(!shown[0].detached && shown[1].detached);
        assert_eq!(shown[1].capacity, 30.0);
    }
}

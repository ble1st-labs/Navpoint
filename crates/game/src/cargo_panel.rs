//! HUD-Anzeige der Frachtregel: ein Feld für den Rumpf und eines je Container,
//! gefüllt in Ladereihenfolge und nach Warenart gefärbt.

use bevy::prelude::*;
use navpoint_simulation::{
    ALLOY_CARGO, CargoHold, CargoStack, ContainerPhase, DetachedContainers, FOOD_CARGO, ORE_CARGO,
    PlayerShip, ShipState, TestSector, container_rig,
};

use crate::{AppScreen, settings_store::UserSettings};

// Below the HUD summary panel (top 76, height 160 at scale 1).
const TOP: f32 = 76.0;
const HUD_HEIGHT: f32 = 166.0;
const WIDTH: f32 = 480.0;

pub(crate) struct CargoPanelPlugin;

impl Plugin for CargoPanelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_cargo_panel);
    }
}

#[derive(Component)]
struct CargoPanel;

/// One field of the bar: capacity and the cargo pieces `(volume, colour)` in it.
#[derive(Debug, Clone, PartialEq)]
struct Field {
    capacity: f32,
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

/// Distribute `stacks` over fields of the given capacities, in order.
fn fill(fields: &mut [Field], stacks: &[CargoStack]) {
    let mut index = 0;
    let mut used = 0.0;
    for stack in stacks {
        let mut left = stack.volume();
        while left > 1e-3 && index < fields.len() {
            let take = left.min(fields[index].capacity - used);
            if take > 1e-3 {
                fields[index].pieces.push((take, colour(stack)));
                left -= take;
                used += take;
            }
            if fields[index].capacity - used <= 1e-3 {
                index += 1;
                used = 0.0;
            }
        }
    }
}

/// Hull field followed by one field per berth.  `floating` holds the cargo of
/// the containers that are away, by berth.
fn fields(
    total: f32,
    count: usize,
    container: f32,
    cargo: &[CargoStack],
    floating: &[(usize, &[CargoStack])],
) -> Vec<Field> {
    let hull = (total - count as f32 * container).max(0.0);
    let field = |capacity, detached| Field {
        capacity,
        detached,
        pieces: Vec::new(),
    };
    let mut aboard = Vec::new();
    if hull > 0.0 {
        aboard.push(field(hull, false));
    }
    let first_container = aboard.len();
    let away = |berth| floating.iter().find(|entry| entry.0 == berth);
    aboard.extend(
        (0..count)
            .filter(|&berth| away(berth).is_none())
            .map(|_| field(container, false)),
    );
    fill(&mut aboard, cargo);
    let mut aboard = aboard.into_iter();
    let mut out: Vec<Field> = aboard.by_ref().take(first_container).collect();
    for berth in 0..count {
        match away(berth) {
            Some((_, stacks)) => {
                let mut one = [field(container, true)];
                fill(&mut one, stacks);
                out.extend(one);
            }
            None => out.extend(aboard.next()),
        }
    }
    out
}

type Player<'w, 's> = Query<
    'w,
    's,
    (
        &'static ShipState,
        &'static CargoHold,
        &'static Transform,
        Option<&'static DetachedContainers>,
    ),
    With<PlayerShip>,
>;

fn update_cargo_panel(
    mut commands: Commands,
    screen: Option<Res<AppScreen>>,
    user: Res<UserSettings>,
    sector: Option<Res<TestSector>>,
    players: Player,
    panels: Query<Entity, With<CargoPanel>>,
    mut shown: Local<Option<(String, Vec<Field>, f32)>>,
) {
    let in_sector = screen.is_none_or(|screen| *screen == AppScreen::Sector);
    let state = players.iter().next().filter(|_| in_sector).map(|player| {
        let (ship, cargo, transform, detached) = player;
        let rig = container_rig(ship.class.id);
        let count = rig.berths.len();
        let total = cargo.volume_capacity + detached.map_or(0.0, DetachedContainers::volume);
        let mut label = format!(
            "FRACHT {:.0}/{:.0}",
            cargo.used_volume(),
            cargo.volume_capacity
        );
        match detached {
            Some(out) if sector.as_ref().is_some_and(|s| s.id != out.sector) => {
                label += &format!(" | Container in Sektor {}", out.sector);
            }
            Some(out) => {
                let load: f32 = out
                    .units
                    .iter()
                    .flat_map(|unit| &unit.cargo)
                    .map(CargoStack::volume)
                    .sum();
                let nearest = out
                    .units
                    .iter()
                    .map(|unit| transform.translation.distance(unit.position))
                    .fold(f32::INFINITY, f32::min);
                let held = out
                    .units
                    .iter()
                    .filter(|unit| matches!(unit.phase, ContainerPhase::Towed { beam: Some(_) }))
                    .count();
                label += &format!(
                    " | {} Container ab ({load:.0} geladen), naechster {nearest:.0} u",
                    out.units.len()
                );
                if out.recall {
                    label += &format!(" | Strahl {held}/{}", rig.projectors.len());
                    if ship.class.id == navpoint_simulation::ShipClassId::Scout && held == 0 {
                        label += " (Reichweite 100 u)";
                    }
                }
            }
            None => label += &format!(" | Container {count} x {:.0}", rig.volume),
        }
        let floating: Vec<(usize, &[CargoStack])> = detached.map_or_else(Vec::new, |out| {
            out.units
                .iter()
                .map(|unit| (unit.berth, unit.cargo.as_slice()))
                .collect()
        });
        let fields = fields(total, count, rig.volume, &cargo.stacks, &floating);
        (label, fields, user.ui_scale)
    });
    if *shown == state && state.is_some() == !panels.is_empty() {
        return;
    }
    for panel in &panels {
        commands.entity(panel).despawn();
    }
    shown.clone_from(&state);
    let Some((label, fields, scale)) = state else {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cargo_fills_the_hull_first_then_the_containers() {
        let food = [CargoStack::new(&FOOD_CARGO, 100.0)];
        let bar = fields(140.0, 2, 30.0, &food, &[]);
        let filled: Vec<f32> = bar
            .iter()
            .map(|field| field.pieces.iter().map(|piece| piece.0).sum())
            .collect();
        assert_eq!(filled, [80.0, 20.0, 0.0]);
    }

    #[test]
    fn detached_fields_show_the_floating_load_at_their_berth() {
        let hull = [CargoStack::new(&FOOD_CARGO, 80.0)];
        let floating = [CargoStack::new(&ORE_CARGO, 10.0)];
        let bar = fields(140.0, 2, 30.0, &hull, &[(1, &floating)]);
        assert!(!bar[0].detached && !bar[1].detached && bar[2].detached);
        assert_eq!(bar[2].pieces, [(20.0, colour(&floating[0]))]);
    }
}

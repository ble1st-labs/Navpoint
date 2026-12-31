//! Building next to a builder: what is chosen and ordered there, the goods it
//! still needs and the way into a finished ship.  Changes go through
//! [`SimulationCommand`]s; the rules are in `navpoint_simulation`.

use bevy::prelude::*;
use navpoint_simulation::{
    BUILD_GOODS, BuildPhase, BuildProduct, BuildSite, CARGO_CLASSES, CargoClassDefinition,
    CargoHold, CommandError, CommandSuccess, Construction, ConstructionError, DockKind,
    MaterialSource, ShipChangeError, ShipState, SimulationCommand, TerminalStocks, TestSector,
    boardable, builder_near, cargo_aboard, products, queue_command,
};

use crate::{
    AppScreen,
    actions::{CommandFeedback, M2Action},
    hud,
    settings_store::UserSettings,
};

/// Distance of the panel from the upper edge.
const TOP: f32 = 8.0;
/// Distance to the status panel on the left and the action buttons on the
/// right, between which the panel stands.
const CLEARANCE: f32 = 6.0;
/// Width of its text, and of two buttons side by side.
const TEXT_WIDTH: f32 = 244.0;
const BUTTONS_WIDTH: f32 = 2.0 * hud::ACTION_BUTTON_WIDTH + hud::PANEL_GAP;
/// The building goods as the panel calls them, in the order of
/// [`BUILD_GOODS`].
const GOODS_SHORT: [&str; 4] = ["Rumpf", "Strukt", "Elektr", "Zellen"];

/// What the next order is for.
#[derive(Resource, Default)]
pub(crate) struct BuildSelection {
    product: Option<BuildProduct>,
}

/// The builder next to the flown ship.
struct Yard {
    kind: DockKind,
    /// Its building sites, by dock.
    sites: Vec<BuildSite>,
}

/// What the keys and buttons work on right now.
struct Situation {
    player: Entity,
    yard: Option<Yard>,
    /// A ship of one's own which is coupled and can be boarded.
    partner: Option<Entity>,
}

impl Situation {
    fn read(world: &mut World) -> Option<Self> {
        let sector = world.get_resource::<TestSector>()?;
        let (player, here) = (sector.player, sector.id);
        let yard = builder_near(world, player).map(|(kind, position)| {
            let mut sites =
                world
                    .get_resource::<Construction>()
                    .map_or_else(Vec::new, |construction| {
                        construction
                            .sites
                            .iter()
                            .filter(|site| {
                                site.builder == kind
                                    && site.sector == here
                                    && site.builder_position == position
                            })
                            .copied()
                            .collect()
                    });
            sites.sort_by_key(|site| site.slot);
            Yard { kind, sites }
        });
        Some(Self {
            player,
            yard,
            partner: boardable(world, player),
        })
    }
}

impl Yard {
    /// The product the panel shows: the chosen one if this builder makes it,
    /// else its first.
    fn product(&self, selection: &BuildSelection) -> Option<BuildProduct> {
        let list = products(self.kind);
        selection
            .product
            .filter(|product| list.contains(product))
            .or_else(|| list.first().copied())
    }

    /// The order which takes goods or is cancelled: the first of the chosen
    /// product, else the first of all.
    fn open_order(&self, selection: &BuildSelection) -> Option<BuildSite> {
        first_of(
            self.sites
                .iter()
                .filter(|site| site.phase == BuildPhase::Collecting),
            self.product(selection),
        )
    }

    /// The finished ship which is taken over, one on its way last.
    fn finished(&self, selection: &BuildSelection) -> Option<BuildSite> {
        let ready = || self.sites.iter().filter(|s| s.finished_ship().is_some());
        let towed = |site: &&BuildSite| matches!(site.phase, BuildPhase::Towing { .. });
        let product = self.product(selection);
        first_of(ready().filter(|site| !towed(site)), product)
            .or_else(|| first_of(ready(), product))
    }
}

fn first_of<'a>(
    sites: impl Iterator<Item = &'a BuildSite> + Clone,
    product: Option<BuildProduct>,
) -> Option<BuildSite> {
    sites
        .clone()
        .find(|site| Some(site.product) == product)
        .or_else(|| sites.clone().next())
        .copied()
}

fn good_class(index: usize) -> Option<&'static CargoClassDefinition> {
    CARGO_CLASSES
        .iter()
        .copied()
        .find(|class| class.id == BUILD_GOODS[index])
}

fn quantities(hold: &CargoHold) -> [u32; 4] {
    core::array::from_fn(|i| good_class(i).map_or(0, |class| hold.quantity(class).floor() as u32))
}

/// What lies in the terminal of `builder` in the current sector.
fn stock_of(world: &World, builder: DockKind) -> [u32; 4] {
    let Some(sector) = world.get_resource::<TestSector>() else {
        return [0; 4];
    };
    let mut hold = CargoHold::unlimited();
    if let Some(stacks) = world
        .get_resource::<TerminalStocks>()
        .and_then(|stocks| stocks.stocks.get(&TerminalStocks::key(sector.id, builder)))
    {
        hold.stacks = stacks.clone();
    }
    quantities(&hold)
}

fn aboard(world: &mut World, ship: Entity) -> [u32; 4] {
    cargo_aboard(world, ship).map_or([0; 4], |hold| quantities(&hold))
}

fn kind_of(product: BuildProduct) -> &'static str {
    match product {
        BuildProduct::Ship(_) => "Schiff",
        BuildProduct::Station(_) => "Station",
    }
}

fn goods_line(quantities: [u32; 4]) -> String {
    quantities.map(|n| n.to_string()).join(" / ")
}

/// Name of the dock or delivery berth of a site.
fn place(site: &BuildSite) -> &'static str {
    let spec = site.builder.spec();
    let slot = usize::from(site.slot);
    spec.docks
        .get(slot)
        .map(|dock| dock.name)
        .or_else(|| spec.delivery.get(slot - spec.docks.len()).map(|b| b.name))
        .unwrap_or("?")
}

fn state_of(site: &BuildSite) -> String {
    match site.phase {
        BuildPhase::Collecting => {
            let required = site.required();
            let parts: [String; 4] =
                core::array::from_fn(|i| format!("{}/{}", site.delivered[i], required[i]));
            format!("sammelt: {}", parts.join("  "))
        }
        BuildPhase::Building { ticks } => {
            let left = site.total_ticks().saturating_sub(ticks).div_ceil(60);
            format!(
                "im Bau {:.0} % (noch {left} s)",
                (site.progress() * 100.0).floor()
            )
        }
        BuildPhase::Towing { berth, .. } => {
            let name = site
                .builder
                .spec()
                .delivery
                .get(usize::from(berth))
                .map_or("?", |berth| berth.name);
            format!("fertig, verholt nach {name}")
        }
        BuildPhase::Holding | BuildPhase::Parked { .. } => "ABHOLBEREIT (Eingabe)".to_string(),
    }
}

/// The text of the panel; `None` hides it.
fn describe(world: &mut World) -> Option<String> {
    let situation = Situation::read(world)?;
    let mut lines = Vec::new();
    if let Some(partner) = situation.partner {
        let name = world
            .get::<ShipState>(partner)
            .map_or("?", |state| BuildProduct::Ship(state.class.id).name());
        lines.push(format!("EIGENES SCHIFF GEKOPPELT: {name}"));
    }
    if let Some(yard) = &situation.yard {
        let selection = world.get_resource::<BuildSelection>()?;
        let product = yard.product(selection)?;
        let open = yard.open_order(selection).map(|site| site.slot);
        let docks = yard.kind.spec().docks;
        lines.push(format!("BAUEN: {}", yard.kind.name()));
        let (cost, seconds) = product.cost()?;
        lines.push(format!("Wahl (7): {}", product.name()));
        lines.push(format!("  {}, Bauzeit {seconds} s", kind_of(product)));
        lines.push(format!("Material: {}", GOODS_SHORT.join("/")));
        lines.push(format!("Braucht:  {}", goods_line(cost)));
        lines.push(format!(
            "An Bord:  {}",
            goods_line(aboard(world, situation.player))
        ));
        lines.push(format!(
            "Lager:    {}",
            goods_line(stock_of(world, yard.kind))
        ));
        let line = |site: &BuildSite| {
            let marker = if open == Some(site.slot) { ">" } else { " " };
            format!(
                "{marker}{}: {}\n   {}",
                place(site),
                site.product.name(),
                state_of(site)
            )
        };
        for (slot, dock) in docks.iter().enumerate() {
            match yard.sites.iter().find(|s| usize::from(s.slot) == slot) {
                Some(site) => lines.push(line(site)),
                None => lines.push(format!(" {}: frei", dock.name)),
            }
        }
        lines.extend(
            yard.sites
                .iter()
                .filter(|s| usize::from(s.slot) >= docks.len())
                .map(line),
        );
    }
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// Handle one of the building keys or buttons.
pub(crate) fn perform(world: &mut World, action: M2Action) {
    world.init_resource::<CommandFeedback>();
    world.init_resource::<BuildSelection>();
    let Some(situation) = Situation::read(world) else {
        return;
    };
    let ship = situation.player;
    if action == M2Action::ShipConfirm {
        // Coupling to a ship is the clearer wish of the two.
        if let Some(partner) = situation.partner {
            queue_command(world, SimulationCommand::BoardShip { ship, partner });
            return;
        }
        let selection = world.resource::<BuildSelection>();
        let finished = situation.yard.as_ref().and_then(|yard| {
            let site = yard.finished(selection)?;
            Some((yard.kind, site.slot))
        });
        match finished {
            Some((builder, slot)) => queue_command(
                world,
                SimulationCommand::TakeOverShip {
                    ship,
                    builder,
                    slot,
                },
            ),
            None => refuse(world, "SCHIFF: hier wartet kein eigenes Schiff"),
        }
        return;
    }
    let Some(yard) = situation.yard else {
        refuse(world, "BAU: kein Bauender in Reichweite");
        return;
    };
    let builder = yard.kind;
    let selection = world.resource::<BuildSelection>();
    let Some(product) = yard.product(selection) else {
        return;
    };
    let open = yard.open_order(selection);
    match action {
        M2Action::BuildProduct => {
            let list = products(builder);
            let at = list.iter().position(|&p| p == product).unwrap_or(0);
            world.resource_mut::<BuildSelection>().product = Some(list[(at + 1) % list.len()]);
        }
        M2Action::BuildOrder => queue_command(
            world,
            SimulationCommand::OrderBuild {
                ship,
                builder,
                product,
            },
        ),
        M2Action::BuildDeliver => {
            let Some(site) = open else {
                refuse(world, "BAU: kein Auftrag sammelt Material");
                return;
            };
            // The terminal first, then the hold for what it lacks.
            let stock = stock_of(world, builder);
            let held = aboard(world, ship);
            let missing = site.missing();
            let from_stock = (0..4).any(|i| missing[i].min(stock[i]) > 0);
            let from_ship = (0..4).any(|i| missing[i].saturating_sub(stock[i]).min(held[i]) > 0);
            let deliver = |source| SimulationCommand::DeliverBuildMaterial {
                ship,
                builder,
                slot: site.slot,
                source,
            };
            if from_stock {
                queue_command(world, deliver(MaterialSource::Stock));
            }
            // With nothing anywhere the hold is asked all the same: the
            // answer says so.
            if from_ship || !from_stock {
                queue_command(world, deliver(MaterialSource::Ship));
            }
        }
        M2Action::BuildCancel => match open {
            Some(site) => queue_command(
                world,
                SimulationCommand::CancelBuild {
                    ship,
                    builder,
                    slot: site.slot,
                },
            ),
            None => refuse(world, "BAU: kein Auftrag laesst sich abbrechen"),
        },
        _ => {}
    }
}

fn refuse(world: &mut World, message: &str) {
    world.resource_mut::<CommandFeedback>().last_error = Some(message.to_string());
}

/// The HUD line for the outcome of a building or ship command; `None` for all
/// other commands.  `Err` carries a refusal.
pub(crate) fn message(
    command: &SimulationCommand,
    result: &Result<CommandSuccess, CommandError>,
) -> Option<Result<String, String>> {
    if !matches!(
        command,
        SimulationCommand::OrderBuild { .. }
            | SimulationCommand::DeliverBuildMaterial { .. }
            | SimulationCommand::CancelBuild { .. }
            | SimulationCommand::TakeOverShip { .. }
            | SimulationCommand::BoardShip { .. }
    ) {
        return None;
    }
    Some(match result {
        Ok(success) => Ok(match success {
            CommandSuccess::BuildOrdered(_) => "BAU: Auftrag angenommen",
            CommandSuccess::BuildMaterialDelivered { complete: true } => {
                "BAU: Material vollstaendig, Bau beginnt"
            }
            CommandSuccess::BuildMaterialDelivered { complete: false } => "BAU: Material geliefert",
            CommandSuccess::BuildCancelled => "BAU: Auftrag abgebrochen, Material zurueck",
            _ => "SCHIFF: gewechselt",
        }
        .to_string()),
        Err(CommandError::Construction(error)) => Err(format!("BAU: {}", construction(*error))),
        Err(CommandError::ShipChange(error)) => Err(format!("SCHIFF: {}", ship_change(*error))),
        Err(error) => Err(format!("BAU: {error:?}")),
    })
}

fn construction(error: ConstructionError) -> &'static str {
    match error {
        ConstructionError::UnknownShip => "unbekanntes Schiff",
        ConstructionError::NoBuilder => "kein Bauender in diesem Sektor",
        ConstructionError::OutOfRange => "zu weit entfernt",
        ConstructionError::CannotBuild => "das wird hier nicht gebaut",
        ConstructionError::SlotBusy => "kein passendes Dock frei",
        ConstructionError::AlreadyExists => "diese Station gibt es im Sektor schon",
        ConstructionError::BayOccupied => "die Deckbucht ist belegt",
        ConstructionError::NoSite => "kein freier Bauplatz",
        ConstructionError::NotPlanetSector => "Handelszentrum nur in Sektoren mit Planet",
        ConstructionError::NoOrder => "kein Auftrag in diesem Dock",
        ConstructionError::NotCollecting => "der Bau hat schon begonnen",
        ConstructionError::NothingToDeliver => "nichts Passendes an Bord oder im Lager",
        ConstructionError::NoRoom => "kein Platz fuer das Material an Bord",
    }
}

fn ship_change(error: ShipChangeError) -> &'static str {
    match error {
        ShipChangeError::NotFlown => "nur vom gesteuerten Schiff aus",
        ShipChangeError::NotFree => "erst ablegen und entkoppeln",
        ShipChangeError::Builder(error) => construction(error),
        ShipChangeError::NothingFinished => "noch nicht fertig",
        ShipChangeError::Moving => "wird noch verholt",
        ShipChangeError::NotCoupled => "nicht gekoppelt",
        ShipChangeError::NotOwn => "das ist nicht dein Schiff",
    }
}

#[derive(Component)]
pub(crate) struct BuildPanel;

#[derive(Component)]
pub(crate) struct BuildText;

/// The buttons which need a builder.
#[derive(Component)]
pub(crate) struct BuildButtons;

/// The button which takes a ship, and only then there.
#[derive(Component)]
pub(crate) struct ConfirmButtons;

pub(crate) fn root_node(scale: f32) -> Node {
    Node {
        display: Display::None,
        position_type: PositionType::Absolute,
        left: px((hud::UI_MARGIN + hud::HUD_WIDTH + CLEARANCE) * scale),
        right: px((hud::UI_MARGIN + hud::ACTION_WIDTH + CLEARANCE) * scale),
        top: px(TOP * scale),
        justify_content: JustifyContent::Center,
        ..default()
    }
}

pub(crate) fn button_row(scale: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Row,
        flex_wrap: FlexWrap::Wrap,
        justify_content: JustifyContent::Center,
        column_gap: px(hud::PANEL_GAP),
        row_gap: px(hud::PANEL_GAP),
        max_width: px(BUTTONS_WIDTH * scale),
        ..default()
    }
}

pub(crate) fn spawn_build_panel(mut commands: Commands, user: Res<UserSettings>) {
    let scale = hud::scaled(user.ui_scale);
    commands.spawn((
        BuildPanel,
        root_node(scale),
        Pickable::IGNORE,
        ZIndex(3),
        children![(
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(hud::PANEL_GAP),
                padding: UiRect::all(px(6.0)),
                border_radius: BorderRadius::all(px(8.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.055, 0.09, 0.85)),
            Pickable::IGNORE,
            children![
                (
                    Node {
                        max_width: px(TEXT_WIDTH * scale),
                        ..default()
                    },
                    Pickable::IGNORE,
                    children![(BuildText, hud::text("", 10.0, scale, Justify::Left))],
                ),
                (
                    BuildButtons,
                    button_row(scale),
                    Pickable::IGNORE,
                    children![
                        hud::action_button(M2Action::BuildProduct, "PRODUKT 7", scale, false),
                        hud::action_button(M2Action::BuildOrder, "AUFTRAG 8", scale, false),
                        hud::action_button(M2Action::BuildDeliver, "LIEFERN 9", scale, false),
                        hud::action_button(M2Action::BuildCancel, "ABBRUCH 0", scale, false),
                    ],
                ),
                (
                    ConfirmButtons,
                    button_row(scale),
                    Pickable::IGNORE,
                    children![hud::action_button(
                        M2Action::ShipConfirm,
                        "UEBERNEHMEN",
                        scale,
                        false
                    )],
                ),
            ],
        )],
    ));
}

fn shown(node: &mut Mut<Node>, show: bool) {
    let display = if show { Display::Flex } else { Display::None };
    if node.display != display {
        node.display = display;
    }
}

/// Show the panel next to a builder or a coupled ship of one's own.
pub(crate) fn update_build_panel(world: &mut World) {
    world.init_resource::<BuildSelection>();
    // The open order board stands in the same place.
    let in_sector = world
        .get_resource::<AppScreen>()
        .is_none_or(|screen| *screen == AppScreen::Sector)
        && !crate::order_panel::covers(world);
    let label = if in_sector { describe(world) } else { None };
    let (building, confirm, boarding) = match Situation::read(world).filter(|_| in_sector) {
        Some(situation) => {
            let selection = world.resource::<BuildSelection>();
            let finished = situation
                .yard
                .as_ref()
                .is_some_and(|yard| yard.finished(selection).is_some());
            let boarding = situation.partner.is_some();
            (situation.yard.is_some(), finished || boarding, boarding)
        }
        None => (false, false, false),
    };
    let scale = hud::scaled(
        world
            .get_resource::<UserSettings>()
            .map_or(1.0, |user| user.ui_scale),
    );
    let mut panels = world.query_filtered::<&mut Node, With<BuildPanel>>();
    for mut node in panels.iter_mut(world) {
        let mut next = root_node(scale);
        if label.is_some() {
            next.display = Display::Flex;
        }
        if *node != next {
            *node = next;
        }
    }
    let mut rows = world.query_filtered::<&mut Node, With<BuildButtons>>();
    for mut node in rows.iter_mut(world) {
        shown(&mut node, building);
    }
    let mut rows = world.query_filtered::<&mut Node, With<ConfirmButtons>>();
    for mut node in rows.iter_mut(world) {
        shown(&mut node, confirm);
    }
    let caption = if boarding { "UMSTEIGEN" } else { "UEBERNEHMEN" };
    let mut buttons = world.query::<(&M2Action, &Children)>();
    let children = buttons
        .iter(world)
        .filter(|(action, _)| **action == M2Action::ShipConfirm)
        .flat_map(|(_, children)| children.iter())
        .collect::<Vec<_>>();
    for child in children {
        if let Some(mut text) = world.get_mut::<Text>(child)
            && text.as_str() != caption
        {
            **text = caption.to_string();
        }
    }
    let Some(label) = label else {
        return;
    };
    let mut texts = world.query_filtered::<&mut Text, With<BuildText>>();
    for mut text in texts.iter_mut(world) {
        if text.as_str() != label {
            **text = label.clone();
        }
    }
}

#[cfg(test)]
#[path = "build_panel_tests.rs"]
mod tests;

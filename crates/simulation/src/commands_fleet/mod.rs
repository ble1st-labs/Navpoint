//! Befehle für NPC-Schiffe und für die eigenen geparkten Schiffe des Spielers
//! (`docs/orders.md`).
//!
//! [`ShipOrders`] hängt an einem Schiff und enthält Haltung, Warteschlange,
//! Liegeplatz und eine laufende Reaktion.  Alles darin ist gespeicherter
//! Zustand und nennt andere Schiffe über [`ShipOrders::id`] und Stationen über
//! [`StationRef`], nie über eine [`Entity`]: Ein Schiff bekommt beim Wechsel
//! des Sektors eine neue.
//!
//! Die Rangfolge ist Überleben vor Reaktion vor Auftrag: Solange eine
//! [`Reaction`] läuft, ruht die Warteschlange und behält ihren Fortschritt.

pub(crate) mod context;
pub(crate) mod economy;
mod flight;
mod jumps;
mod run;

use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::sectors::{AMBER_SECTOR, BLUE_SECTOR, HOME_SECTOR, SectorStore};
use crate::state::ShipState;
use crate::traffic_control::{StationRef, resolve_station};
use crate::{EscapePodEjected, Freighter, GasScoop, Moored, NpcMiner, NpcShip, TestSector};

pub use economy::{CONTRACT_CARRIER, HaulWork, contract_ship};
pub(crate) use run::advance_fleet;

/// Höchstens so viele Befehle stehen in der Warteschlange eines Schiffs.
pub const MAX_TASKS: usize = 16;
/// So viele Wegpunkte hat eine Patrouille höchstens.
pub const PATROL_POINTS: usize = 4;

/// Wie ein Schiff auf einen Angriff antwortet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stance {
    /// Flieht zur nächsten Station.
    Peaceful,
    /// Schießt zurück und führt den Auftrag weiter.
    Defensive,
    /// Verfolgt innerhalb einer Leine.
    Aggressive,
}

impl Stance {
    pub const ALL: [Self; 3] = [Self::Peaceful, Self::Defensive, Self::Aggressive];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Peaceful => "Friedlich",
            Self::Defensive => "Verteidigen",
            Self::Aggressive => "Aggressiv",
        }
    }
}

/// Ziel eines gespeicherten Befehls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Target {
    /// [`ShipOrders::id`] des Schiffs.
    Ship(u32),
    Station(StationRef),
}

/// Ziel, wie es ein Befehl von außen nennt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TargetRequest {
    Ship(Entity),
    Station(StationRef),
}

/// Die Wegpunkte einer Patrouille; nur die ersten `count` zählen, die übrigen
/// sind null.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PatrolRoute {
    pub points: [Vec3; PATROL_POINTS],
    pub count: u8,
}

impl PatrolRoute {
    /// `None` ohne Punkt oder mit mehr als [`PATROL_POINTS`].
    pub fn new(points: &[Vec3]) -> Option<Self> {
        if points.is_empty() || points.len() > PATROL_POINTS {
            return None;
        }
        let mut route = [Vec3::ZERO; PATROL_POINTS];
        route[..points.len()].copy_from_slice(points);
        Some(Self {
            points: route,
            count: points.len() as u8,
        })
    }

    pub fn points(&self) -> &[Vec3] {
        &self.points[..usize::from(self.count).min(PATROL_POINTS)]
    }
}

/// Ein Befehl; `T` ist [`Target`] im Zustand und [`TargetRequest`] im Auftrag
/// von außen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FleetOrder<T = Target> {
    /// Über die Tore nach `point` und dort halten.
    FlyTo { sector: u32, point: Vec3 },
    /// Leitstelle rufen, Liegeplatz, andocken.
    Dock { station: StationRef },
    /// Position halten, bis ein weiterer Befehl eingereiht wird.
    Wait,
    /// Wegpunkte abfliegen, bis abgerufen.
    Patrol { sector: u32, route: PatrolRoute },
    /// Beim Schützling bleiben, bis abgerufen oder das Ziel weg ist.
    Guard { target: T },
    /// In Formation mitfliegen, bis der Begleitete angekommen ist.
    Escort { target: T },
    /// Auf Waffenreichweite gehen, bis das Ziel zerstört oder verloren ist.
    Attack { target: T },
    /// Zur nächsten Station fliehen.
    Flee,
    /// Eine Frachtfahrt für das Auftragsbrett von `sector`: reservieren, volle
    /// Container holen, liefern, leere mitnehmen.
    Haul { sector: u32 },
    /// Frachtfahrten wiederholen, die dringendste zuerst, bis abgerufen.
    Trade { sector: u32 },
    /// Erz am Asteroiden `asteroid` abbauen und abliefern, bis abgerufen oder
    /// das Feld leer ist.
    Mine { sector: u32, asteroid: u32 },
    /// Gas aus der Wolke `cloud` ansaugen und liefern, bis abgerufen.
    Gas { sector: u32, cloud: u32 },
}

impl<T: Copy> FleetOrder<T> {
    pub fn target(&self) -> Option<T> {
        match *self {
            Self::Guard { target } | Self::Escort { target } | Self::Attack { target } => {
                Some(target)
            }
            _ => None,
        }
    }

    pub fn map_target<U>(self, map: impl FnOnce(T) -> U) -> FleetOrder<U> {
        match self {
            Self::FlyTo { sector, point } => FleetOrder::FlyTo { sector, point },
            Self::Dock { station } => FleetOrder::Dock { station },
            Self::Wait => FleetOrder::Wait,
            Self::Patrol { sector, route } => FleetOrder::Patrol { sector, route },
            Self::Guard { target } => FleetOrder::Guard {
                target: map(target),
            },
            Self::Escort { target } => FleetOrder::Escort {
                target: map(target),
            },
            Self::Attack { target } => FleetOrder::Attack {
                target: map(target),
            },
            Self::Flee => FleetOrder::Flee,
            Self::Haul { sector } => FleetOrder::Haul { sector },
            Self::Trade { sector } => FleetOrder::Trade { sector },
            Self::Mine { sector, asteroid } => FleetOrder::Mine { sector, asteroid },
            Self::Gas { sector, cloud } => FleetOrder::Gas { sector, cloud },
        }
    }
}

/// Wohin ein neuer Befehl in der Warteschlange kommt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderMode {
    /// Er ersetzt alles.
    Replace,
    /// Hinten anstellen.
    Append,
    /// Sofort; der laufende Befehl wird danach fortgesetzt.
    Interrupt,
}

/// Ein eingereihter Befehl samt Fortschritt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Task {
    pub order: FleetOrder,
    /// Nächster Wegpunkt einer Patrouille.  Schürfen und Gas: 0 beim
    /// Sammeln, sonst 1 + Platz der belieferten Station in [`crate::DockKind::ALL`].
    pub step: u32,
    /// Angriff: Das Ziel war schon im selben Sektor.  Eskorte: Der Begleitete
    /// hatte schon einen Befehl.
    pub seen: bool,
    /// Gas: die angefangene Einheit.
    pub buffer: f32,
}

impl Task {
    pub const fn new(order: FleetOrder) -> Self {
        Self {
            order,
            step: 0,
            seen: false,
            buffer: 0.0,
        }
    }
}

/// Wie weit ein Schiff mit seinem Liegeplatz ist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockStage {
    /// Alles belegt: auf einem Halteplatz (`None`: alle voll, am Anflugpunkt).
    Waiting {
        slot: Option<u8>,
    },
    /// Liegeplatz zugewiesen, auf dem Weg zu seinem Anflugpunkt.
    Approach {
        berth: u32,
    },
    /// Unter Leitführung hinein.
    Entering {
        berth: u32,
    },
    Docked {
        berth: u32,
    },
    Leaving {
        berth: u32,
    },
}

impl DockStage {
    /// Der belegte Liegeplatz.
    pub const fn berth(self) -> Option<u32> {
        match self {
            Self::Waiting { .. } => None,
            Self::Approach { berth }
            | Self::Entering { berth }
            | Self::Docked { berth }
            | Self::Leaving { berth } => Some(berth),
        }
    }

    /// Im Liegeplatz oder unterwegs hinein oder heraus: keine Reaktion.
    pub const fn in_berth(self) -> bool {
        matches!(
            self,
            Self::Entering { .. } | Self::Docked { .. } | Self::Leaving { .. }
        )
    }
}

/// Was die Leitstelle einem Schiff zugewiesen hat.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DockState {
    pub station: StationRef,
    pub stage: DockStage,
    /// Reihenfolge der Ankunft am Anflugpunkt: Wer länger wartet, kommt zuerst.
    pub ticket: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReactionKind {
    /// Überleben: wenig Hülle.
    Retreat,
    /// Friedliche Schiffe weichen jedem Angriff aus.
    Flee,
    /// Aggressive Schiffe verfolgen innerhalb ihrer Leine.
    Engage,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reaction {
    pub kind: ReactionKind,
    /// Wen die Verfolgung meint.
    pub target: Option<Target>,
    /// Wo das Schiff beim Beginn war.
    pub anchor: Vec3,
}

/// Befehle eines Schiffs.  Ein Schiff, das nur Ziel eines Befehls ist, trägt
/// sie leer: Dann zählt allein `id`.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct ShipOrders {
    pub id: u32,
    /// Ausdrücklich gewählte Haltung, sonst gilt die des Befehls.
    pub stance: Option<Stance>,
    /// Das Schiff hatte einen Befehl und wartet auf weitere, statt seiner
    /// bisherigen Arbeit nachzugehen.
    pub holds: bool,
    /// Der erste läuft.
    pub tasks: Vec<Task>,
    /// Wo das Schiff ohne Befehl und bei [`FleetOrder::Wait`] steht.
    pub hold: Option<Vec3>,
    pub dock: Option<DockState>,
    pub reaction: Option<Reaction>,
    /// Die laufende Frachtfahrt des ersten [`FleetOrder::Haul`] oder
    /// [`FleetOrder::Trade`] in der Warteschlange.
    pub haul: Option<Box<HaulWork>>,
}

impl ShipOrders {
    pub const fn new(id: u32) -> Self {
        Self {
            id,
            stance: None,
            holds: false,
            tasks: Vec::new(),
            hold: None,
            dock: None,
            reaction: None,
            haul: None,
        }
    }

    /// Ob die Befehle das Schiff fliegen, nicht Pilot, Händler oder Schürfer.
    pub fn controls(&self) -> bool {
        self.holds
            || !self.tasks.is_empty()
            || self.reaction.is_some()
            || self.dock.is_some()
            || self.at_terminal()
    }

    /// Am Frachtterminal oder auf dem geraden Stück davor: keine Reaktion, und
    /// das Schiff fährt auch ohne Befehl noch aus.
    pub fn at_terminal(&self) -> bool {
        self.haul.as_deref().is_some_and(HaulWork::at_terminal)
    }

    /// Die geltende Haltung; `None` ohne Befehl und Wahl.
    pub fn effective_stance(&self, miner: bool) -> Option<Stance> {
        if self.stance.is_some() {
            return self.stance;
        }
        if !self.controls() {
            return None;
        }
        Some(match self.tasks.first().map(|task| task.order) {
            Some(
                FleetOrder::Patrol { .. } | FleetOrder::Guard { .. } | FleetOrder::Escort { .. },
            ) => Stance::Aggressive,
            Some(FleetOrder::Mine { .. } | FleetOrder::Gas { .. }) => Stance::Peaceful,
            Some(FleetOrder::Haul { .. } | FleetOrder::Trade { .. }) => Stance::Defensive,
            _ if miner => Stance::Peaceful,
            _ => Stance::Defensive,
        })
    }

    /// Alles fallen lassen; die Nummer bleibt.
    pub(crate) fn stand_down(&mut self) {
        *self = Self::new(self.id);
    }
}

/// Nächste Schiffsnummer und nächste Wartenummer.  Teil des Spielstands.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct FleetCounter {
    pub next_ship: u32,
    pub next_ticket: u32,
}

impl Default for FleetCounter {
    fn default() -> Self {
        Self {
            next_ship: 1,
            next_ticket: 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FleetError {
    /// Weder NPC-Schiff noch eigenes geparktes Schiff; Frachter gehören dem
    /// Auftragsbrett.
    NotCommandable,
    /// Das Ziel gibt es nicht oder passt nicht zum Befehl.
    UnknownTarget,
    /// Der Sektor ist über keine Tore erreichbar.
    NoRoute,
    /// Punkte oder Wegpunkte sind unbrauchbar.
    InvalidOrder,
    QueueFull,
    /// Dem Schiff fehlt für den Befehl die Ausrüstung.
    MissingEquipment,
}

/// Was ein Befehl über die [`crate::CommandQueue`] tut.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FleetAction {
    Order {
        order: FleetOrder<TargetRequest>,
        mode: OrderMode,
    },
    /// `None`: wieder die Haltung des Befehls.
    Stance(Option<Stance>),
    /// Alle Befehle abrufen.  NPCs gehen wieder ihrer Arbeit nach.
    Release,
}

/// Ob die Befehle dieses Schiff fliegen.
pub fn under_orders(world: &World, ship: Entity) -> bool {
    world
        .get::<ShipOrders>(ship)
        .is_some_and(ShipOrders::controls)
}

/// Die Nummer des Schiffs, neu vergeben, falls es noch keine hat.
pub fn tag_ship(world: &mut World, ship: Entity) -> u32 {
    if let Some(orders) = world.get::<ShipOrders>(ship) {
        return orders.id;
    }
    let mut counter = world.get_resource_or_init::<FleetCounter>();
    let id = counter.next_ship;
    counter.next_ship += 1;
    world.entity_mut(ship).insert(ShipOrders::new(id));
    id
}

/// Ob `ship` Befehle annimmt.
pub fn commandable(world: &World, ship: Entity) -> bool {
    let flown = world
        .get_resource::<TestSector>()
        .is_some_and(|sector| sector.player == ship);
    !flown
        && world.get::<ShipState>(ship).is_some()
        && world.get::<EscapePodEjected>(ship).is_none()
        // Frachter fliegen für das Auftragsbrett, siehe `haulers`.
        && world.get::<Freighter>(ship).is_none()
        && (world.get::<NpcShip>(ship).is_some() || world.get::<Moored>(ship).is_some())
}

fn reachable(sector: u32) -> bool {
    [HOME_SECTOR, BLUE_SECTOR, AMBER_SECTOR].contains(&sector)
}

fn check_order(
    world: &mut World,
    ship: Entity,
    order: FleetOrder<TargetRequest>,
) -> Result<(), FleetError> {
    match order {
        FleetOrder::FlyTo { sector, point } => {
            if !reachable(sector) {
                return Err(FleetError::NoRoute);
            }
            if !point.is_finite() {
                return Err(FleetError::InvalidOrder);
            }
        }
        FleetOrder::Patrol { sector, route } => {
            if !reachable(sector) {
                return Err(FleetError::NoRoute);
            }
            if route.count == 0
                || usize::from(route.count) > PATROL_POINTS
                || !route.points.iter().all(|point| point.is_finite())
            {
                return Err(FleetError::InvalidOrder);
            }
        }
        FleetOrder::Dock { station } => {
            if !reachable(station.sector) {
                return Err(FleetError::NoRoute);
            }
            if resolve_station(world, station).is_none() {
                return Err(FleetError::UnknownTarget);
            }
        }
        FleetOrder::Wait | FleetOrder::Flee => {}
        FleetOrder::Haul { sector }
        | FleetOrder::Trade { sector }
        | FleetOrder::Mine { sector, .. }
        | FleetOrder::Gas { sector, .. } => {
            if !reachable(sector) {
                return Err(FleetError::NoRoute);
            }
            economy::check_order(world, ship, order)?;
        }
        FleetOrder::Guard { target }
        | FleetOrder::Attack { target }
        | FleetOrder::Escort { target } => match target {
            TargetRequest::Ship(other) => {
                if other == ship || world.get::<ShipState>(other).is_none() {
                    return Err(FleetError::UnknownTarget);
                }
            }
            TargetRequest::Station(station) => {
                if matches!(order, FleetOrder::Escort { .. })
                    || resolve_station(world, station).is_none()
                {
                    return Err(FleetError::UnknownTarget);
                }
            }
        },
    }
    Ok(())
}

/// Reihe `order` für `ship` ein.
pub fn issue_order(
    world: &mut World,
    ship: Entity,
    order: FleetOrder<TargetRequest>,
    mode: OrderMode,
) -> Result<(), FleetError> {
    if !commandable(world, ship) {
        return Err(FleetError::NotCommandable);
    }
    check_order(world, ship, order)?;
    let queued = world
        .get::<ShipOrders>(ship)
        .map_or(0, |orders| orders.tasks.len());
    if mode != OrderMode::Replace && queued >= MAX_TASKS {
        return Err(FleetError::QueueFull);
    }
    tag_ship(world, ship);
    let order = order.map_target(|target| match target {
        TargetRequest::Ship(other) => Target::Ship(tag_ship(world, other)),
        TargetRequest::Station(station) => Target::Station(station),
    });
    let mut orders = world
        .get_mut::<ShipOrders>(ship)
        .ok_or(FleetError::NotCommandable)?;
    let task = Task::new(order);
    let gas = matches!(order, FleetOrder::Gas { .. });
    match mode {
        OrderMode::Replace => {
            orders.tasks = vec![task];
            orders.reaction = None;
            orders.hold = None;
        }
        OrderMode::Append => orders.tasks.push(task),
        OrderMode::Interrupt => {
            orders.tasks.insert(0, task);
            orders.hold = None;
        }
    }
    orders.holds = true;
    // The order runs the scoop now.
    if gas {
        world.entity_mut(ship).remove::<GasScoop>();
    }
    Ok(())
}

/// Wähle die Haltung von `ship`.
pub fn set_stance(
    world: &mut World,
    ship: Entity,
    stance: Option<Stance>,
) -> Result<(), FleetError> {
    if !commandable(world, ship) {
        return Err(FleetError::NotCommandable);
    }
    tag_ship(world, ship);
    let mut orders = world
        .get_mut::<ShipOrders>(ship)
        .ok_or(FleetError::NotCommandable)?;
    orders.stance = stance;
    Ok(())
}

/// Rufe alle Befehle ab.  Ein NPC verlässt seinen Liegeplatz und arbeitet
/// weiter, ein eigenes Schiff bleibt angedockt liegen.
pub fn release_ship(world: &mut World, ship: Entity) -> Result<(), FleetError> {
    if !commandable(world, ship) {
        return Err(FleetError::NotCommandable);
    }
    let npc = world.get::<Moored>(ship).is_none();
    let miner = world.get::<NpcMiner>(ship).is_some();
    let armed = world
        .get::<ShipOrders>(ship)
        .is_some_and(|orders| orders.effective_stance(miner).is_some());
    if armed {
        crate::combat_orders::hold_fire(world, ship);
    }
    let Some(mut orders) = world.get_mut::<ShipOrders>(ship) else {
        return Ok(());
    };
    let dock = orders.dock;
    // Wer am Terminal steht, fährt erst aus.
    let haul = orders.haul.take().filter(|haul| haul.at_terminal());
    orders.stand_down();
    orders.haul = haul;
    orders.dock = dock.and_then(|mut dock| {
        match dock.stage {
            DockStage::Waiting { .. } | DockStage::Approach { .. } => return None,
            DockStage::Entering { berth } | DockStage::Docked { berth } if npc => {
                dock.stage = DockStage::Leaving { berth };
            }
            _ => {}
        }
        Some(dock)
    });
    Ok(())
}

/// Führe eine [`FleetAction`] aus der Warteschlange aus.
pub(crate) fn execute(
    world: &mut World,
    ship: Entity,
    action: FleetAction,
) -> Result<(), FleetError> {
    match action {
        FleetAction::Order { order, mode } => issue_order(world, ship, order, mode),
        FleetAction::Stance(stance) => set_stance(world, ship, stance),
        FleetAction::Release => release_ship(world, ship),
    }
}

/// Die Befehle aller Schiffe in nicht geladenen Sektoren.
pub fn stored_orders(world: &World) -> Vec<(u32, usize, &ShipOrders)> {
    world
        .get_resource::<SectorStore>()
        .map_or_else(Vec::new, |store| {
            store
                .sectors
                .values()
                .flat_map(|sector| {
                    sector
                        .npcs
                        .iter()
                        .enumerate()
                        .filter_map(|(index, npc)| Some((sector.id, index, npc.fleet.as_deref()?)))
                })
                .collect()
        })
}

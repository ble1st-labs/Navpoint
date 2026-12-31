//! Die Befehle der Wirtschaft (`docs/orders.md` §4): Frachtfahrt, Handel,
//! Schürfen und Gas sammeln.
//!
//! Frachtfahrt und Handel fahren wie ein Frachter ([`crate::haulers`]): Das
//! Schiff nimmt Aufträge vom Brett, hält vor dem Frachtterminal und tauscht
//! Container.  Der Fortschritt steht als [`HaulWork`] in seinen Befehlen; auf
//! dem Brett nennt [`Carrier::Hauler`] das Schiff mit [`CONTRACT_CARRIER`] und
//! seiner Nummer.  Verliert ein Schiff seine Fahrt, gehen nicht geladene
//! Aufträge zurück, geladene entfallen und die Ware bleibt in den Containern.
//!
//! Schürfen und Gas brauchen nur den Schritt des Befehls: Was an Bord ist,
//! sagt den Rest.

use std::collections::BTreeSet;

use bevy_ecs::entity_disabling::Disabled;
use bevy_ecs::prelude::*;
use bevy_math::{Quat, Vec3};

use super::context::{Actor, Context, Place};
use super::flight::ARRIVE_RADIUS;
use super::run::{Plan, finish, travel};
use super::{FleetError, FleetOrder, ShipOrders, TargetRequest};
use crate::freight::{FreightContainer, FreightLink, containers_of};
use crate::haulers::{
    AWAY_EXCHANGE_SECONDS, Other, assign, check_orders, depart, exchange, exchange_away,
    finish_moves, frame_of, idle_place, mounted, terminal_spot,
};
use crate::mining::{MINING_LASER_CHARGE_SECONDS, delivery_station};
use crate::orders::{Carrier, OrderBook, OrderState};
use crate::{
    Asteroid, CargoHold, Coupling, DELIVERY_RADIUS, DockKind, GasClouds, HardpointType, Hauler,
    HaulerPhase, Heading, Leg, MiningBeams, ModuleInventory, NpcMiner, ORE_CARGO, Position,
    SectorStore, ShipClassDefinition, ShipClassId, ShipState, SwapMove, TerminalStocks, TestSector,
    delivery_place, economy_sites, emit_ore_mined, free_gas_units, freight_rig, gas_scoop_rate,
    haul_plan, miner_cargo_almost_full, mining_standoff_position, native_size, ore_wanted,
    stock_rule,
};

/// Frachterträger mit diesem Bit sind Schiffe unter Befehl.
pub const CONTRACT_CARRIER: u32 = 1 << 31;
/// So hoch über den Ruheplätzen der Frachter wartet ein Schiff auf Aufträge.
const IDLE_HEIGHT: f32 = 70.0;

/// Die Nummer des Schiffs hinter dem Träger `carrier`, falls es ein Schiff
/// unter Befehl ist.
pub const fn contract_ship(carrier: u32) -> Option<u32> {
    if carrier & CONTRACT_CARRIER != 0 {
        Some(carrier & !CONTRACT_CARRIER)
    } else {
        None
    }
}

/// Eine Frachtfahrt eines befehligten Schiffs, wie [`Hauler`] ohne Schiff.
#[derive(Debug, Clone, PartialEq)]
pub struct HaulWork {
    pub sector: u32,
    pub leg: Leg,
    pub phase: HaulerPhase,
    /// Sekunden: Stillstand eines Tauschs oder seine Zeit in der Ferne.
    pub timer: f32,
    pub source: DockKind,
    pub dest: DockKind,
    /// Die Aufträge der Fahrt, nach Nummer.
    pub orders: Vec<u32>,
    pub moves: Vec<SwapMove>,
}

impl HaulWork {
    pub const fn new(sector: u32) -> Self {
        Self {
            sector,
            leg: Leg::Idle,
            phase: HaulerPhase::Cruise,
            timer: 0.0,
            source: DockKind::Trade,
            dest: DockKind::Trade,
            orders: Vec::new(),
            moves: Vec::new(),
        }
    }

    pub fn at_terminal(&self) -> bool {
        self.phase.at_terminal()
    }

    /// Die Fahrt des Schiffs `id` als Frachter, für die gemeinsame Rechnung.
    fn hauler(&self, id: u32, class: ShipClassId, ship: Option<Entity>) -> Hauler {
        Hauler {
            id: CONTRACT_CARRIER | id,
            sector: self.sector,
            class,
            ship,
            phase: self.phase,
            leg: self.leg,
            timer: self.timer,
            source: self.source,
            dest: self.dest,
            orders: self.orders.clone(),
            moves: self.moves.clone(),
        }
    }
}

impl From<Hauler> for HaulWork {
    fn from(hauler: Hauler) -> Self {
        Self {
            sector: hauler.sector,
            leg: hauler.leg,
            phase: hauler.phase,
            timer: hauler.timer,
            source: hauler.source,
            dest: hauler.dest,
            orders: hauler.orders,
            moves: hauler.moves,
        }
    }
}

fn keep(actor: &mut Actor, hauler: Hauler) {
    actor.orders.haul = Some(Box::new(hauler.into()));
}

// ---------------------------------------------------------------------------
// Annahme
// ---------------------------------------------------------------------------

fn mining_laser(class: &ShipClassDefinition, inventory: &ModuleInventory) -> Vec<(usize, u64)> {
    inventory
        .hardpoints
        .iter()
        .enumerate()
        .filter_map(|(index, hardpoint)| {
            let definition = class
                .hardpoint_definitions
                .get(hardpoint.definition_index)?;
            let id = hardpoint.module_instance_id?;
            let laser = definition.hardpoint_type == HardpointType::Utility
                && inventory
                    .module(id)
                    .is_some_and(|module| module.definition.id == "mining_laser");
            laser.then_some((index, id))
        })
        .collect()
}

/// Ob `ship` die Ausrüstung für den Befehl hat und es sein Ziel gibt.
pub(super) fn check_order(
    world: &mut World,
    ship: Entity,
    order: FleetOrder<TargetRequest>,
) -> Result<(), FleetError> {
    let class = world
        .get::<ShipState>(ship)
        .ok_or(FleetError::NotCommandable)?
        .class;
    match order {
        FleetOrder::Haul { .. } | FleetOrder::Trade { .. } => {
            let size = native_size(class.id);
            if freight_rig(class.id, size).berths.is_empty()
                || mounted(world, ship).iter().any(|(_, c)| c.size != size)
            {
                return Err(FleetError::MissingEquipment);
            }
        }
        FleetOrder::Mine { sector, asteroid } => {
            let armed = world
                .get::<ModuleInventory>(ship)
                .is_some_and(|inventory| !mining_laser(class, inventory).is_empty());
            if !armed {
                return Err(FleetError::MissingEquipment);
            }
            if !rocks(world, sector).iter().any(|rock| rock.id == asteroid) {
                return Err(FleetError::UnknownTarget);
            }
        }
        FleetOrder::Gas { sector, cloud } => {
            if gas_scoop_rate(class.id).is_none() {
                return Err(FleetError::MissingEquipment);
            }
            if world
                .get_resource::<GasClouds>()
                .and_then(|gas| gas.cloud(sector, cloud))
                .is_none()
            {
                return Err(FleetError::UnknownTarget);
            }
        }
        _ => {}
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Fahrten aller Schiffe
// ---------------------------------------------------------------------------

/// Die Fahrten aller Schiffe, geladener und gespeicherter: Nummer, Klasse,
/// Fahrt.
fn works(world: &World) -> Vec<(u32, ShipClassId, &HaulWork)> {
    let live = world.iter_entities().filter_map(|ship| {
        let orders = ship.get::<ShipOrders>()?;
        let class = ship.get::<ShipState>()?.class.id;
        Some((orders.id, class, orders.haul.as_deref()?))
    });
    let stored = world
        .get_resource::<SectorStore>()
        .into_iter()
        .flat_map(|store| store.sectors.values())
        .flat_map(|sector| &sector.npcs)
        .filter_map(|npc| {
            let orders = npc.fleet.as_deref()?;
            Some((orders.id, npc.state.class.id, orders.haul.as_deref()?))
        });
    live.chain(stored).collect()
}

/// Wer mit seiner Fahrt ein Terminal anfliegt, wie ein Frachter.
pub(crate) fn contract_others(world: &World) -> Vec<Other> {
    works(world)
        .into_iter()
        .map(|(id, class, work)| Other::of(&work.hauler(id, class, None)))
        .collect()
}

/// Die Container, die Stationsstrahlen für Fahrten bewegen.
pub(crate) fn contract_moves(world: &World) -> BTreeSet<u32> {
    works(world)
        .into_iter()
        .flat_map(|(.., work)| work.moves.iter().map(|m| m.container))
        .collect()
}

pub(super) fn economy_keys(world: &mut World) -> BTreeSet<(u32, usize)> {
    economy_sites(world)
        .into_iter()
        .map(|(sector, kind)| TerminalStocks::key(sector, kind))
        .collect()
}

/// Wen das Schiff jetzt an einem Terminal belegt, für die nachfolgenden.
pub(super) fn record(context: &mut Context, actor: &Actor) {
    let id = actor.orders.id;
    context
        .terminals
        .retain(|other| other.id != CONTRACT_CARRIER | id);
    if let Some(work) = actor.orders.haul.as_deref() {
        context
            .terminals
            .push(Other::of(&work.hauler(id, actor.class.id, None)));
    }
}

/// Aufträge zurück, deren Schiff sie nicht mehr fährt: abgerufen, ersetzt,
/// zerstört oder vom Spieler übernommen.
pub(super) fn sweep_contracts(world: &mut World) {
    let contract = |state: OrderState| match state {
        OrderState::Assigned(Carrier::Hauler(id)) | OrderState::Underway(Carrier::Hauler(id)) => {
            contract_ship(id)
        }
        _ => None,
    };
    let open = world
        .get_resource::<OrderBook>()
        .is_some_and(|book| book.orders.iter().any(|o| contract(o.state).is_some()));
    if !open {
        return;
    }
    let held = works(world)
        .into_iter()
        .flat_map(|(ship, _, work)| work.orders.iter().map(move |&order| (ship, order)))
        .collect::<BTreeSet<_>>();
    let mut book = world.resource_mut::<OrderBook>();
    book.orders.retain_mut(|order| {
        let lost = contract(order.state).is_some_and(|ship| !held.contains(&(ship, order.id)));
        if lost && matches!(order.state, OrderState::Assigned(_)) {
            order.state = OrderState::Ready;
            return true;
        }
        !lost
    });
}

// ---------------------------------------------------------------------------
// Frachtfahrt und Handel
// ---------------------------------------------------------------------------

/// Eine Fahrt verwerfen, für die kein Befehl mehr da ist.  Am Terminal bleibt
/// sie, bis das Schiff draußen ist.
pub(super) fn settle_work(actor: &mut Actor) {
    let Some(work) = actor.orders.haul.as_deref() else {
        return;
    };
    let wanted = actor.orders.tasks.iter().find_map(|task| match task.order {
        FleetOrder::Haul { sector } | FleetOrder::Trade { sector } => Some(sector),
        _ => None,
    });
    if !work.at_terminal() && wanted != Some(work.sector) {
        actor.orders.haul = None;
    }
}

/// Container, die die Fahrt noch füllen kann.
fn capacity(world: &mut World, actor: &Actor) -> usize {
    let class = actor.class.id;
    let places = freight_rig(class, native_size(class)).berths.len();
    let loaded = match (actor.place, actor.entity) {
        (Place::Stored(index), _) => world
            .get_resource::<SectorStore>()
            .and_then(|store| store.sectors.get(&actor.sector))
            .and_then(|sector| sector.npcs.get(index))
            .map_or(places, |npc| {
                npc.containers
                    .iter()
                    .filter(|c| !c.unit.cargo.is_empty())
                    .count()
            }),
        (_, Some(ship)) => mounted(world, ship)
            .iter()
            .filter(|(_, c)| !c.unit.cargo.is_empty())
            .count(),
        _ => places,
    };
    places.saturating_sub(loaded)
}

/// Ein Takt einer Fahrt abseits des Terminals.
pub(super) fn haul_plan_step(
    world: &mut World,
    context: &mut Context,
    actor: &mut Actor,
    sector: u32,
) -> Plan {
    actor.orders.hold = None;
    if let Some(plan) = travel(actor, sector) {
        return plan;
    }
    if world.get_resource::<OrderBook>().is_none() {
        return Plan::Hold;
    }
    let class = actor.class.id;
    let id = actor.orders.id;
    let mut hauler = actor
        .orders
        .haul
        .as_deref()
        .cloned()
        .unwrap_or_else(|| HaulWork::new(sector))
        .hauler(id, class, actor.entity);
    let stored = matches!(actor.place, Place::Stored(_));
    check_orders(world, &mut hauler, &context.economy, stored);
    let position = actor.body.position;
    if hauler.leg == Leg::Idle {
        let take = capacity(world, actor);
        if take == 0 || !assign(world, &mut hauler, &context.economy, take) {
            let goal = idle_place(world, sector, id, class) + Vec3::Y * IDLE_HEIGHT;
            hauler.phase = HaulerPhase::Wait;
            keep(actor, hauler);
            return Plan::Reach { goal, face: None };
        }
    }
    let kind = hauler.target();
    let station = frame_of(world, sector, kind)
        .filter(|_| context.economy.contains(&TerminalStocks::key(sector, kind)));
    let found =
        station.and_then(|station| Some((station, haul_plan(kind, class, native_size(class))?)));
    let Some((station, plan)) = found else {
        // Die Station steht nicht mehr.
        depart(world, &mut hauler);
        keep(actor, hauler);
        return Plan::Hold;
    };
    let (far, queue, free) = terminal_spot(&hauler, &context.terminals, &station, plan);
    let mut goal = if free { far } else { queue };
    match hauler.phase {
        HaulerPhase::Cruise => {
            if position.distance(goal) <= ARRIVE_RADIUS {
                hauler.phase = HaulerPhase::Wait;
            }
        }
        _ => {
            if free && position.distance(far) <= ARRIVE_RADIUS {
                hauler.phase = HaulerPhase::Turn;
                goal = far;
            } else {
                hauler.phase = if free {
                    HaulerPhase::Cruise
                } else {
                    HaulerPhase::Wait
                };
            }
        }
    }
    keep(actor, hauler);
    Plan::Reach { goal, face: None }
}

/// Die Container eines gespeicherten NPC für `work` als Entitäten an ein
/// Platzhalterschiff hängen und danach zurücknehmen.
fn with_stored_containers(
    world: &mut World,
    sector: u32,
    place: usize,
    work: impl FnOnce(&mut World, Entity),
) {
    let containers = world
        .get_resource_mut::<SectorStore>()
        .and_then(|mut store| {
            let npc = store.sectors.get_mut(&sector)?.npcs.get_mut(place)?;
            Some(std::mem::take(&mut npc.containers))
        });
    let Some(containers) = containers else {
        return;
    };
    let ship = world.spawn_empty().id();
    for mut container in containers {
        container.link = FreightLink::Mounted(ship);
        world.spawn(container);
    }
    work(world, ship);
    let mut back: Vec<FreightContainer> = Vec::new();
    for (entity, mut container) in containers_of(world, ship) {
        container.link = FreightLink::Free;
        back.push(container);
        world.despawn(entity);
    }
    world.despawn(ship);
    if let Some(mut store) = world.get_resource_mut::<SectorStore>()
        && let Some(npc) = store
            .sectors
            .get_mut(&sector)
            .and_then(|sector| sector.npcs.get_mut(place))
    {
        npc.containers = back;
    }
}

fn wrap(angle: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (angle + PI).rem_euclid(TAU) - PI
}

/// Die gerade Ein- und Ausfahrt und der Tausch.
pub(super) fn terminal_plan(world: &mut World, context: &mut Context, actor: &mut Actor) -> Plan {
    let class = actor.class.id;
    let id = actor.orders.id;
    let Some(work) = actor
        .orders
        .haul
        .as_deref()
        .filter(|work| work.sector == actor.sector)
    else {
        actor.orders.haul = None;
        return Plan::Hold;
    };
    let mut hauler = work.hauler(id, class, actor.entity);
    let kind = hauler.target();
    let found = frame_of(world, actor.sector, kind)
        .filter(|_| {
            context
                .economy
                .contains(&TerminalStocks::key(actor.sector, kind))
        })
        .and_then(|station| Some((station, haul_plan(kind, class, native_size(class))?)));
    let Some((station, plan)) = found else {
        hauler.moves.clear();
        depart(world, &mut hauler);
        keep(actor, hauler);
        return Plan::Hold;
    };
    let yaw = wrap(station.yaw + plan.yaw);
    let (far, halt) = (station.world(plan.far), station.world(plan.halt));
    let position = actor.body.position;
    match hauler.phase {
        HaulerPhase::Turn => {
            let nose = actor.body.heading.rotation() * Vec3::NEG_Z;
            let wanted = Quat::from_rotation_y(yaw) * Vec3::NEG_Z;
            if position.distance(far) < 0.01 && nose.dot(wanted) > 0.999_99 {
                actor.body.heading = Heading::new(yaw, 0.0);
                hauler.phase = HaulerPhase::Enter;
            }
        }
        HaulerPhase::Enter if position.distance(halt) < 0.01 => {
            hauler.phase = HaulerPhase::Swap;
            hauler.timer = 0.0;
        }
        // Im geladenen Sektor tauschen die Strahlen, siehe
        // [`advance_exchanges`].
        HaulerPhase::Swap if actor.place != Place::Resident => {
            hauler.timer += context.dt;
            if hauler.timer >= AWAY_EXCHANGE_SECONDS {
                match actor.place {
                    Place::Stored(place) => {
                        with_stored_containers(world, actor.sector, place, |world, ship| {
                            hauler.ship = Some(ship);
                            exchange_away(world, &mut hauler, &station);
                        });
                        hauler.ship = None;
                    }
                    _ => exchange_away(world, &mut hauler, &station),
                }
                hauler.phase = HaulerPhase::Leave;
                hauler.timer = 0.0;
            }
        }
        HaulerPhase::Leave if position.distance(far) < 0.01 => {
            let delivered = hauler.leg == Leg::Dest;
            depart(world, &mut hauler);
            let done = delivered && hauler.leg == Leg::Idle;
            keep(actor, hauler);
            if done {
                end_run(actor);
            }
            // Abgerufen: Das Schiff ist draußen, die Fahrt ist zu Ende.
            settle_work(actor);
            return Plan::Hold;
        }
        _ => {}
    }
    let goal = match hauler.phase {
        HaulerPhase::Turn | HaulerPhase::Leave => far,
        _ => halt,
    };
    keep(actor, hauler);
    Plan::Run { goal, yaw }
}

/// Eine Frachtfahrt ist geliefert: [`FleetOrder::Haul`] ist damit erledigt,
/// Handel sucht die nächste.
fn end_run(actor: &mut Actor) {
    let first = actor.orders.tasks.iter().position(|task| {
        matches!(
            task.order,
            FleetOrder::Haul { .. } | FleetOrder::Trade { .. }
        )
    });
    let Some(index) = first else {
        return;
    };
    if matches!(actor.orders.tasks[index].order, FleetOrder::Haul { .. }) {
        if index == 0 {
            finish(actor);
        } else {
            actor.orders.tasks.remove(index);
        }
        actor.orders.haul = None;
    }
}

/// Ein Takt aller Tausche im geladenen Sektor, nach dem der Frachter: Die
/// Strahlen werden in jedem Takt neu gesetzt.
pub(crate) fn advance_exchanges(world: &mut World, delta: f32) {
    if world.get_resource::<OrderBook>().is_none() {
        return;
    }
    let Some(sector) = world.get_resource::<TestSector>().map(|s| (s.id, s.player)) else {
        return;
    };
    let (sector, player) = sector;
    let mut ships = world
        .query::<(Entity, &ShipOrders, &ShipState, Has<Disabled>)>()
        .iter(world)
        .filter(|(entity, orders, state, hidden)| {
            !hidden
                && *entity != player
                && state.hull > 0.0
                && orders
                    .haul
                    .as_deref()
                    .is_some_and(|work| work.sector == sector && work.phase == HaulerPhase::Swap)
        })
        .map(|(entity, orders, state, _)| (orders.id, entity, state.class.id))
        .collect::<Vec<_>>();
    ships.sort_unstable_by_key(|&(id, ..)| id);
    for (id, ship, class) in ships {
        if world.get::<Coupling>(ship).is_some() {
            continue;
        }
        let Some(mut hauler) = world
            .get::<ShipOrders>(ship)
            .and_then(|orders| orders.haul.as_deref())
            .map(|work| work.hauler(id, class, Some(ship)))
        else {
            continue;
        };
        let Some(station) = frame_of(world, sector, hauler.target()) else {
            continue;
        };
        exchange(world, &mut hauler, &station, delta);
        if let Some(mut orders) = world.get_mut::<ShipOrders>(ship) {
            orders.haul = Some(Box::new(hauler.into()));
        }
    }
}

/// Bevor der Spieler `sector` verlässt: Container zwischen Schiff und Zelle
/// kommen sofort an.
pub(crate) fn settle_contracts(world: &mut World, sector: u32) {
    let ships = world
        .query::<(Entity, &ShipOrders, &ShipState)>()
        .iter(world)
        .filter(|(_, orders, _)| {
            orders
                .haul
                .as_deref()
                .is_some_and(|work| work.sector == sector && work.phase == HaulerPhase::Swap)
        })
        .map(|(entity, orders, state)| (orders.id, entity, state.class.id))
        .collect::<Vec<_>>();
    for (id, ship, class) in ships {
        let Some(mut hauler) = world
            .get::<ShipOrders>(ship)
            .and_then(|orders| orders.haul.as_deref())
            .map(|work| work.hauler(id, class, Some(ship)))
        else {
            continue;
        };
        if let Some(station) = frame_of(world, sector, hauler.target()) {
            finish_moves(world, &mut hauler, &station);
        }
        hauler.timer = 0.0;
        if let Some(mut orders) = world.get_mut::<ShipOrders>(ship) {
            orders.haul = Some(Box::new(hauler.into()));
        }
    }
}

// ---------------------------------------------------------------------------
// Schürfen und Gas
// ---------------------------------------------------------------------------

/// Rumpf und Container des Schiffs als ein Laderaum.
fn cargo(world: &mut World, actor: &Actor) -> Option<CargoHold> {
    match actor.place {
        Place::Stored(index) => world
            .get_resource::<SectorStore>()?
            .sectors
            .get(&actor.sector)?
            .npcs
            .get(index)
            .map(crate::StoredNpc::cargo_aboard),
        _ => crate::cargo_aboard(world, actor.entity?),
    }
}

fn stow(world: &mut World, actor: &Actor, after: &CargoHold) {
    if let Place::Stored(index) = actor.place {
        if let Some(mut store) = world.get_resource_mut::<SectorStore>()
            && let Some(npc) = store
                .sectors
                .get_mut(&actor.sector)
                .and_then(|sector| sector.npcs.get_mut(index))
        {
            npc.stow_cargo(after);
        }
    } else if let Some(ship) = actor.entity {
        crate::stow_cargo(world, ship, after);
    }
}

#[derive(Clone, Copy)]
struct Rock {
    id: u32,
    /// Nur im geladenen Sektor.
    entity: Option<Entity>,
    position: Vec3,
    radius: f32,
    ore: f32,
}

/// Die Asteroiden von `sector`, nach Nummer.
fn rocks(world: &mut World, sector: u32) -> Vec<Rock> {
    let resident = world.get_resource::<TestSector>().map(|s| s.id);
    let mut found = if resident == Some(sector) {
        world
            .query::<(Entity, &Position, &Asteroid)>()
            .iter(world)
            .map(|(entity, position, rock)| Rock {
                id: rock.id as u32,
                entity: Some(entity),
                position: position.0,
                radius: rock.radius,
                ore: rock.ore_remaining,
            })
            .collect()
    } else {
        world
            .get_resource::<SectorStore>()
            .and_then(|store| store.sectors.get(&sector))
            .map_or_else(Vec::new, |stored| {
                stored
                    .asteroids
                    .iter()
                    .map(|rock| Rock {
                        id: rock.id as u32,
                        entity: None,
                        position: rock.position,
                        radius: rock.radius,
                        ore: rock.ore_remaining,
                    })
                    .collect()
            })
    };
    found.sort_by_key(|rock| rock.id);
    found
}

fn station_number(kind: DockKind) -> u32 {
    DockKind::ALL
        .iter()
        .position(|&other| other == kind)
        .map_or(0, |index| index as u32 + 1)
}

fn numbered_station(step: u32) -> Option<DockKind> {
    DockKind::ALL.get(step.checked_sub(1)? as usize).copied()
}

/// Die Station, der der größte Anteil ihres Erzziels fehlt, und alles, was
/// fehlt.
fn neediest_ore(world: &mut World, sector: u32) -> (Option<DockKind>, u32) {
    let mut best: Option<(DockKind, f64)> = None;
    let mut total = 0;
    for kind in DockKind::ALL {
        let Some(rule) = stock_rule(kind, ORE_CARGO.id) else {
            continue;
        };
        let wanted = ore_wanted(world, sector, kind);
        if wanted == 0 {
            continue;
        }
        total += wanted;
        let share = f64::from(wanted) / f64::from(rule.target.max(1));
        if best.is_none_or(|(_, other)| share > other) {
            best = Some((kind, share));
        }
    }
    (best.map(|(kind, _)| kind), total)
}

/// Die Station, zu der sich die Fahrt mit `held` Einheiten lohnt.
fn worth(found: (Option<DockKind>, u32), held: u32) -> Option<DockKind> {
    found.0.filter(|_| held > 0 && found.1 >= held.div_ceil(2))
}

/// Ein Takt der Bergbaustrahlen auf `rock`.
fn extract(world: &mut World, actor: &Actor, rock: Rock, dt: f32) {
    let Some(mut hold) = cargo(world, actor) else {
        return;
    };
    // Takt, Ausbeute und Ladezeit wie beim NPC-Schürfer.
    let mut miner = NpcMiner::default_ore_miner();
    miner.charge_seconds = MINING_LASER_CHARGE_SECONDS;
    let class = actor.class;
    let enable = |inventory: &mut ModuleInventory| {
        for (hardpoint, module) in mining_laser(class, inventory) {
            inventory.hardpoints[hardpoint].enabled = true;
            if let Some(module) = inventory
                .modules
                .iter_mut()
                .find(|other| other.instance_id == module)
            {
                module.active = true;
            }
        }
    };
    let (position, heading) = (actor.body.position, actor.body.heading);
    let mut ore = rock.ore;
    let entity = actor.entity.filter(|_| actor.place == Place::Resident);
    let added = if let Place::Stored(index) = actor.place {
        let Some(mut store) = world.get_resource_mut::<SectorStore>() else {
            return;
        };
        let Some(npc) = store
            .sectors
            .get_mut(&actor.sector)
            .and_then(|sector| sector.npcs.get_mut(index))
        else {
            return;
        };
        enable(&mut npc.modules);
        crate::mining::step_mining_extraction(
            &mut miner,
            class,
            &mut npc.modules,
            &mut hold,
            &[],
            position,
            heading,
            rock.position,
            rock.radius,
            &mut ore,
            dt,
        )
        .1
    } else {
        let Some(ship) = actor.entity else {
            return;
        };
        let Some(mut inventory) = world.get::<ModuleInventory>(ship).cloned() else {
            return;
        };
        enable(&mut inventory);
        let before = world
            .get::<MiningBeams>(ship)
            .map(|beams| beams.beams.clone())
            .unwrap_or_default();
        let (beams, added) = crate::mining::step_mining_extraction(
            &mut miner,
            class,
            &mut inventory,
            &mut hold,
            &before,
            position,
            heading,
            rock.position,
            rock.radius,
            &mut ore,
            dt,
        );
        world.entity_mut(ship).insert(inventory);
        if entity.is_some() {
            world.entity_mut(ship).insert(MiningBeams { beams });
        }
        added
    };
    if added <= 0.0 {
        return;
    }
    stow(world, actor, &hold);
    if let Some(rock_entity) = rock.entity {
        if let Some(mut asteroid) = world.get_mut::<Asteroid>(rock_entity) {
            asteroid.ore_remaining = ore;
        }
    } else if let Some(mut store) = world.get_resource_mut::<SectorStore>()
        && let Some(stored) = store.sectors.get_mut(&actor.sector)
        && let Some(asteroid) = stored
            .asteroids
            .iter_mut()
            .find(|other| other.id as u32 == rock.id)
    {
        asteroid.ore_remaining = ore;
    }
    if let Some(ship) = entity {
        emit_ore_mined(world, ship, rock.id as usize, actor.sector, added);
    }
}

pub(super) fn mine_step(
    world: &mut World,
    context: &mut Context,
    actor: &mut Actor,
    sector: u32,
    asteroid: u32,
) -> Plan {
    actor.orders.hold = None;
    if let Some(plan) = travel(actor, sector) {
        return plan;
    }
    let (Some(mut task), Some(mut hold)) =
        (actor.orders.tasks.first().copied(), cargo(world, actor))
    else {
        return Plan::Hold;
    };
    let held = hold.quantity(&ORE_CARGO).floor() as u32;
    let position = actor.body.position;
    let plan = if let Some(kind) = numbered_station(task.step) {
        match delivery_station(world, sector, kind) {
            None => {
                task.step = 0;
                Plan::Hold
            }
            Some(station) => {
                let place = delivery_place(&station);
                if position.distance(place) > DELIVERY_RADIUS {
                    Plan::Reach {
                        goal: place,
                        face: None,
                    }
                } else {
                    let units = held.min(ore_wanted(world, sector, kind));
                    if units > 0 && hold.remove(&ORE_CARGO, units as f32).is_ok() {
                        world
                            .get_resource_or_init::<TerminalStocks>()
                            .put(sector, kind, &ORE_CARGO, units);
                        stow(world, actor, &hold);
                    }
                    task.step = match neediest_ore(world, sector).0 {
                        Some(other) if other != kind && held > units => station_number(other),
                        _ => 0,
                    };
                    Plan::Hold
                }
            }
        }
    } else {
        let all = rocks(world, sector);
        let rock = all
            .iter()
            .find(|rock| rock.id == asteroid && rock.ore > 0.0)
            .or_else(|| all.iter().find(|rock| rock.ore > 0.0))
            .copied();
        let station = worth(neediest_ore(world, sector), held);
        match rock {
            // Das Feld ist leer: den Rest abliefern, dann ist Schluss.
            None => {
                let taken = DockKind::ALL.into_iter().any(|kind| {
                    stock_rule(kind, ORE_CARGO.id).is_some()
                        && delivery_station(world, sector, kind).is_some()
                });
                if held == 0 || !taken {
                    return finish(actor);
                }
                if let Some(kind) = neediest_ore(world, sector).0 {
                    task.step = station_number(kind);
                }
                Plan::Hold
            }
            Some(rock) => {
                if let Some(kind) = station.filter(|_| miner_cargo_almost_full(&hold, 0.9)) {
                    task.step = station_number(kind);
                    Plan::Hold
                } else {
                    let defaults = NpcMiner::default_ore_miner();
                    let goal = mining_standoff_position(
                        position,
                        rock.position,
                        defaults.standoff_distance,
                    );
                    if position.distance(goal) <= defaults.arrival_radius {
                        extract(world, actor, rock, context.dt);
                    }
                    Plan::Reach {
                        goal,
                        face: Some(rock.position),
                    }
                }
            }
        }
    };
    actor.orders.tasks[0] = task;
    plan
}

pub(super) fn gas_step(
    world: &mut World,
    context: &mut Context,
    actor: &mut Actor,
    sector: u32,
    cloud: u32,
) -> Plan {
    actor.orders.hold = None;
    if let Some(plan) = travel(actor, sector) {
        return plan;
    }
    let found = world
        .get_resource::<GasClouds>()
        .and_then(|gas| gas.cloud(sector, cloud))
        .copied()
        .zip(gas_scoop_rate(actor.class.id));
    let Some((around, rate)) = found else {
        return finish(actor);
    };
    let (Some(mut task), Some(mut hold)) =
        (actor.orders.tasks.first().copied(), cargo(world, actor))
    else {
        return Plan::Hold;
    };
    let held = crate::gas::gas_aboard(&hold);
    let position = actor.body.position;
    let plan = if let Some(kind) = numbered_station(task.step) {
        match delivery_station(world, sector, kind) {
            None => {
                task.step = 0;
                Plan::Hold
            }
            Some(station) => {
                let place = delivery_place(&station);
                if position.distance(place) > DELIVERY_RADIUS {
                    Plan::Reach {
                        goal: place,
                        face: None,
                    }
                } else {
                    let units = crate::gas::hand_over(world, sector, kind, &mut hold);
                    if units > 0 {
                        stow(world, actor, &hold);
                    }
                    task.step = match crate::gas::neediest(world, sector).0 {
                        Some(other) if other != kind && held > units => station_number(other),
                        _ => 0,
                    };
                    Plan::Hold
                }
            }
        }
    } else if position.distance(around.position) > around.radius * 0.5 {
        Plan::Reach {
            goal: around.position,
            face: None,
        }
    } else {
        if let Some(mut gas) = world.get_resource_mut::<GasClouds>()
            && let Some(source) = gas.cloud_mut(sector, cloud)
        {
            crate::gas::suck(source, &mut hold, &mut task.buffer, rate * context.dt);
        }
        let now = crate::gas::gas_aboard(&hold);
        if now != held {
            stow(world, actor, &hold);
        }
        if now > 0 && free_gas_units(&hold) == 0 {
            let found = crate::gas::neediest(world, sector);
            if let Some(kind) = worth(found, now) {
                task.step = station_number(kind);
            }
        }
        Plan::Hold
    };
    actor.orders.tasks[0] = task;
    plan
}

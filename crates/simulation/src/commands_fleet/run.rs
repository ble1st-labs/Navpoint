//! Ein Takt aller befehligten Schiffe, im geladenen wie in den anderen
//! Sektoren mit denselben Regeln.  Waffen, Treffer und die Kollision mit
//! Stationen gibt es nur im geladenen.
//!
//! Die Reihenfolge richtet sich allein nach Wartenummer und Schiffsnummer,
//! nie nach Entitäten: Diese sind nach dem Laden andere.

use bevy_ecs::entity_disabling::Disabled;
use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use super::context::{Actor, Contact, Context, Place};
use super::economy;
use super::flight::{ARRIVE_RADIUS, Body, gate_to, guide, hull_radius, next_hop, steer};
use super::jumps::{move_stored_npcs, send_npc};
use super::{DockStage, DockState, FleetCounter, FleetOrder, ReactionKind, ShipOrders, Target};
use crate::combat_orders::{self, Foe, REFUGE_RADIUS};
use crate::docking::{DockPhase, Docks};
use crate::haulers::MANOEUVRE_SPEED;
use crate::installation::sector_bounds_of;
use crate::sectors::{
    AMBER_SECTOR, BLUE_SECTOR, GATE_TRIGGER_RADIUS, HOME_SECTOR, SectorStore,
    arrival_position_for_sector,
};
use crate::state::ShipState;
use crate::traffic_control::{
    HOLDING_SLOTS, Reservation, free_berth, pilot_reservations, sites_of,
};
use crate::{
    Attackers, Coupling, EscapePodEjected, Freighter, Heading, MiningBeams, Moored, NpcMiner,
    NpcShip, Position, SectorBounds, SimulationConfig, SustainedBeams, TestSector, ThrusterState,
    Velocity, heading_along, set_motion,
};

/// So nah an den Anflugpunkt muss ein Schiff, um die Leitstelle zu rufen.
const CONTROL_RADIUS: f32 = 30.0;
/// So nah am Anflugpunkt des Liegeplatzes übernimmt die Leitführung.
const CAPTURE_RADIUS: f32 = 40.0;
/// So nah gilt ein Wegpunkt einer Patrouille als erreicht.
const WAYPOINT_RADIUS: f32 = 20.0;
/// Tempo und Drehrate der Leitführung ohne Dock.
const GUIDE_SPEED: f32 = 12.0;
const GUIDE_TURN: f32 = 0.9;
/// Drehrate vor einem Frachtterminal.
const RUN_TURN: f32 = 1.2;

/// Was ein Schiff in diesem Takt tut.
pub(super) enum Plan {
    /// Halten, wo es ist.
    Hold,
    Fly {
        goal: Vec3,
        face: Option<Vec3>,
    },
    /// Gerade geführt; danach gilt `then`.
    Guided {
        goal: Vec3,
        yaw: f32,
        then: Option<DockStage>,
    },
    /// Die Leitführung des Docks fliegt.
    Dockside,
    Jump(u32),
    /// Wie `Fly`, aber auch zu Zielen außerhalb der Sektorgrenzen: eine
    /// Station kann weiter draußen stehen, als diese bisher reichen.
    Reach {
        goal: Vec3,
        face: Option<Vec3>,
    },
    /// Das gerade Stück vor einem Frachtterminal, wie es die Frachter fahren.
    Run {
        goal: Vec3,
        yaw: f32,
    },
}

pub(crate) fn advance_fleet(world: &mut World, config: SimulationConfig) {
    // Ohne je vergebene Schiffsnummer gibt es keine Befehle.
    if world.get_resource::<FleetCounter>().is_none() {
        return;
    }
    fly_fleet(world, config);
    // Aufträge, deren Schiff sie nicht mehr fährt, gehen zurück aufs Brett.
    economy::sweep_contracts(world);
}

fn fly_fleet(world: &mut World, config: SimulationConfig) {
    let Some(sector) = world.get_resource::<TestSector>().cloned() else {
        return;
    };
    // Das gesteuerte Schiff gehorcht dem Piloten.
    if let Some(mut orders) = world.get_mut::<ShipOrders>(sector.player)
        && (orders.controls() || orders.stance.is_some())
    {
        orders.stand_down();
    }
    let mut actors = collect_actors(world, &sector);
    if actors.is_empty() {
        return;
    }
    let mut context = build_context(world, &sector, config, &actors);
    actors.sort_by_key(|actor| {
        (
            actor.orders.dock.map_or(u32::MAX, |dock| dock.ticket),
            actor.orders.id,
        )
    });
    let mut stored = Vec::new();
    let mut leaving = Vec::new();
    for mut actor in actors {
        let before = actor.body;
        let jump = advance(world, &mut context, &mut actor);
        record(&mut context, &actor);
        let moved = actor.body.position != before.position
            || actor.body.velocity != before.velocity
            || actor.body.heading != before.heading;
        write_back(world, &actor, moved);
        let Some(target) = jump else {
            continue;
        };
        match (actor.place, actor.entity) {
            (Place::Stored(index), _) => stored.push((actor.sector, index, target)),
            (_, Some(entity)) if actor.own => {
                move_moored(world, entity, actor.sector, target, sector.id);
            }
            (_, Some(entity)) => leaving.push((entity, target)),
            _ => {}
        }
    }
    // Erst die Gespeicherten: Ihre Plätze gelten noch.
    move_stored_npcs(world, &stored);
    for (entity, target) in leaving {
        send_npc(world, entity, target);
    }
}

fn collect_actors(world: &mut World, sector: &TestSector) -> Vec<Actor> {
    let engaged = |orders: &ShipOrders| orders.controls() || orders.stance.is_some();
    let ships = world
        .query::<(Entity, &ShipOrders, Has<Disabled>)>()
        .iter(world)
        .filter(|(entity, orders, _)| *entity != sector.player && engaged(orders))
        .map(|(entity, orders, hidden)| (entity, orders.clone(), hidden))
        .collect::<Vec<_>>();
    let mut actors = Vec::new();
    for (entity, orders, hidden) in ships {
        let moored = world.get::<Moored>(entity).copied();
        let (place, at) = match moored {
            Some(moored) if moored.sector == sector.id => (Place::Resident, sector.id),
            Some(moored) => (Place::Away, moored.sector),
            None if !hidden && world.get::<NpcShip>(entity).is_some() => {
                (Place::Resident, sector.id)
            }
            None => continue,
        };
        let containers = !crate::freight::containers_of(world, entity).is_empty();
        let (Some(position), Some(velocity), Some(heading), Some(state)) = (
            world.get::<Position>(entity),
            world.get::<Velocity>(entity),
            world.get::<Heading>(entity),
            world.get::<ShipState>(entity),
        ) else {
            continue;
        };
        actors.push(Actor {
            place,
            entity: Some(entity),
            sector: at,
            orders,
            body: Body {
                position: position.0,
                velocity: velocity.0,
                heading: *heading,
            },
            class: state.class,
            hull_fraction: if world.get::<EscapePodEjected>(entity).is_some() {
                0.0
            } else {
                state.hull_fraction()
            },
            own: moored.is_some(),
            miner: world.get::<NpcMiner>(entity).is_some(),
            containers,
        });
    }
    if let Some(store) = world.get_resource::<SectorStore>() {
        for stored in store.sectors.values() {
            for (index, npc) in stored.npcs.iter().enumerate() {
                let Some(orders) = npc.fleet.as_deref().filter(|orders| engaged(orders)) else {
                    continue;
                };
                actors.push(Actor {
                    place: Place::Stored(index),
                    entity: None,
                    sector: stored.id,
                    orders: orders.clone(),
                    body: Body {
                        position: npc.position,
                        velocity: npc.velocity,
                        heading: npc.heading,
                    },
                    class: npc.state.class,
                    hull_fraction: npc.state.hull_fraction(),
                    own: false,
                    miner: npc.miner.is_some(),
                    containers: !npc.containers.is_empty(),
                });
            }
        }
    }
    actors
}

fn build_context(
    world: &mut World,
    sector: &TestSector,
    config: SimulationConfig,
    actors: &[Actor],
) -> Context {
    let mut context = Context {
        dt: config.fixed_delta_seconds,
        ..Context::default()
    };
    let ships = world
        .query::<(Entity, &ShipOrders, Has<Disabled>)>()
        .iter(world)
        .map(|(entity, orders, hidden)| (entity, orders.id, !orders.tasks.is_empty(), hidden))
        .collect::<Vec<_>>();
    for (entity, id, busy, hidden) in ships {
        // Frachter und eigene Schiffe anderer Sektoren sind abgeschaltet,
        // aber noch da.
        let elsewhere = world
            .get::<Moored>(entity)
            .map(|moored| moored.sector)
            .or_else(|| world.get::<Freighter>(entity).map(|f| f.sector));
        let at = match elsewhere {
            Some(at) => at,
            None if !hidden => sector.id,
            None => continue,
        };
        let (Some(position), Some(heading), Some(state)) = (
            world.get::<Position>(entity),
            world.get::<Heading>(entity),
            world.get::<ShipState>(entity),
        ) else {
            continue;
        };
        context.contacts.insert(
            id,
            Contact {
                sector: at,
                position: position.0,
                heading: *heading,
                entity: Some(entity),
                alive: state.hull > 0.0 && world.get::<EscapePodEjected>(entity).is_none(),
                busy,
            },
        );
    }
    if let Some(store) = world.get_resource::<SectorStore>() {
        for stored in store.sectors.values() {
            for npc in &stored.npcs {
                if let Some(orders) = npc.fleet.as_deref() {
                    context.contacts.insert(
                        orders.id,
                        Contact {
                            sector: stored.id,
                            position: npc.position,
                            heading: npc.heading,
                            entity: None,
                            alive: npc.state.hull > 0.0,
                            busy: !orders.tasks.is_empty(),
                        },
                    );
                }
            }
        }
    }
    for at in [HOME_SECTOR, BLUE_SECTOR, AMBER_SECTOR, sector.id] {
        if context.sites.contains_key(&at) {
            continue;
        }
        let sites = sites_of(world, at);
        context.sites.insert(at, sites);
        let bounds = if at == sector.id {
            world.resource::<SectorBounds>().half_extents
        } else {
            sector_bounds_of(world, at)
        };
        context.bounds.insert(at, bounds);
    }
    context.reservations = pilot_reservations(world);
    context.economy = economy::economy_keys(world);
    context.terminals = crate::haulers::freighter_others(world);
    context.terminals.extend(economy::contract_others(world));
    for actor in actors {
        record(&mut context, actor);
    }
    context
}

/// Liegeplatz und Halteplatz des Schiffs für die nachfolgenden eintragen.
fn record(context: &mut Context, actor: &Actor) {
    let id = actor.orders.id;
    context.reservations.retain(|other| other.ship != id);
    context.holding.retain(|&(_, _, ship)| ship != id);
    economy::record(context, actor);
    let Some(dock) = actor.orders.dock else {
        return;
    };
    match dock.stage {
        DockStage::Waiting { slot: Some(slot) } => {
            context.holding.push((dock.station, slot, id));
        }
        stage => {
            if let Some(berth) = stage.berth() {
                context.reservations.push(Reservation {
                    station: dock.station,
                    berth,
                    class: actor.class.id,
                    ship: id,
                });
            }
        }
    }
}

fn write_back(world: &mut World, actor: &Actor, moved: bool) {
    match (actor.place, actor.entity) {
        (Place::Stored(index), _) => {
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
            if moved {
                npc.position = actor.body.position;
                npc.velocity = actor.body.velocity;
                npc.heading = actor.body.heading;
            }
            // Ziele sind Entitäten eines Sektors, den es nicht mehr gibt.
            for hardpoint in &mut npc.modules.hardpoints {
                hardpoint.target = None;
                hardpoint.auto_target = None;
                hardpoint.triggered = false;
            }
            npc.fleet = Some(Box::new(actor.orders.clone()));
        }
        (_, Some(entity)) => {
            if moved {
                set_motion(world, entity, actor.body.position, actor.body.velocity);
                if let Some(mut heading) = world.get_mut::<Heading>(entity) {
                    *heading = actor.body.heading;
                }
            }
            if let Some(mut orders) = world.get_mut::<ShipOrders>(entity)
                && *orders != actor.orders
            {
                *orders = actor.orders.clone();
            }
        }
        _ => {}
    }
}

/// Ein eigenes Schiff fliegt durchs Tor.
fn move_moored(world: &mut World, ship: Entity, from: u32, to: u32, resident: u32) {
    let arrival = arrival_position_for_sector(to, from);
    combat_orders::hold_fire(world, ship);
    crate::escape_pods::clear_target_references(world, ship);
    set_motion(world, ship, arrival, Vec3::ZERO);
    if let Some(mut heading) = world.get_mut::<Heading>(ship) {
        *heading = heading_along(-arrival);
    }
    world
        .entity_mut(ship)
        .remove::<(Docks, Attackers, SustainedBeams)>();
    if let Some(mut moored) = world.get_mut::<Moored>(ship) {
        moored.sector = to;
    }
    for (entity, mut container) in crate::freight::containers_of(world, ship) {
        container.sector = to;
        world.entity_mut(entity).insert(container);
    }
    crate::sync_moorings(world, resident);
}

/// Der Auftrag an der Spitze ist erledigt.
pub(super) fn finish(actor: &mut Actor) -> Plan {
    actor.orders.tasks.remove(0);
    actor.orders.hold = None;
    Plan::Hold
}

fn advance(world: &mut World, context: &mut Context, actor: &mut Actor) -> Option<u32> {
    let resident = actor.entity.filter(|_| actor.place == Place::Resident);
    if actor.hull_fraction <= 0.0 {
        if let Some(entity) = resident {
            combat_orders::hold_fire(world, entity);
        }
        actor.orders.stand_down();
        return None;
    }
    // Gekoppelt hält das Schiff still.
    if resident.is_some_and(|entity| world.get::<Coupling>(entity).is_some()) {
        return None;
    }
    if actor.place == Place::Away
        && let Some(entity) = actor.entity
    {
        // Die Leitführung entsteht im geladenen Sektor neu; Ziele gelten nur
        // dort.
        world.entity_mut(entity).remove::<Docks>();
        combat_orders::hold_fire(world, entity);
    }
    let drifting = resident.is_some_and(|entity| {
        let bounds = world.resource::<SectorBounds>().half_extents;
        let drifting = crate::effects::drift_without_drive(world, entity, context.dt, bounds);
        if drifting {
            actor.body.position = crate::position(world, entity);
            actor.body.velocity = crate::velocity(world, entity);
        }
        drifting
    });
    // A protectee or prey that is gone ends the order, fight and all.
    if actor
        .orders
        .tasks
        .first()
        .and_then(|task| task.order.target())
        .is_some_and(|target| locate(context, target).is_none())
    {
        finish(actor);
        actor.orders.reaction = None;
    }
    let foes = if resident.is_some() {
        combat_orders::foes(world, context, actor)
    } else {
        Vec::new()
    };
    combat_orders::react(world, context, actor, &foes);
    let mut jump = None;
    if actor.orders.controls() {
        // Die Strahlen eines Schürfenden führt sein Auftrag.
        let mining = actor.orders.reaction.is_none()
            && matches!(
                actor.orders.tasks.first().map(|task| task.order),
                Some(FleetOrder::Mine { .. })
            );
        if !mining
            && let Some(entity) = resident
            && let Some(mut beams) = world.get_mut::<MiningBeams>(entity)
            && !beams.beams.is_empty()
        {
            beams.beams.clear();
        }
        if !drifting {
            let plan = plan(world, context, actor, &foes);
            jump = execute(world, context, actor, plan);
        }
    }
    if resident.is_some() {
        combat_orders::aim(world, context, actor, &foes);
    }
    jump
}

/// Liegeplatz aufgeben oder räumen, wenn der Auftrag woandershin führt.
fn maintain_dock(actor: &mut Actor) {
    let Some(mut dock) = actor.orders.dock else {
        return;
    };
    let current = actor.orders.tasks.first().map(|task| task.order);
    let wants = current
        == Some(FleetOrder::Dock {
            station: dock.station,
        });
    let stays = matches!(current, None | Some(FleetOrder::Wait));
    dock.stage = match dock.stage {
        DockStage::Waiting { .. } | DockStage::Approach { .. } if !wants => {
            actor.orders.dock = None;
            return;
        }
        DockStage::Entering { berth } | DockStage::Docked { berth } if !(wants || stays) => {
            DockStage::Leaving { berth }
        }
        DockStage::Leaving { berth } if wants => DockStage::Entering { berth },
        stage => stage,
    };
    actor.orders.dock = Some(dock);
}

fn plan(world: &mut World, context: &mut Context, actor: &mut Actor, foes: &[Foe]) -> Plan {
    if actor.orders.tasks.len() > 1 && actor.orders.tasks[0].order == FleetOrder::Wait {
        finish(actor);
    }
    economy::settle_work(actor);
    // Am Terminal wird zu Ende getauscht und ausgefahren.
    if actor.orders.at_terminal() {
        return economy::terminal_plan(world, context, actor);
    }
    maintain_dock(actor);
    if let Some(dock) = actor.orders.dock {
        return dock_plan(world, context, actor, dock);
    }
    match actor.orders.reaction {
        Some(reaction) if reaction.kind == ReactionKind::Engage => {
            reaction.target.map_or(Plan::Hold, |target| {
                attack_plan(world, context, actor, target)
            })
        }
        Some(_) => flight_plan(context, actor, foes),
        None => task_plan(world, context, actor, foes),
    }
}

/// Zur nächsten Station, ohne eine Station vom Feind weg.
fn flight_plan(context: &Context, actor: &Actor, foes: &[Foe]) -> Plan {
    let position = actor.body.position;
    let goal = context.refuge(actor.sector, position, foes).or_else(|| {
        let foe = foes.first()?;
        Some(position + (position - foe.position).normalize_or(Vec3::Z) * 200.0)
    });
    goal.map_or(Plan::Hold, |goal| Plan::Fly { goal, face: None })
}

/// Auf Waffenreichweite an das Ziel heran, den Bug darauf.
fn attack_plan(world: &World, context: &Context, actor: &Actor, target: Target) -> Plan {
    let Some(mut at) = context.position_of(actor.sector, target) else {
        return Plan::Hold;
    };
    let position = actor.body.position;
    if let Target::Station(station) = target
        && let Some(frame) = context.site(station).and_then(|site| site.frame)
    {
        at = frame.hit_point(position, None);
    }
    let away = (position - at).normalize_or(Vec3::Z);
    Plan::Fly {
        goal: at + away * combat_orders::standoff(world, actor.entity),
        face: Some(at),
    }
}

/// Durch die Tore nach `sector`, falls das Schiff nicht schon dort ist.
pub(super) fn travel(actor: &Actor, sector: u32) -> Option<Plan> {
    if actor.sector == sector {
        return None;
    }
    let Some((hop, gate)) =
        next_hop(actor.sector, sector).and_then(|hop| Some((hop, gate_to(actor.sector, hop)?)))
    else {
        return Some(Plan::Hold);
    };
    Some(
        if actor.body.position.distance(gate) <= GATE_TRIGGER_RADIUS {
            Plan::Jump(hop)
        } else {
            Plan::Fly {
                goal: gate,
                face: None,
            }
        },
    )
}

/// Sektor, Ort und Zustand eines Ziels; `None`, wenn es weg ist.
fn locate(context: &Context, target: Target) -> Option<(u32, Contact)> {
    let contact = match target {
        Target::Ship(id) => *context.contacts.get(&id)?,
        Target::Station(station) => {
            let site = context.site(station)?;
            Contact {
                sector: station.sector,
                position: station.position,
                heading: Heading::new(0.0, 0.0),
                entity: site.entity,
                alive: site.standing,
                busy: false,
            }
        }
    };
    contact.alive.then_some((contact.sector, contact))
}

fn task_plan(world: &mut World, context: &mut Context, actor: &mut Actor, foes: &[Foe]) -> Plan {
    let Some(mut task) = actor.orders.tasks.first().copied() else {
        return Plan::Hold;
    };
    if task.order != FleetOrder::Wait {
        actor.orders.hold = None;
    }
    let position = actor.body.position;
    let radius = hull_radius(actor.class);
    let bounds = context.bounds.get(&actor.sector).copied();
    let fly = |goal| Plan::Fly { goal, face: None };
    let plan = match task.order {
        FleetOrder::Wait => Plan::Hold,
        FleetOrder::FlyTo { sector, point } => {
            if let Some(plan) = travel(actor, sector) {
                return plan;
            }
            let goal = bounds.map_or(point, |bounds| point.clamp(-bounds, bounds));
            if position.distance(goal) <= ARRIVE_RADIUS && actor.body.velocity.length() < 2.0 {
                finish(actor);
                actor.orders.hold = Some(goal);
                return Plan::Hold;
            }
            fly(goal)
        }
        FleetOrder::Dock { station } => {
            if let Some(plan) = travel(actor, station.sector) {
                return plan;
            }
            let Some(site) = context.site(station).filter(|site| site.standing) else {
                return finish(actor);
            };
            let control = site.control_point();
            if position.distance(control) > CONTROL_RADIUS {
                return fly(control);
            }
            let mut counter = world.get_resource_or_init::<FleetCounter>();
            let ticket = counter.next_ticket;
            counter.next_ticket += 1;
            let dock = DockState {
                station,
                stage: DockStage::Waiting { slot: None },
                ticket,
            };
            actor.orders.dock = Some(dock);
            return dock_plan(world, context, actor, dock);
        }
        FleetOrder::Patrol { sector, route } => {
            if let Some(plan) = travel(actor, sector) {
                return plan;
            }
            let points = route.points();
            if points.is_empty() {
                return finish(actor);
            }
            let count = points.len() as u32;
            task.step %= count;
            if position.distance(points[task.step as usize]) <= WAYPOINT_RADIUS {
                task.step = (task.step + 1) % count;
            }
            fly(points[task.step as usize])
        }
        FleetOrder::Guard { target } => {
            let Some((sector, contact)) = locate(context, target) else {
                return finish(actor);
            };
            if let Some(plan) = travel(actor, sector) {
                return plan;
            }
            match target {
                Target::Station(station) => match context.site(station) {
                    Some(site) => fly(site.control_point()),
                    None => return finish(actor),
                },
                Target::Ship(_) => fly(contact.position
                    + contact.heading.rotation() * Vec3::new(-(60.0 + radius), 25.0, 0.0)),
            }
        }
        FleetOrder::Escort { target } => {
            let Some((sector, contact)) = locate(context, target) else {
                return finish(actor);
            };
            if contact.busy {
                task.seen = true;
            } else if task.seen {
                return finish(actor);
            }
            actor.orders.tasks[0] = task;
            if let Some(plan) = travel(actor, sector) {
                return plan;
            }
            fly(contact.position
                + contact.heading.rotation() * Vec3::new(45.0 + radius, 10.0, 50.0 + radius))
        }
        FleetOrder::Attack { target } => {
            let Some((sector, _)) = locate(context, target) else {
                return finish(actor);
            };
            if sector != actor.sector && task.seen {
                return finish(actor);
            }
            if let Some(plan) = travel(actor, sector) {
                return plan;
            }
            task.seen = true;
            attack_plan(world, context, actor, target)
        }
        FleetOrder::Flee => {
            let refuge = context.refuge(actor.sector, position, foes);
            match refuge {
                Some(refuge) if position.distance(refuge) > REFUGE_RADIUS => fly(refuge),
                _ => return finish(actor),
            }
        }
        FleetOrder::Haul { sector } | FleetOrder::Trade { sector } => {
            return economy::haul_plan_step(world, context, actor, sector);
        }
        FleetOrder::Mine { sector, asteroid } => {
            return economy::mine_step(world, context, actor, sector, asteroid);
        }
        FleetOrder::Gas { sector, cloud } => {
            return economy::gas_step(world, context, actor, sector, cloud);
        }
    };
    actor.orders.tasks[0] = task;
    plan
}

fn dock_plan(
    world: &mut World,
    context: &mut Context,
    actor: &mut Actor,
    mut dock: DockState,
) -> Plan {
    let Some(site) = context.site(dock.station) else {
        actor.orders.dock = None;
        return Plan::Hold;
    };
    let position = actor.body.position;
    let fly = |goal| Plan::Fly { goal, face: None };
    let wants = actor.orders.tasks.first().map(|task| task.order)
        == Some(FleetOrder::Dock {
            station: dock.station,
        });
    match dock.stage {
        DockStage::Waiting { slot } => {
            if !site.standing {
                actor.orders.dock = None;
                return Plan::Hold;
            }
            let berth = free_berth(
                world,
                &site,
                actor.class.id,
                actor.orders.id,
                position,
                actor.containers,
                &context.reservations,
            );
            if let Some(berth) = berth {
                dock.stage = DockStage::Approach { berth };
                actor.orders.dock = Some(dock);
                return match site.berth(berth, actor.class.id) {
                    Some(pose) => fly(pose.approach),
                    None => Plan::Hold,
                };
            }
            // Alles belegt: auf den ersten freien Halteplatz.
            let slot = slot.or_else(|| {
                (0..HOLDING_SLOTS).find(|&slot| {
                    !context.holding.iter().any(|&(station, taken, ship)| {
                        station == dock.station && taken == slot && ship != actor.orders.id
                    })
                })
            });
            dock.stage = DockStage::Waiting { slot };
            actor.orders.dock = Some(dock);
            fly(slot.map_or_else(|| site.control_point(), |slot| site.holding_point(slot)))
        }
        DockStage::Approach { berth } => {
            let Some(pose) = site.berth(berth, actor.class.id) else {
                actor.orders.dock = None;
                return Plan::Hold;
            };
            if position.distance(pose.approach) <= CAPTURE_RADIUS
                && site.clear_line(position, pose.approach)
            {
                dock.stage = DockStage::Entering { berth };
                actor.orders.dock = Some(dock);
            }
            fly(pose.approach)
        }
        DockStage::Entering { berth }
        | DockStage::Docked { berth }
        | DockStage::Leaving { berth } => {
            if wants && matches!(dock.stage, DockStage::Docked { .. }) {
                finish(actor);
            }
            if actor.place == Place::Resident && site.frame.is_some() {
                return Plan::Dockside;
            }
            let Some(pose) = site.berth(berth, actor.class.id) else {
                actor.orders.dock = None;
                return Plan::Hold;
            };
            let (goal, then) = match dock.stage {
                DockStage::Leaving { .. } => (pose.approach, None),
                _ => (pose.rest, Some(DockStage::Docked { berth })),
            };
            Plan::Guided {
                goal,
                yaw: pose.yaw,
                then,
            }
        }
    }
}

/// Die Leitführung des Docks fliegen lassen, wie beim Piloten.
fn dockside(world: &mut World, context: &Context, actor: &mut Actor, ship: Entity) {
    let Some(mut dock) = actor.orders.dock else {
        return;
    };
    let (Some(berth), Some(template)) = (
        dock.stage.berth(),
        context.site(dock.station).and_then(|site| site.dock_site()),
    ) else {
        return;
    };
    set_motion(world, ship, actor.body.position, actor.body.velocity);
    world.entity_mut(ship).insert(actor.body.heading);
    let mut docks = world.get::<Docks>(ship).cloned().unwrap_or_default();
    let place = |site: &crate::DockSite| {
        site.kind == template.kind
            && site.sector == template.sector
            && site.position == template.position
    };
    let index = docks.sites.iter().position(place).unwrap_or_else(|| {
        docks.sites.push(template.clone());
        docks.sites.len() - 1
    });
    let site = &mut docks.sites[index];
    site.berth = berth as usize;
    site.phase = match dock.stage {
        DockStage::Entering { .. } if !site.phase.in_berth() => DockPhase::Aligning,
        DockStage::Entering { .. } if site.phase == DockPhase::Leaving => DockPhase::Entering,
        DockStage::Docked { .. } => DockPhase::Docked,
        DockStage::Leaving { .. } => DockPhase::Leaving,
        _ => site.phase,
    };
    world.entity_mut(ship).insert(docks);
    crate::docking::fly_dock(world, ship, context.dt);
    let phase = world
        .get::<Docks>(ship)
        .and_then(|docks| docks.sites.iter().find(|site| place(site)))
        .map_or(DockPhase::Free, |site| site.phase);
    actor.orders.dock = match dock.stage {
        DockStage::Entering { berth } if phase == DockPhase::Docked => {
            dock.stage = DockStage::Docked { berth };
            Some(dock)
        }
        DockStage::Entering { .. } | DockStage::Leaving { .. } if phase == DockPhase::Free => None,
        _ => Some(dock),
    };
    if actor.orders.dock.is_none() {
        world.entity_mut(ship).remove::<Docks>();
    }
    actor.body.position = crate::position(world, ship);
    actor.body.velocity = crate::velocity(world, ship);
    if let Some(heading) = world.get::<Heading>(ship) {
        actor.body.heading = *heading;
    }
}

fn execute(world: &mut World, context: &Context, actor: &mut Actor, plan: Plan) -> Option<u32> {
    let resident = actor.entity.filter(|_| actor.place == Place::Resident);
    let slow = resident.map_or(1.0, |entity| crate::effects::speed_factor(world, entity));
    let frames = context.frames(actor.sector);
    let bounds = context
        .bounds
        .get(&actor.sector)
        .copied()
        .unwrap_or_else(|| crate::SectorBounds::default().half_extents);
    let dt = context.dt;
    if !matches!(plan, Plan::Dockside)
        && let Some(entity) = resident
        && let Some(mut thrusters) = world.get_mut::<ThrusterState>(entity)
        && *thrusters != ThrusterState::default()
    {
        *thrusters = ThrusterState::default();
    }
    let fly = |body: &mut Body, goal, face| {
        steer(body, actor.class, goal, face, &frames, bounds, slow, dt);
    };
    match plan {
        Plan::Hold => {
            fly(&mut actor.body, actor.orders.hold, None);
            if actor.orders.hold.is_none() && actor.body.velocity == Vec3::ZERO {
                actor.orders.hold = Some(actor.body.position);
            }
        }
        Plan::Fly { goal, face } => fly(&mut actor.body, Some(goal), face),
        Plan::Guided { goal, yaw, then } => {
            let arrived = guide(&mut actor.body, goal, yaw, GUIDE_SPEED, GUIDE_TURN, dt);
            if arrived {
                actor.orders.dock = actor
                    .orders
                    .dock
                    .zip(then)
                    .map(|(dock, stage)| DockState { stage, ..dock });
            }
        }
        Plan::Reach { goal, face } => {
            let bounds = bounds.max(goal.abs());
            steer(
                &mut actor.body,
                actor.class,
                Some(goal),
                face,
                &frames,
                bounds,
                slow,
                dt,
            );
        }
        Plan::Run { goal, yaw } => {
            guide(&mut actor.body, goal, yaw, MANOEUVRE_SPEED, RUN_TURN, dt);
        }
        Plan::Dockside => {
            if let Some(entity) = resident {
                dockside(world, context, actor, entity);
            }
        }
        Plan::Jump(target) => {
            actor.orders.dock = None;
            actor.orders.reaction = None;
            actor.orders.hold = None;
            return Some(target);
        }
    }
    None
}

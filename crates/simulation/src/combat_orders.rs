//! Haltungen, Feinde, Reaktionen und Feuer der befehligten Schiffe
//! (`docs/orders.md` §5).
//!
//! Fraktionen gibt es nicht.  Feind ist, wer das Schiff oder seinen Schützling
//! in den letzten [`crate::GRIEVANCE_SECONDS`] getroffen hat, wer als
//! [`Hostile`] markiert in Reichweite ist und, für Wachen und Patrouillen der
//! NPCs, wer bei einer Station des Sektors als Angreifer geführt wird.
//! Gekämpft wird nur im geladenen Sektor.

use bevy_ecs::entity_disabling::Disabled;
use bevy_ecs::prelude::*;
use bevy_math::Vec3;

use crate::commands_fleet::context::{Actor, Context};
use crate::commands_fleet::{
    DockStage, FleetOrder, Reaction, ReactionKind, ShipOrders, Stance, Target, tag_ship,
};
use crate::modules::ModuleInventory;
use crate::state::ShipState;
use crate::station_modules::StationHull;
use crate::station_turrets::{Grievances, Hostile};
use crate::traffic_control::station_ref;
use crate::weapons::WeaponFamily;
use crate::{
    Attackers, DockedTo, EscapePodEjected, Heading, Moored, PlayerShip, Position, TestSector,
};

/// So weit werden markierte Feinde bemerkt.
pub const DETECTION_RANGE: f32 = 400.0;
/// Leine einer Patrouille: Abstand des Feindes von der Route.
pub const PATROL_LEASH: f32 = 400.0;
/// Leine eines Bewachers: Abstand des Feindes vom Schützling.
pub const GUARD_LEASH: f32 = 300.0;
/// Leine einer Eskorte: Abstand des Feindes vom Begleiteten.
pub const ESCORT_LEASH: f32 = 250.0;
/// Leine eines aggressiven Schiffs sonst: Abstand vom Halte- oder Ausgangspunkt.
pub const ENGAGE_LEASH: f32 = 500.0;
/// Unter diesem Hüllenanteil zieht sich ein angegriffenes Schiff zurück.
pub const RETREAT_HULL: f32 = 0.3;
/// So nah am Anflugpunkt einer Station ist ein Flüchtender in Sicherheit.
pub const REFUGE_RADIUS: f32 = 60.0;
/// Kampfabstand als Anteil der größten Waffenreichweite, begrenzt auf
/// [`STANDOFF_LIMITS`].
pub const STANDOFF_FACTOR: f32 = 0.6;
pub const STANDOFF_LIMITS: (f32, f32) = (80.0, 300.0);
/// Kampfabstand eines Schiffs ohne Waffen.
const UNARMED_STANDOFF: f32 = 150.0;

/// Ein Feind im geladenen Sektor.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Foe {
    pub entity: Entity,
    pub position: Vec3,
}

/// Ob `entity` im geladenen Sektor beschossen werden kann.
fn target_point(world: &World, entity: Entity) -> Option<Vec3> {
    let hull = world
        .get::<ShipState>(entity)
        .map(|state| state.hull)
        .or_else(|| world.get::<StationHull>(entity).map(|hull| hull.hull))?;
    if hull <= 0.0
        || world.get::<Disabled>(entity).is_some()
        || world.get::<EscapePodEjected>(entity).is_some()
        || world.get::<DockedTo>(entity).is_some()
    {
        return None;
    }
    world.get::<Position>(entity).map(|position| position.0)
}

/// Schiffe des Spielers greifen sich nicht von selbst an.
fn own(world: &World, entity: Entity) -> bool {
    world.get::<PlayerShip>(entity).is_some() || world.get::<Moored>(entity).is_some()
}

/// Wie ein Befehl `entity` nennt.
fn target_of(world: &mut World, entity: Entity) -> Option<Target> {
    if world.get::<ShipState>(entity).is_some() {
        Some(Target::Ship(tag_ship(world, entity)))
    } else {
        station_ref(world, entity).map(Target::Station)
    }
}

/// Alle Feinde des Schiffs, in fester Reihenfolge.
pub(crate) fn foes(world: &mut World, context: &Context, actor: &Actor) -> Vec<Foe> {
    let Some(ship) = actor.entity else {
        return Vec::new();
    };
    let order = actor.orders.tasks.first().map(|task| task.order);
    let mut suspects = Vec::new();
    let attackers = |world: &World, victim: Entity| {
        world
            .get::<Attackers>(victim)
            .map(|attackers| attackers.0.iter().map(|a| a.entity).collect::<Vec<_>>())
            .unwrap_or_default()
    };
    let grudges = |world: &World, station: Entity| {
        world
            .get::<Grievances>(station)
            .map(|grievances| grievances.0.iter().map(|g| g.ship).collect::<Vec<_>>())
            .unwrap_or_default()
    };
    suspects.extend(attackers(world, ship));
    // Die Angreifer des Schützlings.
    if let Some(FleetOrder::Guard { target } | FleetOrder::Escort { target }) = order {
        let protected = context.entity_of(actor.sector, target);
        if let Some(protected) = protected {
            suspects.extend(attackers(world, protected));
            suspects.extend(grudges(world, protected));
        }
    }
    if !actor.own
        && matches!(
            order,
            Some(FleetOrder::Patrol { .. } | FleetOrder::Guard { .. })
        )
    {
        for site in context.sites(actor.sector) {
            if let Some(entity) = site.entity {
                suspects.extend(grudges(world, entity));
            }
        }
    }
    let mut marked = world
        .query_filtered::<(Entity, &Position), With<Hostile>>()
        .iter(world)
        .filter(|(_, position)| position.0.distance(actor.body.position) <= DETECTION_RANGE)
        .map(|(entity, position)| (entity, position.0))
        .collect::<Vec<_>>();
    // Nach Ort, nicht nach Entität: Diese ist nach dem Laden eine andere.
    marked.sort_by(|(_, a), (_, b)| {
        a.x.total_cmp(&b.x)
            .then(a.y.total_cmp(&b.y))
            .then(a.z.total_cmp(&b.z))
    });
    suspects.extend(marked.into_iter().map(|(entity, _)| entity));
    let mut foes: Vec<Foe> = Vec::new();
    for entity in suspects {
        if entity == ship
            || (actor.own && own(world, entity))
            || foes.iter().any(|foe| foe.entity == entity)
        {
            continue;
        }
        if let Some(position) = target_point(world, entity) {
            foes.push(Foe { entity, position });
        }
    }
    foes
}

/// Abstand von `point` zum geschlossenen Weg durch `route`.
fn distance_to_route(point: Vec3, route: &[Vec3]) -> f32 {
    (0..route.len())
        .map(|index| {
            let (a, b) = (route[index], route[(index + 1) % route.len()]);
            let along = b - a;
            let t = if along.length_squared() > 0.0 {
                ((point - a).dot(along) / along.length_squared()).clamp(0.0, 1.0)
            } else {
                0.0
            };
            point.distance(a + along * t)
        })
        .fold(f32::INFINITY, f32::min)
}

/// Ob das Schiff einen Feind bei `at` noch innerhalb seiner Leine hat.
fn within_leash(context: &Context, actor: &Actor, at: Vec3) -> bool {
    let anchor = actor
        .orders
        .hold
        .or(actor.orders.reaction.map(|reaction| reaction.anchor))
        .unwrap_or(actor.body.position);
    match actor.orders.tasks.first().map(|task| task.order) {
        Some(FleetOrder::Patrol { sector, route }) if sector == actor.sector => {
            distance_to_route(at, route.points()) <= PATROL_LEASH
        }
        Some(FleetOrder::Guard { target }) => context
            .position_of(actor.sector, target)
            .is_some_and(|protected| protected.distance(at) <= GUARD_LEASH),
        Some(FleetOrder::Escort { target }) => context
            .position_of(actor.sector, target)
            .is_some_and(|protected| protected.distance(at) <= ESCORT_LEASH),
        _ => anchor.distance(at) <= ENGAGE_LEASH,
    }
}

/// Überleben vor Reaktion vor Auftrag: die laufende Reaktion beginnen,
/// fortsetzen oder beenden.
pub(crate) fn react(world: &mut World, context: &Context, actor: &mut Actor, foes: &[Foe]) {
    let stance = actor.orders.effective_stance(actor.miner);
    let in_berth =
        actor.orders.at_terminal() || actor.orders.dock.is_some_and(|dock| dock.stage.in_berth());
    let Some(stance) = stance.filter(|_| !in_berth) else {
        actor.orders.reaction = None;
        return;
    };
    let position = actor.body.position;
    let running = actor.orders.reaction;
    let anchor = running.map_or(position, |reaction| reaction.anchor);
    let flight = |kind| Reaction {
        kind,
        target: None,
        anchor,
    };

    let next = if let Some(reaction) = running
        && matches!(reaction.kind, ReactionKind::Retreat | ReactionKind::Flee)
    {
        // Bis es ruhig ist und das Schiff die Station erreicht hat.
        let safe = context
            .refuge(actor.sector, position, foes)
            .is_none_or(|refuge| refuge.distance(position) <= REFUGE_RADIUS);
        (!foes.is_empty() || !safe).then_some(reaction)
    } else if actor.hull_fraction < RETREAT_HULL && !foes.is_empty() {
        Some(flight(ReactionKind::Retreat))
    } else if stance == Stance::Peaceful {
        (!foes.is_empty()).then(|| flight(ReactionKind::Flee))
    } else if stance == Stance::Aggressive
        && !matches!(
            actor.orders.tasks.first().map(|task| task.order),
            Some(FleetOrder::Attack { .. } | FleetOrder::Flee)
        )
    {
        let current = running
            .and_then(|reaction| reaction.target)
            .and_then(|target| context.entity_of(actor.sector, target));
        let mut chosen = foes
            .iter()
            .filter(|foe| within_leash(context, actor, foe.position))
            .collect::<Vec<_>>();
        // Beim einmal gewählten Feind bleiben, sonst der nächste.
        chosen.sort_by(|a, b| {
            (Some(a.entity) != current)
                .cmp(&(Some(b.entity) != current))
                .then(
                    a.position
                        .distance_squared(position)
                        .total_cmp(&b.position.distance_squared(position)),
                )
        });
        chosen.first().and_then(|foe| {
            Some(Reaction {
                kind: ReactionKind::Engage,
                target: Some(target_of(world, foe.entity)?),
                anchor,
            })
        })
    } else {
        None
    };
    if next.is_some()
        && actor.orders.dock.is_some_and(|dock| {
            matches!(
                dock.stage,
                DockStage::Waiting { .. } | DockStage::Approach { .. }
            )
        })
    {
        actor.orders.dock = None;
    }
    actor.orders.reaction = next;
}

/// Die Waffen, die ein befehligtes Schiff selbst bedient: alles außer
/// Punktverteidigung und Bergbaustrahl.
fn combat_mounts(inventory: &ModuleInventory) -> Vec<usize> {
    inventory
        .hardpoints
        .iter()
        .enumerate()
        .filter(|(_, hardpoint)| {
            hardpoint
                .module_instance_id
                .and_then(|id| inventory.module(id))
                .and_then(|module| module.definition.weapon)
                .is_some_and(|weapon| {
                    !matches!(
                        weapon.family,
                        WeaponFamily::PointDefense | WeaponFamily::MiningBeam
                    )
                })
        })
        .map(|(index, _)| index)
        .collect()
}

/// Größte Reichweite der Waffen des Schiffs.
fn weapon_range(world: &World, ship: Entity) -> Option<f32> {
    let inventory = world.get::<ModuleInventory>(ship)?;
    let class = world.get::<ShipState>(ship)?.class;
    combat_mounts(inventory)
        .into_iter()
        .filter_map(|index| {
            let hardpoint = &inventory.hardpoints[index];
            let weapon = inventory
                .module(hardpoint.module_instance_id?)?
                .definition
                .weapon?;
            let definition = class
                .hardpoint_definitions
                .get(hardpoint.definition_index)?;
            Some(definition.arc_for(weapon).max_range)
        })
        .reduce(f32::max)
}

/// Abstand, auf den das Schiff an sein Ziel herangeht.
pub(crate) fn standoff(world: &World, ship: Option<Entity>) -> f32 {
    ship.and_then(|ship| weapon_range(world, ship))
        .map_or(UNARMED_STANDOFF, |range| {
            (range * STANDOFF_FACTOR).clamp(STANDOFF_LIMITS.0, STANDOFF_LIMITS.1)
        })
}

/// Setze Ziel und Abzug aller Kampfwaffen; `None` stellt das Feuer ein.
fn set_fire(world: &mut World, ship: Entity, target: Option<Entity>) {
    let Some(mut inventory) = world.get::<ModuleInventory>(ship).cloned() else {
        return;
    };
    let before = inventory.clone();
    for index in combat_mounts(&inventory) {
        let hardpoint = &mut inventory.hardpoints[index];
        hardpoint.target = target;
        hardpoint.triggered = target.is_some();
        if target.is_none() {
            continue;
        }
        // NPCs tragen ihre Waffen abgeschaltet.
        hardpoint.enabled = true;
        let id = hardpoint.module_instance_id;
        if let Some(module) = inventory
            .modules
            .iter_mut()
            .find(|module| Some(module.instance_id) == id)
        {
            module.active = true;
        }
    }
    if inventory != before {
        world.entity_mut(ship).insert(inventory);
    }
}

pub(crate) fn hold_fire(world: &mut World, ship: Entity) {
    set_fire(world, ship, None);
}

/// Vor einem Sektorwechsel: Kein befehligtes Schiff nimmt ein Ziel mit.
pub(crate) fn cease_all(world: &mut World) {
    let player = world
        .get_resource::<TestSector>()
        .map(|sector| sector.player);
    let ships = world
        .query::<(Entity, &ShipOrders, Has<Disabled>)>()
        .iter(world)
        .filter(|(entity, orders, _)| {
            Some(*entity) != player && (orders.controls() || orders.stance.is_some())
        })
        .map(|(entity, ..)| entity)
        .collect::<Vec<_>>();
    for ship in ships {
        hold_fire(world, ship);
    }
}

/// Wen die Waffen jetzt beschießen.
pub(crate) fn aim(world: &mut World, context: &Context, actor: &Actor, foes: &[Foe]) {
    let Some(ship) = actor.entity else {
        return;
    };
    let Some(stance) = actor.orders.effective_stance(actor.miner) else {
        return;
    };
    let order = actor.orders.tasks.first().map(|task| task.order);
    let chosen = actor
        .orders
        .reaction
        .and_then(|reaction| reaction.target)
        .or_else(|| match order {
            Some(FleetOrder::Attack { target }) if actor.orders.reaction.is_none() => Some(target),
            _ => None,
        })
        .and_then(|target| context.entity_of(actor.sector, target))
        .filter(|&target| target_point(world, target).is_some());
    let target = chosen.or_else(|| {
        if stance == Stance::Peaceful {
            return None;
        }
        // Zurückschießen auf den nächsten Feind in Reichweite.
        let range = weapon_range(world, ship)?;
        let from = actor.body.position;
        foes.iter()
            .filter(|foe| foe.position.distance(from) <= range)
            .min_by(|a, b| {
                a.position
                    .distance_squared(from)
                    .total_cmp(&b.position.distance_squared(from))
            })
            .map(|foe| foe.entity)
    });
    let docked = actor.orders.dock.is_some_and(|dock| dock.stage.in_berth());
    // Heading wird vom Flug gesetzt; ohne Lage gibt es nichts zu zielen.
    if world.get::<Heading>(ship).is_some() {
        set_fire(world, ship, target.filter(|_| !docked));
    }
}

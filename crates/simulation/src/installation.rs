//! Stationen als Weltentitäten (auch der Amboss) und Sichtlinien gegen ihre
//! Trefferboxen.  Hülle und Türme hängen an ihnen, siehe
//! [`crate::station_turrets`].  Die Entität entsteht zusammen mit dem ersten Dock
//! ([`crate::spawn_dock`]) und bleibt über Sektorwechsel hinweg bestehen; sie
//! wird nicht gespeichert, sondern nach dem Laden aus den Docks neu angelegt
//! ([`ensure_installations`]).

use bevy_ecs::prelude::*;
use bevy_math::{Quat, Vec3};

use crate::definitions::LocalAabb;
use crate::docking::{DockKind, Docks};
use crate::station_modules::StationHull;
use crate::station_turrets::{Grievances, StationTurrets, installation_hull_max};
use crate::{Heading, Position, SectorBounds};

/// Eine Station eines Sektors.  [`Position`] ist ihr Ursprung, `Heading::yaw`
/// ihre Drehung.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Installation {
    pub kind: DockKind,
    pub sector: u32,
}

/// Eine Station mit ihrer Lage, für Tests gegen ihre Trefferboxen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StationFrame {
    pub entity: Entity,
    pub kind: DockKind,
    pub position: Vec3,
    pub yaw: f32,
    /// Radius um `position`, der alle Trefferboxen einschließt.
    pub radius: f32,
}

impl StationFrame {
    pub fn rotation(&self) -> Quat {
        Quat::from_rotation_y(self.yaw)
    }

    pub fn world(&self, local: Vec3) -> Vec3 {
        self.position + self.rotation() * local
    }

    pub fn local(&self, world: Vec3) -> Vec3 {
        self.rotation().inverse() * (world - self.position)
    }

    pub fn hull(&self) -> &'static [LocalAabb] {
        self.kind.spec().hull
    }

    /// Ob die Strecke `from..to` (Weltkoordinaten) durch die Station führt.
    pub fn blocks(&self, from: Vec3, to: Vec3) -> bool {
        segment_hits_hull(self.hull(), self.local(from), self.local(to))
    }

    /// Ob `point` näher als `margin` an einer Trefferbox oder darin liegt.
    pub fn covers(&self, point: Vec3, margin: f32) -> bool {
        if point.distance(self.position) > self.radius + margin {
            return false;
        }
        let p = self.local(point);
        self.hull().iter().any(|b| {
            let outside = (b.min - p).max(p - b.max).max(Vec3::ZERO);
            outside.length_squared() <= margin * margin
        })
    }
}

impl StationFrame {
    /// Punkt der Hülle, auf den ein Schiffsgeschütz bei `from` hält: entlang
    /// `along`, falls der Strahl die Station trifft, sonst der nächste Punkt.
    /// Das Stück davor führt durch keine Box der Station.
    pub fn hit_point(&self, from: Vec3, along: Option<Vec3>) -> Vec3 {
        let p = self.local(from);
        let entry = along.and_then(|along| {
            let dir = self.rotation().inverse() * along.normalize_or_zero();
            self.hull()
                .iter()
                .filter_map(|&b| ray_entry(p, dir, b))
                .min_by(f32::total_cmp)
                .map(|t| p + dir * t)
        });
        let nearest = || {
            self.hull()
                .iter()
                .map(|b| p.clamp(b.min, b.max))
                .min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)))
        };
        entry
            .or_else(nearest)
            .map_or(self.position, |local| self.world(local))
    }
}

/// Entfernung, bei der der Strahl ab `from` in die Box eintritt.
pub(crate) fn ray_entry(from: Vec3, dir: Vec3, b: LocalAabb) -> Option<f32> {
    let (mut near, mut far) = (0.0_f32, f32::MAX);
    for axis in 0..3 {
        if dir[axis].abs() < 1e-6 {
            if from[axis] < b.min[axis] || from[axis] > b.max[axis] {
                return None;
            }
            continue;
        }
        let u = (b.min[axis] - from[axis]) / dir[axis];
        let v = (b.max[axis] - from[axis]) / dir[axis];
        near = near.max(u.min(v));
        far = far.min(u.max(v));
    }
    (near <= far && dir != Vec3::ZERO).then_some(near)
}

/// Ob die Strecke `from..to` durch das Innere der Box führt (Koordinaten der
/// Box).  Streifen an einer Fläche zählt nicht.
pub fn segment_hits_box(from: Vec3, to: Vec3, b: LocalAabb) -> bool {
    let line = to - from;
    let (mut near, mut far) = (0.0_f32, 1.0_f32);
    for axis in 0..3 {
        if line[axis].abs() < 1e-6 {
            if from[axis] <= b.min[axis] || from[axis] >= b.max[axis] {
                return false;
            }
            continue;
        }
        let u = (b.min[axis] - from[axis]) / line[axis];
        let v = (b.max[axis] - from[axis]) / line[axis];
        near = near.max(u.min(v));
        far = far.min(u.max(v));
    }
    far - near > 1e-6
}

/// [`segment_hits_box`] für eine ganze Hülle, etwa `spec().hull` oder
/// `self_occlusion_boxes` eines Schiffs, mit der Strecke in deren Koordinaten.
pub fn segment_hits_hull(hull: &[LocalAabb], from: Vec3, to: Vec3) -> bool {
    hull.iter().any(|&b| segment_hits_box(from, to, b))
}

/// Wohin ein Schiff auf dem Weg von `from` nach `goal` steuert: auf das Ziel
/// selbst oder auf die nächste Ecke des Wegs um eine Station dazwischen.
/// `margin` ist der Platz, den es neben einer Hülle braucht.
pub fn way_around(stations: &[StationFrame], from: Vec3, goal: Vec3, margin: f32) -> Vec3 {
    let mut aim = goal;
    let mut nearest = f32::MAX;
    for station in stations {
        let distance = station.position.distance_squared(from);
        if distance >= nearest {
            continue;
        }
        let (start, end) = (station.local(from), station.local(goal));
        if let Some(point) = detour(station.hull(), start, end, margin) {
            aim = station.world(point);
            nearest = distance;
        }
    }
    aim
}

/// Nächster Punkt des kürzesten Wegs um die Hülle, falls sie zwischen `from`
/// und `goal` liegt; Stationskoordinaten.  Sichtgraph aus den Ecken des
/// Hüllenumrisses und den Lotpunkten von Start und Ziel auf seine Seiten.
fn detour(hull: &[LocalAabb], from: Vec3, goal: Vec3, margin: f32) -> Option<Vec3> {
    /// Näher gelegene Wegpunkte gelten als erreicht.
    const REACHED: f32 = 2.0;
    let holds = |b: &LocalAabb, p: Vec3| p.cmpgt(b.min).all() && p.cmplt(b.max).all();
    // Wer schon dicht an der Hülle steht, muss nur sie selbst meiden.
    let boxes = hull
        .iter()
        .filter_map(|&b| {
            let wide = LocalAabb::new(b.min - margin, b.max + margin);
            [wide, b]
                .into_iter()
                .find(|b| !holds(b, from) && !holds(b, goal))
        })
        .collect::<Vec<_>>();
    let sees = |a: Vec3, b: Vec3| !boxes.iter().any(|&bx| segment_hits_box(a, b, bx));
    if sees(from, goal) {
        return None;
    }
    let clear = Vec3::splat(margin + 4.0);
    let (low, high) = hull.iter().fold((Vec3::MAX, Vec3::MIN), |(low, high), b| {
        (low.min(b.min), high.max(b.max))
    });
    let (low, high) = (low - clear, high + clear);
    let mut nodes = vec![from, goal];
    for corner in 0..8_u32 {
        let pick = |axis: usize| {
            if corner & (1 << axis) == 0 {
                low[axis]
            } else {
                high[axis]
            }
        };
        nodes.push(Vec3::new(pick(0), pick(1), pick(2)));
    }
    // Die Lotpunkte des Starts wandern mit dem Schiff.  Sie dienen deshalb nur
    // als erster Schritt; sonst entstehen Wege, die nach einem Takt wieder
    // verschwinden, und das Schiff pendelt.
    let moving = nodes.len()..nodes.len() + 6;
    for point in [from, goal] {
        for axis in 0..3 {
            for side in [low, high] {
                let mut projected = point;
                projected[axis] = side[axis];
                nodes.push(projected);
            }
        }
    }
    // Dijkstra vom Start aus; Sichtlinien werden erst bei Bedarf geprüft.
    let mut length = vec![f32::MAX; nodes.len()];
    let mut previous = vec![0; nodes.len()];
    let mut done = vec![false; nodes.len()];
    length[0] = 0.0;
    while let Some(here) = (0..nodes.len())
        .filter(|&i| !done[i] && length[i] < f32::MAX)
        .min_by(|&a, &b| length[a].total_cmp(&length[b]))
    {
        if here == 1 {
            break;
        }
        done[here] = true;
        for next in 0..nodes.len() {
            let total = length[here] + nodes[here].distance(nodes[next]);
            if !done[next]
                && (here == 0 || !moving.contains(&next))
                && total < length[next]
                && sees(nodes[here], nodes[next])
            {
                length[next] = total;
                previous[next] = here;
            }
        }
    }
    if length[1] == f32::MAX {
        return None;
    }
    let mut path = vec![1];
    while let Some(&last) = path.last().filter(|&&last| last != 0) {
        path.push(previous[last]);
    }
    path.iter()
        .rev()
        .map(|&index| nodes[index])
        .find(|point| point.distance(from) > REACHED)
}

fn frame(entity: Entity, kind: DockKind, position: Vec3, yaw: f32) -> StationFrame {
    StationFrame {
        entity,
        kind,
        position,
        yaw,
        radius: kind
            .spec()
            .hull
            .iter()
            .map(|b| b.min.abs().max(b.max.abs()).length())
            .fold(0.0, f32::max),
    }
}

/// Die Lage der Station `entity`, falls sie eine ist.
pub fn installation_frame(world: &World, entity: Entity) -> Option<StationFrame> {
    let station = world.get::<Installation>(entity)?;
    Some(frame(
        entity,
        station.kind,
        world.get::<Position>(entity)?.0,
        world.get::<Heading>(entity)?.yaw,
    ))
}

/// Alle Stationen des Sektors in fester Reihenfolge.
pub fn stations_in(world: &mut World, sector: u32) -> Vec<StationFrame> {
    let mut found = world
        .query::<(Entity, &Installation, &Position, &Heading)>()
        .iter(world)
        .filter(|(_, station, ..)| station.sector == sector)
        .map(|(entity, station, position, heading)| {
            frame(entity, station.kind, position.0, heading.yaw)
        })
        .collect::<Vec<_>>();
    found.sort_by_key(|station| station.entity.to_bits());
    found
}

/// Ob von `from` nach `to` keine Station des Sektors im Weg ist.  Wer viele
/// Strecken prüft, holt sich einmal [`stations_in`] und fragt
/// [`StationFrame::blocks`].
pub fn line_of_sight(world: &mut World, sector: u32, from: Vec3, to: Vec3) -> bool {
    !stations_in(world, sector)
        .iter()
        .any(|station| station.blocks(from, to))
}

/// Die Station an diesem Platz, neu angelegt, falls es sie noch nicht gibt.
pub fn spawn_installation(
    world: &mut World,
    kind: DockKind,
    sector: u32,
    position: Vec3,
    yaw: f32,
) -> Entity {
    let existing = world
        .query::<(Entity, &Installation, &Position)>()
        .iter(world)
        .find(|(_, station, place)| {
            station.kind == kind && station.sector == sector && place.0 == position
        })
        .map(|(entity, ..)| entity);
    existing.unwrap_or_else(|| {
        let entity = world
            .spawn((
                Installation { kind, sector },
                Position(position),
                Heading::new(yaw, 0.0),
            ))
            .id();
        // Amboss und Polier sind Schiffe ohne Trefferpunkte und Türme.
        if kind.asset_key().is_some() {
            world.entity_mut(entity).insert((
                StationHull::new(installation_hull_max(kind)),
                StationTurrets::new(kind),
                Grievances::default(),
            ));
        }
        entity
    })
}

/// Zu jedem Dock eines Schiffs die Station anlegen (nach dem Laden).
pub fn ensure_installations(world: &mut World) {
    let sites = world
        .query::<&Docks>()
        .iter(world)
        .flat_map(|docks| &docks.sites)
        .map(|site| (site.kind, site.sector, site.position, site.yaw))
        .collect::<Vec<_>>();
    for (kind, sector, position, yaw) in sites {
        spawn_installation(world, kind, sector, position, yaw);
    }
}

/// Freier Raum, den die Sektorgrenzen um eine Station lassen: Platz für die
/// größten Stationen samt Anflug.
const BOUNDS_MARGIN: Vec3 = Vec3::new(600.0, 300.0, 600.0);

/// Die Grenzen, die `sector` beim Laden bekommt.
pub(crate) fn sector_bounds_of(world: &mut World, sector: u32) -> Vec3 {
    stations_in(world, sector).iter().fold(
        crate::sector_bounds_half_extents(sector),
        |bounds, station| bounds.max(station.position.abs() + BOUNDS_MARGIN),
    )
}

/// Die Sektorgrenzen vergrößern, bis alle Stationen des Sektors darin liegen.
pub fn fit_sector_bounds(world: &mut World, sector: u32) {
    let Some(mut bounds) = world.get_resource::<SectorBounds>().copied() else {
        return;
    };
    for station in stations_in(world, sector) {
        let reach = station.position.abs() + BOUNDS_MARGIN;
        bounds.half_extents = bounds.half_extents.max(reach);
    }
    world.insert_resource(bounds);
}

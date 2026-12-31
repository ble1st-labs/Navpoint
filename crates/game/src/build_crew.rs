//! Baudrohnen als reine Zeitachse (`docs/station-design.md` §11.8): woher sie
//! kommen, wo sie schweißen und wie sie zurückkommen.  Alles folgt aus Plan,
//! Umgebung, Bauzeit und Zeitpunkt; nichts wird mitgeführt, deshalb stimmt das
//! Bild auch nach Laden und Sektorwechsel.
//!
//! Wege: aus dem Schacht der Klappe gerade heraus, um Rümpfe herum zu einer
//! Spur außerhalb des Bauwerks und von dort senkrecht auf die Arbeitsstelle.
//! Kleine Drohnen schweißen, große bringen Sektionen und fliegen zurück.

use bevy::math::Vec3;

use crate::build_plan::{Face, Heights, Plan, Stage};

/// Half width, height and length of the two build drones.
pub(crate) const SMALL_HALF: Vec3 = Vec3::new(2.0, 1.0, 2.5);
pub(crate) const HEAVY_HALF: Vec3 = Vec3::new(5.0, 2.4, 6.0);
/// Depth of the shafts behind side hatches, small and large.
const SHAFT: [f32; 2] = [6.5, 14.0];
/// Depth of a small shaft under a deck.
const DECK_SHAFT: f32 = 4.5;
/// Free space between a working drone and what it works on.
const GAP: f32 = 1.0;
/// Speed a drone aims at.
const SPEED: f32 = 28.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Hatch {
    /// Centre of the opening on the face of the builder.
    pub at: Vec3,
    /// Axis unit vector out of the face.
    pub out: Vec3,
    pub heavy: bool,
}

/// A box, as its lowest and highest corner.
pub(crate) type Bounds = (Vec3, Vec3);

/// The builder as seen from the product.
#[derive(Debug, Clone, Default)]
pub(crate) struct Surroundings {
    pub hatches: Vec<Hatch>,
    /// What no drone flies through, besides the product.
    pub obstacles: Vec<Bounds>,
    /// The dock the drones work in; none in open space.
    pub clear: Option<Bounds>,
}

/// A point of a route.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Key {
    pub time: f32,
    pub at: Vec3,
    /// From here to the next key the drone welds at this point.
    pub work: Option<Vec3>,
    /// From here to the next key it carries a section.
    pub carry: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct Route {
    pub hatch: usize,
    pub heavy: bool,
    pub face: Face,
    pub keys: Vec<Key>,
}

/// Where a drone is and what it does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Pose {
    pub at: Vec3,
    pub forward: Vec3,
    pub work: Option<Vec3>,
    pub carry: bool,
}

/// The drones of one building site.
#[derive(Debug, Clone)]
pub(crate) struct Crew {
    pub routes: Vec<Route>,
    /// Building time.
    pub seconds: f32,
    /// Seconds a hatch takes to open or shut.
    pub cover: f32,
    /// The hatches are shut again from here on.
    pub shut: f32,
    /// When the first part appears and when the last one does.
    pub window: (f32, f32),
}

impl Route {
    pub(crate) fn pose(&self, time: f32) -> Pose {
        let keys = &self.keys;
        let last = keys.len() - 1;
        let next = keys.partition_point(|key| key.time <= time).clamp(1, last);
        let (a, b) = (keys[next - 1], keys[next]);
        let share = ((time - a.time) / (b.time - a.time).max(1e-4)).clamp(0.0, 1.0);
        let mut at = a.at.lerp(b.at, share);
        let forward = match a.work {
            Some(work) => {
                // A small sway along the hull while welding.
                let along = self.face.tangents()[1];
                at[along] += 0.35 * (time * 2.3 + self.hatch as f32 * 1.7).sin();
                work - at
            }
            None => b.at - a.at,
        };
        Pose {
            at,
            forward,
            work: a.work,
            carry: a.carry,
        }
    }
}

impl Crew {
    /// How far the hatches are open at `time`, `0..=1`.
    pub(crate) fn open(&self, time: f32) -> f32 {
        if self.routes.is_empty() {
            return 0.0;
        }
        let opening = time / self.cover;
        let closing = (self.shut - time) / self.cover;
        opening.min(closing).clamp(0.0, 1.0)
    }

    /// The share of the work which is done at `time`; negative before the first
    /// part.
    pub(crate) fn work(&self, time: f32) -> f32 {
        let (from, to) = self.window;
        (time - from) / (to - from).max(1e-3)
    }

    /// Plan the flights for a product built in `seconds`.
    pub(crate) fn new(plan: &Plan, around: &Surroundings, seconds: f32) -> Self {
        let cover = (seconds * 0.03).clamp(0.1, 0.8);
        let margin = (seconds * 0.02).clamp(0.05, 0.6);
        let shut = seconds - margin;
        // No flight takes longer than this: most of the time is for building.
        let longest = (seconds * 0.06).max(0.2);
        let flight = |path: &[Vec3]| (length(path) / SPEED).clamp(longest.min(1.0), longest);

        // The sides of the product lie across the axis it grows along.
        let drones = assign(&around.hatches, 2 - plan.axis);
        // Where every drone hovers and what it welds, step by step, above what
        // stands by then.  A large drone is still on its way up while the next
        // two steps appear.
        let mut spots: Vec<Vec<(Vec3, Vec3)>> = vec![Vec::new(); drones.len()];
        let faces = drones.iter().map(|drone| drone.face);
        let cell = (plan.spacing * 2.0).max(2.0);
        let mut built = Heights::new(cell, faces.clone());
        let mut ahead = Heights::new(cell, faces);
        let mut added = 0;
        for step in 0..plan.steps.len() {
            for &point in &plan.steps[step].points {
                built.add(point);
            }
            while added < (step + 3).min(plan.steps.len()) {
                for &point in &plan.steps[added].points {
                    ahead.add(point);
                }
                added += 1;
            }
            for (drone, spots) in drones.iter().zip(&mut spots) {
                let heights = if drone.heavy { &ahead } else { &built };
                spots.push(spot(plan, around, drone, heights, step));
            }
        }
        let exits: Vec<(Vec3, Vec3)> = drones
            .iter()
            .map(|drone| leave(plan, around, &around.hatches[drone.hatch]))
            .collect();
        let outward: Vec<Vec<Vec3>> = drones
            .iter()
            .enumerate()
            .map(|(d, drone)| {
                let (_, exit) = exits[d];
                match spots[d].first() {
                    Some(&(hover, _)) if !drone.heavy => approach(plan, around, drone, exit, hover),
                    _ => vec![exit],
                }
            })
            .collect();
        let homeward: Vec<Vec<Vec3>> = drones
            .iter()
            .enumerate()
            .map(|(d, drone)| {
                let (inside, exit) = exits[d];
                let mut path = match spots[d].last() {
                    Some(&(hover, _)) if !drone.heavy => {
                        let mut back = approach(plan, around, drone, exit, hover);
                        back.reverse();
                        back
                    }
                    _ => vec![exit],
                };
                path.push(inside);
                path
            })
            .collect();
        let longest_out = outward
            .iter()
            .enumerate()
            .map(|(d, path)| {
                let mut whole = vec![exits[d].0];
                whole.extend(path);
                flight(&whole)
            })
            .fold(0.0, f32::max);
        let longest_back = homeward.iter().map(|p| flight(p)).fold(0.0, f32::max);
        let from = cover + longest_out;
        let to = (shut - cover - longest_back).max(from + 0.1);
        let times: Vec<(f32, f32)> = plan
            .steps
            .iter()
            .map(|step| (from + step.at * (to - from), step.slot * (to - from)))
            .collect();

        let mut routes: Vec<Route> = drones
            .iter()
            .enumerate()
            .map(|(d, drone)| {
                let (inside, _) = exits[d];
                Route {
                    hatch: drone.hatch,
                    heavy: drone.heavy,
                    face: drone.face,
                    keys: vec![
                        Key {
                            time: 0.0,
                            at: inside,
                            work: None,
                            carry: false,
                        },
                        Key {
                            time: cover,
                            at: inside,
                            work: None,
                            carry: false,
                        },
                    ],
                }
            })
            .collect();

        // Small drones weld their way through the steps.
        for (d, drone) in drones.iter().enumerate() {
            if drone.heavy || plan.steps.is_empty() {
                continue;
            }
            let keys = &mut routes[d].keys;
            follow(keys, &outward[d], from, false);
            for step in 0..plan.steps.len() {
                let (time, slot) = times[step];
                let (hover, target) = spots[d][step];
                let way = spots[d].get(step + 1).map(|&(next, _)| {
                    vec![
                        hover,
                        lane(plan, around, drone, hover),
                        lane(plan, around, drone, next),
                        next,
                    ]
                });
                let moving = way.as_ref().map_or(0.0, |way| {
                    (length(way) / SPEED / slot.max(1e-3)).clamp(0.2, 0.7) * slot
                });
                let welded = time + slot - moving;
                keys.push(Key {
                    time,
                    at: hover,
                    work: Some(target),
                    carry: false,
                });
                keys.push(Key {
                    time: welded,
                    at: hover,
                    work: None,
                    carry: false,
                });
                if let Some(way) = way {
                    follow(keys, &way[1..], time + slot, false);
                }
            }
            let back = &homeward[d];
            follow(keys, &back[1..], to + flight(back), false);
        }

        // Large drones wait outside their hatches and bring sections.
        let heavy: Vec<usize> = (0..drones.len()).filter(|&d| drones[d].heavy).collect();
        let mut free: Vec<f32> = heavy.iter().map(|_| cover).collect();
        for &d in &heavy {
            let out = flight(&[exits[d].0, exits[d].1]);
            follow(&mut routes[d].keys, &outward[d], cover + out, false);
        }
        for (step, plan_step) in plan.steps.iter().enumerate() {
            if !matches!(plan_step.stage, Stage::Skin | Stage::Upper) || heavy.is_empty() {
                continue;
            }
            let (time, slot) = times[step];
            let Some((n, &d)) = heavy
                .iter()
                .enumerate()
                .min_by(|a, b| free[a.0].total_cmp(&free[b.0]))
            else {
                break;
            };
            let drone = &drones[d];
            let (hover, target) = spots[d][step];
            let mut way = approach(plan, around, drone, exits[d].1, hover);
            let fly = flight(&way);
            let dwell = slot.min(1.2);
            if time - fly < free[n] || time + dwell + fly > to {
                continue;
            }
            let keys = &mut routes[d].keys;
            keys.push(Key {
                time: time - fly,
                at: exits[d].1,
                work: None,
                carry: true,
            });
            follow(keys, &way[1..], time, true);
            if let Some(arrived) = keys.last_mut() {
                arrived.work = Some(target);
                arrived.carry = false;
            }
            keys.push(Key {
                time: time + dwell,
                at: hover,
                work: None,
                carry: false,
            });
            way.reverse();
            follow(keys, &way[1..], time + dwell + fly, false);
            free[n] = time + dwell + fly;
        }
        for &d in &heavy {
            let (inside, exit) = exits[d];
            let keys = &mut routes[d].keys;
            let start = keys.last().map_or(to, |key| key.time).max(to);
            keys.push(Key {
                time: start,
                at: exit,
                work: None,
                carry: false,
            });
            keys.push(Key {
                time: start + flight(&[exit, inside]),
                at: inside,
                work: None,
                carry: false,
            });
        }
        Self {
            routes,
            seconds,
            cover,
            shut,
            window: (from, to),
        }
    }
}

/// Add the points of `path` to `keys`, arriving at its end at `until`; the time
/// is shared by the length of the legs.
fn follow(keys: &mut Vec<Key>, path: &[Vec3], until: f32, carry: bool) {
    let Some(start) = keys.last().copied() else {
        return;
    };
    let mut whole = vec![start.at];
    whole.extend(path);
    let total = length(&whole).max(1e-3);
    let span = until - start.time;
    let mut gone = 0.0;
    for pair in whole.windows(2) {
        gone += pair[0].distance(pair[1]);
        keys.push(Key {
            time: start.time + span * (gone / total),
            at: pair[1],
            work: None,
            carry,
        });
    }
}

fn length(path: &[Vec3]) -> f32 {
    path.windows(2).map(|p| p[0].distance(p[1])).sum()
}

struct Drone {
    hatch: usize,
    heavy: bool,
    face: Face,
    /// Of drones on the same face the second keeps to the far half.
    far: bool,
}

impl Drone {
    /// Radius around the drone that is kept free.
    fn radius(&self) -> f32 {
        radius(self.heavy)
    }
}

pub(crate) fn radius(heavy: bool) -> f32 {
    if heavy { HEAVY_HALF } else { SMALL_HALF }.max_element()
}

/// One drone per hatch, each with its side of the product; `across` is the
/// horizontal axis of its two sides.
fn assign(hatches: &[Hatch], across: usize) -> Vec<Drone> {
    let (port, starboard) = (Face::new(across, false), Face::new(across, true));
    let of = |heavy: bool| {
        let mut list: Vec<usize> = (0..hatches.len())
            .filter(|&i| hatches[i].heavy == heavy)
            .collect();
        list.sort_by(|&a, &b| hatches[a].at.x.total_cmp(&hatches[b].at.x));
        list
    };
    let (small, large) = (of(false), of(true));
    let sides: &[Face] = match small.len() {
        0..=3 => &[port, Face::TOP, starboard],
        _ => &[port, Face::TOP, Face::BOTTOM, Face::TOP, starboard],
    };
    let mut drones: Vec<Drone> = Vec::new();
    for (n, &hatch) in small.iter().enumerate() {
        let face = sides[n % sides.len()];
        let far = drones.iter().any(|d| d.face == face);
        drones.push(Drone {
            hatch,
            heavy: false,
            face,
            far,
        });
    }
    for (n, &hatch) in large.iter().enumerate() {
        drones.push(Drone {
            hatch,
            heavy: true,
            face: [Face::BOTTOM, Face::TOP][n % 2],
            far: false,
        });
    }
    drones
}

/// The furthest a drone may go towards `face`, along the face's normal.
fn limit(around: &Surroundings, face: Face, radius: f32) -> f32 {
    around.clear.map_or(f32::INFINITY, |(low, high)| {
        let edge = if face.positive { high } else { low };
        face.sign() * edge[face.axis] - radius - 0.3
    })
}

/// The point of the lane of `drone` straight out from `hover`.
fn lane(plan: &Plan, around: &Surroundings, drone: &Drone, hover: Vec3) -> Vec3 {
    let face = drone.face;
    let edge = if face.positive { plan.high } else { plan.low };
    let radius = drone.radius();
    let level = (face.sign() * edge[face.axis] + radius + GAP).min(limit(around, face, radius));
    let mut at = hover;
    at[face.axis] = face.sign() * level.max(face.sign() * hover[face.axis]);
    at
}

/// Where `drone` hovers during `step` above `heights` and the point it welds
/// there.
fn spot(
    plan: &Plan,
    around: &Surroundings,
    drone: &Drone,
    heights: &Heights,
    step: usize,
) -> (Vec3, Vec3) {
    let face = drone.face;
    let points = &plan.steps[step].points;
    let size = plan.high - plan.low;
    let long = if size.x > size.z { 0 } else { 2 };
    let middle = points.iter().map(|p| p[long]).sum::<f32>() / points.len().max(1) as f32;
    // Above all what can be seen from the face, and of that the outermost.
    let radius = drone.radius();
    let reach_of = |p: Vec3| {
        heights
            .height(face, p, radius)
            .unwrap_or(face.sign() * p[face.axis])
    };
    let score = |p: Vec3| {
        let depth = (reach_of(p) - face.sign() * p[face.axis] - 2.0).max(0.0);
        face.sign() * p[face.axis] - 4.0 * depth
    };
    // A couple of hundred candidates are plenty.
    let skip = (points.len() / 250).max(1);
    let best = |only: bool| {
        points
            .iter()
            .step_by(skip)
            .filter(|p| !only || p[long] > middle)
            .copied()
            .max_by(|&a, &b| score(a).total_cmp(&score(b)))
    };
    let target = best(drone.far)
        .or_else(|| best(false))
        .unwrap_or((plan.low + plan.high) / 2.0);
    let mut hover = target;
    if let Some((low, high)) = around.clear {
        for axis in face.tangents() {
            let (from, to) = (low[axis] + radius + 0.3, high[axis] - radius - 0.3);
            if from < to {
                hover[axis] = hover[axis].clamp(from, to);
            }
        }
    }
    let reach = heights
        .height(face, hover, radius)
        .unwrap_or(f32::NEG_INFINITY)
        .max(face.sign() * target[face.axis]);
    hover[face.axis] = face.sign() * (reach + radius + GAP).min(limit(around, face, radius));
    (hover, target)
}

fn grown(b: Bounds, by: f32) -> Bounds {
    (b.0 - Vec3::splat(by), b.1 + Vec3::splat(by))
}

fn inside(b: Bounds, p: Vec3) -> bool {
    p.cmpgt(b.0).all() && p.cmplt(b.1).all()
}

/// Whether the segment runs through the inside of the box.
pub(crate) fn crosses(b: Bounds, from: Vec3, to: Vec3) -> bool {
    let (mut enter, mut leave) = (0.0_f32, 1.0_f32);
    for axis in 0..3 {
        let step = to[axis] - from[axis];
        if step.abs() < 1e-6 {
            if from[axis] <= b.0[axis] || from[axis] >= b.1[axis] {
                return false;
            }
            continue;
        }
        let one = (b.0[axis] - from[axis]) / step;
        let two = (b.1[axis] - from[axis]) / step;
        enter = enter.max(one.min(two));
        leave = leave.min(one.max(two));
    }
    enter + 1e-4 < leave
}

/// The boxes a drone of `radius` keeps out of: the builder and the product.
fn boxes(plan: &Plan, around: &Surroundings, radius: f32) -> Vec<Bounds> {
    around
        .obstacles
        .iter()
        .map(|&b| grown(b, radius))
        .chain([grown((plan.low, plan.high), radius)])
        .collect()
}

/// The bottom of the shaft of `hatch` and the first free point before it.
fn leave(plan: &Plan, around: &Surroundings, hatch: &Hatch) -> (Vec3, Vec3) {
    let radius = radius(hatch.heavy);
    let half = if hatch.heavy { HEAVY_HALF } else { SMALL_HALF }.z;
    let shaft = match (hatch.heavy, hatch.out.y != 0.0) {
        (true, _) => SHAFT[1],
        (false, true) => DECK_SHAFT,
        (false, false) => SHAFT[0],
    };
    let bottom = hatch.at - hatch.out * (shaft - half - 0.3).max(0.0);
    let mut exit = hatch.at + hatch.out * (half + 1.0);
    // Straight on until clear of everything around the hatch.
    let around_it = boxes(plan, around, radius);
    for _ in 0..4 {
        let Some(&(low, high)) = around_it.iter().find(|&&b| inside(b, exit)) else {
            break;
        };
        let far: f32 = (0..3)
            .map(|axis| {
                if hatch.out[axis] > 0.5 {
                    high[axis] - exit[axis]
                } else if hatch.out[axis] < -0.5 {
                    exit[axis] - low[axis]
                } else {
                    0.0
                }
            })
            .sum();
        exit += hatch.out * (far + 0.2);
    }
    (bottom, exit)
}

/// From the point before the hatch to `hover`: around everything to the lane
/// and straight down.
fn approach(
    plan: &Plan,
    around: &Surroundings,
    drone: &Drone,
    exit: Vec3,
    hover: Vec3,
) -> Vec<Vec3> {
    let lane = lane(plan, around, drone, hover);
    let within = around
        .clear
        .map(|clear| grown(clear, -drone.radius().min(3.0)));
    let mut path = route(exit, lane, &boxes(plan, around, drone.radius()), within);
    path.push(hover);
    path
}

/// The shortest way from `from` to `to` around `boxes`, over their corners
/// `within` the given bounds.  Boxes which hold one of the ends are passed over.
pub(crate) fn route(from: Vec3, to: Vec3, boxes: &[Bounds], within: Option<Bounds>) -> Vec<Vec3> {
    let boxes: Vec<Bounds> = boxes
        .iter()
        .copied()
        .filter(|&b| !inside(b, from) && !inside(b, to))
        .collect();
    let free = |a: Vec3, b: Vec3| !boxes.iter().any(|&solid| crosses(solid, a, b));
    if free(from, to) {
        return vec![from, to];
    }
    let mut nodes = vec![from, to];
    for &b in &boxes {
        let (low, high) = grown(b, 0.2);
        for corner in 0..8 {
            let p = Vec3::new(
                if corner & 1 == 0 { low.x } else { high.x },
                if corner & 2 == 0 { low.y } else { high.y },
                if corner & 4 == 0 { low.z } else { high.z },
            );
            if within.is_none_or(|w| inside(w, p)) && !boxes.iter().any(|&other| inside(other, p)) {
                nodes.push(p);
            }
        }
    }
    // A*.
    let mut cost = vec![f32::INFINITY; nodes.len()];
    let mut before = vec![usize::MAX; nodes.len()];
    let mut done = vec![false; nodes.len()];
    cost[0] = 0.0;
    loop {
        let next = (0..nodes.len())
            .filter(|&i| !done[i] && cost[i].is_finite())
            .min_by(|&a, &b| {
                (cost[a] + nodes[a].distance(to)).total_cmp(&(cost[b] + nodes[b].distance(to)))
            });
        let Some(at) = next else {
            return vec![from, to];
        };
        if at == 1 {
            break;
        }
        done[at] = true;
        for i in 0..nodes.len() {
            let through = cost[at] + nodes[at].distance(nodes[i]);
            if !done[i] && through < cost[i] && free(nodes[at], nodes[i]) {
                cost[i] = through;
                before[i] = at;
            }
        }
    }
    let mut path = vec![to];
    let mut at = 1;
    while before[at] != usize::MAX {
        at = before[at];
        path.push(nodes[at]);
    }
    path.reverse();
    path
}

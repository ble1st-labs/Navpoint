//! Schlüssigkeit der Bauanimation mit den echten Modellen: Reihenfolge,
//! Zusammenhang und Endzustand des Bauplans, Klappen, Wege und Arbeitsstellen
//! der Drohnen (`docs/station-design.md` §11.8).

use std::collections::{HashMap, HashSet};

use bevy::{gltf::gltf, math::IVec3, prelude::*};
use navpoint_simulation::{
    BUILD_GOODS, BuildPhase, BuildProduct, BuildSite, DockKind, SHIP_STATS, builds, fitting_docks,
    ship_bounds,
};

use crate::build_crew::{Crew, HEAVY_HALF, SMALL_HALF, Surroundings};
use crate::build_plan::{Plan, SCAFFOLD, Source, Stage, Vertex};
use crate::construction_view::surroundings;
use crate::fleet_assets::{fleet_ship_asset, ship_asset_id_for_class};

/// The visible meshes of a runtime model.
fn glb(path: &str) -> Vec<Source> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/runtime")
        .join(path);
    let file = gltf::Gltf::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let blob = file.blob.as_deref().unwrap();
    let mut sources = Vec::new();
    let scene = file.document.default_scene().unwrap();
    let mut nodes: Vec<(gltf::Node, Mat4)> = scene.nodes().map(|n| (n, Mat4::IDENTITY)).collect();
    while let Some((node, parent)) = nodes.pop() {
        let place = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
        nodes.extend(node.children().map(|child| (child, place)));
        for primitive in node.mesh().into_iter().flat_map(|m| m.primitives()) {
            let reader = primitive.reader(|_| Some(blob));
            let vertices: Vec<Vertex> = reader
                .read_positions()
                .unwrap()
                .map(|p| Vertex {
                    position: place.transform_point3(Vec3::from_array(p)),
                    normal: Vec3::Y,
                    uv: Vec2::ZERO,
                    color: [1.0; 4],
                })
                .collect();
            let indices: Vec<u32> = reader.read_indices().unwrap().into_u32().collect();
            let name = primitive.material().name().unwrap_or_default();
            sources.push(Source {
                vertices,
                triangles: indices.as_chunks::<3>().0.to_vec(),
                finishing: name.contains("Window") || name.contains("Engine"),
            });
        }
    }
    sources
}

struct Case {
    name: String,
    site: BuildSite,
    plan: Plan,
    around: Surroundings,
    crew: Crew,
    area: f32,
}

fn area<'a>(vertices: &[Vertex], triangles: impl Iterator<Item = &'a [u32; 3]>) -> f32 {
    triangles
        .map(|t| {
            let [a, b, c] = t.map(|i| vertices[i as usize].position);
            (b - a).cross(c - a).length() / 2.0
        })
        .sum()
}

fn case(builder: DockKind, slot: usize, product: BuildProduct) -> Case {
    let (path, position) = match product {
        BuildProduct::Ship(class) => {
            let asset = fleet_ship_asset(ship_asset_id_for_class(class)).unwrap();
            (
                asset.lod0_glb.to_string(),
                builder.spec().docks[slot].centre,
            )
        }
        BuildProduct::Station(kind) => {
            let z = |kind: DockKind, pick: fn(f32, f32) -> f32, from: f32| {
                kind.spec()
                    .hull
                    .iter()
                    .fold(from, |v, b| pick(v, pick(b.min.z, b.max.z)))
            };
            // Ahead of the builder, as the simulation places it first.
            let ahead = z(builder, f32::min, f32::MAX) - 60.0 - z(kind, f32::max, f32::MIN);
            (
                format!("stations/station.{}.lod0.glb", kind.asset_key().unwrap()),
                Vec3::new(0.0, 0.0, ahead),
            )
        }
    };
    let sources = glb(&path);
    let total = sources
        .iter()
        .map(|s| area(&s.vertices, s.triangles.iter()))
        .sum();
    let site = BuildSite {
        builder,
        sector: 0,
        builder_position: Vec3::ZERO,
        slot: slot as u8,
        product,
        delivered: [0; BUILD_GOODS.len()],
        phase: BuildPhase::Building { ticks: 0 },
        position,
        yaw: 0.0,
    };
    let plan = Plan::new(&sources, matches!(product, BuildProduct::Ship(_))).unwrap();
    let around = surroundings(&site, &[]);
    let seconds = product.cost().unwrap().1 as f32;
    let crew = Crew::new(&plan, &around, seconds);
    Case {
        name: format!("{builder:?} dock {slot} builds {}", product.name()),
        site,
        plan,
        around,
        crew,
        area: total,
    }
}

/// Every product in every kind of dock which takes it.
fn products(builder: DockKind) -> Vec<(usize, BuildProduct)> {
    let ships = SHIP_STATS
        .iter()
        .filter_map(|stats| stats.class)
        .map(BuildProduct::Ship);
    let stations = DockKind::ALL
        .into_iter()
        .filter(|kind| !kind.is_ship())
        .map(BuildProduct::Station);
    ships
        .chain(stations)
        .filter(|&product| builds(builder, product))
        // In the bay of the Amboss ships are built unseen.
        .filter(|product| !(builder.is_ship() && matches!(product, BuildProduct::Ship(_))))
        .filter_map(|product| Some((fitting_docks(builder, product).last()?, product)))
        .collect()
}

fn check_plan(case: &Case) {
    let Case { name, plan, .. } = case;
    let stages: Vec<Stage> = plan.steps.iter().map(|s| s.stage).collect();
    let order = |stage: &Stage| {
        [
            Stage::Keel,
            Stage::Frames,
            Stage::Inner,
            Stage::Skin,
            Stage::Upper,
            Stage::Details,
        ]
        .iter()
        .position(|s| s == stage)
    };
    assert!(stages.is_sorted_by_key(order), "{name}: {stages:?}");
    for stage in [Stage::Keel, Stage::Frames, Stage::Skin] {
        assert!(stages.contains(&stage), "{name}: no {stage:?}");
    }
    assert_eq!(plan.steps[0].at, 0.0, "{name}");
    let end = plan.steps.last().unwrap();
    assert!((end.at + end.slot - 1.0).abs() < 1e-4, "{name}");
    assert!(plan.steps.iter().all(|s| !s.points.is_empty()), "{name}");

    // The finished state is the finished model, without any scaffold.
    let standing: f32 = plan
        .pieces
        .iter()
        .filter(|p| plan.stands(p, 1.0 + 1e-3))
        .map(|p| {
            assert_ne!(p.source, SCAFFOLD, "{name}: scaffold stays");
            area(&p.vertices, p.triangles.iter())
        })
        .sum();
    assert!(
        (standing - case.area).abs() <= 2e-3 * case.area,
        "{name}: {standing} of {}",
        case.area
    );
    // At the start there is only scaffold.
    assert!(
        plan.pieces
            .iter()
            .filter(|p| plan.stands(p, 0.0))
            .all(|p| p.source == SCAFFOLD),
        "{name}"
    );
    // Hardly any body of a model floats on its own.
    if plan.floating > 0 {
        println!("FLOAT {name}: {}", plan.floating);
    }
}

/// Every piece which appears touches what stands already (or another piece
/// which appears with it and does).
fn check_connected(case: &Case) -> usize {
    let plan = &case.plan;
    let size = plan.high - plan.low;
    let cell = (size.length() / 150.0).clamp(1.0, 4.0);
    let cells = |vertices: &[Vertex], triangles: &[[u32; 3]]| {
        let mut set = HashSet::new();
        for t in triangles {
            let [a, b, c] = t.map(|i| vertices[i as usize].position);
            let n = (a.distance(b).max(a.distance(c)) / (cell * 0.5))
                .ceil()
                .max(1.0) as u32;
            for i in 0..=n {
                for j in 0..=n - i {
                    let p = a + (b - a) * (i as f32 / n as f32) + (c - a) * (j as f32 / n as f32);
                    set.insert((p / cell).floor().as_ivec3());
                }
            }
        }
        set
    };
    let near = |built: &HashSet<IVec3>, own: &HashSet<IVec3>| {
        own.iter().any(|&k| {
            (-1..=1).any(|x| {
                (-1..=1).any(|y| (-1..=1).any(|z| built.contains(&(k + IVec3::new(x, y, z)))))
            })
        })
    };
    let pieces: Vec<HashSet<IVec3>> = plan
        .pieces
        .iter()
        .map(|p| cells(&p.vertices, &p.triangles))
        .collect();
    let mut loose = 0;
    for (number, step) in plan.steps.iter().enumerate().skip(1) {
        let mut built = HashSet::new();
        for (piece, own) in plan.pieces.iter().zip(&pieces) {
            if piece.step < number && plan.stands(piece, step.at + 1e-6) {
                built.extend(own.iter().copied());
            }
        }
        let new: Vec<&HashSet<IVec3>> = plan
            .pieces
            .iter()
            .zip(&pieces)
            .filter(|(p, _)| p.step == number)
            .map(|(_, own)| own)
            .collect();
        // At least the pieces of a step hang together with the rest.
        if !new.iter().any(|own| near(&built, own)) {
            loose += 1;
        }
    }
    loose
}

fn check_drones(case: &Case) {
    let Case {
        name,
        plan,
        around,
        crew,
        ..
    } = case;
    let small = crew.routes.iter().filter(|r| !r.heavy).count();
    let heavy = crew.routes.len() - small;
    let wanted = match (case.site.builder, case.site.slot) {
        (DockKind::Shipyard, 0) | (DockKind::Polier, _) => (3, 2),
        _ => (5, 0),
    };
    assert_eq!((small, heavy), wanted, "{name}");

    // Surface samples of everything that is ever built, in cells, with the
    // piece they belong to.
    let cell = 3.0;
    let mut matter: HashMap<IVec3, Vec<(Vec3, usize)>> = HashMap::new();
    for (number, piece) in plan.pieces.iter().enumerate() {
        for t in &piece.triangles {
            let [a, b, c] = t.map(|i| piece.vertices[i as usize].position);
            let n = (a.distance(b).max(a.distance(c)) / 0.8).ceil().max(1.0) as u32;
            for i in 0..=n {
                for j in 0..=n - i {
                    let p = a + (b - a) * (i as f32 / n as f32) + (c - a) * (j as f32 / n as f32);
                    matter
                        .entry((p / cell).floor().as_ivec3())
                        .or_default()
                        .push((p, number));
                }
            }
        }
    }
    let touches = |at: Vec3, radius: f32, work: f32| {
        let low = ((at - radius) / cell).floor().as_ivec3();
        let high = ((at + radius) / cell).floor().as_ivec3();
        (low.x..=high.x).any(|x| {
            (low.y..=high.y).any(|y| {
                (low.z..=high.z).any(|z| {
                    matter.get(&IVec3::new(x, y, z)).is_some_and(|points| {
                        points.iter().any(|&(p, piece)| {
                            p.distance_squared(at) < radius * radius
                                && plan.stands(&plan.pieces[piece], work)
                        })
                    })
                })
            })
        })
    };

    let home = |route: &crate::build_crew::Route, time: f32| {
        let hatch = around.hatches[route.hatch];
        (route.pose(time).at - hatch.at).dot(hatch.out) < 0.0
    };
    for route in &crew.routes {
        let hatch = around.hatches[route.hatch];
        assert_eq!(hatch.heavy, route.heavy, "{name}");
        // Inside behind the shut hatch at the start and before the end.
        assert!(home(route, 0.0) && home(route, crew.cover), "{name}");
        assert!(
            home(route, crew.shut - crew.cover) && home(route, crew.seconds),
            "{name}: drone {} still out",
            route.hatch
        );
        assert!(
            route.keys.is_sorted_by(|a, b| a.time <= b.time + 1e-3),
            "{name}"
        );
        let half = if route.heavy { HEAVY_HALF } else { SMALL_HALF };
        let room = half.y * 0.9;
        let step = (crew.seconds / 1500.0).max(0.05);
        let mut time = 0.0;
        while time <= crew.seconds {
            let pose = route.pose(time);
            // Past the mouth of its own hatch.
            let out = (pose.at - hatch.at).dot(hatch.out) > half.z + 0.5;
            if out {
                assert!(
                    !touches(pose.at, room, crew.work(time)),
                    "{name}: drone {} in the hull at {} ({time} s)",
                    route.hatch,
                    pose.at
                );
                // The hull box of the Amboss holds its own hatches.
                let leaving = |low: Vec3, high: Vec3| {
                    hatch.at.clamp(low, high) == hatch.at && pose.at.distance(hatch.at) < 16.0
                };
                for &(low, high) in around.obstacles.iter().filter(|b| !leaving(b.0, b.1)) {
                    assert!(
                        pose.at.clamp(low, high).distance(pose.at) > 0.5,
                        "{name}: drone {} in the builder at {} ({time} s)",
                        route.hatch,
                        pose.at
                    );
                }
                if let Some((low, high)) = around.clear {
                    assert!(
                        pose.at.cmpge(low).all() && pose.at.cmple(high).all(),
                        "{name}: drone {} leaves the dock at {} ({time} s)",
                        route.hatch,
                        pose.at
                    );
                }
            }
            if pose.work.is_some() {
                assert!(crew.open(time) == 1.0, "{name}");
            }
            time += step;
        }
    }

    // While a step appears every small drone welds on it, and each large
    // section arrives with its drone.
    let (from, to) = crew.window;
    assert!(from > 0.0 && to < crew.shut, "{name}");
    let mut delivered = 0;
    let (mut far, mut welds) = (0, 0);
    for step in &plan.steps {
        let time = from + step.at * (to - from) + 1e-3;
        for route in &crew.routes {
            let pose = route.pose(time);
            let on_step = |work: Vec3| step.points.iter().any(|p| p.distance(work) < 0.05);
            if !route.heavy {
                welds += 1;
                let work = pose.work.unwrap_or_else(|| panic!("{name}: idle drone"));
                assert!(on_step(work), "{name}: welds elsewhere");
                // Keel and inner parts lie deep inside the frames.
                let near = if matches!(step.stage, Stage::Inner | Stage::Keel | Stage::Frames) {
                    (plan.high - plan.low).max_element() / 2.0 + 20.0
                } else {
                    60.0
                };
                if pose.at.distance(work) > near {
                    println!(
                        "FAR {name}: {:?} {:?} at {} work {work} size {}",
                        step.stage,
                        route.face,
                        pose.at,
                        plan.high - plan.low
                    );
                    far += 1;
                }
            } else if pose.work.is_some_and(on_step) {
                delivered += 1;
            }
        }
    }
    // Now and then a drone has to reach through the frames.
    assert!(
        far * 10 <= welds,
        "{name}: {far} of {welds} welds from far away"
    );
    if heavy > 0 {
        assert!(delivered >= 2, "{name}: {delivered} sections");
        assert!(
            crew.routes.iter().any(|r| r.keys.iter().any(|k| k.carry)),
            "{name}"
        );
    }
}

fn check_all(builder: DockKind) {
    let mut loose = Vec::new();
    for (slot, product) in products(builder) {
        let case = case(builder, slot, product);
        check_plan(&case);
        check_drones(&case);
        let count = check_connected(&case);
        if count > 0 {
            loose.push((case.name, count));
        }
    }
    assert!(loose.is_empty(), "steps which float: {loose:#?}");
}

#[test]
fn every_ship_of_the_shipyard_is_built_sensibly() {
    check_all(DockKind::Shipyard);
}

#[test]
fn every_platform_and_satellite_of_the_amboss_is_built_sensibly() {
    check_all(DockKind::Amboss);
}

#[test]
fn every_station_of_the_polier_is_built_sensibly() {
    check_all(DockKind::Polier);
}

#[test]
fn a_small_ship_in_a_small_dock_and_the_holk_in_the_large_one() {
    for (slot, product) in [
        (
            1,
            BuildProduct::Ship(navpoint_simulation::ShipClassId::Scout),
        ),
        (
            0,
            BuildProduct::Ship(navpoint_simulation::ShipClassId::Hauler),
        ),
    ] {
        let case = case(DockKind::Shipyard, slot, product);
        check_plan(&case);
        check_drones(&case);
        // The model lies where the simulation says.
        let bounds = match product {
            BuildProduct::Ship(class) => ship_bounds(class),
            BuildProduct::Station(_) => unreachable!(),
        };
        assert!(case.plan.low.distance(bounds.min) < 4.0, "{}", case.name);
        assert!(case.plan.high.distance(bounds.max) < 4.0, "{}", case.name);
    }
}

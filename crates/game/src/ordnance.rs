//! What the weapons put into space, drawn from the simulation: projectiles,
//! mines and decoys with their models, sustained beams, point defense tracers
//! and the flashes of hits.  Nothing here decides anything.

use bevy::{asset::AssetServer, gltf::GltfAssetLabel, prelude::*};
use navpoint_simulation::{
    CombatEvent, Decoy, PlayerShip, Projectile, ProjectileKind, SustainedBeams, WeaponFamily,
};

use crate::{hardpoint_view::HardpointView, weapon_assets::MuzzleNodes};

/// The ammunition with a model in `assets/runtime/projectiles`.  Cannon, armour
/// piercing, point defense and flak rounds hit at once and have none.
pub(crate) const ORDNANCE_MODELS: &[&str] = &[
    "rail_slug",
    "rail_heavy",
    "rail_penetrator",
    "swarm_pack",
    "swarm_hunter",
    "swarm_area",
    "swarm_dense",
    "missile",
    "missile_chaser",
    "missile_breaker",
    "missile_hardened",
    "torpedo",
    "torpedo_siege",
    "torpedo_light",
    "torpedo_emp",
    "mine_contact",
    "mine_proximity",
    "mine_sticky",
    "mine_lure",
    "decoy",
];

/// What a lure mine looks like to everyone but its layer.
const LURE_CARGO: &str = "m2_ships/cargo.container.v3.small.lod0.glb";
const DECOY_MODEL: &str = "projectiles/projectile.decoy.lod0.glb";
/// A point defense tracer stays this long.
const TRACER_SECONDS: f32 = 0.12;

pub(crate) fn projectile_model(ammo_id: &str) -> Option<String> {
    ORDNANCE_MODELS
        .contains(&ammo_id)
        .then(|| format!("projectiles/projectile.{ammo_id}.lod0.glb"))
}

/// The model `viewer` sees for a projectile.
fn model_for(projectile: &Projectile, viewer: Option<Entity>) -> Option<String> {
    if viewer.is_some_and(|viewer| projectile.appears_as_cargo(viewer)) {
        return Some(LURE_CARGO.to_string());
    }
    projectile_model(projectile.weapon.ammo?.id)
}

/// Events of the fixed steps which have something to show.
#[derive(Resource, Default)]
pub(crate) struct PendingOrdnanceEvents(pub(crate) Vec<CombatEvent>);

pub(crate) fn has_visual(event: &CombatEvent) -> bool {
    matches!(
        event,
        CombatEvent::MineLaid { .. }
            | CombatEvent::ProjectileImpact { .. }
            | CombatEvent::ProjectileIntercepted { .. }
            | CombatEvent::ProjectileDecoyed { .. }
            | CombatEvent::PointDefenseFired { .. }
            | CombatEvent::EffectApplied { .. }
    )
}

/// A projectile or decoy which already carries its visual.
#[derive(Component)]
pub(crate) struct OrdnanceVisual;

/// A short-lived flash or tracer; `size` is the scale it starts with.
#[derive(Component)]
pub(crate) struct Flash {
    remaining: f32,
    total: f32,
    size: Vec3,
}

#[derive(Component)]
pub(crate) struct SustainedBeamVisual;

#[derive(Resource, Clone)]
pub(crate) struct OrdnanceAssets {
    sphere: Handle<Mesh>,
    cylinder: Handle<Mesh>,
    engine: Handle<StandardMaterial>,
    hit: Handle<StandardMaterial>,
    intercept: Handle<StandardMaterial>,
    emp: Handle<StandardMaterial>,
    beam: Handle<StandardMaterial>,
}

/// Unlit materials show their base colour, so it keeps the hue of `colour`.
fn glow(materials: &mut Assets<StandardMaterial>, colour: LinearRgba) -> Handle<StandardMaterial> {
    let peak = colour.red.max(colour.green).max(colour.blue).max(1.0);
    materials.add(StandardMaterial {
        base_color: Color::LinearRgba(LinearRgba::new(
            colour.red / peak,
            colour.green / peak,
            colour.blue / peak,
            1.0,
        )),
        emissive: colour,
        unlit: true,
        ..default()
    })
}

/// `None` without the asset stores of a renderer.
fn assets(world: &mut World) -> Option<OrdnanceAssets> {
    if let Some(assets) = world.get_resource::<OrdnanceAssets>() {
        return Some(assets.clone());
    }
    let mut meshes = world.get_resource_mut::<Assets<Mesh>>()?;
    let sphere = meshes.add(Sphere::new(1.0));
    let cylinder = meshes.add(Cylinder::new(1.0, 1.0));
    let mut materials = world.get_resource_mut::<Assets<StandardMaterial>>()?;
    let assets = OrdnanceAssets {
        sphere,
        cylinder,
        engine: glow(&mut materials, LinearRgba::new(6.0, 3.0, 0.8, 1.0)),
        hit: glow(&mut materials, LinearRgba::new(8.0, 4.5, 1.2, 1.0)),
        intercept: glow(&mut materials, LinearRgba::new(3.0, 6.0, 8.0, 1.0)),
        emp: glow(&mut materials, LinearRgba::new(2.0, 2.5, 9.0, 1.0)),
        beam: glow(&mut materials, LinearRgba::new(6.5, 1.0, 2.5, 1.0)),
    };
    world.insert_resource(assets.clone());
    Some(assets)
}

/// A unit cylinder stretched from `from` to `to`.
fn segment(from: Vec3, to: Vec3, radius: f32) -> Transform {
    let delta = to - from;
    let length = delta.length().max(0.001);
    Transform::from_translation((from + to) * 0.5)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, delta / length))
        .with_scale(Vec3::new(radius, length, radius))
}

fn pointing(direction: Vec3) -> Quat {
    Quat::from_rotation_arc(Vec3::NEG_Z, direction.normalize_or(Vec3::NEG_Z))
}

/// Middle of the muzzles of the model on a ship mount, once it is attached.
pub(crate) fn muzzle_position(world: &mut World, ship: Entity, mount: usize) -> Option<Vec3> {
    let module_mesh = world
        .query::<&HardpointView>()
        .iter(world)
        .find(|view| !view.station && view.owner == ship && view.hardpoint_index == mount)?
        .module_mesh;
    let points = world
        .get::<MuzzleNodes>(module_mesh)?
        .0
        .iter()
        .filter_map(|&node| world.get::<GlobalTransform>(node))
        .map(GlobalTransform::translation)
        .collect::<Vec<_>>();
    (!points.is_empty()).then(|| points.iter().sum::<Vec3>() / points.len() as f32)
}

fn attach_model(world: &mut World, entity: Entity, path: String) {
    let Some(server) = world.get_resource::<AssetServer>() else {
        return;
    };
    let scene = server.load(GltfAssetLabel::Scene(0).from_asset(path));
    world.spawn((
        ChildOf(entity),
        WorldAssetRoot(scene),
        Visibility::Inherited,
    ));
}

fn attach_glow(world: &mut World, entity: Entity, at: Vec3, radius: f32) {
    let Some(assets) = assets(world) else {
        return;
    };
    world.spawn((
        ChildOf(entity),
        Mesh3d(assets.sphere),
        MeshMaterial3d(assets.engine),
        Transform::from_translation(at).with_scale(Vec3::splat(radius)),
    ));
}

fn sync_projectiles(world: &mut World) {
    let viewer = world
        .query_filtered::<Entity, With<PlayerShip>>()
        .iter(world)
        .next();
    let new = world
        .query_filtered::<(Entity, &Projectile), Without<OrdnanceVisual>>()
        .iter(world)
        .map(|(entity, projectile)| (entity, projectile.kind, model_for(projectile, viewer)))
        .collect::<Vec<_>>();
    for (entity, kind, model) in new {
        world.entity_mut(entity).insert((
            OrdnanceVisual,
            Transform::default(),
            Visibility::default(),
        ));
        if let Some(model) = model {
            attach_model(world, entity, model);
        }
        match kind {
            ProjectileKind::SwarmRocket => attach_glow(world, entity, Vec3::Z * 0.8, 0.35),
            ProjectileKind::Missile => attach_glow(world, entity, Vec3::Z * 1.7, 0.55),
            ProjectileKind::Torpedo => attach_glow(world, entity, Vec3::Z * 3.0, 0.9),
            ProjectileKind::Slug | ProjectileKind::Mine => {}
        }
    }
    let mut flying = world.query::<(&Projectile, &mut Transform)>();
    for (projectile, mut transform) in flying.iter_mut(world) {
        transform.translation = projectile.position;
        transform.rotation = pointing(projectile.direction);
    }

    let new = world
        .query_filtered::<Entity, (With<Decoy>, Without<OrdnanceVisual>)>()
        .iter(world)
        .collect::<Vec<_>>();
    for entity in new {
        world.entity_mut(entity).insert((
            OrdnanceVisual,
            Transform::default(),
            Visibility::default(),
        ));
        attach_model(world, entity, DECOY_MODEL.to_string());
        attach_glow(world, entity, Vec3::ZERO, 0.9);
    }
    let mut burning = world.query::<(&Decoy, &mut Transform)>();
    for (decoy, mut transform) in burning.iter_mut(world) {
        transform.translation = decoy.position;
    }
}

fn sync_sustained_beams(world: &mut World) {
    let running = world
        .query::<(Entity, &SustainedBeams)>()
        .iter(world)
        .flat_map(|(ship, active)| {
            active
                .beams
                .iter()
                .map(move |beam| (ship, beam.hardpoint_index, beam.from, beam.to))
        })
        .collect::<Vec<_>>();
    let pool = world
        .query_filtered::<Entity, With<SustainedBeamVisual>>()
        .iter(world)
        .collect::<Vec<_>>();
    for &spare in pool.iter().skip(running.len()) {
        world.entity_mut(spare).insert(Visibility::Hidden);
    }
    for (slot, (ship, mount, from, to)) in running.into_iter().enumerate() {
        let from = muzzle_position(world, ship, mount).unwrap_or(from);
        let transform = segment(from, to, 0.45);
        if let Some(&entity) = pool.get(slot) {
            world
                .entity_mut(entity)
                .insert((transform, Visibility::Visible));
        } else if let Some(assets) = assets(world) {
            world.spawn((
                SustainedBeamVisual,
                Mesh3d(assets.cylinder),
                MeshMaterial3d(assets.beam),
                transform,
                Visibility::Visible,
            ));
        }
    }
}

fn flash(
    world: &mut World,
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    transform: Transform,
    seconds: f32,
) {
    world.spawn((
        Flash {
            remaining: seconds,
            total: seconds,
            size: transform.scale,
        },
        Mesh3d(mesh),
        MeshMaterial3d(material),
        transform,
    ));
}

fn burst(
    world: &mut World,
    assets: &OrdnanceAssets,
    material: &Handle<StandardMaterial>,
    at: Vec3,
    radius: f32,
) {
    flash(
        world,
        assets.sphere.clone(),
        material.clone(),
        Transform::from_translation(at).with_scale(Vec3::splat(radius)),
        0.35,
    );
}

fn show_events(world: &mut World) {
    let events = std::mem::take(&mut world.get_resource_or_init::<PendingOrdnanceEvents>().0);
    if events.is_empty() {
        return;
    }
    let Some(assets) = assets(world) else {
        return;
    };
    for event in events {
        match event {
            CombatEvent::MineLaid { position, .. } => {
                burst(world, &assets, &assets.engine, position, 1.2);
            }
            CombatEvent::ProjectileImpact {
                weapon, position, ..
            } => {
                let radius = match weapon.family {
                    WeaponFamily::Torpedo => 9.0,
                    WeaponFamily::GuidedMissile => 5.0,
                    _ => 2.5,
                };
                // An area weapon shows how far it reaches.
                burst(
                    world,
                    &assets,
                    &assets.hit,
                    position,
                    weapon.blast_radius.max(radius),
                );
            }
            CombatEvent::ProjectileIntercepted { position, .. }
            | CombatEvent::ProjectileDecoyed { position, .. } => {
                burst(world, &assets, &assets.intercept, position, 3.0);
            }
            CombatEvent::PointDefenseFired {
                owner,
                hardpoint_index,
                from,
                to,
                ..
            } => {
                let from = muzzle_position(world, owner, hardpoint_index).unwrap_or(from);
                flash(
                    world,
                    assets.cylinder.clone(),
                    assets.intercept.clone(),
                    segment(from, to, 0.18),
                    TRACER_SECONDS,
                );
            }
            CombatEvent::EffectApplied { target, .. } => {
                let at = world
                    .get::<navpoint_simulation::Position>(target)
                    .map(|position| position.0);
                if let Some(at) = at {
                    burst(world, &assets, &assets.emp, at, 6.0);
                }
            }
            _ => {}
        }
    }
}

/// Flashes shrink away; tracers keep their length and get thinner.
fn fade_flashes(world: &mut World) {
    let dt = world
        .get_resource::<Time>()
        .map_or(1.0 / 60.0, |time| time.delta_secs());
    let mut burnt_out = Vec::new();
    let mut flashes = world.query::<(Entity, &mut Flash, &mut Transform)>();
    for (entity, mut flash, mut transform) in flashes.iter_mut(world) {
        flash.remaining -= dt;
        if flash.remaining <= 0.0 {
            burnt_out.push(entity);
            continue;
        }
        let left = (flash.remaining / flash.total).clamp(0.0, 1.0);
        let round = flash.size.x == flash.size.y;
        transform.scale = if round {
            flash.size * (0.4 + 0.6 * left)
        } else {
            flash.size * Vec3::new(left, 1.0, left)
        };
    }
    for entity in burnt_out {
        world.despawn(entity);
    }
}

/// Remove every flash and sustained beam.
pub(crate) fn clear_effects(world: &mut World) {
    let effects = world
        .query_filtered::<Entity, Or<(With<Flash>, With<SustainedBeamVisual>)>>()
        .iter(world)
        .collect::<Vec<_>>();
    for entity in effects {
        world.despawn(entity);
    }
}

pub(crate) fn sync_ordnance(world: &mut World) {
    sync_projectiles(world);
    sync_sustained_beams(world);
    fade_flashes(world);
    show_events(world);
}

/// Streaks behind everything that flies and the trigger range of the player's
/// own mines.
pub(crate) fn draw_ordnance(
    mut gizmos: Gizmos,
    projectiles: Query<&Projectile>,
    players: Query<Entity, With<PlayerShip>>,
) {
    let player = players.iter().next();
    for projectile in &projectiles {
        let (length, colour) = match projectile.kind {
            ProjectileKind::Slug => (45.0, Color::srgba(0.75, 0.9, 1.0, 0.8)),
            ProjectileKind::SwarmRocket => (7.0, Color::srgba(1.0, 0.75, 0.3, 0.6)),
            ProjectileKind::Missile => (14.0, Color::srgba(1.0, 0.65, 0.25, 0.7)),
            ProjectileKind::Torpedo => (22.0, Color::srgba(1.0, 0.45, 0.2, 0.7)),
            ProjectileKind::Mine => {
                if player == Some(projectile.owner) {
                    gizmos.circle(
                        Isometry3d::new(
                            projectile.position,
                            Quat::from_rotation_x(core::f32::consts::FRAC_PI_2),
                        ),
                        projectile.weapon.range,
                        Color::srgba(1.0, 0.35, 0.25, 0.3),
                    );
                }
                continue;
            }
        };
        let tail = projectile.position - projectile.direction.normalize_or_zero() * length;
        gizmos.line(projectile.position, tail, colour);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use navpoint_simulation::{
        MODULE_DEFINITIONS, PendingShot, Position, TestSector, WeaponDefinition, WeaponSource,
        resolve_volley, spawn_test_sector, step,
    };

    fn weapon(id: &str) -> &'static WeaponDefinition {
        navpoint_simulation::weapon_by_id(id).unwrap()
    }

    fn fire(world: &mut World, owner: Entity, target: Entity, id: &str) {
        let weapon = weapon(id);
        let muzzle = world.get::<Position>(owner).unwrap().0;
        resolve_volley(
            world,
            &[PendingShot {
                source: WeaponSource::Ship,
                owner,
                hardpoint_index: 0,
                target,
                weapon_id: weapon.id,
                weapon,
                damage: weapon.damage,
                muzzle_position: muzzle,
                direction: Vec3::NEG_Z,
            }],
        );
    }

    fn world() -> (World, Entity, Entity) {
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        spawn_test_sector(&mut world);
        let sector = world.resource::<TestSector>().clone();
        (world, sector.player, sector.npcs[0])
    }

    #[test]
    fn every_projectile_weapon_has_a_model() {
        let runtime = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/runtime");
        for module in MODULE_DEFINITIONS {
            let Some(weapon) = module.weapon else {
                continue;
            };
            let flies = matches!(
                weapon.delivery,
                navpoint_simulation::Delivery::Projectile { .. }
                    | navpoint_simulation::Delivery::Homing { .. }
                    | navpoint_simulation::Delivery::Mine
            );
            if !flies {
                continue;
            }
            let path = weapon
                .ammo
                .and_then(|ammo| projectile_model(ammo.id))
                .unwrap_or_else(|| panic!("{} has no projectile model", weapon.id));
            assert!(runtime.join(&path).is_file(), "{path}");
        }
        assert!(runtime.join(LURE_CARGO).is_file());
        assert!(runtime.join(DECOY_MODEL).is_file());
    }

    #[test]
    fn projectiles_are_shown_where_the_simulation_has_them() {
        let (mut world, player, npc) = world();
        fire(&mut world, player, npc, "weapon.torpedo.base.l");
        sync_ordnance(&mut world);
        step(&mut world);
        sync_ordnance(&mut world);
        let shown = world
            .query_filtered::<(&Projectile, &Transform), With<OrdnanceVisual>>()
            .iter(&world)
            .collect::<Vec<_>>();
        assert!(!shown.is_empty());
        for (projectile, transform) in shown {
            assert_eq!(transform.translation, projectile.position);
            assert!((transform.rotation * Vec3::NEG_Z).abs_diff_eq(projectile.direction, 1e-4));
        }
    }

    #[test]
    fn a_lure_mine_is_cargo_to_everyone_but_its_layer() {
        let (mut world, player, npc) = world();
        fire(&mut world, npc, player, "weapon.mine.lure.s");
        let mine = world.query::<&Projectile>().iter(&world).next().unwrap();
        assert_eq!(model_for(mine, Some(player)).as_deref(), Some(LURE_CARGO));
        assert_eq!(
            model_for(mine, Some(npc)).as_deref(),
            Some("projectiles/projectile.mine_lure.lod0.glb")
        );
    }

    #[test]
    fn only_weapons_which_hit_at_once_draw_a_pulse() {
        use crate::combat_beams::draws_pulse;
        assert!(draws_pulse(weapon("weapon.pulse_turret.long.l")));
        for id in [
            "weapon.heavy_laser.cutter.l",
            "weapon.missile.base.m",
            "weapon.railgun.base.s",
            "weapon.mine.base.s",
        ] {
            assert!(!draws_pulse(weapon(id)), "{id}");
        }
    }

    #[test]
    fn hits_flash_and_the_flash_burns_out() {
        let (mut world, player, _) = world();
        world.insert_resource(PendingOrdnanceEvents(vec![
            CombatEvent::PointDefenseFired {
                owner: player,
                hardpoint_index: 2,
                weapon: weapon("weapon.point_defense.base.s"),
                from: Vec3::ZERO,
                to: Vec3::X * 40.0,
            },
        ]));
        sync_ordnance(&mut world);
        let flashes = |world: &mut World| world.query::<&Flash>().iter(world).count();
        assert_eq!(flashes(&mut world), 1);
        for _ in 0..30 {
            sync_ordnance(&mut world);
        }
        assert_eq!(flashes(&mut world), 0);

        world.insert_resource(PendingOrdnanceEvents(vec![CombatEvent::MineLaid {
            owner: player,
            weapon: weapon("weapon.mine.base.s"),
            position: Vec3::ZERO,
        }]));
        sync_ordnance(&mut world);
        clear_effects(&mut world);
        assert_eq!(flashes(&mut world), 0);
    }
}

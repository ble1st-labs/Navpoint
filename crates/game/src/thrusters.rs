//! Schubdüsen abgetrennter Teile (Rettungskapseln, Container): kurze, sichtbare
//! Gasstöße, solange das Teil treibt.

use bevy::prelude::*;

/// Abgetrennte Teile treiben so lange und stehen dann fest.
pub(crate) const DRIFT_SECONDS: f32 = 10.0;
/// Ab hier bremsen die Gegendüsen; entspricht `ESCAPE_POD_BRAKE_TICKS`.
const BRAKE_AT: f32 = 7.0;
const ACCEL_SECONDS: f32 = 2.0;

/// Covered fraction of the drift distance after `elapsed` seconds: main thrust
/// accelerates, the part coasts, counter thrust brakes it to a standstill.
pub(crate) fn drift_progress(elapsed: f32) -> f32 {
    let t = elapsed.clamp(0.0, DRIFT_SECONDS);
    let brake = DRIFT_SECONDS - BRAKE_AT;
    let peak = 1.0 / (DRIFT_SECONDS - 0.5 * (ACCEL_SECONDS + brake));
    if t < ACCEL_SECONDS {
        0.5 * peak * t * t / ACCEL_SECONDS
    } else if t < BRAKE_AT {
        peak * (t - 0.5 * ACCEL_SECONDS)
    } else {
        let left = DRIFT_SECONDS - t;
        1.0 - 0.5 * peak * left * left / brake
    }
}

const PUFF_INTERVAL: f32 = 0.04;
const PUFF_LIFE: f32 = 0.7;
const PUFF_SPEED: f32 = 11.0;

/// Nozzles of a detached part in its local frame; present while it drifts.
#[derive(Component)]
pub(crate) struct Thrusting {
    nozzles: [Vec3; 2],
    brake_nozzles: [Vec3; 2],
    exhaust: Vec3,
    size: f32,
    elapsed: f32,
    since_puff: f32,
    count: u32,
}

impl Thrusting {
    #[cfg(test)]
    pub(crate) fn exhaust(&self) -> Vec3 {
        self.exhaust
    }

    pub(crate) fn new(
        nozzles: [Vec3; 2],
        brake_nozzles: [Vec3; 2],
        exhaust: Vec3,
        size: f32,
    ) -> Self {
        Self {
            nozzles,
            brake_nozzles,
            exhaust: exhaust.normalize_or_zero(),
            size,
            elapsed: 0.0,
            since_puff: PUFF_INTERVAL,
            count: 0,
        }
    }
}

#[derive(Component)]
pub(crate) struct Puff {
    velocity: Vec3,
    size: f32,
    age: f32,
}

#[derive(Resource, Clone)]
pub(crate) struct PuffAssets {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
}

pub(crate) fn emit_puffs(
    mut commands: Commands,
    time: Res<Time>,
    cached: Option<Res<PuffAssets>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    mut thrusters: Query<(Entity, &mut Thrusting)>,
) {
    let assets = if let Some(cached) = cached {
        cached.clone()
    } else {
        let (Some(mut meshes), Some(mut materials)) = (meshes, materials) else {
            return;
        };
        let assets = PuffAssets {
            mesh: meshes.add(Sphere::new(1.0).mesh().uv(8, 6)),
            material: materials.add(StandardMaterial {
                base_color: Color::srgba(0.82, 0.9, 1.0, 0.6),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                ..default()
            }),
        };
        commands.insert_resource(assets.clone());
        assets
    };
    for (entity, mut thruster) in &mut thrusters {
        thruster.elapsed += time.delta_secs();
        if thruster.elapsed >= DRIFT_SECONDS {
            commands.entity(entity).remove::<Thrusting>();
            continue;
        }
        thruster.since_puff += time.delta_secs();
        if thruster.since_puff < PUFF_INTERVAL {
            continue;
        }
        thruster.since_puff = 0.0;
        thruster.count += 1;
        // Braking fires the opposite nozzles in the opposite direction.
        let (nozzles, exhaust) = if thruster.elapsed < BRAKE_AT {
            (thruster.nozzles, thruster.exhaust)
        } else {
            (thruster.brake_nozzles, -thruster.exhaust)
        };
        for nozzle in nozzles {
            spawn_puff(
                &mut commands,
                &assets,
                entity,
                nozzle,
                exhaust,
                thruster.size,
                thruster.count,
            );
        }
    }
}

/// One gas puff as a child of `parent`, in its local frame.
pub(crate) fn spawn_puff(
    commands: &mut Commands,
    assets: &PuffAssets,
    parent: Entity,
    nozzle: Vec3,
    exhaust: Vec3,
    size: f32,
    count: u32,
) {
    // Small deterministic spread so the jet reads as gas, not as a rod.
    let phase = count as f32 * 2.4;
    let spread = Vec3::new(phase.sin(), (phase * 1.7).cos(), (phase * 0.6).sin()) * 0.16;
    commands.spawn((
        ChildOf(parent),
        Puff {
            velocity: (exhaust + spread) * PUFF_SPEED,
            size,
            age: 0.0,
        },
        Mesh3d(assets.mesh.clone()),
        MeshMaterial3d(assets.material.clone()),
        Transform::from_translation(nozzle).with_scale(Vec3::splat(size * 0.5)),
        Visibility::Inherited,
    ));
}

/// Move, grow and finally remove the puffs.
pub(crate) fn animate_puffs(
    mut commands: Commands,
    time: Res<Time>,
    mut puffs: Query<(Entity, &mut Puff, &mut Transform)>,
) {
    for (entity, mut puff, mut transform) in &mut puffs {
        puff.age += time.delta_secs();
        let t = puff.age / PUFF_LIFE;
        if t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation += puff.velocity * time.delta_secs();
        // Expand, then thin out to nothing.
        let size = puff.size * (0.5 + 2.2 * t) * (1.0 - t * t);
        transform.scale = Vec3::splat(size);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drift_accelerates_brakes_and_stands() {
        assert_eq!(drift_progress(0.0), 0.0);
        assert!((drift_progress(DRIFT_SECONDS) - 1.0).abs() < 1e-6);
        assert_eq!(drift_progress(19.0), drift_progress(DRIFT_SECONDS));
        let speed = |t: f32| drift_progress(t + 0.05) - drift_progress(t);
        assert!(speed(0.2) < speed(4.0), "accelerating");
        assert!(
            speed(9.6) < speed(7.2) && speed(7.2) < speed(4.0),
            "braking"
        );
        assert!(speed(9.95) < 0.1 * speed(4.0), "almost still at the end");
    }
}

//! Headless proofs and regression tests for event-partitioned turret coverage.

use bevy_math::Vec3;
use navpoint_simulation::turret_coverage::{
    TurretDirectionStatus, TurretInterval, TurretIntervalKind, TurretIntervalReport,
    TurretIntervalStatus, combined_turret_direction_status, measure_combined_turret_coverage,
    measure_horizontal_turret_intervals, measure_turret_intervals,
    measure_turret_intervals_certified, turret_coverage_direction_grid,
    turret_interval_partition_is_valid, turret_interval_status_at,
};
use navpoint_simulation::{
    FiringArc, HAULER_HARDPOINTS, HAULER_SHIP_CLASS, HardpointDefinition, LocalAabb, SHIP_CLASSES,
    STANDARD_HARDPOINTS, STANDARD_SHIP_CLASS, ShipClassDefinition, direction_from_local_yaw_pitch,
};

const TAU: f64 = core::f64::consts::TAU;

fn full_arc() -> FiringArc {
    FiringArc {
        min_range: 0.0,
        max_range: 1_000.0,
        yaw_half_angle: core::f32::consts::PI,
        pitch_half_angle: core::f32::consts::FRAC_PI_2,
        min_pitch: Some(-core::f32::consts::FRAC_PI_2),
    }
}

fn synthetic_mount(id: &'static str, local_up: Vec3, local_direction: Vec3) -> HardpointDefinition {
    let mut mount = STANDARD_HARDPOINTS[2];
    mount.id = id;
    // occlusion_origin_local adds 1.5 along local_up for rotating mounts.
    // With dorsal +Y this puts the synthetic ray origin at (0, 10, 0).
    mount.local_position = Vec3::new(0.0, 8.5, 0.0);
    mount.local_direction = local_direction;
    mount.local_up = local_up;
    mount.firing_arc = full_arc();
    mount.rotation_speed = 1.0;
    mount
}

fn direction(azimuth_radians: f64, elevation_radians: f64) -> Vec3 {
    direction_from_local_yaw_pitch(azimuth_radians as f32, elevation_radians as f32)
}

type D3 = [f64; 3];

fn d3_dot(first: D3, second: D3) -> f64 {
    first[0] * second[0] + first[1] * second[1] + first[2] * second[2]
}

fn d3_cross(first: D3, second: D3) -> D3 {
    [
        first[1] * second[2] - first[2] * second[1],
        first[2] * second[0] - first[0] * second[2],
        first[0] * second[1] - first[1] * second[0],
    ]
}

fn d3_normalize(vector: D3) -> D3 {
    let length = d3_dot(vector, vector).sqrt();
    [vector[0] / length, vector[1] / length, vector[2] / length]
}

fn d3_from_vec3(vector: Vec3) -> D3 {
    [vector.x as f64, vector.y as f64, vector.z as f64]
}

/// Independent f64 cartesian arc oracle for test fixtures without boxes.
fn cartesian_arc_status(
    mount: &HardpointDefinition,
    azimuth_radians: f64,
    elevation_radians: f64,
) -> TurretIntervalStatus {
    let (sin_elevation, cos_elevation) = elevation_radians.sin_cos();
    let direction = [
        cos_elevation * azimuth_radians.sin(),
        sin_elevation,
        -cos_elevation * azimuth_radians.cos(),
    ];
    let forward = d3_normalize(d3_from_vec3(mount.local_direction));
    let up_hint = d3_normalize(d3_from_vec3(mount.local_up));
    let right = d3_normalize(d3_cross(forward, up_hint));
    let up = d3_normalize(d3_cross(right, forward));
    let x = d3_dot(direction, right);
    let y = d3_dot(direction, up);
    let forward_component = d3_dot(direction, forward);
    let local = d3_normalize([x, y, -forward_component]);
    let horizontal = local[0].hypot(local[2]);
    let yaw = if horizontal == 0.0 {
        0.0
    } else {
        local[0].atan2(-local[2])
    };
    let pitch = local[1].atan2(horizontal);
    let arc = mount.firing_arc;
    let lower = arc.lower_pitch_bound() as f64;
    let upper = arc.upper_pitch_bound() as f64;
    if yaw.is_finite()
        && pitch.is_finite()
        && yaw.abs() <= arc.yaw_half_angle as f64
        && pitch >= lower
        && pitch <= upper
    {
        TurretIntervalStatus::Covered
    } else {
        TurretIntervalStatus::OutsideAllArcs
    }
}

fn cartesian_aabb_status(
    mount: &HardpointDefinition,
    boxes: &[LocalAabb],
    azimuth_radians: f64,
    elevation_radians: f64,
) -> TurretIntervalStatus {
    let (sin_elevation, cos_elevation) = elevation_radians.sin_cos();
    let direction = d3_normalize([
        cos_elevation * azimuth_radians.sin(),
        sin_elevation,
        -cos_elevation * azimuth_radians.cos(),
    ]);
    let position = d3_from_vec3(mount.local_position);
    let up = d3_from_vec3(mount.local_up);
    let origin = [
        position[0] + up[0] * 1.5,
        position[1] + up[1] * 1.5,
        position[2] + up[2] * 1.5,
    ];
    let near = 0.35f32 as f64;
    let inflation = 0.25f32 as f64;
    let inflated: Vec<(D3, D3)> = boxes
        .iter()
        .map(|aabb| {
            let min = d3_from_vec3(aabb.min);
            let max = d3_from_vec3(aabb.max);
            (
                [min[0] - inflation, min[1] - inflation, min[2] - inflation],
                [max[0] + inflation, max[1] + inflation, max[2] + inflation],
            )
        })
        .collect();
    let mut max_distance = near;
    for (min, max) in &inflated {
        for x in [min[0], max[0]] {
            for y in [min[1], max[1]] {
                for z in [min[2], max[2]] {
                    let delta = [x - origin[0], y - origin[1], z - origin[2]];
                    max_distance = max_distance.max(d3_dot(delta, delta).sqrt());
                }
            }
        }
    }
    let far = max_distance + near;
    for (min, max) in inflated {
        let mut t_min = near;
        let mut t_max = far;
        let mut intersects = far > near;
        for axis in 0..3 {
            let o = origin[axis];
            let d = direction[axis];
            if d.abs() < 1e-8f32 as f64 {
                if o < min[axis] || o > max[axis] {
                    intersects = false;
                    break;
                }
            } else {
                let inverse = 1.0 / d;
                let mut first = (min[axis] - o) * inverse;
                let mut second = (max[axis] - o) * inverse;
                if first > second {
                    core::mem::swap(&mut first, &mut second);
                }
                t_min = t_min.max(first);
                t_max = t_max.min(second);
                if t_min > t_max {
                    intersects = false;
                    break;
                }
            }
        }
        if intersects && t_max > near && t_min <= t_max {
            return TurretIntervalStatus::SelfOccluded;
        }
    }
    TurretIntervalStatus::Covered
}

fn next_up_f32(value: f32) -> f32 {
    if value.is_nan() || value == f32::INFINITY {
        value
    } else if value == f32::NEG_INFINITY {
        -f32::MAX
    } else if value == 0.0 {
        f32::from_bits(1)
    } else if value > 0.0 {
        f32::from_bits(value.to_bits() + 1)
    } else {
        f32::from_bits(value.to_bits() - 1)
    }
}

fn next_down_f32(value: f32) -> f32 {
    if value.is_nan() || value == f32::NEG_INFINITY {
        value
    } else if value == f32::INFINITY {
        f32::MAX
    } else if value == 0.0 {
        -f32::from_bits(1)
    } else if value > 0.0 {
        f32::from_bits(value.to_bits() - 1)
    } else {
        f32::from_bits(value.to_bits() + 1)
    }
}

fn next_up_f64(value: f64) -> f64 {
    if value.is_nan() || value == f64::INFINITY {
        value
    } else if value == f64::NEG_INFINITY {
        -f64::MAX
    } else if value == 0.0 {
        f64::from_bits(1)
    } else if value > 0.0 {
        f64::from_bits(value.to_bits() + 1)
    } else {
        f64::from_bits(value.to_bits() - 1)
    }
}

fn next_down_f64(value: f64) -> f64 {
    if value.is_nan() || value == f64::NEG_INFINITY {
        value
    } else if value == f64::INFINITY {
        f64::MAX
    } else if value == 0.0 {
        -f64::from_bits(1)
    } else if value > 0.0 {
        f64::from_bits(value.to_bits() - 1)
    } else {
        f64::from_bits(value.to_bits() + 1)
    }
}

fn cartesian_direction(azimuth_radians: f64, elevation_radians: f64) -> D3 {
    if elevation_radians == core::f64::consts::FRAC_PI_2 {
        [0.0, 1.0, 0.0]
    } else if elevation_radians == -core::f64::consts::FRAC_PI_2 {
        [0.0, -1.0, 0.0]
    } else {
        let (sin_elevation, cos_elevation) = elevation_radians.sin_cos();
        [
            cos_elevation * azimuth_radians.sin(),
            sin_elevation,
            -cos_elevation * azimuth_radians.cos(),
        ]
    }
}

/// Independent f64 cartesian arc oracle for test fixtures without boxes.
fn mutation_cartesian_arc_status(
    mount: &HardpointDefinition,
    azimuth_radians: f64,
    elevation_radians: f64,
) -> TurretIntervalStatus {
    let direction = cartesian_direction(azimuth_radians, elevation_radians);
    let forward = d3_normalize(d3_from_vec3(mount.local_direction));
    let up_hint = d3_normalize(d3_from_vec3(mount.local_up));
    let right = d3_normalize(d3_cross(forward, up_hint));
    let up = d3_normalize(d3_cross(right, forward));
    let x = d3_dot(direction, right);
    let y = d3_dot(direction, up);
    let forward_component = d3_dot(direction, forward);
    let local = d3_normalize([x, y, -forward_component]);
    let horizontal = local[0].hypot(local[2]);
    let yaw = if horizontal == 0.0 {
        0.0
    } else {
        local[0].atan2(-local[2])
    };
    let pitch = local[1].atan2(horizontal);
    let arc = mount.firing_arc;
    let lower = arc.lower_pitch_bound() as f64;
    let upper = arc.upper_pitch_bound() as f64;
    if yaw.is_finite()
        && pitch.is_finite()
        && yaw.abs() <= arc.yaw_half_angle as f64
        && pitch >= lower
        && pitch <= upper
    {
        TurretIntervalStatus::Covered
    } else {
        TurretIntervalStatus::OutsideAllArcs
    }
}

fn mutation_origin(mount: &HardpointDefinition) -> D3 {
    let position = d3_from_vec3(mount.local_position);
    let up = d3_from_vec3(mount.local_up);
    [
        position[0] + up[0] * 1.5,
        position[1] + up[1] * 1.5,
        position[2] + up[2] * 1.5,
    ]
}

fn mutation_inflated_boxes(boxes: &[LocalAabb]) -> Vec<(D3, D3)> {
    let inflation = 0.25f32 as f64;
    boxes
        .iter()
        .map(|aabb| {
            let min = d3_from_vec3(aabb.min);
            let max = d3_from_vec3(aabb.max);
            (
                [min[0] - inflation, min[1] - inflation, min[2] - inflation],
                [max[0] + inflation, max[1] + inflation, max[2] + inflation],
            )
        })
        .collect()
}

fn mutation_far_bound_from_inflated(origin: D3, inflated: &[(D3, D3)], near: f64) -> f64 {
    let mut max_distance = near;
    for (min, max) in inflated {
        for x in [min[0], max[0]] {
            for y in [min[1], max[1]] {
                for z in [min[2], max[2]] {
                    let delta = [x - origin[0], y - origin[1], z - origin[2]];
                    max_distance = max_distance.max(d3_dot(delta, delta).sqrt());
                }
            }
        }
    }
    max_distance + near
}

fn mutation_aabb_status_from_inflated(
    origin: D3,
    inflated: &[(D3, D3)],
    direction: D3,
    near: f64,
    far: f64,
    parallel_epsilon: f64,
) -> TurretIntervalStatus {
    let direction = d3_normalize(direction);
    for (min, max) in inflated {
        let mut t_min = near;
        let mut t_max = far;
        let mut intersects = far > near;
        for axis in 0..3 {
            let o = origin[axis];
            let d = direction[axis];
            if d.abs() < parallel_epsilon {
                if o < min[axis] || o > max[axis] {
                    intersects = false;
                    break;
                }
            } else {
                let inverse = 1.0 / d;
                let mut first = (min[axis] - o) * inverse;
                let mut second = (max[axis] - o) * inverse;
                if first > second {
                    core::mem::swap(&mut first, &mut second);
                }
                t_min = t_min.max(first);
                t_max = t_max.min(second);
                if t_min > t_max {
                    intersects = false;
                    break;
                }
            }
        }
        if intersects && t_max > near && t_min <= t_max {
            return TurretIntervalStatus::SelfOccluded;
        }
    }
    TurretIntervalStatus::Covered
}

fn mutation_cartesian_aabb_status_with_constants(
    mount: &HardpointDefinition,
    boxes: &[LocalAabb],
    azimuth_radians: f64,
    elevation_radians: f64,
    near: f64,
    parallel_epsilon: f64,
) -> TurretIntervalStatus {
    let origin = mutation_origin(mount);
    let inflated = mutation_inflated_boxes(boxes);
    let far = mutation_far_bound_from_inflated(origin, &inflated, near);
    mutation_aabb_status_from_inflated(
        origin,
        &inflated,
        cartesian_direction(azimuth_radians, elevation_radians),
        near,
        far,
        parallel_epsilon,
    )
}

fn mutation_cartesian_aabb_status(
    mount: &HardpointDefinition,
    boxes: &[LocalAabb],
    azimuth_radians: f64,
    elevation_radians: f64,
) -> TurretIntervalStatus {
    mutation_cartesian_aabb_status_with_constants(
        mount,
        boxes,
        azimuth_radians,
        elevation_radians,
        0.35f32 as f64,
        1e-8f32 as f64,
    )
}

fn assert_open_cells_match_f64_oracle(
    report: &TurretIntervalReport,
    mount: &HardpointDefinition,
    boxes: &[LocalAabb],
    elevation: f64,
) {
    for interval in &report.all_mount_union {
        if interval.kind != TurretIntervalKind::Open
            || interval.status == TurretIntervalStatus::Unresolved
        {
            continue;
        }
        for fraction in [0.11, 0.37, 0.63, 0.89] {
            let azimuth =
                interval.start_radians + (interval.end_radians - interval.start_radians) * fraction;
            let expected = if boxes.is_empty() {
                cartesian_arc_status(mount, azimuth, elevation)
            } else {
                cartesian_aabb_status(mount, boxes, azimuth, elevation)
            };
            assert_eq!(
                interval.status,
                expected,
                "cell {:?}, fraction {fraction}, azimuth {}",
                interval,
                azimuth.to_degrees()
            );
        }
    }
}

fn independent_mount_status(
    mount: &HardpointDefinition,
    boxes: &[LocalAabb],
    azimuth_radians: f64,
    elevation_radians: f64,
) -> TurretIntervalStatus {
    let arc = mutation_cartesian_arc_status(mount, azimuth_radians, elevation_radians);
    if arc != TurretIntervalStatus::Covered || boxes.is_empty() {
        arc
    } else {
        mutation_cartesian_aabb_status(mount, boxes, azimuth_radians, elevation_radians)
    }
}

fn assert_covered_cells_match_independent_oracle(
    report: &TurretIntervalReport,
    mount: &HardpointDefinition,
    boxes: &[LocalAabb],
    context: &str,
) {
    for interval in &report.all_mount_union {
        if interval.status != TurretIntervalStatus::Covered {
            continue;
        }
        let fractions: &[f64] = match interval.kind {
            TurretIntervalKind::Point => &[0.0],
            TurretIntervalKind::Open => &[0.11, 0.37, 0.63, 0.89],
        };
        for fraction in fractions {
            let azimuth =
                interval.start_radians + (interval.end_radians - interval.start_radians) * fraction;
            let expected =
                independent_mount_status(mount, boxes, azimuth, report.elevation_radians);
            assert_eq!(
                expected,
                TurretIntervalStatus::Covered,
                "false Covered in {context}: cell {interval:?}, fraction {fraction}, azimuth {}, elevation {}",
                azimuth.to_degrees(),
                report.elevation_radians
            );
        }
    }
    if report
        .all_mount_union
        .iter()
        .all(|interval| interval.status == TurretIntervalStatus::Unresolved)
    {
        assert_eq!(report.covered_azimuth_radians(), 0.0, "{context}");
        assert!(!report.is_continuously_covered(), "{context}");
    }
}

fn direct_status(
    mounts: &[HardpointDefinition],
    boxes: &[LocalAabb],
    ship_direction: Vec3,
) -> TurretIntervalStatus {
    match combined_turret_direction_status(mounts, ship_direction, boxes) {
        TurretDirectionStatus::Covered(_) => TurretIntervalStatus::Covered,
        TurretDirectionStatus::OutsideAllArcs => TurretIntervalStatus::OutsideAllArcs,
        TurretDirectionStatus::SelfOccluded => TurretIntervalStatus::SelfOccluded,
    }
}

fn assert_interval_partition(intervals: &[TurretInterval]) {
    assert!(turret_interval_partition_is_valid(intervals, false));
    assert!(!intervals.is_empty());
    let mut cursor = 0.0;
    let mut previous_point = None;
    for (index, interval) in intervals.iter().enumerate() {
        assert!(interval.start_radians.is_finite(), "interval {index}");
        assert!(interval.end_radians.is_finite(), "interval {index}");
        assert!(
            (interval.start_radians - cursor).abs() <= 1e-12,
            "gap/overlap before interval {index}: {:?}, cursor {cursor}",
            interval
        );
        assert_eq!(
            interval.start_radians, cursor,
            "strict gap/overlap before interval {index}: {interval:?}"
        );
        match interval.kind {
            TurretIntervalKind::Point => {
                assert_eq!(interval.start_radians, interval.end_radians);
                assert_ne!(previous_point, Some(interval.start_radians));
                previous_point = Some(interval.start_radians);
            }
            TurretIntervalKind::Open => {
                assert!(interval.end_radians > interval.start_radians);
                assert_eq!(
                    previous_point,
                    Some(interval.start_radians),
                    "Open interval {index} lacks its immediately preceding Point: {interval:?}"
                );
                cursor = interval.end_radians;
                previous_point = None;
            }
        }
    }
    assert!((cursor - TAU).abs() <= 1e-12, "cursor {cursor}");
    assert_eq!(cursor, TAU, "strict cursor {cursor}");
    let open_width: f64 = intervals.iter().map(TurretInterval::width_radians).sum();
    assert!((open_width - TAU).abs() <= 1e-9);
}

fn assert_partition(report: &TurretIntervalReport) {
    assert_eq!(report.mounts.len(), report.rotating_mounts);
    assert_interval_partition(&report.all_mount_union);
    assert_interval_partition_with_pole(&report.all_mount_union, report.is_pole);
    for mount in &report.mounts {
        assert_interval_partition(&mount.intervals);
    }
    let accounted = report.covered_azimuth_radians()
        + report.outside_all_arcs_azimuth_radians()
        + report.self_occluded_azimuth_radians()
        + report.unresolved_azimuth_radians();
    assert!((accounted - TAU).abs() <= 1e-9);
}

fn assert_real_class_row_has_resolved_open_cells(
    intervals: &[TurretInterval],
    class_name: &str,
    row_name: &str,
) {
    let mut resolved_open_cells = 0;
    let mut resolved_open_width = 0.0;
    for interval in intervals.iter().filter(|interval| {
        interval.kind == TurretIntervalKind::Open
            && interval.status != TurretIntervalStatus::Unresolved
    }) {
        resolved_open_cells += 1;
        resolved_open_width += interval.width_radians();
    }
    assert!(
        resolved_open_cells > 0,
        "real class {class_name} row {row_name} has no resolved Open cell"
    );
    assert!(
        resolved_open_width > 0.0,
        "real class {class_name} row {row_name} has no positive resolved width"
    );
}

fn assert_real_class_report_is_resolved(report: &TurretIntervalReport, class_name: &str) {
    assert_real_class_row_has_resolved_open_cells(&report.all_mount_union, class_name, "union");
    for mount in &report.mounts {
        assert_real_class_row_has_resolved_open_cells(&mount.intervals, class_name, mount.mount_id);
    }
}

fn assert_resolved_union_cells_match_direct(
    report: &TurretIntervalReport,
    mounts: &[HardpointDefinition],
    boxes: &[LocalAabb],
) {
    for interval in &report.all_mount_union {
        if interval.status == TurretIntervalStatus::Unresolved {
            continue;
        }
        let fractions: &[f64] = match interval.kind {
            TurretIntervalKind::Point => &[0.0],
            // Independent parity checks for certified cells only; an
            // Unresolved cell deliberately makes no parity claim.
            TurretIntervalKind::Open => &[0.37, 0.63],
        };
        for fraction in fractions {
            let azimuth =
                interval.start_radians + (interval.end_radians - interval.start_radians) * fraction;
            let ship_direction = if report.is_pole {
                if report.elevation_radians.is_sign_positive() {
                    Vec3::Y
                } else {
                    Vec3::NEG_Y
                }
            } else {
                direction(azimuth, report.elevation_radians)
            };
            assert_eq!(
                interval.status,
                direct_status(mounts, boxes, ship_direction),
                "azimuth {} at elevation {}",
                azimuth.to_degrees(),
                report.elevation_radians.to_degrees()
            );
        }
    }
}

fn assert_legacy_horizontal_samples_covered(mounts: &[HardpointDefinition], boxes: &[LocalAabb]) {
    for sample in turret_coverage_direction_grid()
        .into_iter()
        .filter(|sample| sample.elevation_degrees == 0)
    {
        assert!(
            matches!(
                combined_turret_direction_status(mounts, sample.direction, boxes),
                TurretDirectionStatus::Covered(_)
            ),
            "legacy sample {} must miss the synthetic gap",
            sample.azimuth_degrees
        );
    }
}

#[test]
fn full_dorsal_arc_is_continuous_and_deterministic() {
    let mounts = [synthetic_mount("synthetic_dorsal", Vec3::Y, Vec3::NEG_Z)];
    let report = measure_turret_intervals(&mounts, &[], 0.0);
    assert_partition(&report);
    assert_resolved_union_cells_match_direct(&report, &mounts, &[]);
    assert!(!report.has_unresolved(), "{:?}", report.all_mount_union);
    assert!(report.is_continuously_covered());
    assert!((report.covered_azimuth_radians() - TAU).abs() <= 1e-12);
    assert_eq!(report.status_at(0.0), Some(TurretIntervalStatus::Covered));
    assert_eq!(report.status_at(TAU), Some(TurretIntervalStatus::Covered));
    assert_eq!(report, measure_turret_intervals(&mounts, &[], 0.0));
}

#[test]
fn sub_five_degree_arc_gap_is_found_between_legacy_samples() {
    // The arc gap is centered at 182.5°, between the legacy 180° and 185°
    // samples, and is only 2° wide.
    let forward = direction_from_local_yaw_pitch(2.5f32.to_radians(), 0.0);
    let mut mount = synthetic_mount("synthetic_narrow_arc_gap", Vec3::Y, forward);
    mount.firing_arc.yaw_half_angle = core::f32::consts::PI - 1.0f32.to_radians();
    let mounts = [mount];
    assert_legacy_horizontal_samples_covered(&mounts, &[]);

    let report = measure_turret_intervals(&mounts, &[], 0.0);
    assert_partition(&report);
    assert_resolved_union_cells_match_direct(&report, &mounts, &[]);
    let gap = report.outside_all_arcs_azimuth_radians();
    assert!(gap > 1.9f64.to_radians(), "gap {}", gap.to_degrees());
    assert!(gap < 2.1f64.to_radians(), "gap {}", gap.to_degrees());
    assert_eq!(
        report.status_at(182.5f64.to_radians()),
        Some(TurretIntervalStatus::OutsideAllArcs)
    );
    assert_eq!(
        report.status_at(180f64.to_radians()),
        Some(TurretIntervalStatus::Covered)
    );
    assert_eq!(
        report.status_at(185f64.to_radians()),
        Some(TurretIntervalStatus::Covered)
    );
    assert!(!report.is_continuously_covered());
}

#[test]
fn arc_gap_across_the_pm_pi_seam_preserves_its_full_width() {
    // Rest forward is aft, so the missing rear arc is centered on ship
    // forward azimuth 0/360 and crosses the partition seam.
    let mut mount = synthetic_mount("synthetic_seam_gap", Vec3::Y, Vec3::Z);
    mount.firing_arc.yaw_half_angle = core::f32::consts::PI - 1.0f32.to_radians();
    let mounts = [mount];
    let report = measure_turret_intervals(&mounts, &[], 0.0);
    assert_partition(&report);
    assert_resolved_union_cells_match_direct(&report, &mounts, &[]);

    let gap = report.outside_all_arcs_azimuth_radians();
    assert!(gap > 1.9f64.to_radians(), "gap {}", gap.to_degrees());
    assert!(gap < 2.1f64.to_radians(), "gap {}", gap.to_degrees());
    for azimuth in [0.0, 0.5f64.to_radians(), 359.5f64.to_radians(), TAU] {
        assert_eq!(
            report.status_at(azimuth),
            Some(TurretIntervalStatus::OutsideAllArcs),
            "azimuth {}",
            azimuth.to_degrees()
        );
    }
    assert_eq!(
        report.status_at(180f64.to_radians()),
        Some(TurretIntervalStatus::Covered)
    );
}

#[test]
fn sub_five_degree_aabb_shadow_is_found_between_legacy_samples() {
    let mount = synthetic_mount("synthetic_narrow_aabb_gap", Vec3::Y, Vec3::NEG_Z);
    let mounts = [mount];
    let origin = Vec3::new(0.0, 10.0, 0.0);
    let center_azimuth = 182.5f64.to_radians();
    let center = origin + direction(center_azimuth, 0.0) * 20.0;
    let half_extents = Vec3::new(0.05, 1.0, 0.05);
    let boxes = [LocalAabb::new(center - half_extents, center + half_extents)];
    assert_legacy_horizontal_samples_covered(&mounts, &boxes);
    assert_eq!(
        direct_status(&mounts, &boxes, direction(center_azimuth, 0.0)),
        TurretIntervalStatus::SelfOccluded
    );

    let report = measure_turret_intervals(&mounts, &boxes, 0.0);
    assert_partition(&report);
    assert_resolved_union_cells_match_direct(&report, &mounts, &boxes);
    let shadow = report.self_occluded_azimuth_radians();
    assert!(
        shadow > 0.2f64.to_radians(),
        "shadow {}",
        shadow.to_degrees()
    );
    assert!(
        shadow < 5.0f64.to_radians(),
        "shadow {}",
        shadow.to_degrees()
    );
    assert_eq!(
        report.status_at(center_azimuth),
        Some(TurretIntervalStatus::SelfOccluded)
    );
    assert_eq!(
        report.status_at(180f64.to_radians()),
        Some(TurretIntervalStatus::Covered)
    );
    assert_eq!(
        report.status_at(185f64.to_radians()),
        Some(TurretIntervalStatus::Covered)
    );
}

#[test]
fn arc_event_points_are_present_and_numeric_boundaries_stay_unresolved() {
    let mut mount = synthetic_mount("synthetic_arc_boundaries", Vec3::Y, Vec3::NEG_Z);
    mount.firing_arc.yaw_half_angle = core::f32::consts::PI - 1.0f32.to_radians();
    let mounts = [mount];
    let report = measure_turret_intervals(&mounts, &[], 0.0);
    assert_partition(&report);

    for expected_degrees in [179.0, 181.0] {
        let boundary = report
            .all_mount_union
            .iter()
            .filter(|interval| interval.kind == TurretIntervalKind::Point)
            .min_by(|first, second| {
                (first.start_degrees() - expected_degrees)
                    .abs()
                    .total_cmp(&(second.start_degrees() - expected_degrees).abs())
            })
            .expect("arc boundary point");
        assert!((boundary.start_degrees() - expected_degrees).abs() < 0.001);
        assert_eq!(boundary.status, TurretIntervalStatus::Unresolved);
    }
    // These are cartesian expectations away from the uncertain boundary,
    // not a comparison against the same production helper used by the code.
    assert_eq!(
        report.status_at(180f64.to_radians()),
        Some(TurretIntervalStatus::OutsideAllArcs)
    );
    assert_eq!(
        report.status_at(178f64.to_radians()),
        Some(TurretIntervalStatus::Covered)
    );
    assert_eq!(
        report.status_at(182f64.to_radians()),
        Some(TurretIntervalStatus::Covered)
    );
}

#[test]
fn existing_side_mount_axes_match_the_direct_solver() {
    let mounts = [HAULER_HARDPOINTS[1], HAULER_HARDPOINTS[2]];
    let report = measure_turret_intervals(&mounts, &[], 0.0);
    assert_partition(&report);
    assert_resolved_union_cells_match_direct(&report, &mounts, &[]);

    for mount_report in &report.mounts {
        let mount = &mounts[mount_report.mount_index];
        let single = std::slice::from_ref(mount);
        for interval in &mount_report.intervals {
            if interval.status == TurretIntervalStatus::Unresolved {
                continue;
            }
            let fraction = match interval.kind {
                TurretIntervalKind::Point => 0.0,
                TurretIntervalKind::Open => 0.41,
            };
            let azimuth =
                interval.start_radians + (interval.end_radians - interval.start_radians) * fraction;
            assert_eq!(
                interval.status,
                direct_status(single, &[], direction(azimuth, 0.0)),
                "{} at {}",
                mount.id,
                azimuth.to_degrees()
            );
        }
        assert!(
            mount_report
                .intervals
                .iter()
                .any(|interval| { interval.status == TurretIntervalStatus::Covered })
        );
        assert!(
            mount_report
                .intervals
                .iter()
                .any(|interval| { interval.status == TurretIntervalStatus::OutsideAllArcs })
        );
    }
}

#[test]
fn synthetic_ventral_minus_y_honors_pitch_sign_and_elevation_path() {
    let dorsal = synthetic_mount("synthetic_dorsal_pitch", Vec3::Y, Vec3::NEG_Z);
    let ventral = synthetic_mount("synthetic_ventral_pitch", Vec3::NEG_Y, Vec3::NEG_Z);
    for mount in [&dorsal, &ventral] {
        let mut limited = *mount;
        limited.firing_arc.pitch_half_angle = 20.0f32.to_radians();
        limited.firing_arc.min_pitch = Some(-10.0f32.to_radians());
        let mounts = [limited];
        let elevation = 15.0f64.to_radians();
        let report = measure_turret_intervals(&mounts, &[], elevation);
        assert_partition(&report);
        assert_resolved_union_cells_match_direct(&report, &mounts, &[]);
        if mount.local_up == Vec3::Y {
            assert!(report.is_continuously_covered());
        } else {
            assert!((report.outside_all_arcs_azimuth_radians() - TAU).abs() < 1e-9);
            assert_eq!(report.covered_azimuth_radians(), 0.0);
            assert!(!report.is_continuously_covered());
        }
    }
}

#[test]
fn exact_poles_are_degenerate_rows_and_keep_side_mount_parity() {
    let side_mounts = [HAULER_HARDPOINTS[1], HAULER_HARDPOINTS[2]];
    for elevation in [core::f64::consts::FRAC_PI_2, -core::f64::consts::FRAC_PI_2] {
        let report = measure_turret_intervals(&side_mounts, &[], elevation);
        assert!(report.is_pole);
        assert_partition(&report);
        assert_resolved_union_cells_match_direct(&report, &side_mounts, &[]);
        assert!(report.is_continuously_covered());
        for azimuth in [0.0, 1.0, 3.0, 6.0, TAU] {
            assert_eq!(
                report.status_at(azimuth),
                Some(TurretIntervalStatus::Covered)
            );
        }
    }
}

#[test]
fn zero_yaw_cardinal_expectations_and_local_pole_uncertainty() {
    let mut mount = synthetic_mount("synthetic_zero_yaw_side", Vec3::X, Vec3::NEG_Z);
    mount.firing_arc.yaw_half_angle = 0.0;
    let mounts = [mount];
    let report = measure_turret_intervals_certified(&mounts, &[], 0.0);
    assert_partition(&report);
    assert!(report.all_mount_union.iter().any(|interval| {
        interval.kind == TurretIntervalKind::Point
            && (interval.start_degrees() - 90.0).abs() < 0.001
    }));
    assert!(report.all_mount_union.iter().any(|interval| {
        interval.kind == TurretIntervalKind::Point
            && (interval.start_degrees() - 270.0).abs() < 0.001
    }));

    // For D=-Z,U=+X: local x=0, local y=sin(a), forward component=cos(a).
    // Thus zero yaw covers the forward half, not the backward half.  These
    // expected values are derived cartesianly, not obtained from the helper.
    for (azimuth_degrees, expected) in [
        (0.0f64, TurretIntervalStatus::Covered),
        (45.0, TurretIntervalStatus::Covered),
        (135.0, TurretIntervalStatus::OutsideAllArcs),
        (180.0, TurretIntervalStatus::OutsideAllArcs),
        (315.0, TurretIntervalStatus::Covered),
    ] {
        assert_eq!(
            report.status_at(azimuth_degrees.to_radians()),
            Some(expected),
            "azimuth {azimuth_degrees}"
        );
    }
    // At the exact mathematical local poles the f64 direction and the f32
    // legacy direction can choose different yaw branches.  No Covered guess is
    // permitted at those numerically ambiguous points.
    for azimuth_degrees in [90.0f64, 270.0] {
        assert_eq!(
            report.status_at(azimuth_degrees.to_radians()),
            Some(TurretIntervalStatus::Unresolved)
        );
    }
}

#[test]
fn invalid_geometry_is_unresolved_and_fixed_only_union_is_outside() {
    let mut invalid = synthetic_mount("synthetic_invalid_arc", Vec3::Y, Vec3::NEG_Z);
    invalid.firing_arc.yaw_half_angle = f32::NAN;
    let report = measure_turret_intervals_certified(&[invalid], &[], 0.0);
    assert_partition(&report);
    assert!(report.has_unresolved());
    assert!(!report.is_continuously_covered());
    assert_eq!(report.covered_azimuth_radians(), 0.0);
    assert!(
        report
            .all_mount_union
            .iter()
            .all(|interval| interval.status == TurretIntervalStatus::Unresolved)
    );

    // Fixed weapons never silently become rotating coverage.  This also
    // covers the Sperber-style zero-rotating-mount diagnostic without adding
    // a turret or changing any product definition.
    let fixed_only = &STANDARD_HARDPOINTS[0..2];
    let fixed_report = measure_turret_intervals_certified(fixed_only, &[], 0.0);
    assert_partition(&fixed_report);
    assert_eq!(fixed_report.rotating_mounts, 0);
    assert!(fixed_report.mounts.is_empty());
    assert!((fixed_report.outside_all_arcs_azimuth_radians() - TAU).abs() < 1e-12);
    assert!(!fixed_report.is_continuously_covered());
}

#[test]
fn real_class_partitions_are_deterministic_and_preserve_legacy_goldens() {
    let mut measured_classes = 0;
    for class in SHIP_CLASSES {
        let report = measure_horizontal_turret_intervals(class);
        assert_partition(&report);
        assert_real_class_report_is_resolved(&report, class.name);
        assert_resolved_union_cells_match_direct(
            &report,
            class.hardpoint_definitions,
            class.self_occlusion_boxes,
        );
        assert_eq!(report, measure_horizontal_turret_intervals(class));
        println!(
            "INTERVAL|{}|covered={:.9}|outside={:.9}|occluded={:.9}|unresolved={:.9}|cells={}",
            class.name,
            report.covered_azimuth_radians().to_degrees(),
            report.outside_all_arcs_azimuth_radians().to_degrees(),
            report.self_occluded_azimuth_radians().to_degrees(),
            report.unresolved_azimuth_radians().to_degrees(),
            report.all_mount_union.len()
        );
        measured_classes += 1;
    }
    assert_eq!(measured_classes, 26);

    // Representative old goldens: the new API must not replace or perturb the
    // established 2,522-direction and 72-horizontal-sample measurement.
    let standard = measure_combined_turret_coverage(&STANDARD_SHIP_CLASS);
    assert_eq!(standard.total_directions(), 2_522);
    assert_eq!(standard.covered_directions(), 958);
    assert_eq!(standard.outside_all_arcs_directions(), 1_514);
    assert_eq!(standard.self_occluded_directions(), 50);
    assert_eq!(horizontal_counts(&STANDARD_SHIP_CLASS), [72, 0, 0]);

    let hauler = measure_combined_turret_coverage(&HAULER_SHIP_CLASS);
    assert_eq!(hauler.total_directions(), 2_522);
    assert_eq!(hauler.covered_directions(), 2_353);
    assert_eq!(hauler.outside_all_arcs_directions(), 118);
    assert_eq!(hauler.self_occluded_directions(), 51);
    assert_eq!(horizontal_counts(&HAULER_SHIP_CLASS), [70, 0, 2]);
}

#[test]
fn deterministic_varied_geometry_parity_smoke() {
    let mut state = 0x4d59_5df4_d0f3_3173u64;
    let mut random = move || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 11) as f64 / ((1u64 << 53) as f64)
    };

    for case in 0..24 {
        let up = match case % 4 {
            0 => Vec3::Y,
            1 => Vec3::NEG_Y,
            2 => Vec3::X,
            _ => Vec3::NEG_X,
        };
        let forward = direction_from_local_yaw_pitch(((random() * 360.0) as f32).to_radians(), 0.0);
        let mut mount = synthetic_mount("synthetic_varied_aabb", up, forward);
        let origin = Vec3::new(
            (random() * 10.0 - 5.0) as f32,
            (random() * 10.0 - 5.0) as f32,
            (random() * 10.0 - 5.0) as f32,
        );
        mount.local_position = origin - up * 1.5;
        let center = Vec3::new(
            (random() * 40.0 - 20.0) as f32,
            (random() * 40.0 - 20.0) as f32,
            (random() * 40.0 - 20.0) as f32,
        );
        let half = Vec3::new(
            (0.2 + random() * 2.0) as f32,
            (0.2 + random() * 2.0) as f32,
            (0.2 + random() * 2.0) as f32,
        );
        let boxes = [LocalAabb::new(center - half, center + half)];
        let mounts = [mount];
        let elevation = match case % 3 {
            0 => 0.0,
            1 => 15.0f64.to_radians(),
            _ => -30.0f64.to_radians(),
        };
        let report = measure_turret_intervals_certified(&mounts, &boxes, elevation);
        assert_partition(&report);
        assert_open_cells_match_f64_oracle(&report, &mounts[0], &boxes, elevation);
        for index in 0..720 {
            let azimuth = (index as f64 + 0.371) * TAU / 720.0;
            let predicted = report.status_at(azimuth).expect("partition status");
            if predicted == TurretIntervalStatus::Unresolved {
                continue;
            }
            assert_eq!(
                predicted,
                cartesian_aabb_status(&mounts[0], &boxes, azimuth, elevation),
                "AABB case {case}, azimuth {}",
                azimuth.to_degrees()
            );
        }
    }

    for case in 0..24 {
        let up = match case % 4 {
            0 => Vec3::Y,
            1 => Vec3::NEG_Y,
            2 => Vec3::X,
            _ => Vec3::NEG_X,
        };
        let forward = direction_from_local_yaw_pitch(((random() * 360.0) as f32).to_radians(), 0.0);
        let mut mount = synthetic_mount("synthetic_varied_arc", up, forward);
        let lower = -(5.0 + random() * 75.0);
        let upper = 5.0 + random() * 75.0;
        // `min_pitch` and `pitch_half_angle` are radians in the definition.
        mount.firing_arc.min_pitch = Some((lower as f32).to_radians());
        mount.firing_arc.pitch_half_angle = (upper as f32).to_radians();
        mount.firing_arc.yaw_half_angle = (random() as f32) * core::f32::consts::PI;
        let mounts = [mount];
        let elevation = match case % 3 {
            0 => 0.0,
            1 => 15.0f64.to_radians(),
            _ => -30.0f64.to_radians(),
        };
        let report = measure_turret_intervals_certified(&mounts, &[], elevation);
        assert_partition(&report);
        assert_open_cells_match_f64_oracle(&report, &mounts[0], &[], elevation);
        for index in 0..720 {
            let azimuth = (index as f64 + 0.619) * TAU / 720.0;
            let predicted = report.status_at(azimuth).expect("partition status");
            if predicted == TurretIntervalStatus::Unresolved {
                continue;
            }
            assert_eq!(
                predicted,
                cartesian_arc_status(&mounts[0], azimuth, elevation),
                "arc case {case}, azimuth {}",
                azimuth.to_degrees()
            );
        }
    }
}

fn horizontal_counts(class: &ShipClassDefinition) -> [usize; 3] {
    let report = measure_combined_turret_coverage(class);
    let mut counts = [0; 3];
    for result in report
        .samples
        .iter()
        .filter(|result| result.sample.elevation_degrees == 0)
    {
        match result.status {
            TurretDirectionStatus::Covered(_) => counts[0] += 1,
            TurretDirectionStatus::OutsideAllArcs => counts[1] += 1,
            TurretDirectionStatus::SelfOccluded => counts[2] += 1,
        }
    }
    counts
}

#[test]
fn near_pole_never_snaps_for_either_pole_or_any_mount_axis() {
    for up in [Vec3::Y, Vec3::NEG_Y, Vec3::X, Vec3::NEG_X] {
        for pole_sign in [1.0f64, -1.0] {
            for offset in [2.0 * f64::EPSILON, 1e-14, 1e-12, 1e-10, 1e-8] {
                let mut mount = synthetic_mount("review_near_pole", up, Vec3::NEG_Z);
                mount.firing_arc.yaw_half_angle = 0.0;
                let elevation = pole_sign * (core::f64::consts::FRAC_PI_2 - offset);
                let report = measure_turret_intervals_certified(&[mount], &[], elevation);
                assert!(!report.is_pole, "up={up}, pole_sign={pole_sign}");
                let status = report.status_at(core::f64::consts::FRAC_PI_2);
                if offset < 1e-8 {
                    assert!(
                        report.all_mount_union.iter().all(|interval| {
                            interval.status == TurretIntervalStatus::Unresolved
                        }),
                        "up={up}, pole_sign={pole_sign}, offset={offset}"
                    );
                    assert_eq!(status, Some(TurretIntervalStatus::Unresolved));
                    assert_eq!(report.covered_azimuth_radians(), 0.0);
                } else {
                    assert_ne!(status, Some(TurretIntervalStatus::Covered));
                }
                assert!(!report.is_continuously_covered());
            }
        }
    }
}

#[test]
fn exact_poles_have_cartesian_axis_specific_expectations() {
    for up in [Vec3::Y, Vec3::NEG_Y, Vec3::X, Vec3::NEG_X] {
        for elevation in [core::f64::consts::FRAC_PI_2, -core::f64::consts::FRAC_PI_2] {
            let mut mount = synthetic_mount("review_exact_pole", up, Vec3::NEG_Z);
            mount.firing_arc.yaw_half_angle = 0.0;
            let report = measure_turret_intervals_certified(&[mount], &[], elevation);
            assert!(report.is_pole);
            assert_partition(&report);
            let expected = if up.y != 0.0 {
                // Dorsal/ventral full-pitch zero-yaw arcs include their local
                // +/-Y pole because the canonical pole yaw is defined as zero.
                TurretIntervalStatus::Covered
            } else {
                // At ship +/-Y a side frame has local horizontal direction
                // +/-Y and zero forward component: zero yaw is outside.
                TurretIntervalStatus::OutsideAllArcs
            };
            for azimuth in [0.0, 1.0, core::f64::consts::FRAC_PI_2, TAU] {
                assert_eq!(report.status_at(azimuth), Some(expected), "up={up}");
            }
        }
    }
}

#[test]
fn review_repro_incomplete_public_partition_is_not_continuous() {
    for elevation in [0.0, core::f64::consts::FRAC_PI_2] {
        let mut report = measure_turret_intervals_certified(
            &[synthetic_mount("review_partition", Vec3::Y, Vec3::NEG_Z)],
            &[],
            elevation,
        );
        report.all_mount_union = vec![TurretInterval {
            start_radians: 0.0,
            end_radians: 0.0,
            kind: TurretIntervalKind::Point,
            status: TurretIntervalStatus::Covered,
        }];
        assert!(!turret_interval_partition_is_valid(
            &report.all_mount_union,
            report.is_pole
        ));
        assert!(!report.is_continuously_covered());
    }
}

#[test]
fn open_cells_require_an_immediately_preceding_point_at_the_same_coordinate() {
    let intervals = vec![
        TurretInterval {
            start_radians: 0.0,
            end_radians: 0.0,
            kind: TurretIntervalKind::Point,
            status: TurretIntervalStatus::Covered,
        },
        TurretInterval {
            start_radians: 0.0,
            end_radians: 1.0,
            kind: TurretIntervalKind::Open,
            status: TurretIntervalStatus::Covered,
        },
        TurretInterval {
            start_radians: 1.0,
            end_radians: TAU,
            kind: TurretIntervalKind::Open,
            status: TurretIntervalStatus::Covered,
        },
    ];

    assert!(!turret_interval_partition_is_valid(&intervals, false));
    assert_eq!(turret_interval_status_at(&intervals, false, 1.0), None);
}

#[test]
fn review_repro_point_tolerance_does_not_overwrite_open_cell() {
    let intervals = vec![
        TurretInterval {
            start_radians: 0.0,
            end_radians: 0.0,
            kind: TurretIntervalKind::Point,
            status: TurretIntervalStatus::Covered,
        },
        TurretInterval {
            start_radians: 0.0,
            end_radians: 1.0,
            kind: TurretIntervalKind::Open,
            status: TurretIntervalStatus::Unresolved,
        },
        TurretInterval {
            start_radians: 1.0,
            end_radians: 1.0,
            kind: TurretIntervalKind::Point,
            status: TurretIntervalStatus::Covered,
        },
        TurretInterval {
            start_radians: 1.0,
            end_radians: TAU,
            kind: TurretIntervalKind::Open,
            status: TurretIntervalStatus::Covered,
        },
    ];
    assert_eq!(
        turret_interval_status_at(&intervals, false, 5e-13),
        Some(TurretIntervalStatus::Unresolved)
    );

    let agreeing_neighbours = vec![
        TurretInterval {
            start_radians: 0.0,
            end_radians: 0.0,
            kind: TurretIntervalKind::Point,
            status: TurretIntervalStatus::Covered,
        },
        TurretInterval {
            start_radians: 0.0,
            end_radians: TAU,
            kind: TurretIntervalKind::Open,
            status: TurretIntervalStatus::Covered,
        },
    ];
    assert_eq!(
        turret_interval_status_at(&agreeing_neighbours, false, 0.0),
        Some(TurretIntervalStatus::Covered)
    );
    assert_eq!(
        turret_interval_status_at(&agreeing_neighbours, false, 5e-13),
        Some(TurretIntervalStatus::Unresolved)
    );
}

#[test]
fn review_repro_invalid_elevation_and_parallel_frame_are_unresolved() {
    let mount = synthetic_mount("review_invalid_frame", Vec3::Y, Vec3::Y);
    let frame_report = measure_turret_intervals_certified(&[mount], &[], 0.0);
    assert!(frame_report.has_unresolved());
    assert!(!frame_report.is_continuously_covered());

    let valid = synthetic_mount("review_invalid_elevation", Vec3::Y, Vec3::NEG_Z);
    let elevation_report = measure_turret_intervals_certified(&[valid], &[], 2.0);
    assert!(elevation_report.has_unresolved());
    assert!(!elevation_report.is_continuously_covered());
}

#[test]
fn seam_guards_and_point_open_neighbors_are_circular() {
    let mut mount = synthetic_mount("review_seam_guard", Vec3::Y, Vec3::NEG_Z);
    mount.firing_arc.yaw_half_angle = 0.0;
    let report = measure_turret_intervals(&[mount], &[], 0.0);
    assert_partition(&report);
    for azimuth in [5e-13, -5e-13, 5e-10, -5e-10] {
        assert_eq!(
            report.status_at(azimuth),
            Some(TurretIntervalStatus::Unresolved),
            "azimuth {azimuth}"
        );
    }
    assert!(!report.is_continuously_covered());

    // A standalone valid partition exercises exact circular lookup with
    // distinct Point/Open neighbours on both sides of the seam.
    let intervals = vec![
        TurretInterval {
            start_radians: 0.0,
            end_radians: 0.0,
            kind: TurretIntervalKind::Point,
            status: TurretIntervalStatus::Covered,
        },
        TurretInterval {
            start_radians: 0.0,
            end_radians: 5e-10,
            kind: TurretIntervalKind::Open,
            status: TurretIntervalStatus::Unresolved,
        },
        TurretInterval {
            start_radians: 5e-10,
            end_radians: 5e-10,
            kind: TurretIntervalKind::Point,
            status: TurretIntervalStatus::Covered,
        },
        TurretInterval {
            start_radians: 5e-10,
            end_radians: TAU - 5e-10,
            kind: TurretIntervalKind::Open,
            status: TurretIntervalStatus::Covered,
        },
        TurretInterval {
            start_radians: TAU - 5e-10,
            end_radians: TAU - 5e-10,
            kind: TurretIntervalKind::Point,
            status: TurretIntervalStatus::Unresolved,
        },
        TurretInterval {
            start_radians: TAU - 5e-10,
            end_radians: TAU,
            kind: TurretIntervalKind::Open,
            status: TurretIntervalStatus::Unresolved,
        },
    ];
    assert!(turret_interval_partition_is_valid(&intervals, false));
    for azimuth in [5e-13f64, -5e-13, 5e-10, -5e-10] {
        let expected = if azimuth.abs() == 5e-10 {
            if azimuth.is_sign_positive() {
                TurretIntervalStatus::Covered
            } else {
                TurretIntervalStatus::Unresolved
            }
        } else {
            TurretIntervalStatus::Unresolved
        };
        assert_eq!(
            turret_interval_status_at(&intervals, false, azimuth),
            Some(expected),
            "azimuth {azimuth}"
        );
    }
}

#[test]
fn pole_partitions_reject_mixed_status_for_one_direction() {
    let intervals = vec![
        TurretInterval {
            start_radians: 0.0,
            end_radians: 0.0,
            kind: TurretIntervalKind::Point,
            status: TurretIntervalStatus::Covered,
        },
        TurretInterval {
            start_radians: 0.0,
            end_radians: TAU,
            kind: TurretIntervalKind::Open,
            status: TurretIntervalStatus::Unresolved,
        },
    ];
    assert!(turret_interval_partition_is_valid(&intervals, false));
    assert!(!turret_interval_partition_is_valid(&intervals, true));
    assert_eq!(turret_interval_status_at(&intervals, true, 1.0), None);
}

#[test]
fn mutating_a_complete_public_partition_invalidates_its_certificate() {
    let mut mount = synthetic_mount("review_mutation", Vec3::Y, Vec3::NEG_Z);
    mount.firing_arc.yaw_half_angle = core::f32::consts::PI - 1.0f32.to_radians();
    let mut report = measure_turret_intervals_certified(&[mount], &[], 0.0);
    assert!(!report.is_continuously_covered());
    for interval in &mut report.all_mount_union {
        interval.status = TurretIntervalStatus::Covered;
    }
    assert!(!report.is_continuously_covered());
    assert!(report.has_unresolved());
    assert_eq!(report.status_at(0.0), None);
    assert_eq!(report.covered_azimuth_radians(), 0.0);
    assert_eq!(report.unresolved_azimuth_radians(), TAU);
}

#[test]
fn invalid_frames_and_elevations_are_fully_unresolved() {
    let mut parallel = synthetic_mount("invalid_parallel", Vec3::Y, Vec3::Y);
    parallel.firing_arc.yaw_half_angle = 0.0;
    let mut non_unit = synthetic_mount("invalid_non_unit", Vec3::new(2.0, 0.0, 0.0), Vec3::NEG_Z);
    non_unit.firing_arc.yaw_half_angle = 0.0;
    let mut non_orthogonal = synthetic_mount(
        "invalid_non_orthogonal",
        Vec3::new(0.0, 1.0, 1.0).normalize(),
        Vec3::NEG_Z,
    );
    non_orthogonal.firing_arc.yaw_half_angle = 0.0;
    let mut non_finite = synthetic_mount(
        "invalid_non_finite",
        Vec3::new(f32::NAN, 1.0, 0.0),
        Vec3::NEG_Z,
    );
    non_finite.firing_arc.yaw_half_angle = 0.0;
    for mount in [parallel, non_unit, non_orthogonal, non_finite] {
        let report = measure_turret_intervals_certified(&[mount], &[], 0.0);
        assert!(
            report
                .all_mount_union
                .iter()
                .all(|interval| { interval.status == TurretIntervalStatus::Unresolved })
        );
        assert!(!report.is_continuously_covered());
    }

    let valid = synthetic_mount("invalid_elevations", Vec3::Y, Vec3::NEG_Z);
    for elevation in [
        2.0,
        -2.0,
        core::f64::consts::FRAC_PI_2 + f64::EPSILON,
        -core::f64::consts::FRAC_PI_2 - f64::EPSILON,
        f64::NAN,
        f64::INFINITY,
    ] {
        let report = measure_turret_intervals_certified(&[valid], &[], elevation);
        assert!(
            report
                .all_mount_union
                .iter()
                .all(|interval| { interval.status == TurretIntervalStatus::Unresolved })
        );
        assert!(!report.is_continuously_covered());
        assert_eq!(
            report.status_at(0.0),
            Some(TurretIntervalStatus::Unresolved)
        );
    }
}

fn mutate_f32(value: f32, mutation: i32) -> f32 {
    match mutation {
        -1 => next_down_f32(value),
        0 => value,
        1 => next_up_f32(value),
        _ => unreachable!("only one-ulp mutations are used"),
    }
}

fn mutate_vec3(vector: Vec3, axis: usize, mutation: i32) -> Vec3 {
    let mut components = [vector.x, vector.y, vector.z];
    components[axis] = mutate_f32(components[axis], mutation);
    Vec3::new(components[0], components[1], components[2])
}

fn vec3_from_d3(vector: D3) -> Vec3 {
    Vec3::new(vector[0] as f32, vector[1] as f32, vector[2] as f32)
}

#[test]
fn computed_exact_nullradius_pole_and_one_ulp_arc_mutations_are_conservative() {
    let mut reports = 0;
    let mut covered_cells = 0;
    let mut unresolved_cells = 0;
    let mut observe = |report: &TurretIntervalReport| {
        reports += 1;
        covered_cells += report
            .all_mount_union
            .iter()
            .filter(|interval| interval.status == TurretIntervalStatus::Covered)
            .count();
        unresolved_cells += report
            .all_mount_union
            .iter()
            .filter(|interval| interval.status == TurretIntervalStatus::Unresolved)
            .count();
    };
    let pole = core::f64::consts::FRAC_PI_2;
    let elevations = [
        0.0,
        next_up_f64(0.0),
        next_down_f64(0.0),
        0.3,
        next_up_f64(0.3),
        next_down_f64(0.3),
        pole,
        next_down_f64(pole),
        next_up_f64(pole),
        -pole,
        next_up_f64(-pole),
        next_down_f64(-pole),
    ];
    for up in [Vec3::Y, Vec3::NEG_Y, Vec3::X, Vec3::NEG_X] {
        for yaw in [
            next_down_f32(0.0),
            0.0,
            next_up_f32(0.0),
            next_down_f32(0.3),
            0.3,
            next_up_f32(0.3),
            next_down_f32(core::f32::consts::PI),
            core::f32::consts::PI,
            next_up_f32(core::f32::consts::PI),
        ] {
            let mut mount = synthetic_mount("numeric_arc_yaw", up, Vec3::NEG_Z);
            mount.firing_arc.yaw_half_angle = yaw;
            for elevation in elevations {
                let report = measure_turret_intervals_certified(&[mount], &[], elevation);
                assert_partition(&report);
                assert_covered_cells_match_independent_oracle(
                    &report,
                    &mount,
                    &[],
                    &format!("arc yaw up={up:?} yaw={yaw:?} elevation={elevation:?}"),
                );
                observe(&report);
            }
        }

        for pitch in [
            next_down_f32(0.0),
            0.0,
            next_up_f32(0.0),
            next_down_f32(0.3),
            0.3,
            next_up_f32(0.3),
            next_down_f32(core::f32::consts::FRAC_PI_2),
            core::f32::consts::FRAC_PI_2,
            next_up_f32(core::f32::consts::FRAC_PI_2),
        ] {
            let mut mount = synthetic_mount("numeric_arc_pitch", up, Vec3::NEG_Z);
            mount.firing_arc.pitch_half_angle = pitch;
            mount.firing_arc.min_pitch = Some(-core::f32::consts::FRAC_PI_2);
            for elevation in elevations {
                let report = measure_turret_intervals_certified(&[mount], &[], elevation);
                assert_partition(&report);
                assert_covered_cells_match_independent_oracle(
                    &report,
                    &mount,
                    &[],
                    &format!("arc pitch up={up:?} pitch={pitch:?} elevation={elevation:?}"),
                );
                observe(&report);
            }
        }
    }
    assert_eq!(reports, 864);
    assert!(covered_cells > 0);
    assert!(unresolved_cells > 0);
    println!(
        "NUMERIC_ARC|reports={reports}|covered_cells={covered_cells}|unresolved_cells={unresolved_cells}"
    );
}

#[test]
fn one_ulp_aabb_input_mutations_never_manufacture_covered() {
    let mut reports = 0;
    let mut covered_cells = 0;
    let mut occluded_cells = 0;
    let mut unresolved_cells = 0;
    let mut observe = |report: &TurretIntervalReport| {
        reports += 1;
        for interval in &report.all_mount_union {
            match interval.status {
                TurretIntervalStatus::Covered => covered_cells += 1,
                TurretIntervalStatus::SelfOccluded => occluded_cells += 1,
                TurretIntervalStatus::Unresolved => unresolved_cells += 1,
                TurretIntervalStatus::OutsideAllArcs => {}
            }
        }
    };
    let pole = core::f64::consts::FRAC_PI_2;
    for up in [Vec3::Y, Vec3::NEG_Y, Vec3::X, Vec3::NEG_X] {
        let mount = synthetic_mount("numeric_aabb", up, Vec3::NEG_Z);
        let position = d3_from_vec3(mount.local_position);
        let mount_up = d3_from_vec3(mount.local_up);
        let origin = [
            position[0] + mount_up[0] * 1.5,
            position[1] + mount_up[1] * 1.5,
            position[2] + mount_up[2] * 1.5,
        ];
        for elevation in [0.0, next_up_f64(0.0), pole, next_down_f64(pole)] {
            for azimuth in [0.0, 0.37] {
                let direction = d3_normalize(cartesian_direction(azimuth, elevation));
                let side_reference = if direction[1].abs() < 0.9 {
                    [0.0, 1.0, 0.0]
                } else {
                    [1.0, 0.0, 0.0]
                };
                let side = d3_normalize(d3_cross(direction, side_reference));
                let center = [
                    origin[0] + direction[0] * 5.0 + side[0] * 0.75,
                    origin[1] + direction[1] * 5.0 + side[1] * 0.75,
                    origin[2] + direction[2] * 5.0 + side[2] * 0.75,
                ];
                let half = [0.5; 3];
                let base = LocalAabb::new(
                    vec3_from_d3([
                        center[0] - half[0],
                        center[1] - half[1],
                        center[2] - half[2],
                    ]),
                    vec3_from_d3([
                        center[0] + half[0],
                        center[1] + half[1],
                        center[2] + half[2],
                    ]),
                );
                for axis in 0..3 {
                    for mutation in [-1, 1] {
                        for mutate_min in [false, true] {
                            let mut aabb = base;
                            if mutate_min {
                                aabb.min = mutate_vec3(aabb.min, axis, mutation);
                            } else {
                                aabb.max = mutate_vec3(aabb.max, axis, mutation);
                            }
                            let boxes = [aabb];
                            let report =
                                measure_turret_intervals_certified(&[mount], &boxes, elevation);
                            assert_partition(&report);
                            assert_covered_cells_match_independent_oracle(
                                &report,
                                &mount,
                                &boxes,
                                &format!(
                                    "AABB up={up:?} elevation={elevation:?} azimuth={azimuth:?} axis={axis} mutation={mutation} min={mutate_min}"
                                ),
                            );
                            observe(&report);
                        }
                    }
                }
            }
        }
    }
    assert_eq!(reports, 384);
    assert!(covered_cells > 0);
    assert!(occluded_cells > 0);
    assert!(unresolved_cells > 0);
    println!(
        "NUMERIC_AABB|reports={reports}|covered_cells={covered_cells}|occluded_cells={occluded_cells}|unresolved_cells={unresolved_cells}"
    );
}

fn assert_interval_partition_with_pole(intervals: &[TurretInterval], is_pole: bool) {
    assert!(turret_interval_partition_is_valid(intervals, is_pole));
    assert_interval_partition(intervals);
}

#[test]
fn review2_seam_queries_preserve_nonzero_ambiguity() {
    let intervals = vec![
        TurretInterval {
            start_radians: 0.0,
            end_radians: 0.0,
            kind: TurretIntervalKind::Point,
            status: TurretIntervalStatus::Covered,
        },
        TurretInterval {
            start_radians: 0.0,
            end_radians: 1.0,
            kind: TurretIntervalKind::Open,
            status: TurretIntervalStatus::OutsideAllArcs,
        },
        TurretInterval {
            start_radians: 1.0,
            end_radians: 1.0,
            kind: TurretIntervalKind::Point,
            status: TurretIntervalStatus::OutsideAllArcs,
        },
        TurretInterval {
            start_radians: 1.0,
            end_radians: TAU,
            kind: TurretIntervalKind::Open,
            status: TurretIntervalStatus::OutsideAllArcs,
        },
    ];
    assert!(turret_interval_partition_is_valid(&intervals, false));
    assert_eq!(
        turret_interval_status_at(&intervals, false, 0.5),
        Some(TurretIntervalStatus::OutsideAllArcs)
    );

    for azimuth in [-1e-20, -f64::from_bits(1)] {
        assert_eq!(
            turret_interval_status_at(&intervals, false, azimuth),
            Some(TurretIntervalStatus::Unresolved),
            "negative seam query {azimuth}"
        );
    }
    for azimuth in [1e-20, f64::from_bits(1), next_down_f64(TAU)] {
        assert_eq!(
            turret_interval_status_at(&intervals, false, azimuth),
            Some(TurretIntervalStatus::Unresolved),
            "positive seam query {azimuth}"
        );
    }
    for azimuth in [0.0, -0.0, TAU, -TAU] {
        assert_eq!(
            turret_interval_status_at(&intervals, false, azimuth),
            Some(TurretIntervalStatus::Covered),
            "exact seam query {azimuth}"
        );
    }
}

#[test]
fn review2_partition_helpers_reject_duplicate_seam_and_mixed_poles() {
    let duplicate_seam = vec![
        TurretInterval {
            start_radians: 0.0,
            end_radians: 0.0,
            kind: TurretIntervalKind::Point,
            status: TurretIntervalStatus::Covered,
        },
        TurretInterval {
            start_radians: 0.0,
            end_radians: TAU,
            kind: TurretIntervalKind::Open,
            status: TurretIntervalStatus::Covered,
        },
        TurretInterval {
            start_radians: TAU,
            end_radians: TAU,
            kind: TurretIntervalKind::Point,
            status: TurretIntervalStatus::Covered,
        },
    ];
    assert!(!turret_interval_partition_is_valid(&duplicate_seam, false));
    assert!(std::panic::catch_unwind(|| assert_interval_partition(&duplicate_seam)).is_err());
    assert!(
        std::panic::catch_unwind(|| assert_interval_partition_with_pole(&duplicate_seam, false))
            .is_err()
    );

    let mixed_pole = vec![
        TurretInterval {
            start_radians: 0.0,
            end_radians: 0.0,
            kind: TurretIntervalKind::Point,
            status: TurretIntervalStatus::Covered,
        },
        TurretInterval {
            start_radians: 0.0,
            end_radians: TAU,
            kind: TurretIntervalKind::Open,
            status: TurretIntervalStatus::OutsideAllArcs,
        },
    ];
    assert!(turret_interval_partition_is_valid(&mixed_pole, false));
    assert!(!turret_interval_partition_is_valid(&mixed_pole, true));
    assert!(
        std::panic::catch_unwind(|| assert_interval_partition_with_pole(&mixed_pole, true))
            .is_err()
    );
}

#[test]
fn review2_near_boundary_uses_exact_f32_input() {
    let mount = synthetic_mount("review2_near_boundary", Vec3::Y, Vec3::NEG_Z);
    let near_f32 = 0.35f32 as f64;
    // Decimal-f64 discriminator only; never an AABB oracle input.
    let near_f64 = f64::from_bits(0x3fd6_6666_6666_6666);
    let exit = (near_f32 + near_f64) * 0.5;
    let cos_elevation = near_f32 / exit;
    let elevation = cos_elevation.acos();
    let boxes = [LocalAabb::new(
        Vec3::new(-1.0, -100.0, next_up_f32(-0.1)),
        Vec3::new(1.0, 100.0, 0.0),
    )];
    assert!(exit > near_f32 && exit < near_f64);

    let expected = mutation_cartesian_aabb_status_with_constants(
        &mount,
        &boxes,
        0.0,
        elevation,
        near_f32,
        1e-8f32 as f64,
    );
    assert_eq!(expected, TurretIntervalStatus::SelfOccluded);
    assert_eq!(
        mutation_cartesian_aabb_status(&mount, &boxes, 0.0, elevation),
        expected,
        "default mutation oracle must use the exact f32 near input"
    );

    let report = measure_turret_intervals(&[mount], &boxes, elevation);
    let status = report.status_at(0.0);
    assert!(
        matches!(
            status,
            Some(TurretIntervalStatus::SelfOccluded | TurretIntervalStatus::Unresolved)
        ),
        "production status {status:?}"
    );
}

#[test]
fn review2_parallel_boundary_uses_exact_f32_input() {
    let mut mount = synthetic_mount("review2_parallel_boundary", Vec3::Y, Vec3::NEG_Z);
    mount.local_position = Vec3::new(0.0, -1.5, 0.0);
    let epsilon_f32 = 1e-8f32 as f64;
    // Decimal-f64 discriminator only; never an AABB oracle input.
    let epsilon_f64 = f64::from_bits(0x3e45_798e_e230_8c3a);
    let component = (epsilon_f32 + epsilon_f64) * 0.5;
    let azimuth = component.asin();
    let boxes = [LocalAabb::new(
        Vec3::new(1.25, -1.0, -200_000_000.0),
        Vec3::new(1.75, 1.0, 200_000_000.0),
    )];
    assert!(component > epsilon_f32 && component < epsilon_f64);

    let expected = mutation_cartesian_aabb_status_with_constants(
        &mount,
        &boxes,
        azimuth,
        0.0,
        0.35f32 as f64,
        epsilon_f32,
    );
    assert_eq!(expected, TurretIntervalStatus::SelfOccluded);
    assert_eq!(
        mutation_cartesian_aabb_status(&mount, &boxes, azimuth, 0.0),
        expected,
        "default mutation oracle must use the exact f32 parallel epsilon"
    );

    let report = measure_turret_intervals(&[mount], &boxes, 0.0);
    let status = report.status_at(azimuth);
    assert!(
        matches!(
            status,
            Some(TurretIntervalStatus::SelfOccluded | TurretIntervalStatus::Unresolved)
        ),
        "production status {status:?}"
    );
}

#[test]
fn review3_real_far_bound_uses_productive_measurement() {
    let mut mount = synthetic_mount("review3_real_far_bound", Vec3::Y, Vec3::NEG_Z);
    mount.local_position = Vec3::new(0.0, -1.5, 0.0);
    let boxes = [LocalAabb::new(
        Vec3::new(-1.0, -1.0, -11.0),
        Vec3::new(1.0, 1.0, -10.0),
    )];
    let near_f32 = 0.35f32 as f64;
    // This decimal-f64 value is only an independent boundary discriminator;
    // it is never supplied to either AABB status oracle.
    let near_decimal_f64 = f64::from_bits(0x3fd6_6666_6666_6666);
    let farthest_corner_distance = 129.6875f64.sqrt();
    let far_f32 = farthest_corner_distance + near_f32;
    let far_decimal_f64 = farthest_corner_distance + near_decimal_f64;
    assert!((far_f32 - 11.73804196797).abs() < 1e-9, "{far_f32}");
    assert!(
        (far_decimal_f64 - 11.73804197393).abs() < 1e-9,
        "{far_decimal_f64}"
    );

    // Independent -Z slab recalculation for the real inflated box.  Both real
    // far bounds exceed Exit=11.25, so both independently imply SelfOccluded.
    let entry = 9.75;
    let exit = 11.25;
    for (near, far) in [(near_f32, far_f32), (near_decimal_f64, far_decimal_f64)] {
        assert!(far > exit, "near={near}, far={far}");
        let t_min = near.max(entry);
        let t_max = far.min(exit);
        assert!(t_max > near && t_min <= t_max, "near={near}, far={far}");
        assert_eq!(t_min, entry);
        assert_eq!(t_max, exit);
    }

    let report = measure_turret_intervals(&[mount], &boxes, 0.0);
    assert_partition(&report);
    let status = report.status_at(0.0);
    assert!(
        matches!(
            status,
            Some(TurretIntervalStatus::SelfOccluded | TurretIntervalStatus::Unresolved)
        ),
        "productive far-bound path returned {status:?}"
    );
}

#[test]
fn review3_rounded_inner_point_queries_do_not_inherit_covered() {
    let intervals = vec![
        TurretInterval {
            start_radians: 0.0,
            end_radians: 0.0,
            kind: TurretIntervalKind::Point,
            status: TurretIntervalStatus::OutsideAllArcs,
        },
        TurretInterval {
            start_radians: 0.0,
            end_radians: 5.0,
            kind: TurretIntervalKind::Open,
            status: TurretIntervalStatus::OutsideAllArcs,
        },
        TurretInterval {
            start_radians: 5.0,
            end_radians: 5.0,
            kind: TurretIntervalKind::Point,
            status: TurretIntervalStatus::Covered,
        },
        TurretInterval {
            start_radians: 5.0,
            end_radians: TAU,
            kind: TurretIntervalKind::Open,
            status: TurretIntervalStatus::OutsideAllArcs,
        },
    ];
    assert!(turret_interval_partition_is_valid(&intervals, false));
    assert_eq!(
        turret_interval_status_at(&intervals, false, 2.5),
        Some(TurretIntervalStatus::OutsideAllArcs)
    );

    // Sterbenz subtraction makes base + TAU exactly 5 in the real values of
    // these f64 inputs.  Its two neighbours instead lie on opposite sides of
    // the inner Point even though rem_euclid rounds both to 5.0.
    let base = 5.0 - TAU;
    let queries = [next_down_f64(base), next_up_f64(base)];
    assert_eq!(queries[0].to_bits(), 0xbff4_87ed_5110_b461);
    assert_eq!(queries[1].to_bits(), 0xbff4_87ed_5110_b45f);
    assert_eq!(
        turret_interval_status_at(&intervals, false, base),
        Some(TurretIntervalStatus::Covered)
    );
    assert_eq!(
        turret_interval_status_at(&intervals, false, 5.0),
        Some(TurretIntervalStatus::Covered)
    );
    let actual = queries.map(|query| {
        assert_eq!(
            query.rem_euclid(TAU),
            5.0,
            "query bits {:#x}",
            query.to_bits()
        );
        turret_interval_status_at(&intervals, false, query)
    });
    assert_eq!(
        actual,
        [
            Some(TurretIntervalStatus::Unresolved),
            Some(TurretIntervalStatus::Unresolved),
        ],
        "rounded inner-Point query bits {:?}",
        queries.map(|query| query.to_bits())
    );
}

#[test]
fn review3_near_oracle_and_production_use_exact_f32_inputs() {
    let mount = synthetic_mount("review3_near_oracle", Vec3::Y, Vec3::NEG_Z);
    let near = 0.35f32 as f64;
    let decimal_near = f64::from_bits(0x3fd6_6666_6666_6666);
    let exit = (near + decimal_near) * 0.5;
    let cos_elevation = near / exit;
    let elevation = cos_elevation.acos();
    let boxes = [LocalAabb::new(
        Vec3::new(-1.0, -100.0, next_up_f32(-0.1)),
        Vec3::new(1.0, 100.0, 0.0),
    )];
    assert!(exit > near && exit < decimal_near);
    assert_eq!(
        mutation_cartesian_aabb_status(&mount, &boxes, 0.0, elevation),
        TurretIntervalStatus::SelfOccluded
    );

    // Independent Z-slab calculation at azimuth zero.  X is parallel and
    // inside; the Y exit and the productive far bound are both far above the
    // sub-0.35 Z exit, so they cannot change this boundary decision.
    let direction = d3_normalize(cartesian_direction(0.0, elevation));
    let inflation = 0.25f32 as f64;
    let origin = [0.0, 10.0, 0.0];
    let min_z = boxes[0].min.z as f64 - inflation;
    let max_z = boxes[0].max.z as f64 + inflation;
    let first = (min_z - origin[2]) / direction[2];
    let second = (max_z - origin[2]) / direction[2];
    let slab_entry = first.min(second);
    let slab_exit = first.max(second);
    let y_exit = (100.0 + inflation - origin[1]) / direction[1];
    let t_min = near.max(slab_entry);
    let t_max = slab_exit.min(y_exit);
    assert_eq!(direction[0], 0.0);
    assert!(t_min < t_max, "t_min={t_min}, t_max={t_max}");
    assert!(t_max < decimal_near, "t_max={t_max}");
    assert_eq!(t_max, slab_exit);

    let report = measure_turret_intervals(&[mount], &boxes, elevation);
    let production = report.status_at(0.0);
    assert!(
        matches!(
            production,
            Some(TurretIntervalStatus::SelfOccluded | TurretIntervalStatus::Unresolved)
        ),
        "production status {production:?}"
    );
    assert_eq!(
        cartesian_aabb_status(&mount, &boxes, 0.0, elevation),
        TurretIntervalStatus::SelfOccluded,
        "the original cartesian_aabb_status path must use the f32 near input"
    );
}

#[test]
fn review3_parallel_oracle_and_production_use_exact_f32_inputs() {
    let mut mount = synthetic_mount("review3_parallel_oracle", Vec3::Y, Vec3::NEG_Z);
    mount.local_position = Vec3::new(0.0, -1.5, 0.0);
    let epsilon = 1e-8f32 as f64;
    let decimal_epsilon = f64::from_bits(0x3e45_798e_e230_8c3a);
    let component = (epsilon + decimal_epsilon) * 0.5;
    let azimuth = component.asin();
    let boxes = [LocalAabb::new(
        Vec3::new(1.25, -1.0, -200_000_000.0),
        Vec3::new(1.75, 1.0, 200_000_000.0),
    )];
    assert!(component > epsilon && component < decimal_epsilon);
    assert_eq!(
        mutation_cartesian_aabb_status(&mount, &boxes, azimuth, 0.0),
        TurretIntervalStatus::SelfOccluded
    );

    // Independent branch and slab recalculation: the actual normalized X
    // component is above the f32 epsilon but below the decimal-f64 epsilon.
    // The origin is outside the inflated X slab, so only the former branch
    // can reach the real X/Z intersection.
    let direction = d3_normalize(cartesian_direction(azimuth, 0.0));
    assert!(direction[0].abs() > epsilon, "{}", direction[0]);
    assert!(direction[0].abs() < decimal_epsilon, "{}", direction[0]);
    let inflation = 0.25f32 as f64;
    let near = 0.35f32 as f64;
    let min_x = boxes[0].min.x as f64 - inflation;
    let max_x = boxes[0].max.x as f64 + inflation;
    assert!(0.0 < min_x);
    let x_entry = min_x / direction[0];
    let x_exit = max_x / direction[0];
    let z_exit = (200_000_000.0 + inflation) / -direction[2];
    let far = (2.0f64 * 2.0 + 1.25f64 * 1.25 + 200_000_000.25f64 * 200_000_000.25f64).sqrt() + near;
    assert!(x_entry > near && x_entry < x_exit);
    assert!(x_entry < far && x_entry < z_exit);

    let report = measure_turret_intervals(&[mount], &boxes, 0.0);
    let production = report.status_at(azimuth);
    assert!(
        matches!(
            production,
            Some(TurretIntervalStatus::SelfOccluded | TurretIntervalStatus::Unresolved)
        ),
        "production status {production:?}"
    );
    assert_eq!(
        cartesian_aabb_status(&mount, &boxes, azimuth, 0.0),
        TurretIntervalStatus::SelfOccluded,
        "the original cartesian_aabb_status path must use the f32 parallel epsilon"
    );
}

//! Headless proofs and regression tests for event-partitioned turret coverage.

use bevy_math::Vec3;
use navpoint_simulation::turret_coverage::{
    TurretDirectionStatus, TurretInterval, TurretIntervalKind, TurretIntervalReport,
    TurretIntervalStatus, combined_turret_direction_status, measure_combined_turret_coverage,
    measure_horizontal_turret_intervals, measure_turret_intervals, turret_coverage_direction_grid,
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
    let near = 0.35f64;
    let inflation = 0.25f64;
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
            if d.abs() < 1e-8 {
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
    assert!(!intervals.is_empty());
    let mut cursor = 0.0;
    for (index, interval) in intervals.iter().enumerate() {
        assert!(interval.start_radians.is_finite(), "interval {index}");
        assert!(interval.end_radians.is_finite(), "interval {index}");
        assert!(
            (interval.start_radians - cursor).abs() <= 1e-12,
            "gap/overlap before interval {index}: {:?}, cursor {cursor}",
            interval
        );
        match interval.kind {
            TurretIntervalKind::Point => {
                assert_eq!(interval.start_radians, interval.end_radians);
            }
            TurretIntervalKind::Open => {
                assert!(interval.end_radians > interval.start_radians);
                cursor = interval.end_radians;
            }
        }
    }
    assert!((cursor - TAU).abs() <= 1e-12, "cursor {cursor}");
    let open_width: f64 = intervals.iter().map(TurretInterval::width_radians).sum();
    assert!((open_width - TAU).abs() <= 1e-9);
}

fn assert_partition(report: &TurretIntervalReport) {
    assert_eq!(report.mounts.len(), report.rotating_mounts);
    assert_interval_partition(&report.all_mount_union);
    for mount in &report.mounts {
        assert_interval_partition(&mount.intervals);
    }
    let accounted = report.covered_azimuth_radians()
        + report.outside_all_arcs_azimuth_radians()
        + report.self_occluded_azimuth_radians()
        + report.unresolved_azimuth_radians();
    assert!((accounted - TAU).abs() <= 1e-9);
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
    let report = measure_turret_intervals(&mounts, &[], 0.0);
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
    let report = measure_turret_intervals(&[invalid], &[], 0.0);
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
    let fixed_report = measure_turret_intervals(fixed_only, &[], 0.0);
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
        let report = measure_turret_intervals(&mounts, &boxes, elevation);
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
        let report = measure_turret_intervals(&mounts, &[], elevation);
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
                let report = measure_turret_intervals(&[mount], &[], elevation);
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
            let report = measure_turret_intervals(&[mount], &[], elevation);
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
        let mut report = measure_turret_intervals(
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
    let frame_report = measure_turret_intervals(&[mount], &[], 0.0);
    assert!(frame_report.has_unresolved());
    assert!(!frame_report.is_continuously_covered());

    let valid = synthetic_mount("review_invalid_elevation", Vec3::Y, Vec3::NEG_Z);
    let elevation_report = measure_turret_intervals(&[valid], &[], 2.0);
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
    let mut report = measure_turret_intervals(&[mount], &[], 0.0);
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
        let report = measure_turret_intervals(&[mount], &[], 0.0);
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
        let report = measure_turret_intervals(&[valid], &[], elevation);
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

//! Deterministic static coverage of ship-local directions by all rotating mounts.
//!
//! This is a sampling metric over the class definitions, not a runtime firing
//! test. Weapon range, installed weapons, other vessels and stations are
//! deliberately excluded. Own-ship occlusion uses the same local AABBs and
//! geometry helpers as the weapon solver.

use bevy_math::Vec3;

use crate::definitions::{
    HardpointDefinition, LocalAabb, ShipClassDefinition, direction_from_local_yaw_pitch,
    validate_hardpoint_rest,
};
use crate::hardpoints::ship_to_hardpoint_direction;
use crate::weapon_geometry::{
    SHIP_TURRET_BARREL_HEIGHT, direction_occluded_by_self_without_range, occlusion_origin_local,
};

/// Number of equally spaced azimuth samples on every non-polar elevation.
pub const TURRET_COVERAGE_AZIMUTH_STEPS: usize = 72;
/// Spacing of both azimuth and elevation samples in degrees.
pub const TURRET_COVERAGE_ANGLE_STEP_DEGREES: i32 = 5;
/// 35 non-polar elevations with 72 azimuths each, plus one sample per pole.
pub const TURRET_COVERAGE_SAMPLE_COUNT: usize = 35 * TURRET_COVERAGE_AZIMUTH_STEPS + 2;

const MIN_ELEVATION_DEGREES: i32 = -90;
const MAX_ELEVATION_DEGREES: i32 = 90;

/// One direction in the fixed ship-local sampling grid.
///
/// Azimuth zero points along ship forward `-Z` and increases toward `+X`.
/// Elevation is positive toward `+Y`. Samples are ordered by increasing
/// elevation and then increasing azimuth. Each pole occurs once with azimuth
/// zero; its azimuth is only a label because the direction itself is exact.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TurretCoverageSample {
    pub azimuth_degrees: i32,
    pub elevation_degrees: i32,
    pub direction: Vec3,
}

/// Result for one ship-local direction across every rotating mount.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurretDirectionStatus {
    /// The first free mount in definition order, identified by its index in
    /// the complete hardpoint slice (including fixed mounts).
    Covered(usize),
    /// No rotating mount's angular firing arc contains the direction.
    OutsideAllArcs,
    /// At least one rotating arc contains the direction, but every mount whose
    /// arc contains it is blocked by the ship's own occlusion boxes.
    SelfOccluded,
}

/// One sampled direction and its combined result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TurretCoverageSampleResult {
    pub sample: TurretCoverageSample,
    pub status: TurretDirectionStatus,
}

/// Deterministic combined measurement for one ship class.
#[derive(Debug, Clone, PartialEq)]
pub struct TurretCoverageReport {
    pub rotating_mounts: usize,
    pub samples: Vec<TurretCoverageSampleResult>,
}

impl TurretCoverageReport {
    pub fn total_directions(&self) -> usize {
        self.samples.len()
    }

    pub fn covered_directions(&self) -> usize {
        self.samples
            .iter()
            .filter(|result| matches!(result.status, TurretDirectionStatus::Covered(_)))
            .count()
    }

    pub fn outside_all_arcs_directions(&self) -> usize {
        self.samples
            .iter()
            .filter(|result| result.status == TurretDirectionStatus::OutsideAllArcs)
            .count()
    }

    pub fn self_occluded_directions(&self) -> usize {
        self.samples
            .iter()
            .filter(|result| result.status == TurretDirectionStatus::SelfOccluded)
            .count()
    }

    pub fn uncovered_directions(&self) -> usize {
        self.total_directions() - self.covered_directions()
    }

    /// Percentage of discrete grid samples covered, not solid-angle area.
    pub fn coverage_percent(&self) -> f32 {
        let total = self.total_directions();
        if total == 0 {
            0.0
        } else {
            100.0 * self.covered_directions() as f32 / total as f32
        }
    }
}

/// Construct the fixed 5° ship-local grid. Non-polar elevations run from
/// -85° through +85° and have 72 azimuths each. Nadir (-90°) and zenith
/// (+90°) are exact `Vec3::NEG_Y`/`Vec3::Y` samples and occur only once.
pub fn turret_coverage_direction_grid() -> Vec<TurretCoverageSample> {
    let mut samples = Vec::with_capacity(TURRET_COVERAGE_SAMPLE_COUNT);
    for elevation_degrees in (MIN_ELEVATION_DEGREES..=MAX_ELEVATION_DEGREES)
        .step_by(TURRET_COVERAGE_ANGLE_STEP_DEGREES as usize)
    {
        let polar = elevation_degrees.abs() == MAX_ELEVATION_DEGREES;
        let azimuth_steps = if polar {
            1
        } else {
            TURRET_COVERAGE_AZIMUTH_STEPS
        };
        for azimuth_index in 0..azimuth_steps {
            let azimuth_degrees = if polar {
                0
            } else {
                azimuth_index as i32 * TURRET_COVERAGE_ANGLE_STEP_DEGREES
            };
            let direction = match elevation_degrees {
                MIN_ELEVATION_DEGREES => Vec3::NEG_Y,
                MAX_ELEVATION_DEGREES => Vec3::Y,
                _ => direction_from_local_yaw_pitch(
                    (azimuth_degrees as f32).to_radians(),
                    (elevation_degrees as f32).to_radians(),
                ),
            };
            samples.push(TurretCoverageSample {
                azimuth_degrees,
                elevation_degrees,
                direction,
            });
        }
    }
    samples
}

/// Evaluate one ship-local direction as the union of all rotating mounts.
/// Fixed mounts are ignored. Angular arc checks honor each mount's rest frame
/// and `local_up`; occlusion starts at the same barrel origin as runtime fire.
/// No weapon or target range participates in either check.
pub fn combined_turret_direction_status(
    mounts: &[HardpointDefinition],
    ship_local_direction: Vec3,
    self_occlusion_boxes: &[LocalAabb],
) -> TurretDirectionStatus {
    let direction = ship_local_direction.normalize_or_zero();
    let mut inside_any_arc = false;
    for (index, mount) in mounts.iter().enumerate() {
        if !mount.is_rotating() {
            continue;
        }
        let local = ship_to_hardpoint_direction(direction, mount);
        if !mount.firing_arc.contains_direction(local) {
            continue;
        }
        inside_any_arc = true;
        if !direction_occluded_by_self_without_range(
            occlusion_origin_local(mount),
            direction,
            self_occlusion_boxes,
        ) {
            return TurretDirectionStatus::Covered(index);
        }
    }
    if inside_any_arc {
        TurretDirectionStatus::SelfOccluded
    } else {
        TurretDirectionStatus::OutsideAllArcs
    }
}

/// Measure every direction of [`turret_coverage_direction_grid`] for `class`.
pub fn measure_combined_turret_coverage(class: &ShipClassDefinition) -> TurretCoverageReport {
    let rotating_mounts = class
        .hardpoint_definitions
        .iter()
        .filter(|mount| mount.is_rotating())
        .count();
    let samples = turret_coverage_direction_grid()
        .into_iter()
        .map(|sample| TurretCoverageSampleResult {
            status: combined_turret_direction_status(
                class.hardpoint_definitions,
                sample.direction,
                class.self_occlusion_boxes,
            ),
            sample,
        })
        .collect();
    TurretCoverageReport {
        rotating_mounts,
        samples,
    }
}

// ---------------------------------------------------------------------------
// Conservative, event-partitioned direction diagnostics
// ---------------------------------------------------------------------------
//
// The sampling API above is intentionally unchanged.  The interval API below
// uses an explicit f64 geometric model and interval enclosures for every
// non-point status.  Analytic events only determine where the enclosure is
// evaluated; they are not treated as proof by themselves.

const INTERVAL_TAU: f64 = core::f64::consts::TAU;
const INTERVAL_PI: f64 = core::f64::consts::PI;
const INTERVAL_FRAC_PI_2: f64 = core::f64::consts::FRAC_PI_2;
const INTERVAL_ROOT_CLUSTER_EPSILON: f64 = 1e-9;
const INTERVAL_MIN_OPEN_CELL_WIDTH: f64 = 1e-10;
// Resolution/ambiguity guard only, never evidence of coverage.  Every cell
// outside it still has to pass certified_cell_status on its closed enclosure.
const INTERVAL_EVENT_GUARD: f64 = 1e-5;
const INTERVAL_STATUS_POINT_EPSILON: f64 = 1e-12;
const INTERVAL_NEAR_POLE_COSINE: f64 = 1e-8;
// Explicit numerical model bounds, not hidden sample tolerances.  The trig
// pad is the assumed engineering bound for sin/cos/atan2/asin evaluation and
// critical-point location on the bounded angle domain (thousands of f64 ulps);
// it is not a platform-independent libm proof.  The parameter pad covers
// conversion and arithmetic on f32-defined geometry.  Every interval operation
// additionally rounds both ends outwards by one ulp.
const INTERVAL_TRIG_ABS_ERROR: f64 = 1e-12;
const INTERVAL_PARAM_REL_ERROR: f64 = 1e-12;
// Input frames must be unit length and orthogonal to this f32-roundoff
// tolerance.  The certified model then uses its own checked f64 Gram-Schmidt
// frame, never the production helper's parallel-axis fallback.
const INTERVAL_FRAME_TOLERANCE: f64 = 1e-6;
// Integration point: weapon_geometry.rs keeps these values private.  They are
// mirrored here without changing them; the main agent must replace this
// duplication with shared crate-visible constants/helpers after runtime review.
const INTERVAL_OCCLUSION_MIN_T_F32: f32 = 0.35;
const INTERVAL_OCCLUSION_INFLATION_F32: f32 = 0.25;
const INTERVAL_PARALLEL_EPSILON_F32: f32 = 1e-8;

/// Status of a certified interval in the diagnostic all-mount union.
/// `Unresolved` means that the interval enclosure did not prove a uniform
/// status and is never included in a continuous-coverage claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurretIntervalStatus {
    Covered,
    OutsideAllArcs,
    SelfOccluded,
    Unresolved,
}

/// Point cells contain exactly one azimuth; Open cells contain neither end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurretIntervalKind {
    Point,
    Open,
}

/// One deterministic cell of an azimuth partition, in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TurretInterval {
    pub start_radians: f64,
    pub end_radians: f64,
    pub kind: TurretIntervalKind,
    pub status: TurretIntervalStatus,
}

impl TurretInterval {
    pub fn width_radians(&self) -> f64 {
        match self.kind {
            TurretIntervalKind::Point => 0.0,
            TurretIntervalKind::Open => (self.end_radians - self.start_radians).max(0.0),
        }
    }

    pub fn start_degrees(&self) -> f64 {
        self.start_radians.to_degrees()
    }

    pub fn end_degrees(&self) -> f64 {
        self.end_radians.to_degrees()
    }
}

/// Return whether `intervals` is an exact, non-overlapping partition of
/// `[0, 2π)`.  The first point represents the seam and the final Open cell
/// ends at `2π`; a Point at `2π` is rejected as a duplicate of zero.  Pole
/// rows use the same azimuth-label partition and additionally must have one
/// uniform status because every azimuth label denotes the same direction.
pub fn turret_interval_partition_is_valid(intervals: &[TurretInterval], is_pole: bool) -> bool {
    if intervals.is_empty()
        || intervals[0].kind != TurretIntervalKind::Point
        || intervals[0].start_radians != 0.0
    {
        return false;
    }
    let mut cursor = 0.0;
    let mut previous_point = None;
    let mut saw_open = false;
    for interval in intervals {
        if !interval.start_radians.is_finite()
            || !interval.end_radians.is_finite()
            || interval.start_radians < 0.0
            || interval.end_radians > INTERVAL_TAU
            || interval.start_radians != cursor
        {
            return false;
        }
        match interval.kind {
            TurretIntervalKind::Point => {
                if interval.end_radians != interval.start_radians
                    || interval.start_radians >= INTERVAL_TAU
                    || previous_point == Some(interval.start_radians)
                {
                    return false;
                }
                previous_point = Some(interval.start_radians);
            }
            TurretIntervalKind::Open => {
                if interval.end_radians <= interval.start_radians
                    || previous_point != Some(interval.start_radians)
                {
                    return false;
                }
                cursor = interval.end_radians;
                previous_point = None;
                saw_open = true;
            }
        }
    }
    saw_open
        && cursor == INTERVAL_TAU
        && intervals.last().is_some_and(|interval| {
            interval.kind == TurretIntervalKind::Open && interval.end_radians == INTERVAL_TAU
        })
        && (!is_pole
            || intervals
                .iter()
                .all(|interval| interval.status == intervals[0].status))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IntervalApiMode {
    Legacy,
    Certified,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct CertifiedMeasurement {
    point_evaluations: usize,
    open_evaluations: usize,
    box_visits: usize,
    global_budget_exhausted: bool,
    report_budget_exhausted: bool,
    report_count_exceeded: bool,
}

/// Intervallpartition eines rotierenden Mounts.  Private Snapshots verhindern,
/// dass öffentliche Intervall- oder Metadatenmutationen weiterhin als
/// zertifiziert gelten.
#[derive(Debug, Clone, PartialEq)]
pub struct TurretMountIntervalReport {
    pub mount_index: usize,
    pub mount_id: &'static str,
    pub intervals: Vec<TurretInterval>,
    certified_intervals: Vec<TurretInterval>,
    certified_mount_index: usize,
    certified_mount_id: &'static str,
    api_mode: IntervalApiMode,
    is_pole: bool,
    certified_api_mode: IntervalApiMode,
    certified_is_pole: bool,
}

impl TurretMountIntervalReport {
    fn is_untampered(&self) -> bool {
        self.mount_index == self.certified_mount_index
            && self.mount_id == self.certified_mount_id
            && self.intervals == self.certified_intervals
            && self.api_mode == self.certified_api_mode
            && self.is_pole == self.certified_is_pole
            && turret_interval_partition_is_valid(&self.intervals, self.is_pole)
    }

    pub fn status_at(&self, azimuth_radians: f64) -> Option<TurretIntervalStatus> {
        if !self.is_untampered() {
            return None;
        }
        match self.api_mode {
            IntervalApiMode::Legacy => interval_status_at(&self.intervals, azimuth_radians),
            IntervalApiMode::Certified => {
                certified_interval_status_at(&self.intervals, self.is_pole, azimuth_radians)
            }
        }
    }

    pub fn has_unresolved(&self) -> bool {
        !self.is_untampered()
            || self
                .intervals
                .iter()
                .any(|interval| interval.status == TurretIntervalStatus::Unresolved)
    }
}

#[derive(Debug, Clone, PartialEq)]
struct CertifiedReport {
    elevation_radians: f64,
    is_pole: bool,
    rotating_mounts: usize,
    mounts: Vec<TurretMountIntervalReport>,
    all_mount_union: Vec<TurretInterval>,
    api_mode: IntervalApiMode,
    measurement: Option<CertifiedMeasurement>,
}

/// Certified fixed-elevation diagnostics for all rotating mounts and their
/// union.  This is not a full-sphere or reference-matrix measurement.
///
/// Only an elevation exactly equal to +/-FRAC_PI_2 is degenerate.  Near-pole
/// rows are not snapped; rows too close to a pole for the explicit enclosure
/// are returned as Unresolved.  Elevations outside [-pi/2,+pi/2] are rejected.
/// Public fields are retained for diagnostic inspection, while a private
/// certification snapshot makes mutation invalidate all continuum predicates.
/// Certification is relative to the explicit f64 model and its stated error
/// pads, not a runtime-f32 parity proof or a formal real-arithmetic proof.
/// The raw union is role-neutral: class wrappers do not apply Sperber/Polier
/// exclusions, reference weapons, target radii, or a PD matrix.  The mirrored
/// occlusion constants and far-bound calculation remain an explicit shared-
/// helper integration point; runtime-identical occlusion is not claimed.
#[derive(Debug, Clone, PartialEq)]
pub struct TurretIntervalReport {
    pub elevation_radians: f64,
    pub is_pole: bool,
    pub rotating_mounts: usize,
    pub mounts: Vec<TurretMountIntervalReport>,
    pub all_mount_union: Vec<TurretInterval>,
    certified: CertifiedReport,
    api_mode: IntervalApiMode,
}

impl TurretIntervalReport {
    fn is_untampered(&self) -> bool {
        self.elevation_radians.to_bits() == self.certified.elevation_radians.to_bits()
            && self.api_mode == self.certified.api_mode
            && self.is_pole == self.certified.is_pole
            && self.rotating_mounts == self.certified.rotating_mounts
            && self.mounts == self.certified.mounts
            && self.all_mount_union == self.certified.all_mount_union
            && turret_interval_partition_is_valid(&self.all_mount_union, self.is_pole)
            && self
                .mounts
                .iter()
                .all(TurretMountIntervalReport::is_untampered)
    }

    pub fn status_at(&self, azimuth_radians: f64) -> Option<TurretIntervalStatus> {
        if !self.is_untampered() {
            return None;
        }
        match self.api_mode {
            IntervalApiMode::Legacy => interval_status_at(&self.all_mount_union, azimuth_radians),
            IntervalApiMode::Certified => {
                certified_interval_status_at(&self.all_mount_union, self.is_pole, azimuth_radians)
            }
        }
    }

    pub fn has_unresolved(&self) -> bool {
        !self.is_untampered()
            || self
                .all_mount_union
                .iter()
                .any(|interval| interval.status == TurretIntervalStatus::Unresolved)
    }

    /// True only for an untampered, complete partition whose every cell was
    /// certified Covered by the interval enclosure.  It is not a witness-only
    /// predicate and not a full-sphere claim.
    pub fn is_continuously_covered(&self) -> bool {
        self.is_untampered()
            && self
                .all_mount_union
                .iter()
                .all(|interval| interval.status == TurretIntervalStatus::Covered)
    }

    fn width_with_status(&self, status: TurretIntervalStatus) -> f64 {
        if !self.is_untampered() {
            return if status == TurretIntervalStatus::Unresolved {
                INTERVAL_TAU
            } else {
                0.0
            };
        }
        if self.api_mode == IntervalApiMode::Certified
            && status == TurretIntervalStatus::Unresolved
            && self
                .all_mount_union
                .iter()
                .all(|interval| interval.status == TurretIntervalStatus::Unresolved)
        {
            // Die validierte Partition ueberdeckt exakt einen Vollkreis; die
            // Summe vieler f64-Zellbreiten darf davon nicht abrunden.
            return INTERVAL_TAU;
        }
        azimuth_width_with_status(&self.all_mount_union, status)
    }

    pub fn covered_azimuth_radians(&self) -> f64 {
        self.width_with_status(TurretIntervalStatus::Covered)
    }

    pub fn outside_all_arcs_azimuth_radians(&self) -> f64 {
        self.width_with_status(TurretIntervalStatus::OutsideAllArcs)
    }

    pub fn self_occluded_azimuth_radians(&self) -> f64 {
        self.width_with_status(TurretIntervalStatus::SelfOccluded)
    }

    pub fn unresolved_azimuth_radians(&self) -> f64 {
        self.width_with_status(TurretIntervalStatus::Unresolved)
    }
}

fn azimuth_width_with_status(intervals: &[TurretInterval], status: TurretIntervalStatus) -> f64 {
    let width: f64 = intervals
        .iter()
        .filter(|interval| interval.status == status)
        .map(TurretInterval::width_radians)
        .sum();
    if width == 0.0 { 0.0 } else { width }
}

fn normalize_interval_azimuth(azimuth_radians: f64) -> Option<f64> {
    if !azimuth_radians.is_finite() {
        return None;
    }
    let remainder = azimuth_radians % INTERVAL_TAU;
    let normalized = azimuth_radians.rem_euclid(INTERVAL_TAU);
    if normalized >= INTERVAL_TAU || normalized == 0.0 {
        // Only an exact multiple of TAU may collapse to the seam.  A nonzero
        // remainder can be lost when rem_euclid rounds to 0 or TAU; preserve
        // that ambiguity as None instead of manufacturing an exact Point(0).
        (remainder == 0.0).then_some(0.0)
    } else {
        Some(normalized)
    }
}

/// Whether the final rem_euclid step preserved the signed f64 remainder.
/// Negative remainders need one addition of TAU; TwoSum checks that local f64
/// operation.  This is not a formal real-arithmetic or platform-libm proof.
fn interval_azimuth_normalization_is_exact(azimuth_radians: f64, normalized: f64) -> bool {
    let remainder = azimuth_radians % INTERVAL_TAU;
    if remainder < 0.0 {
        exact_add(remainder, INTERVAL_TAU) == Some(normalized)
    } else {
        remainder == normalized
    }
}

fn circular_angle_distance(first: f64, second: f64) -> f64 {
    let direct = (first - second).abs() % INTERVAL_TAU;
    direct.min(INTERVAL_TAU - direct)
}

/// Exact point assignment with a conservative ambiguity band.  A nearby
/// point never lends its Covered status to a different adjacent Open cell.
fn interval_status_at(
    intervals: &[TurretInterval],
    azimuth_radians: f64,
) -> Option<TurretIntervalStatus> {
    let azimuth = match normalize_interval_azimuth(azimuth_radians) {
        Some(azimuth) => azimuth,
        None if azimuth_radians.is_finite() => {
            return Some(TurretIntervalStatus::Unresolved);
        }
        None => return None,
    };
    let nearby: Vec<&TurretInterval> = intervals
        .iter()
        .filter(|interval| {
            interval.kind == TurretIntervalKind::Point
                && circular_angle_distance(azimuth, interval.start_radians)
                    <= INTERVAL_STATUS_POINT_EPSILON
        })
        .collect();
    if let Some(point) = nearby
        .iter()
        .find(|interval| interval.start_radians == azimuth)
    {
        if !interval_azimuth_normalization_is_exact(azimuth_radians, azimuth)
            || nearby.iter().any(|other| other.status != point.status)
        {
            // A rounded query may have landed on this inner Point from either
            // adjacent Open cell.  Only an exact normalized query inherits the
            // Point status; otherwise the ambiguity remains Unresolved.
            return Some(TurretIntervalStatus::Unresolved);
        }
        return Some(point.status);
    }
    if !nearby.is_empty() {
        // No non-exact query in the ambiguity band inherits a point status.
        // This is intentionally conservative even when all neighbours happen
        // to agree; it makes the tolerance incapable of manufacturing Covered.
        return Some(TurretIntervalStatus::Unresolved);
    }
    let open = intervals.iter().find(|interval| {
        interval.kind == TurretIntervalKind::Open
            && azimuth > interval.start_radians
            && azimuth < interval.end_radians
    });
    match open {
        Some(open) => Some(open.status),
        // A valid partition has a point at every cut.  If floating-point
        // conversion lands between representations, do not guess Covered.
        None => Some(TurretIntervalStatus::Unresolved),
    }
}

/// Default-deny-Lookup fuer root-freie certified Reports.  Anders als der
/// Legacy-Lookup wird die Normalisierung vor jeder Statusantwort geprueft.
/// Ein exakter Point braucht eine eindeutige Point-Nachbarschaft und darf
/// keinen anders resolved circular Open-Nachbarn haben; Open-Antworten bleiben
/// ausserhalb des Point-Ambiguitätsbands.  Ungueltige Reports liefern None,
/// ungueltige Queries auf gueltigen Reports dagegen Unresolved.
fn certified_interval_status_at(
    intervals: &[TurretInterval],
    is_pole: bool,
    azimuth_radians: f64,
) -> Option<TurretIntervalStatus> {
    if !turret_interval_partition_is_valid(intervals, is_pole) {
        return None;
    }
    let Some(azimuth) = normalize_interval_azimuth(azimuth_radians) else {
        return Some(TurretIntervalStatus::Unresolved);
    };
    if !interval_azimuth_normalization_is_exact(azimuth_radians, azimuth) {
        return Some(TurretIntervalStatus::Unresolved);
    }

    let mut nearby_points = 0usize;
    let mut exact_point = None;
    for (index, interval) in intervals.iter().enumerate() {
        if interval.kind == TurretIntervalKind::Point
            && circular_angle_distance(azimuth, interval.start_radians)
                <= INTERVAL_STATUS_POINT_EPSILON
        {
            nearby_points += 1;
            if interval.start_radians == azimuth {
                exact_point = Some(index);
            }
        }
    }

    if let Some(point_index) = exact_point {
        let point = &intervals[point_index];
        if nearby_points != 1 || point.status == TurretIntervalStatus::Unresolved {
            return Some(TurretIntervalStatus::Unresolved);
        }
        // Eine gueltige Partition alterniert Point/Open.  Unbekannte Open-
        // Nachbarn widerlegen den direkt bewerteten Point nicht; ein anderer
        // resolved Nachbarstatus ist dagegen ein harter Ambiguitaetsfall.
        let previous_open = if point_index == 0 {
            intervals.len() - 1
        } else {
            point_index - 1
        };
        let next_open = point_index + 1;
        let neighbours_compatible = [previous_open, next_open].into_iter().all(|index| {
            let status = intervals[index].status;
            status == TurretIntervalStatus::Unresolved || status == point.status
        });
        if neighbours_compatible {
            Some(point.status)
        } else {
            Some(TurretIntervalStatus::Unresolved)
        }
    } else if nearby_points != 0 {
        Some(TurretIntervalStatus::Unresolved)
    } else {
        let open = intervals.iter().find(|interval| {
            interval.kind == TurretIntervalKind::Open
                && azimuth > interval.start_radians
                && azimuth < interval.end_radians
        });
        Some(open.map_or(TurretIntervalStatus::Unresolved, |interval| interval.status))
    }
}

/// Validated, conservative status lookup for a standalone partition slice.
/// Invalid or incomplete partitions return `None` rather than a Covered guess.
/// This is only a lookup helper, not an independent continuity certificate.
pub fn turret_interval_status_at(
    intervals: &[TurretInterval],
    is_pole: bool,
    azimuth_radians: f64,
) -> Option<TurretIntervalStatus> {
    if !turret_interval_partition_is_valid(intervals, is_pole) {
        return None;
    }
    interval_status_at(intervals, azimuth_radians)
}

#[derive(Debug, Clone, Copy)]
struct DVec3 {
    x: f64,
    y: f64,
    z: f64,
}

impl DVec3 {
    fn from_vec3(vector: Vec3) -> Self {
        Self {
            x: vector.x as f64,
            y: vector.y as f64,
            z: vector.z as f64,
        }
    }

    fn component(self, axis: usize) -> f64 {
        match axis {
            0 => self.x,
            1 => self.y,
            2 => self.z,
            _ => unreachable!("only three direction axes exist"),
        }
    }

    fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    fn cross(self, other: Self) -> Self {
        Self {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }

    fn length(self) -> f64 {
        self.dot(self).sqrt()
    }

    fn normalized(self) -> Option<Self> {
        let length = self.length();
        (length.is_finite() && length > 0.0).then_some(Self {
            x: self.x / length,
            y: self.y / length,
            z: self.z / length,
        })
    }

    fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}

fn next_down(value: f64) -> f64 {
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

fn next_up(value: f64) -> f64 {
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

fn nonzero_subnormal(value: f64) -> bool {
    value != 0.0 && value.abs() < f64::MIN_POSITIVE
}

/// Return the sum only when a TwoSum residual is zero for these finite f64
/// inputs.  Subnormal intermediates are rejected because their residual can
/// underflow just like the product case below.  Exact cancellation remains a
/// cardinal control.  This is a local operation check, not a formal real,
/// libm, or f32-runtime proof.
fn exact_add(first: f64, second: f64) -> Option<f64> {
    if !first.is_finite() || !second.is_finite() {
        return None;
    }
    let sum = first + second;
    if !sum.is_finite() {
        return None;
    }
    if sum == 0.0 && first == -second {
        return Some(sum);
    }
    // Die Addition einer vorzeichenbehafteten Null ist auch fuer subnormale
    // endliche Werte eine exakte f64-Identitaet und kein inexacter Root-Schritt.
    if first == 0.0 || second == 0.0 {
        return Some(sum);
    }
    if nonzero_subnormal(first)
        || nonzero_subnormal(second)
        || (sum != 0.0 && sum.abs() < 2.0 * f64::MIN_POSITIVE)
    {
        return None;
    }
    let second_virtual = sum - first;
    let first_virtual = sum - second_virtual;
    let error = (first - first_virtual) + (second - second_virtual);
    if !second_virtual.is_finite() || !first_virtual.is_finite() || !error.is_finite() {
        return None;
    }
    (error == 0.0).then_some(sum)
}

/// Exakte Multiplikation nur fuer die endliche Null-Identitaet und eine
/// nachweisbar exakte kleine Ganzzahl-Domaene.
///
/// Bei von null verschiedenen Operanden muessen beide ganzzahlig und hoechstens
/// 2^26 im Betrag sein.  Dann ist das Produkt eine Ganzzahl mit hoechstens 2^52
/// im Betrag und damit in f64 exakt darstellbar; ein FMA-Residual ist weder
/// noetig noch als Beweis ausreichend.
///
/// Die oeffentlichen Konstruktoren erreichen `exact=true` nur ueber
/// `DirectionPath` bei Elevation 0/exakten Polen und `exact_cardinal`-Frames.
/// Dort bleiben Faktoren und Koeffizienten kardinal beziehungsweise kleine
/// Ganzzahlen.  `Sinusoid` ist privat, sodass Aufrufer keine beliebigen
/// `exact=true`-Eingaben injizieren koennen.  Alle anderen endlichen
/// Nichtnull-Eingaben liefern konservativ `None` und damit den inexact-Pfad mit
/// Pads.  Das ist eine Domäneninvariante, kein formaler Real-/libm-Beweis.
fn exact_mul(first: f64, second: f64) -> Option<f64> {
    if !first.is_finite() || !second.is_finite() {
        return None;
    }
    if first == 0.0 || second == 0.0 {
        return Some(first * second);
    }
    const SMALL_INTEGER_LIMIT: f64 = 67_108_864.0; // 2^26
    if first.abs() > SMALL_INTEGER_LIMIT
        || second.abs() > SMALL_INTEGER_LIMIT
        || first.fract() != 0.0
        || second.fract() != 0.0
    {
        return None;
    }
    Some(first * second)
}

fn exact_dot(first: DVec3, second: DVec3) -> Option<f64> {
    let x = exact_mul(first.x, second.x)?;
    let y = exact_mul(first.y, second.y)?;
    let z = exact_mul(first.z, second.z)?;
    exact_add(exact_add(x, y)?, z)
}

/// True only for a unit axis in the explicit f64 cardinal model.  Input and
/// output provenance is checked separately; cardinal-looking cancellation is
/// not sufficient.
fn exact_cardinal(vector: DVec3) -> bool {
    let components = [vector.x, vector.y, vector.z];
    components
        .iter()
        .all(|component| *component == 0.0 || component.abs() == 1.0)
        && components
            .iter()
            .filter(|component| **component != 0.0)
            .count()
            == 1
}

/// Outward-rounded interval.  Every arithmetic operation moves both ends by
/// one representable float in addition to the explicit model error pads.
#[derive(Debug, Clone, Copy)]
struct Interval {
    lo: f64,
    hi: f64,
}

impl Interval {
    fn new(lo: f64, hi: f64) -> Self {
        if lo.is_nan() || hi.is_nan() || lo > hi {
            return Self {
                lo: f64::NAN,
                hi: f64::NAN,
            };
        }
        Self {
            lo: next_down(lo),
            hi: next_up(hi),
        }
    }

    fn exact(value: f64) -> Self {
        Self {
            lo: value,
            hi: value,
        }
    }

    fn parameter(value: f64) -> Self {
        let pad = INTERVAL_PARAM_REL_ERROR * (1.0 + value.abs());
        Self::new(value - pad, value + pad)
    }

    /// Enclose a computed value whose evaluation scale can be much larger
    /// than its cancelled result.  In particular, a computed zero must not be
    /// treated as an exact zero merely because its floating-point result is 0.
    fn computed(value: f64, scale: f64) -> Self {
        if !value.is_finite() || !scale.is_finite() || scale < 0.0 {
            return Self::invalid();
        }
        let pad = (INTERVAL_TRIG_ABS_ERROR + INTERVAL_PARAM_REL_ERROR) * (1.0 + scale);
        Self::new(value - pad, value + pad)
    }

    fn invalid() -> Self {
        Self {
            lo: f64::NAN,
            hi: f64::NAN,
        }
    }

    fn is_valid(self) -> bool {
        self.lo.is_finite() && self.hi.is_finite() && self.lo <= self.hi
    }

    fn add(self, other: Self) -> Self {
        if !self.is_valid() || !other.is_valid() {
            return Self::invalid();
        }
        Self::new(self.lo + other.lo, self.hi + other.hi)
    }

    fn sub(self, other: Self) -> Self {
        if !self.is_valid() || !other.is_valid() {
            return Self::invalid();
        }
        Self::new(self.lo - other.hi, self.hi - other.lo)
    }

    fn mul(self, other: Self) -> Self {
        if !self.is_valid() || !other.is_valid() {
            return Self::invalid();
        }
        let products = [
            self.lo * other.lo,
            self.lo * other.hi,
            self.hi * other.lo,
            self.hi * other.hi,
        ];
        let lo = products[0]
            .min(products[1])
            .min(products[2])
            .min(products[3]);
        let hi = products[0]
            .max(products[1])
            .max(products[2])
            .max(products[3]);
        Self::new(lo, hi)
    }

    fn div(self, other: Self) -> Self {
        if !self.is_valid() || !other.is_valid() || (other.lo <= 0.0 && other.hi >= 0.0) {
            return Self::invalid();
        }
        let quotients = [
            self.lo / other.lo,
            self.lo / other.hi,
            self.hi / other.lo,
            self.hi / other.hi,
        ];
        let lo = quotients[0]
            .min(quotients[1])
            .min(quotients[2])
            .min(quotients[3]);
        let hi = quotients[0]
            .max(quotients[1])
            .max(quotients[2])
            .max(quotients[3]);
        Self::new(lo, hi)
    }

    fn definitely_nonnegative(self) -> bool {
        self.is_valid() && self.lo >= 0.0
    }

    fn definitely_negative(self) -> bool {
        self.is_valid() && self.hi < 0.0
    }
}

#[derive(Debug, Clone, Copy)]
struct Sinusoid {
    sin_coefficient: f64,
    cos_coefficient: f64,
    constant: f64,
    /// All three coefficients passed the local exact-operation checks in the
    /// explicit f64 model.  This provenance is not a libm, formal
    /// real-arithmetic, or f32-runtime certificate.
    exact: bool,
}

impl Sinusoid {
    fn scaled(self, factor: f64) -> Self {
        self.scaled_with_exactness(factor, false)
    }

    fn scaled_with_exactness(self, factor: f64, factor_exact: bool) -> Self {
        if self.exact
            && factor_exact
            && let (Some(a), Some(b), Some(c)) = (
                exact_mul(self.sin_coefficient, factor),
                exact_mul(self.cos_coefficient, factor),
                exact_mul(self.constant, factor),
            )
        {
            return Self {
                sin_coefficient: a,
                cos_coefficient: b,
                constant: c,
                exact: true,
            };
        }
        Self {
            sin_coefficient: self.sin_coefficient * factor,
            cos_coefficient: self.cos_coefficient * factor,
            constant: self.constant * factor,
            exact: false,
        }
    }

    fn add(self, other: Self) -> Self {
        if self.exact
            && other.exact
            && let (Some(a), Some(b), Some(c)) = (
                exact_add(self.sin_coefficient, other.sin_coefficient),
                exact_add(self.cos_coefficient, other.cos_coefficient),
                exact_add(self.constant, other.constant),
            )
        {
            return Self {
                sin_coefficient: a,
                cos_coefficient: b,
                constant: c,
                exact: true,
            };
        }
        Self {
            sin_coefficient: self.sin_coefficient + other.sin_coefficient,
            cos_coefficient: self.cos_coefficient + other.cos_coefficient,
            constant: self.constant + other.constant,
            exact: false,
        }
    }

    fn sub(self, other: Self) -> Self {
        if self.exact
            && other.exact
            && let (Some(a), Some(b), Some(c)) = (
                exact_add(self.sin_coefficient, -other.sin_coefficient),
                exact_add(self.cos_coefficient, -other.cos_coefficient),
                exact_add(self.constant, -other.constant),
            )
        {
            return Self {
                sin_coefficient: a,
                cos_coefficient: b,
                constant: c,
                exact: true,
            };
        }
        Self {
            sin_coefficient: self.sin_coefficient - other.sin_coefficient,
            cos_coefficient: self.cos_coefficient - other.cos_coefficient,
            constant: self.constant - other.constant,
            exact: false,
        }
    }

    fn evaluate(self, azimuth: f64) -> f64 {
        self.sin_coefficient * azimuth.sin() + self.cos_coefficient * azimuth.cos() + self.constant
    }

    fn interval(self, start: f64, end: f64) -> Interval {
        self.interval_with_extra_padding(start, end, 0.0)
    }

    /// Evaluate the correlated sinusoid at its endpoints and its actual
    /// extrema.  This avoids the severe dependency loss of multiplying
    /// independent sin/cos intervals.  The pad covers libm evaluation, root
    /// location roundoff, and an optional coefficient-error allowance.
    fn interval_with_extra_padding(self, start: f64, end: f64, extra_padding: f64) -> Interval {
        if !start.is_finite()
            || !end.is_finite()
            || !extra_padding.is_finite()
            || extra_padding < 0.0
            || start < 0.0
            || end > INTERVAL_TAU
            || start > end
        {
            return Interval::invalid();
        }
        let a = self.sin_coefficient;
        let b = self.cos_coefficient;
        let radius = a.hypot(b);
        let padding = INTERVAL_TRIG_ABS_ERROR * (1.0 + a.abs() + b.abs() + radius) + extra_padding;
        if radius == 0.0 {
            if self.exact && extra_padding == 0.0 {
                // Every coefficient and the constant operation was proven
                // exact; a cardinal zero is not rounded away here.
                return Interval::exact(self.constant);
            }
            // Without that provenance a zero computed radius is not proof of
            // an exact constant.  Ambiguous signs become Unresolved.
            let constant_padding = padding + INTERVAL_PARAM_REL_ERROR * (1.0 + self.constant.abs());
            return Interval::new(
                self.constant - constant_padding,
                self.constant + constant_padding,
            );
        }
        if end - start >= INTERVAL_TAU {
            return Interval::new(
                self.constant - radius - padding,
                self.constant + radius + padding,
            );
        }
        let phase = b.atan2(a);
        let mut values = vec![self.evaluate(start), self.evaluate(end)];
        for turn in -2..=2 {
            for critical in [
                INTERVAL_FRAC_PI_2 - phase + turn as f64 * INTERVAL_TAU,
                3.0 * INTERVAL_FRAC_PI_2 - phase + turn as f64 * INTERVAL_TAU,
            ] {
                if critical >= start - INTERVAL_TRIG_ABS_ERROR
                    && critical <= end + INTERVAL_TRIG_ABS_ERROR
                {
                    values.push(self.evaluate(critical.clamp(start, end)));
                }
            }
        }
        let lo = values.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        Interval::new(lo - padding, hi + padding)
    }
}

fn scalar_sin_interval(angle: f64) -> Interval {
    if angle == 0.0 {
        Interval::exact(0.0)
    } else {
        let value = angle.sin();
        Interval::new(
            value - INTERVAL_TRIG_ABS_ERROR,
            value + INTERVAL_TRIG_ABS_ERROR,
        )
    }
}

fn scalar_cos_interval(angle: f64) -> Interval {
    if angle == 0.0 {
        Interval::exact(1.0)
    } else {
        let value = angle.cos();
        Interval::new(
            value - INTERVAL_TRIG_ABS_ERROR,
            value + INTERVAL_TRIG_ABS_ERROR,
        )
    }
}

#[derive(Debug, Clone, Copy)]
struct DirectionPath {
    sin_elevation: f64,
    cos_elevation: f64,
    is_pole: bool,
    near_pole: bool,
    exact_cartesian: bool,
    valid: bool,
}

impl DirectionPath {
    fn new(elevation_radians: f64) -> Self {
        if !elevation_radians.is_finite()
            || !(-INTERVAL_FRAC_PI_2..=INTERVAL_FRAC_PI_2).contains(&elevation_radians)
        {
            return Self {
                sin_elevation: f64::NAN,
                cos_elevation: f64::NAN,
                is_pole: false,
                near_pole: false,
                exact_cartesian: false,
                valid: false,
            };
        }
        // Only the exact API constants are poles.  Near-pole inputs are never
        // snapped and keep their small-circle behavior.
        let is_pole =
            elevation_radians == INTERVAL_FRAC_PI_2 || elevation_radians == -INTERVAL_FRAC_PI_2;
        let (sin_elevation, cos_elevation) = if elevation_radians == 0.0 {
            (0.0, 1.0)
        } else if is_pole {
            (
                if elevation_radians.is_sign_positive() {
                    1.0
                } else {
                    -1.0
                },
                0.0,
            )
        } else {
            elevation_radians.sin_cos()
        };
        let near_pole = !is_pole && cos_elevation.abs() < INTERVAL_NEAR_POLE_COSINE;
        Self {
            sin_elevation,
            cos_elevation,
            is_pole,
            near_pole,
            exact_cartesian: elevation_radians == 0.0 || is_pole,
            valid: true,
        }
    }

    fn component(self, axis: usize) -> Sinusoid {
        match axis {
            0 => Sinusoid {
                sin_coefficient: self.cos_elevation,
                cos_coefficient: 0.0,
                constant: 0.0,
                exact: self.exact_cartesian,
            },
            1 => Sinusoid {
                sin_coefficient: 0.0,
                cos_coefficient: 0.0,
                constant: self.sin_elevation,
                exact: self.exact_cartesian,
            },
            2 => Sinusoid {
                sin_coefficient: 0.0,
                cos_coefficient: -self.cos_elevation,
                constant: 0.0,
                exact: self.exact_cartesian,
            },
            _ => unreachable!("only three direction axes exist"),
        }
    }

    fn component_interval(self, axis: usize, start: f64, end: f64) -> Interval {
        if self.is_pole {
            return match axis {
                // The API defines all three exact pole components directly.
                0 | 2 => Interval::exact(0.0),
                1 if self.exact_cartesian => Interval::exact(self.sin_elevation),
                1 => Interval::computed(self.sin_elevation, self.sin_elevation.abs()),
                _ => unreachable!(),
            };
        }
        self.component(axis).interval(start, end)
    }

    fn linear(self, vector: DVec3, vector_exact: bool) -> Sinusoid {
        if self.exact_cartesian
            && vector_exact
            && let (Some(a), Some(b), Some(c)) = (
                exact_mul(self.cos_elevation, vector.x),
                exact_mul(-self.cos_elevation, vector.z),
                exact_mul(self.sin_elevation, vector.y),
            )
        {
            return Sinusoid {
                sin_coefficient: a,
                cos_coefficient: b,
                constant: c,
                exact: true,
            };
        }
        Sinusoid {
            sin_coefficient: self.cos_elevation * vector.x,
            cos_coefficient: -self.cos_elevation * vector.z,
            constant: self.sin_elevation * vector.y,
            exact: false,
        }
    }

    fn linear_interval(self, vector: DVec3, vector_exact: bool, start: f64, end: f64) -> Interval {
        if self.is_pole {
            let direction = DVec3 {
                x: 0.0,
                y: self.sin_elevation,
                z: 0.0,
            };
            if self.exact_cartesian
                && vector_exact
                && let Some(value) = exact_dot(direction, vector)
            {
                return Interval::exact(value);
            }
            return Interval::computed(direction.dot(vector), vector.y.abs());
        }
        self.linear(vector, vector_exact).interval(start, end)
    }
}

#[derive(Debug, Clone, Copy)]
struct IntervalFrame {
    right: DVec3,
    up: DVec3,
    forward: DVec3,
    exact_cartesian: bool,
}

/// Construct a frame without the production helper's parallel-axis fallback.
/// Non-finite, non-unit, parallel, or measurably non-orthogonal input is
/// rejected instead of being silently replaced by another mount frame.
fn interval_frame(mount: &HardpointDefinition) -> Option<IntervalFrame> {
    let raw_forward = DVec3::from_vec3(mount.local_direction);
    let raw_up = DVec3::from_vec3(mount.local_up);
    if !raw_forward.is_finite()
        || !raw_up.is_finite()
        || (raw_forward.length() - 1.0).abs() > INTERVAL_FRAME_TOLERANCE
        || (raw_up.length() - 1.0).abs() > INTERVAL_FRAME_TOLERANCE
    {
        return None;
    }
    let forward = raw_forward.normalized()?;
    let up_hint = raw_up.normalized()?;
    if forward.dot(up_hint).abs() > INTERVAL_FRAME_TOLERANCE {
        return None;
    }
    let right = forward.cross(up_hint).normalized()?;
    let up = right.cross(forward).normalized()?;
    // Require exact cardinal provenance at both input and output.  A computed
    // cancellation that merely looks cardinal does not qualify.
    let exact_cartesian = exact_cardinal(raw_forward)
        && exact_cardinal(raw_up)
        && exact_cardinal(forward)
        && exact_cardinal(right)
        && exact_cardinal(up);
    let frame = IntervalFrame {
        right,
        up,
        forward,
        exact_cartesian,
    };
    if forward.dot(right).abs() > INTERVAL_FRAME_TOLERANCE
        || forward.dot(up).abs() > INTERVAL_FRAME_TOLERANCE
        || right.dot(up).abs() > INTERVAL_FRAME_TOLERANCE
        || (right.length() - 1.0).abs() > INTERVAL_FRAME_TOLERANCE
        || (up.length() - 1.0).abs() > INTERVAL_FRAME_TOLERANCE
    {
        None
    } else {
        Some(frame)
    }
}

fn interval_occlusion_origin(mount: &HardpointDefinition) -> DVec3 {
    let position = DVec3::from_vec3(mount.local_position);
    let up = DVec3::from_vec3(mount.local_up);
    let barrel_height = SHIP_TURRET_BARREL_HEIGHT as f64;
    DVec3 {
        x: position.x + up.x * barrel_height,
        y: position.y + up.y * barrel_height,
        z: position.z + up.z * barrel_height,
    }
}

#[derive(Debug, Clone, Copy)]
struct EventAngle {
    angle: f64,
    geometric: bool,
}

#[derive(Debug)]
struct EventSet {
    angles: Vec<EventAngle>,
    valid: bool,
}

#[derive(Debug)]
struct EventBuilder {
    angles: Vec<EventAngle>,
    valid: bool,
}

impl EventBuilder {
    fn new() -> Self {
        Self {
            angles: Vec::new(),
            valid: true,
        }
    }

    fn push_roots(&mut self, equation: Sinusoid, target: f64) {
        let a = equation.sin_coefficient;
        let b = equation.cos_coefficient;
        let c = equation.constant - target;
        if !a.is_finite() || !b.is_finite() || !c.is_finite() {
            self.valid = false;
            return;
        }
        let radius = a.hypot(b);
        if radius == 0.0 {
            // A constant equation has no isolated root to add (and c != 0 has
            // no root).  This branch supplies no status evidence: every cell
            // still needs the separately padded certified_cell_status enclosure.
            return;
        }
        if radius < 1e-14 {
            self.valid = false;
            return;
        }
        let ratio = -c / radius;
        if !ratio.is_finite() {
            self.valid = false;
            return;
        }
        if !(-1.0 - 1e-12..=1.0 + 1e-12).contains(&ratio) {
            return;
        }
        let ratio = ratio.clamp(-1.0, 1.0);
        let phase = b.atan2(a);
        let base = ratio.asin();
        let first_raw = base - phase;
        let second_intermediate = INTERVAL_PI - base;
        let second_raw = second_intermediate - phase;
        let raw_roots = [
            (first_raw, exact_add(base, -phase) == Some(first_raw)),
            (
                second_raw,
                exact_add(INTERVAL_PI, -base) == Some(second_intermediate)
                    && exact_add(second_intermediate, -phase) == Some(second_raw),
            ),
        ];
        for (raw, arithmetic_exact) in raw_roots {
            let Some(angle) = normalize_interval_azimuth(raw) else {
                // Reject non-finite input and finite nonzero roots that
                // collapsed onto the seam during rounding; never turn the
                // latter into an exact zero event.
                self.valid = false;
                return;
            };
            let normalization_exact = interval_azimuth_normalization_is_exact(raw, angle);
            if !arithmetic_exact || !normalization_exact {
                // Either inexact raw root arithmetic or inexact final
                // normalization can place a root on a rounded angle.  Adjacent
                // cuts activate the existing root-cluster and event guards at
                // every angle, instead of manufacturing exact geometric events
                // and Covered/Clear evidence.  Exact local operations keep
                // their existing path; this is not a formal real-arithmetic or
                // platform-libm proof.
                let lower = if angle == 0.0 {
                    next_down(INTERVAL_TAU)
                } else {
                    next_down(angle)
                };
                let upper = if angle == 0.0 {
                    next_up(0.0)
                } else {
                    next_up(angle)
                };
                for adjacent in [lower, upper] {
                    let Some(adjacent) = normalize_interval_azimuth(adjacent) else {
                        self.valid = false;
                        return;
                    };
                    self.angles.push(EventAngle {
                        angle: adjacent,
                        geometric: true,
                    });
                }
            } else {
                self.angles.push(EventAngle {
                    angle,
                    geometric: true,
                });
            }
        }
    }

    fn finish(mut self) -> EventSet {
        self.angles.push(EventAngle {
            angle: 0.0,
            geometric: false,
        });
        if !self.valid {
            return EventSet {
                angles: Vec::new(),
                valid: false,
            };
        }
        self.angles
            .sort_by(|first, second| first.angle.total_cmp(&second.angle));
        let mut angles: Vec<EventAngle> = Vec::new();
        for event in self.angles {
            if !event.angle.is_finite() {
                return EventSet {
                    angles: Vec::new(),
                    valid: false,
                };
            }
            if let Some(last) = angles.last_mut()
                && last.angle == event.angle
            {
                last.geometric |= event.geometric;
            } else {
                angles.push(event);
            }
        }
        EventSet {
            angles,
            valid: true,
        }
    }
}

fn interval_mount_geometry_valid(mount: &HardpointDefinition) -> bool {
    if validate_hardpoint_rest(mount).is_err()
        || !mount.local_position.is_finite()
        || interval_frame(mount).is_none()
    {
        return false;
    }
    let arc = mount.firing_arc;
    let lower = arc.lower_pitch_bound();
    let upper = arc.upper_pitch_bound();
    arc.yaw_half_angle.is_finite()
        && arc.pitch_half_angle.is_finite()
        && arc.min_pitch.is_none_or(|pitch| pitch.is_finite())
        && lower.is_finite()
        && upper.is_finite()
        && lower <= upper
}

fn interval_box_valid(aabb: &LocalAabb) -> bool {
    aabb.min.is_finite()
        && aabb.max.is_finite()
        && aabb.min.x <= aabb.max.x
        && aabb.min.y <= aabb.max.y
        && aabb.min.z <= aabb.max.z
}

fn interval_boxes_valid_with_budget(
    boxes: &[LocalAabb],
    budget: &mut CertifiedEvaluationBudget<'_>,
) -> bool {
    for aabb in boxes {
        if !budget.visit_box() || !interval_box_valid(aabb) {
            return false;
        }
    }
    true
}

fn interval_boxes_valid(boxes: &[LocalAabb]) -> bool {
    let mut budget = CertifiedEvaluationBudget::legacy();
    interval_boxes_valid_with_budget(boxes, &mut budget)
}

fn add_arc_events(path: DirectionPath, mount: &HardpointDefinition, events: &mut EventBuilder) {
    let Some(frame) = interval_frame(mount) else {
        events.valid = false;
        return;
    };
    let right_path = path.linear(frame.right, frame.exact_cartesian);
    let up_path = path.linear(frame.up, frame.exact_cartesian);
    let forward_path = path.linear(frame.forward, frame.exact_cartesian);
    let arc = mount.firing_arc;
    let yaw_limit = arc.yaw_half_angle as f64;

    if (0.0..INTERVAL_PI).contains(&yaw_limit) {
        let (sin_yaw, cos_yaw) = yaw_limit.sin_cos();
        let yaw_factors_exact = yaw_limit == 0.0;
        let sin_forward = forward_path.scaled_with_exactness(sin_yaw, yaw_factors_exact);
        events.push_roots(
            sin_forward.sub(right_path.scaled_with_exactness(cos_yaw, yaw_factors_exact)),
            0.0,
        );
        events.push_roots(
            sin_forward.add(right_path.scaled_with_exactness(cos_yaw, yaw_factors_exact)),
            0.0,
        );
        if yaw_limit == 0.0 {
            events.push_roots(forward_path, 0.0);
        }
    }

    let lower = arc.lower_pitch_bound() as f64;
    let upper = arc.upper_pitch_bound() as f64;
    for bound in [lower, upper] {
        if bound > -INTERVAL_FRAC_PI_2 && bound < INTERVAL_FRAC_PI_2 {
            events.push_roots(up_path, bound.sin());
        }
    }
    events.push_roots(up_path, 1.0);
    events.push_roots(up_path, -1.0);
}

fn interval_inflated_bounds(aabb: &LocalAabb) -> (DVec3, DVec3) {
    let padding = INTERVAL_OCCLUSION_INFLATION_F32 as f64;
    let min = DVec3::from_vec3(aabb.min);
    let max = DVec3::from_vec3(aabb.max);
    (
        DVec3 {
            x: min.x - padding,
            y: min.y - padding,
            z: min.z - padding,
        },
        DVec3 {
            x: max.x + padding,
            y: max.y + padding,
            z: max.z + padding,
        },
    )
}

// Engineering-Startwerte, keine formale Laufzeit- oder Soundness-Freigabe.
// Die getrennten Gesamtdeckel gelten fuer 26 Klassen beziehungsweise 90
// Reports. Pro Aufruf wird konservativ floor(Gesamtdeckel / 26) reserviert;
// dadurch bleibt auch die Summe von 26 beliebigen Aufrufen unter dem Deckel.
const CERTIFIED_START_CELLS: usize = 72;
const CERTIFIED_MAX_DEPTH: usize = 12;
const CERTIFIED_POINT_EVALUATIONS_PER_REPORT: usize = 4_096;
const CERTIFIED_OPEN_EVALUATIONS_PER_REPORT: usize = 4_096;
const CERTIFIED_BOX_VISITS_PER_REPORT: usize = 131_072;
const CERTIFIED_CAMPAIGN_CLASSES: usize = 26;
/// 64 Mount-Reports plus 26 Union-Reports bilden die vermessene Architekturbasis.
const CERTIFIED_MAX_REPORTS_PER_CALL: usize = 90;
const CERTIFIED_TOTAL_POINT_EVALUATIONS: usize = 368_640;
const CERTIFIED_TOTAL_OPEN_EVALUATIONS: usize = 368_640;
const CERTIFIED_TOTAL_BOX_VISITS: usize = 12_779_520;

#[derive(Debug, Clone, Copy)]
struct CertifiedReportLimits {
    point_evaluations: usize,
    open_evaluations: usize,
    box_visits: usize,
}

impl CertifiedReportLimits {
    const UNLIMITED: Self = Self {
        point_evaluations: usize::MAX,
        open_evaluations: usize::MAX,
        box_visits: usize::MAX,
    };
}

#[derive(Debug)]
struct CertifiedGlobalBudget {
    point_evaluations: usize,
    open_evaluations: usize,
    box_visits: usize,
    point_evaluation_cap: usize,
    open_evaluation_cap: usize,
    box_visit_cap: usize,
    mount_limits: CertifiedReportLimits,
    union_limits: CertifiedReportLimits,
    /// Blockiert alle weiteren Reports erst beim echten Klassen-Gesamtdeckel.
    global_budget_exhausted: bool,
    /// Messmerkmal fuer ein lokales Limit; blockiert keine anderen Reports.
    report_budget_exhausted: bool,
    /// Vertragsverletzung: mehr als die architekturbasierten 90 Reports.
    report_count_exceeded: bool,
}

impl CertifiedGlobalBudget {
    #[cfg(test)]
    fn new() -> Self {
        Self::with_report_count(1)
    }

    fn with_report_count(report_count: usize) -> Self {
        let report_count = report_count.max(1);
        let mount_count = report_count - 1;
        let reserved_point_cap = CERTIFIED_TOTAL_POINT_EVALUATIONS / CERTIFIED_CAMPAIGN_CLASSES;
        let reserved_open_cap = CERTIFIED_TOTAL_OPEN_EVALUATIONS / CERTIFIED_CAMPAIGN_CLASSES;
        let reserved_box_cap = CERTIFIED_TOTAL_BOX_VISITS / CERTIFIED_CAMPAIGN_CLASSES;
        let point_evaluations =
            (reserved_point_cap / report_count).min(CERTIFIED_POINT_EVALUATIONS_PER_REPORT);
        let open_evaluations =
            (reserved_open_cap / report_count).min(CERTIFIED_OPEN_EVALUATIONS_PER_REPORT);
        let (mount_box_visits, union_box_visits) = if mount_count == 0 {
            (
                reserved_box_cap.min(CERTIFIED_BOX_VISITS_PER_REPORT),
                reserved_box_cap.min(CERTIFIED_BOX_VISITS_PER_REPORT),
            )
        } else {
            (
                (reserved_box_cap / mount_count.saturating_mul(2))
                    .min(CERTIFIED_BOX_VISITS_PER_REPORT),
                (reserved_box_cap / 2).min(CERTIFIED_BOX_VISITS_PER_REPORT),
            )
        };
        // Der wirksame globale Deckel ist die Summe der fair vergebenen
        // Reportlimits. Er ist dadurch erreichbar und ueberschreitet niemals
        // den reservierten Anteil am 26-Klassen-Gesamtdeckel.
        let point_evaluation_cap = point_evaluations.saturating_mul(report_count);
        let open_evaluation_cap = open_evaluations.saturating_mul(report_count);
        let box_visit_cap = mount_count
            .saturating_mul(mount_box_visits)
            .saturating_add(union_box_visits);
        let report_count_exceeded = report_count > CERTIFIED_MAX_REPORTS_PER_CALL;
        Self {
            point_evaluations: 0,
            open_evaluations: 0,
            box_visits: 0,
            point_evaluation_cap,
            open_evaluation_cap,
            box_visit_cap,
            mount_limits: CertifiedReportLimits {
                point_evaluations,
                open_evaluations,
                box_visits: mount_box_visits,
            },
            union_limits: CertifiedReportLimits {
                point_evaluations,
                open_evaluations,
                box_visits: union_box_visits,
            },
            global_budget_exhausted: report_count_exceeded,
            report_budget_exhausted: false,
            report_count_exceeded,
        }
    }

    fn measurement(&self) -> CertifiedMeasurement {
        CertifiedMeasurement {
            point_evaluations: self.point_evaluations,
            open_evaluations: self.open_evaluations,
            box_visits: self.box_visits,
            global_budget_exhausted: self.global_budget_exhausted,
            report_budget_exhausted: self.report_budget_exhausted,
            report_count_exceeded: self.report_count_exceeded,
        }
    }
}

#[derive(Debug)]
struct CertifiedEvaluationBudget<'a> {
    point_evaluations: usize,
    open_evaluations: usize,
    box_visits: usize,
    limits: CertifiedReportLimits,
    exhausted: bool,
    limited: bool,
    global: Option<&'a mut CertifiedGlobalBudget>,
}

impl<'a> CertifiedEvaluationBudget<'a> {
    fn with_limits(global: &'a mut CertifiedGlobalBudget, limits: CertifiedReportLimits) -> Self {
        Self {
            point_evaluations: 0,
            open_evaluations: 0,
            box_visits: 0,
            limits,
            exhausted: false,
            limited: true,
            global: Some(global),
        }
    }

    fn new(global: &'a mut CertifiedGlobalBudget) -> Self {
        let limits = global.mount_limits;
        Self::with_limits(global, limits)
    }

    fn new_union(global: &'a mut CertifiedGlobalBudget) -> Self {
        let limits = global.union_limits;
        Self::with_limits(global, limits)
    }

    fn legacy() -> Self {
        Self {
            point_evaluations: 0,
            open_evaluations: 0,
            box_visits: 0,
            limits: CertifiedReportLimits::UNLIMITED,
            exhausted: false,
            limited: false,
            global: None,
        }
    }

    fn is_exhausted(&self) -> bool {
        self.exhausted
            || self
                .global
                .as_deref()
                .is_some_and(|global| global.global_budget_exhausted)
    }

    fn fail_report(&mut self) {
        self.exhausted = true;
        if let Some(global) = self.global.as_deref_mut() {
            global.report_budget_exhausted = true;
        }
    }

    fn fail_global(&mut self) {
        self.exhausted = true;
        if let Some(global) = self.global.as_deref_mut() {
            global.global_budget_exhausted = true;
        }
    }

    fn can_evaluate_mount(&self) -> bool {
        !self.limited || !self.is_exhausted()
    }

    fn begin_cell(&mut self, open: bool) -> bool {
        if !self.limited {
            return true;
        }
        if self.is_exhausted() {
            return false;
        }
        let (report_allowed, global_allowed) = {
            let global = self.global.as_deref();
            if open {
                (
                    self.open_evaluations < self.limits.open_evaluations,
                    global
                        .is_some_and(|global| global.open_evaluations < global.open_evaluation_cap),
                )
            } else {
                (
                    self.point_evaluations < self.limits.point_evaluations,
                    global.is_some_and(|global| {
                        global.point_evaluations < global.point_evaluation_cap
                    }),
                )
            }
        };
        if !global_allowed {
            self.fail_global();
            return false;
        }
        if !report_allowed {
            self.fail_report();
            return false;
        }
        if open {
            self.open_evaluations += 1;
            if let Some(global) = self.global.as_deref_mut() {
                global.open_evaluations += 1;
            }
        } else {
            self.point_evaluations += 1;
            if let Some(global) = self.global.as_deref_mut() {
                global.point_evaluations += 1;
            }
        }
        true
    }

    fn visit_box(&mut self) -> bool {
        if !self.limited {
            return true;
        }
        if self.is_exhausted() {
            return false;
        }
        let report_allowed = self.box_visits < self.limits.box_visits;
        let global_allowed = self
            .global
            .as_deref()
            .is_some_and(|global| global.box_visits < global.box_visit_cap);
        if !global_allowed {
            self.fail_global();
            return false;
        }
        if !report_allowed {
            self.fail_report();
            return false;
        }
        self.box_visits += 1;
        if let Some(global) = self.global.as_deref_mut() {
            global.box_visits += 1;
        }
        true
    }
}

/// Integration point: this far-bound calculation mirrors the current private
/// weapon_geometry helper in the explicit f64 model.  It must move to a shared
/// helper with the runtime implementation before runtime parity is claimed.
fn interval_far_bound(mount: &HardpointDefinition, boxes: &[LocalAabb]) -> Option<f64> {
    let mut budget = CertifiedEvaluationBudget::legacy();
    interval_far_bound_with_budget(mount, boxes, &mut budget)
}

fn interval_far_bound_with_budget(
    mount: &HardpointDefinition,
    boxes: &[LocalAabb],
    budget: &mut CertifiedEvaluationBudget<'_>,
) -> Option<f64> {
    let origin = interval_occlusion_origin(mount);
    let near = INTERVAL_OCCLUSION_MIN_T_F32 as f64;
    let mut max_distance = near;
    for aabb in boxes {
        if !budget.visit_box() {
            return None;
        }
        let (min, max) = interval_inflated_bounds(aabb);
        for x in [min.x, max.x] {
            for y in [min.y, max.y] {
                for z in [min.z, max.z] {
                    let corner = DVec3 { x, y, z };
                    let dx = corner.x - origin.x;
                    let dy = corner.y - origin.y;
                    let dz = corner.z - origin.z;
                    max_distance = max_distance.max((dx * dx + dy * dy + dz * dz).sqrt());
                }
            }
        }
    }
    let far = max_distance + near;
    (far.is_finite() && far > 0.0).then_some(far)
}

fn add_occlusion_events(
    path: DirectionPath,
    mount: &HardpointDefinition,
    boxes: &[LocalAabb],
    events: &mut EventBuilder,
) {
    let origin = interval_occlusion_origin(mount);
    let clearance = INTERVAL_OCCLUSION_MIN_T_F32 as f64;
    let parallel_epsilon = INTERVAL_PARALLEL_EPSILON_F32 as f64;
    let Some(far) = interval_far_bound(mount, boxes) else {
        events.valid = false;
        return;
    };
    for aabb in boxes {
        let (min, max) = interval_inflated_bounds(aabb);
        let components = [path.component(0), path.component(1), path.component(2)];
        for component in components {
            events.push_roots(component, 0.0);
            events.push_roots(component, parallel_epsilon);
            events.push_roots(component, -parallel_epsilon);
        }
        for (axis, component) in components.iter().enumerate() {
            for bound in [min.component(axis), max.component(axis)] {
                let offset = bound - origin.component(axis);
                events.push_roots(*component, offset / clearance);
                events.push_roots(*component, offset / far);
            }
        }
        for first_axis in 0..3 {
            for second_axis in first_axis + 1..3 {
                for first_bound in [min.component(first_axis), max.component(first_axis)] {
                    for second_bound in [min.component(second_axis), max.component(second_axis)] {
                        let equation = components[second_axis]
                            .scaled(first_bound - origin.component(first_axis))
                            .sub(
                                components[first_axis]
                                    .scaled(second_bound - origin.component(second_axis)),
                            );
                        events.push_roots(equation, 0.0);
                    }
                }
            }
        }
    }
}

fn build_interval_events(
    path: DirectionPath,
    mounts: &[HardpointDefinition],
    boxes: &[LocalAabb],
    selected_mount: Option<usize>,
) -> EventSet {
    let mut events = EventBuilder::new();
    if !path.valid || path.near_pole {
        events.valid = false;
        return events.finish();
    }
    let mut has_selected_rotating_mount = false;
    for (index, mount) in mounts.iter().enumerate() {
        if !mount.is_rotating() || selected_mount.is_some_and(|selected| selected != index) {
            continue;
        }
        has_selected_rotating_mount = true;
        if !interval_mount_geometry_valid(mount) {
            events.valid = false;
            continue;
        }
        if !path.is_pole {
            add_arc_events(path, mount, &mut events);
            add_occlusion_events(path, mount, boxes, &mut events);
        }
    }
    if has_selected_rotating_mount && !interval_boxes_valid(boxes) {
        events.valid = false;
    }
    events.finish()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Truth {
    True,
    False,
    Unknown,
}

fn truth_and(first: Truth, second: Truth) -> Truth {
    match (first, second) {
        (Truth::False, _) | (_, Truth::False) => Truth::False,
        (Truth::True, Truth::True) => Truth::True,
        _ => Truth::Unknown,
    }
}

fn truth_or(first: Truth, second: Truth) -> Truth {
    match (first, second) {
        (Truth::True, _) | (_, Truth::True) => Truth::True,
        (Truth::False, Truth::False) => Truth::False,
        _ => Truth::Unknown,
    }
}

fn nonnegative_condition(value: Interval) -> Truth {
    if value.definitely_nonnegative() {
        Truth::True
    } else if value.definitely_negative() {
        Truth::False
    } else {
        Truth::Unknown
    }
}

fn pitch_lower_condition(lower: f64, up: Interval) -> Truth {
    if lower <= -INTERVAL_FRAC_PI_2 {
        Truth::True
    } else if lower > INTERVAL_FRAC_PI_2 {
        Truth::False
    } else {
        nonnegative_condition(up.sub(scalar_sin_interval(lower)))
    }
}

fn pitch_upper_condition(upper: f64, up: Interval) -> Truth {
    if upper >= INTERVAL_FRAC_PI_2 {
        Truth::True
    } else if upper < -INTERVAL_FRAC_PI_2 {
        Truth::False
    } else {
        nonnegative_condition(scalar_sin_interval(upper).sub(up))
    }
}

/// Uniform arc membership over the complete closed azimuth enclosure.
fn certified_arc_state(
    path: DirectionPath,
    frame: IntervalFrame,
    arc: crate::definitions::FiringArc,
    start: f64,
    end: f64,
) -> Truth {
    let up = path.linear_interval(frame.up, frame.exact_cartesian, start, end);
    let lower = pitch_lower_condition(arc.lower_pitch_bound() as f64, up);
    let upper = pitch_upper_condition(arc.upper_pitch_bound() as f64, up);
    let pitch = truth_and(lower, upper);
    if pitch == Truth::False {
        return Truth::False;
    }

    let yaw_limit = arc.yaw_half_angle as f64;
    if !yaw_limit.is_finite() {
        return Truth::Unknown;
    }
    if yaw_limit < 0.0 {
        return Truth::False;
    }
    if yaw_limit >= INTERVAL_PI {
        return pitch;
    }

    let forward = path.linear_interval(frame.forward, frame.exact_cartesian, start, end);
    let (sin_yaw, cos_yaw) = yaw_limit.sin_cos();
    let (first, second) = if path.is_pole {
        let right = path.linear_interval(frame.right, frame.exact_cartesian, start, end);
        if yaw_limit == 0.0 && forward.lo == forward.hi && right.lo == right.hi {
            // linear_interval returned a point interval only after the local
            // exact_dot checks passed in the explicit cardinal f64 model.
            // sin(0)=0/cos(0)=1 are exact constants in that model; this is no
            // libm or f32-runtime certificate.
            (Interval::exact(-right.lo), Interval::exact(right.lo))
        } else {
            // Without exact provenance, enclose the computed dot products and
            // yaw factors instead of certifying a cancelled exact zero.
            let forward_yaw = scalar_sin_interval(yaw_limit).mul(forward);
            let right_yaw = scalar_cos_interval(yaw_limit).mul(right);
            (forward_yaw.sub(right_yaw), forward_yaw.add(right_yaw))
        }
    } else {
        let forward_sinusoid = path.linear(frame.forward, frame.exact_cartesian);
        let right_sinusoid = path.linear(frame.right, frame.exact_cartesian);
        let right = right_sinusoid.interval(start, end);
        let yaw_factors_exact = yaw_limit == 0.0;
        let first_sinusoid = forward_sinusoid
            .scaled_with_exactness(sin_yaw, yaw_factors_exact)
            .sub(right_sinusoid.scaled_with_exactness(cos_yaw, yaw_factors_exact));
        let second_sinusoid = forward_sinusoid
            .scaled_with_exactness(sin_yaw, yaw_factors_exact)
            .add(right_sinusoid.scaled_with_exactness(cos_yaw, yaw_factors_exact));
        let coefficient_padding = if yaw_limit == 0.0 {
            // Exact factors preserve proven cardinal zeros; all other
            // sinusoids still receive their own outward nullradius pad.
            0.0
        } else {
            (INTERVAL_TRIG_ABS_ERROR + INTERVAL_PARAM_REL_ERROR)
                * (1.0
                    + forward.lo.abs().max(forward.hi.abs())
                    + right.lo.abs().max(right.hi.abs()))
        };
        (
            first_sinusoid.interval_with_extra_padding(start, end, coefficient_padding),
            second_sinusoid.interval_with_extra_padding(start, end, coefficient_padding),
        )
    };
    let yaw = if yaw_limit <= INTERVAL_FRAC_PI_2 {
        let mut result = truth_and(nonnegative_condition(first), nonnegative_condition(second));
        if yaw_limit == 0.0 {
            result = truth_and(result, nonnegative_condition(forward));
        }
        result
    } else {
        truth_or(nonnegative_condition(first), nonnegative_condition(second))
    };
    truth_and(pitch, yaw)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OcclusionState {
    Clear,
    Occluded,
    Unknown,
}

/// Conservative ray/AABB enclosure.  Clear and Occluded are returned only
/// when the corresponding statement holds for every direction and every
/// parameter in the outward intervals; mixed cases remain Unknown.
fn certified_box_occlusion(
    path: DirectionPath,
    origin: DVec3,
    aabb: &LocalAabb,
    far: f64,
    start: f64,
    end: f64,
) -> OcclusionState {
    let near = Interval::parameter(INTERVAL_OCCLUSION_MIN_T_F32 as f64);
    let far = Interval::parameter(far);
    let epsilon = Interval::parameter(INTERVAL_PARALLEL_EPSILON_F32 as f64);
    let (min, max) = interval_inflated_bounds(aabb);
    // Exact placeholders are read only for restricted axes, after the outward
    // rounded division below has replaced them.
    let mut entries = [Interval::exact(0.0); 3];
    let mut exits = [Interval::exact(0.0); 3];
    let mut restricted = [false; 3];

    for axis in 0..3 {
        let direction = path.component_interval(axis, start, end);
        let origin_axis = Interval::parameter(origin.component(axis));
        let min_axis = Interval::parameter(min.component(axis));
        let max_axis = Interval::parameter(max.component(axis));
        if !direction.is_valid()
            || !origin_axis.is_valid()
            || !min_axis.is_valid()
            || !max_axis.is_valid()
            || !near.is_valid()
            || !far.is_valid()
            || !epsilon.is_valid()
        {
            return OcclusionState::Unknown;
        }
        let min_offset = min_axis.sub(origin_axis);
        let max_offset = max_axis.sub(origin_axis);
        let positive = direction.lo >= epsilon.hi;
        let negative = direction.hi <= -epsilon.hi;
        let all_parallel = direction.hi < epsilon.lo && direction.lo > -epsilon.lo;

        if all_parallel {
            if origin_axis.hi < min_axis.lo || origin_axis.lo > max_axis.hi {
                return OcclusionState::Clear;
            }
            if origin_axis.lo < min_axis.hi || origin_axis.hi > max_axis.lo {
                return OcclusionState::Unknown;
            }
            // A parallel ray inside this slab imposes no entry/exit limit.
            continue;
        }
        if !positive && !negative {
            // The enclosure crosses the solver's parallel branch threshold.
            return OcclusionState::Unknown;
        }
        let (entry, exit) = if positive {
            (min_offset.div(direction), max_offset.div(direction))
        } else {
            (max_offset.div(direction), min_offset.div(direction))
        };
        if !entry.is_valid() || !exit.is_valid() {
            return OcclusionState::Unknown;
        }
        entries[axis] = entry;
        exits[axis] = exit;
        restricted[axis] = true;
    }

    // For Clear, use the largest possible segment and the most pessimistic
    // entry/exit bounds.  For Occluded, use the smallest possible segment.
    let mut clear_entry = near.lo;
    let mut clear_exit = far.hi;
    let mut occluded_entry = near.hi;
    let mut occluded_exit = far.lo;
    for axis in 0..3 {
        if restricted[axis] {
            clear_entry = clear_entry.max(entries[axis].lo);
            clear_exit = clear_exit.min(exits[axis].hi);
            occluded_entry = occluded_entry.max(entries[axis].hi);
            occluded_exit = occluded_exit.min(exits[axis].lo);
        }
    }
    let clear = clear_entry.is_finite()
        && clear_exit.is_finite()
        && (clear_entry > clear_exit || clear_exit <= near.lo);
    let occluded = occluded_entry.is_finite()
        && occluded_exit.is_finite()
        && occluded_entry <= occluded_exit
        && occluded_exit > near.hi;
    match (clear, occluded) {
        (true, false) => OcclusionState::Clear,
        (false, true) => OcclusionState::Occluded,
        _ => OcclusionState::Unknown,
    }
}

fn certified_mount_occlusion(
    path: DirectionPath,
    mount: &HardpointDefinition,
    boxes: &[LocalAabb],
    far: f64,
    start: f64,
    end: f64,
    budget: &mut CertifiedEvaluationBudget<'_>,
) -> OcclusionState {
    if boxes.is_empty() {
        return OcclusionState::Clear;
    }
    let origin = interval_occlusion_origin(mount);
    let mut all_clear = true;
    for aabb in boxes {
        if !budget.visit_box() {
            return OcclusionState::Unknown;
        }
        match certified_box_occlusion(path, origin, aabb, far, start, end) {
            OcclusionState::Occluded => return OcclusionState::Occluded,
            OcclusionState::Clear => {}
            OcclusionState::Unknown => all_clear = false,
        }
    }
    if all_clear {
        OcclusionState::Clear
    } else {
        OcclusionState::Unknown
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MountState {
    Outside,
    Covered,
    Occluded,
    Unknown,
}

fn certified_mount_state(
    path: DirectionPath,
    mount: &HardpointDefinition,
    boxes: &[LocalAabb],
    start: f64,
    end: f64,
    budget: &mut CertifiedEvaluationBudget<'_>,
) -> MountState {
    if !budget.can_evaluate_mount() {
        return MountState::Unknown;
    }
    if !interval_mount_geometry_valid(mount) || !interval_boxes_valid_with_budget(boxes, budget) {
        return MountState::Unknown;
    }
    let Some(frame) = interval_frame(mount) else {
        return MountState::Unknown;
    };
    match certified_arc_state(path, frame, mount.firing_arc, start, end) {
        Truth::False => MountState::Outside,
        Truth::Unknown => MountState::Unknown,
        Truth::True => {
            let Some(far) = interval_far_bound_with_budget(mount, boxes, budget) else {
                return MountState::Unknown;
            };
            match certified_mount_occlusion(path, mount, boxes, far, start, end, budget) {
                OcclusionState::Clear => MountState::Covered,
                OcclusionState::Occluded => MountState::Occluded,
                OcclusionState::Unknown => MountState::Unknown,
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum IntervalSubject<'a> {
    Mount(&'a HardpointDefinition),
    Union(&'a [HardpointDefinition]),
}

fn certified_subject_status(
    subject: IntervalSubject<'_>,
    path: DirectionPath,
    boxes: &[LocalAabb],
    start: f64,
    end: f64,
    budget: &mut CertifiedEvaluationBudget<'_>,
) -> TurretIntervalStatus {
    if !budget.can_evaluate_mount() {
        return TurretIntervalStatus::Unresolved;
    }
    match subject {
        IntervalSubject::Mount(mount) => {
            match certified_mount_state(path, mount, boxes, start, end, budget) {
                MountState::Outside => TurretIntervalStatus::OutsideAllArcs,
                MountState::Covered => TurretIntervalStatus::Covered,
                MountState::Occluded => TurretIntervalStatus::SelfOccluded,
                MountState::Unknown => TurretIntervalStatus::Unresolved,
            }
        }
        IntervalSubject::Union(mounts) => {
            let rotating: Vec<&HardpointDefinition> =
                mounts.iter().filter(|mount| mount.is_rotating()).collect();
            let mut geometry_valid = true;
            for mount in &rotating {
                if !budget.can_evaluate_mount() {
                    return TurretIntervalStatus::Unresolved;
                }
                if !interval_mount_geometry_valid(mount) {
                    geometry_valid = false;
                }
            }
            if !geometry_valid
                || (!rotating.is_empty() && !interval_boxes_valid_with_budget(boxes, budget))
            {
                return TurretIntervalStatus::Unresolved;
            }
            if rotating.is_empty() {
                return TurretIntervalStatus::OutsideAllArcs;
            }
            let mut any_covered = false;
            let mut any_occluded = false;
            let mut any_unknown = false;
            for mount in rotating {
                match certified_mount_state(path, mount, boxes, start, end, budget) {
                    MountState::Covered => any_covered = true,
                    MountState::Occluded => any_occluded = true,
                    MountState::Unknown => any_unknown = true,
                    MountState::Outside => {}
                }
            }
            if any_covered {
                TurretIntervalStatus::Covered
            } else if any_unknown {
                TurretIntervalStatus::Unresolved
            } else if any_occluded {
                TurretIntervalStatus::SelfOccluded
            } else {
                TurretIntervalStatus::OutsideAllArcs
            }
        }
    }
}

fn certified_cell_status(
    events: &EventSet,
    subject: IntervalSubject<'_>,
    path: DirectionPath,
    boxes: &[LocalAabb],
    start: f64,
    end: f64,
) -> TurretIntervalStatus {
    if !events.valid
        || !path.valid
        || path.near_pole
        || !start.is_finite()
        || !end.is_finite()
        || start < 0.0
        || end > INTERVAL_TAU
        || start > end
    {
        return TurretIntervalStatus::Unresolved;
    }
    let mut budget = CertifiedEvaluationBudget::legacy();
    certified_subject_status(subject, path, boxes, start, end, &mut budget)
}

/// Direkter root-freier Zellpfad.  Alle Guards stehen vor der ersten
/// Mount-/Union-Auswertung; offene Zellen verwenden ihre geschlossene Hülle.
fn certified_cell_status_without_events(
    subject: IntervalSubject<'_>,
    path: DirectionPath,
    boxes: &[LocalAabb],
    start: f64,
    end: f64,
    budget: &mut CertifiedEvaluationBudget<'_>,
) -> TurretIntervalStatus {
    if !path.valid
        || path.near_pole
        || !start.is_finite()
        || !end.is_finite()
        || start < 0.0
        || end > INTERVAL_TAU
        || start > end
        || !budget.begin_cell(start != end)
    {
        return TurretIntervalStatus::Unresolved;
    }
    certified_subject_status(subject, path, boxes, start, end, budget)
}

fn point_interval(azimuth: f64, status: TurretIntervalStatus) -> TurretInterval {
    TurretInterval {
        start_radians: azimuth,
        end_radians: azimuth,
        kind: TurretIntervalKind::Point,
        status,
    }
}

fn open_interval(start: f64, end: f64, status: TurretIntervalStatus) -> TurretInterval {
    TurretInterval {
        start_radians: start,
        end_radians: end,
        kind: TurretIntervalKind::Open,
        status,
    }
}

fn unresolved_interval_partition() -> Vec<TurretInterval> {
    vec![
        point_interval(0.0, TurretIntervalStatus::Unresolved),
        open_interval(0.0, INTERVAL_TAU, TurretIntervalStatus::Unresolved),
    ]
}

fn normalized_cut(angle: f64) -> Option<f64> {
    let normalized = normalize_interval_azimuth(angle)?;
    Some(if normalized == 0.0 { 0.0 } else { normalized })
}

fn geometric_events(events: &EventSet) -> Vec<f64> {
    events
        .angles
        .iter()
        .filter(|event| event.geometric)
        .map(|event| event.angle)
        .collect()
}

fn uncertain_event_point(events: &[f64], angle: f64) -> bool {
    events.iter().any(|event| {
        let distance = circular_angle_distance(angle, *event);
        distance > 0.0 && distance <= INTERVAL_ROOT_CLUSTER_EPSILON
    })
}

fn partition_point_status(
    events: &EventSet,
    geometric: &[f64],
    subject: IntervalSubject<'_>,
    path: DirectionPath,
    boxes: &[LocalAabb],
    angle: f64,
) -> TurretIntervalStatus {
    if uncertain_event_point(geometric, angle) {
        return TurretIntervalStatus::Unresolved;
    }
    let exact_event = geometric
        .iter()
        .any(|event| circular_angle_distance(angle, *event) == 0.0);
    if !exact_event
        && geometric
            .iter()
            .any(|event| circular_angle_distance(angle, *event) <= INTERVAL_EVENT_GUARD)
    {
        return TurretIntervalStatus::Unresolved;
    }
    certified_cell_status(events, subject, path, boxes, angle, angle)
}

fn partition_open_status(
    events: &EventSet,
    geometric: &[f64],
    subject: IntervalSubject<'_>,
    path: DirectionPath,
    boxes: &[LocalAabb],
    start: f64,
    end: f64,
) -> TurretIntervalStatus {
    let width = end - start;
    if !width.is_finite() || width <= INTERVAL_MIN_OPEN_CELL_WIDTH {
        return TurretIntervalStatus::Unresolved;
    }
    let midpoint = start + width * 0.5;
    // Cuts include both sides of every guard, including wrapped guards at
    // the seam.  Thus this circular test covers the complete guard region,
    // not just its linear [0,2π) representation.
    if geometric
        .iter()
        .any(|event| circular_angle_distance(midpoint, *event) <= INTERVAL_EVENT_GUARD)
    {
        return TurretIntervalStatus::Unresolved;
    }
    certified_cell_status(events, subject, path, boxes, start, end)
}

fn partition_intervals(
    events: &EventSet,
    subject: IntervalSubject<'_>,
    path: DirectionPath,
    boxes: &[LocalAabb],
) -> Vec<TurretInterval> {
    if !events.valid || !path.valid || path.near_pole {
        return unresolved_interval_partition();
    }
    let geometric = geometric_events(events);
    let mut cuts = vec![0.0, INTERVAL_TAU];
    for event in &geometric {
        for angle in [
            *event,
            *event - INTERVAL_EVENT_GUARD,
            *event + INTERVAL_EVENT_GUARD,
        ] {
            let Some(cut) = normalized_cut(angle) else {
                return unresolved_interval_partition();
            };
            cuts.push(cut);
        }
    }
    cuts.sort_by(|first, second| first.total_cmp(second));
    cuts.dedup_by(|first, second| *first == *second);
    if cuts.len() < 2 || cuts[0] != 0.0 || cuts[cuts.len() - 1] != INTERVAL_TAU {
        return unresolved_interval_partition();
    }

    let mut intervals = Vec::new();
    for index in 0..cuts.len() - 1 {
        let start = cuts[index];
        let end = cuts[index + 1];
        intervals.push(point_interval(
            start,
            partition_point_status(events, &geometric, subject, path, boxes, start),
        ));
        if end > start {
            intervals.push(open_interval(
                start,
                end,
                partition_open_status(events, &geometric, subject, path, boxes, start, end),
            ));
        }
    }
    if turret_interval_partition_is_valid(&intervals, path.is_pole) {
        intervals
    } else {
        unresolved_interval_partition()
    }
}

#[derive(Debug, Clone, Copy)]
struct CertifiedPointCell {
    azimuth: f64,
    status: Option<TurretIntervalStatus>,
}

#[derive(Debug, Clone, Copy)]
struct CertifiedOpenCell {
    start: f64,
    end: f64,
    depth: usize,
    status: Option<TurretIntervalStatus>,
}

fn certified_start_cuts() -> Vec<f64> {
    (0..=CERTIFIED_START_CELLS)
        .map(|index| {
            if index == CERTIFIED_START_CELLS {
                INTERVAL_TAU
            } else {
                (index as f64 * 5.0).to_radians()
            }
        })
        .collect()
}

fn certified_evaluate_point(
    subject: IntervalSubject<'_>,
    path: DirectionPath,
    boxes: &[LocalAabb],
    point: &mut CertifiedPointCell,
    budget: &mut CertifiedEvaluationBudget<'_>,
) {
    let before = budget.point_evaluations;
    let status = certified_cell_status_without_events(
        subject,
        path,
        boxes,
        point.azimuth,
        point.azimuth,
        budget,
    );
    if budget.point_evaluations != before {
        point.status = Some(status);
    }
}

fn certified_evaluate_open(
    subject: IntervalSubject<'_>,
    path: DirectionPath,
    boxes: &[LocalAabb],
    cell: &mut CertifiedOpenCell,
    budget: &mut CertifiedEvaluationBudget<'_>,
) {
    let before = budget.open_evaluations;
    let status =
        certified_cell_status_without_events(subject, path, boxes, cell.start, cell.end, budget);
    if budget.open_evaluations != before {
        cell.status = Some(if cell.end - cell.start <= INTERVAL_MIN_OPEN_CELL_WIDTH {
            TurretIntervalStatus::Unresolved
        } else {
            status
        });
    }
}

/// Markieren widersprüchlicher Point-/Open-Paare.  Wegen der geschlossenen
/// Open-Hülle ist auch Unknown Point plus resolved Open ein Konflikt; die
/// Umkehrung widerlegt den direkten Point-Beweis nicht.  Beide circular an den
/// Point angrenzenden Open-Zellen werden ebenfalls invalidiert.
fn certified_mark_point_open_conflicts(intervals: &mut [TurretInterval]) {
    let open_count = intervals.len() / 2;
    if open_count == 0 {
        return;
    }
    let mut conflicts = Vec::new();
    for open in 0..open_count {
        let open_index = 2 * open + 1;
        let open_status = intervals[open_index].status;
        if open_status == TurretIntervalStatus::Unresolved {
            continue;
        }
        let end_point = if open + 1 == open_count {
            0
        } else {
            2 * (open + 1)
        };
        for point_index in [2 * open, end_point] {
            let point_status = intervals[point_index].status;
            if point_status == TurretIntervalStatus::Unresolved || point_status != open_status {
                conflicts.push((open, point_index));
            }
        }
    }
    for (open, point_index) in conflicts {
        intervals[point_index].status = TurretIntervalStatus::Unresolved;
        intervals[2 * open + 1].status = TurretIntervalStatus::Unresolved;
        let other_open = if point_index == 2 * open {
            if open == 0 { open_count - 1 } else { open - 1 }
        } else {
            (open + 1) % open_count
        };
        intervals[2 * other_open + 1].status = TurretIntervalStatus::Unresolved;
    }
}

/// Root-freie, deterministische Breitensuche über geschlossenen Zellhüllen.
/// None bedeutet «nicht ausgewertet» und wird ausschließlich zu Unresolved.
fn certified_partition_intervals_without_events(
    subject: IntervalSubject<'_>,
    path: DirectionPath,
    boxes: &[LocalAabb],
    budget: &mut CertifiedEvaluationBudget<'_>,
) -> Vec<TurretInterval> {
    let cuts = certified_start_cuts();
    let point_count = cuts.len() - 1;
    let mut points: Vec<CertifiedPointCell> = cuts[..point_count]
        .iter()
        .map(|&azimuth| CertifiedPointCell {
            azimuth,
            status: None,
        })
        .collect();
    let mut opens: Vec<CertifiedOpenCell> = cuts
        .windows(2)
        .map(|window| CertifiedOpenCell {
            start: window[0],
            end: window[1],
            depth: 0,
            status: None,
        })
        .collect();

    for point in &mut points {
        certified_evaluate_point(subject, path, boxes, point, budget);
    }
    for cell in &mut opens {
        certified_evaluate_open(subject, path, boxes, cell, budget);
    }

    // Exact poles are direction-independent and are never adaptively refined.
    // Invalid/near-pole paths likewise retain their complete start partition.
    if path.valid && !path.near_pole && !path.is_pole {
        for depth in 0..CERTIFIED_MAX_DEPTH {
            let current = core::mem::take(&mut opens);
            let mut next = Vec::with_capacity(current.len());
            for mut cell in current {
                let width = cell.end - cell.start;
                let should_split = cell.depth == depth
                    && cell.status == Some(TurretIntervalStatus::Unresolved)
                    && width > INTERVAL_MIN_OPEN_CELL_WIDTH
                    && !budget.is_exhausted();
                if !should_split {
                    next.push(cell);
                    continue;
                }
                let mid = cell.start + (cell.end - cell.start) * 0.5;
                if !mid.is_finite() || mid <= cell.start || mid >= cell.end {
                    cell.status = Some(TurretIntervalStatus::Unresolved);
                    next.push(cell);
                    continue;
                }

                let mut point = CertifiedPointCell {
                    azimuth: mid,
                    status: None,
                };
                certified_evaluate_point(subject, path, boxes, &mut point, budget);
                if point.status.is_none() {
                    // Kein Parent-Status wird auf nicht ausgewertete Kinder
                    // übertragen; der direkt unbekannte Parent bleibt erhalten.
                    cell.status = Some(TurretIntervalStatus::Unresolved);
                    next.push(cell);
                    continue;
                }
                points.push(point);
                let mut left = CertifiedOpenCell {
                    start: cell.start,
                    end: mid,
                    depth: depth + 1,
                    status: None,
                };
                let mut right = CertifiedOpenCell {
                    start: mid,
                    end: cell.end,
                    depth: depth + 1,
                    status: None,
                };
                certified_evaluate_open(subject, path, boxes, &mut left, budget);
                certified_evaluate_open(subject, path, boxes, &mut right, budget);
                next.push(left);
                next.push(right);
            }
            opens = next;
            if budget.is_exhausted() {
                break;
            }
        }
    }

    let all_evaluated = points.iter().all(|point| point.status.is_some())
        && opens.iter().all(|cell| cell.status.is_some());
    let budget_exhausted = budget.is_exhausted();
    points.sort_by(|first, second| first.azimuth.total_cmp(&second.azimuth));
    opens.sort_by(|first, second| {
        first
            .start
            .total_cmp(&second.start)
            .then_with(|| first.end.total_cmp(&second.end))
    });

    let mut intervals = Vec::with_capacity(points.len() + opens.len());
    let mut point_index = 0usize;
    let mut structure_valid = points.len() == opens.len();
    for cell in &opens {
        if point_index >= points.len() || points[point_index].azimuth != cell.start {
            structure_valid = false;
            break;
        }
        let point = points[point_index];
        intervals.push(point_interval(
            point.azimuth,
            point.status.unwrap_or(TurretIntervalStatus::Unresolved),
        ));
        intervals.push(open_interval(
            cell.start,
            cell.end,
            cell.status.unwrap_or(TurretIntervalStatus::Unresolved),
        ));
        point_index += 1;
    }
    structure_valid &=
        point_index == points.len() && opens.last().is_some_and(|cell| cell.end == INTERVAL_TAU);
    if !structure_valid {
        // Dies ist ein interner Strukturfehler, keine geometrische Evidenz.
        // Der Default-deny-Fallback enthält niemals einen resolved Status.
        return unresolved_interval_partition();
    }

    certified_mark_point_open_conflicts(&mut intervals);
    if path.is_pole {
        let uniform_resolved = all_evaluated
            && !budget_exhausted
            && intervals.first().is_some_and(|first| {
                first.status != TurretIntervalStatus::Unresolved
                    && intervals
                        .iter()
                        .all(|interval| interval.status == first.status)
            });
        if !uniform_resolved {
            for interval in &mut intervals {
                interval.status = TurretIntervalStatus::Unresolved;
            }
        }
    }

    if turret_interval_partition_is_valid(&intervals, path.is_pole) {
        intervals
    } else {
        // Ein Pol-Mismatch oder eine andere Inkonsistenz darf niemals durch
        // einen resolved Fallback verdeckt werden; die Zellen bleiben erhalten.
        for interval in &mut intervals {
            interval.status = TurretIntervalStatus::Unresolved;
        }
        if turret_interval_partition_is_valid(&intervals, path.is_pole) {
            intervals
        } else {
            unresolved_interval_partition()
        }
    }
}

fn certified_hardpoint_type_order(mount: &HardpointDefinition) -> u8 {
    match mount.hardpoint_type {
        crate::definitions::HardpointType::External => 0,
        crate::definitions::HardpointType::FixedForward => 1,
        crate::definitions::HardpointType::RotatingTurret => 2,
        crate::definitions::HardpointType::Utility => 3,
    }
}

/// Kanonische, von der Eingabereihenfolge unabhängige Union-Auswertung.
fn certified_mount_order(
    first: &HardpointDefinition,
    second: &HardpointDefinition,
) -> core::cmp::Ordering {
    let ordering = first.id.cmp(second.id).then_with(|| {
        certified_hardpoint_type_order(first).cmp(&certified_hardpoint_type_order(second))
    });
    if ordering != core::cmp::Ordering::Equal {
        return ordering;
    }
    let first_values = [
        first.local_position.x,
        first.local_position.y,
        first.local_position.z,
        first.local_direction.x,
        first.local_direction.y,
        first.local_direction.z,
        first.local_up.x,
        first.local_up.y,
        first.local_up.z,
        first.firing_arc.min_range,
        first.firing_arc.max_range,
        first.firing_arc.yaw_half_angle,
        first.firing_arc.lower_pitch_bound(),
        first.firing_arc.upper_pitch_bound(),
        first.rotation_speed,
    ];
    let second_values = [
        second.local_position.x,
        second.local_position.y,
        second.local_position.z,
        second.local_direction.x,
        second.local_direction.y,
        second.local_direction.z,
        second.local_up.x,
        second.local_up.y,
        second.local_up.z,
        second.firing_arc.min_range,
        second.firing_arc.max_range,
        second.firing_arc.yaw_half_angle,
        second.firing_arc.lower_pitch_bound(),
        second.firing_arc.upper_pitch_bound(),
        second.rotation_speed,
    ];
    for (first, second) in first_values.into_iter().zip(second_values) {
        let ordering = first.total_cmp(&second);
        if ordering != core::cmp::Ordering::Equal {
            return ordering;
        }
    }
    core::cmp::Ordering::Equal
}

fn certified_uniform_resolved_status(intervals: &[TurretInterval]) -> Option<TurretIntervalStatus> {
    let first = intervals.first()?.status;
    (first != TurretIntervalStatus::Unresolved
        && intervals.iter().all(|interval| interval.status == first))
    .then_some(first)
}

fn certified_pole_union_status<'a>(
    mounts: impl IntoIterator<Item = &'a [TurretInterval]>,
) -> Option<TurretIntervalStatus> {
    let mut any_covered = false;
    let mut any_occluded = false;
    for intervals in mounts {
        match certified_uniform_resolved_status(intervals)? {
            TurretIntervalStatus::Covered => any_covered = true,
            TurretIntervalStatus::SelfOccluded => any_occluded = true,
            TurretIntervalStatus::OutsideAllArcs => {}
            TurretIntervalStatus::Unresolved => return None,
        }
    }
    Some(if any_covered {
        TurretIntervalStatus::Covered
    } else if any_occluded {
        TurretIntervalStatus::SelfOccluded
    } else {
        TurretIntervalStatus::OutsideAllArcs
    })
}

/// Legacy-Messung mit dem unverändert analytischen Root-Pfad.
/// Fixed mounts are ignored.  This is a fixed-row diagnostic, not a
/// full-sphere or reference-matrix measurement.
pub fn measure_turret_intervals(
    mounts: &[HardpointDefinition],
    self_occlusion_boxes: &[LocalAabb],
    elevation_radians: f64,
) -> TurretIntervalReport {
    let path = DirectionPath::new(elevation_radians);
    let rotating_indices: Vec<usize> = mounts
        .iter()
        .enumerate()
        .filter(|(_, mount)| mount.is_rotating())
        .map(|(index, _)| index)
        .collect();
    let mount_reports: Vec<TurretMountIntervalReport> = rotating_indices
        .iter()
        .map(|&index| {
            let events = build_interval_events(path, mounts, self_occlusion_boxes, Some(index));
            let intervals = partition_intervals(
                &events,
                IntervalSubject::Mount(&mounts[index]),
                path,
                self_occlusion_boxes,
            );
            TurretMountIntervalReport {
                mount_index: index,
                mount_id: mounts[index].id,
                certified_intervals: intervals.clone(),
                certified_mount_index: index,
                certified_mount_id: mounts[index].id,
                intervals,
                api_mode: IntervalApiMode::Legacy,
                is_pole: false,
                certified_api_mode: IntervalApiMode::Legacy,
                certified_is_pole: false,
            }
        })
        .collect();
    let union_events = build_interval_events(path, mounts, self_occlusion_boxes, None);
    let all_mount_union = partition_intervals(
        &union_events,
        IntervalSubject::Union(mounts),
        path,
        self_occlusion_boxes,
    );
    let certified = CertifiedReport {
        elevation_radians,
        is_pole: path.is_pole,
        rotating_mounts: rotating_indices.len(),
        mounts: mount_reports.clone(),
        all_mount_union: all_mount_union.clone(),
        api_mode: IntervalApiMode::Legacy,
        measurement: None,
    };
    TurretIntervalReport {
        elevation_radians,
        is_pole: path.is_pole,
        rotating_mounts: rotating_indices.len(),
        mounts: mount_reports,
        all_mount_union,
        certified,
        api_mode: IntervalApiMode::Legacy,
    }
}

/// Class-level convenience wrapper for the certified fixed-row diagnostic.
pub fn measure_combined_turret_intervals(
    class: &ShipClassDefinition,
    elevation_radians: f64,
) -> TurretIntervalReport {
    measure_turret_intervals(
        class.hardpoint_definitions,
        class.self_occlusion_boxes,
        elevation_radians,
    )
}

/// Legacy-Messung der horizontalen Reihe über den analytischen Root-Pfad.
pub fn measure_horizontal_turret_intervals(class: &ShipClassDefinition) -> TurretIntervalReport {
    measure_combined_turret_intervals(class, 0.0)
}

/// Totale Rotationsklassifikation fuer den neuen certified oeffentlichen Pfad.
/// Im Gegensatz zu `is_rotating()` darf kein ungueltiger Wert still als fixed
/// interpretiert werden. Vorzeichenbehaftete null zaehlt bei fixed/ignorierten
/// Mounts als null; RotatingTurret benötigt dagegen echt positives, endliches
/// rad/s. Range- und Aim-Metadaten sind nicht Teil dieses Modells.
fn certified_rotation_classification_valid(mount: &HardpointDefinition) -> bool {
    let speed = mount.rotation_speed;
    if !speed.is_finite() {
        return false;
    }
    match mount.hardpoint_type {
        crate::definitions::HardpointType::External => speed >= 0.0,
        crate::definitions::HardpointType::RotatingTurret => speed > 0.0,
        crate::definitions::HardpointType::FixedForward
        | crate::definitions::HardpointType::Utility => speed == 0.0,
    }
}

/// Zweistufige Boundary des neuen certified Wrappers.  Stufe 1 prüft die
/// Rotationsklassifikation aller Mounts und jede AABB.  Stufe 2 validiert nur
/// die Geometrie der Mounts, die `is_rotating()` anschließend ignorieren würde.
/// Rotierende Geometrie und Elevation/Pfad bleiben bewusst den bestehenden
/// Core-Guards überlassen, einschließlich adaptiver Partitionen und Counter.
fn certified_boundary_inputs_valid(
    mounts: &[HardpointDefinition],
    self_occlusion_boxes: &[LocalAabb],
) -> bool {
    let classification_valid = mounts.iter().all(certified_rotation_classification_valid);
    let boxes_valid = self_occlusion_boxes.iter().all(interval_box_valid);
    if !classification_valid || !boxes_valid {
        return false;
    }
    mounts
        .iter()
        .filter(|mount| !mount.is_rotating())
        .all(interval_mount_geometry_valid)
}

/// Root-freie certified Messung mit adaptiven 5°-Startzellen.
///
/// Die Zertifizierung gilt nur für das dokumentierte f64-/Engineering-Modell
/// mit seinen Pads und Budgets. Sie ist weder ein formaler Real-/libm-Beweis
/// noch eine Produktivcoverage-Freigabe. Gültige Fixed Mounts werden ignoriert.
/// Die Wrapper-Grenze hat zwei Stufen: Zuerst müssen alle Mounts eine gültige
/// Rotationsklassifikation haben (External `>= 0`, RotatingTurret `> 0`,
/// FixedForward/Utility `== 0`, jeweils endlich) und jede AABB gültig sein.
/// Danach wird nur die Geometrie ignorierter Mounts vor ihrem Entfallen geprüft.
/// Rotierende Geometrie sowie Elevation/Pfad werden **nicht** hier vorvalidiert,
/// sondern durchlaufen unverändert die bestehenden Core-Guards mit adaptiven
/// Partitionen und Countern. Ein Boundary-Fehler macht den ganzen Aufruf ohne
/// Zellauswertung komplett Unresolved.
pub fn measure_turret_intervals_certified(
    mounts: &[HardpointDefinition],
    self_occlusion_boxes: &[LocalAabb],
    elevation_radians: f64,
) -> TurretIntervalReport {
    // Zweistufige Boundary vor Filterung/Sortierung: Klassifikation und AABBs
    // für alle, Geometrie nur für ignorierte Mounts. Rotierende Geometrie und
    // Pfadbehandlung bleiben unverändert im bestehenden Core.
    let inputs_valid = certified_boundary_inputs_valid(mounts, self_occlusion_boxes);
    let path = DirectionPath::new(elevation_radians);
    let mut rotating: Vec<(usize, HardpointDefinition)> = mounts
        .iter()
        .enumerate()
        .filter(|(_, mount)| mount.is_rotating())
        .map(|(index, mount)| (index, *mount))
        .collect();
    rotating.sort_by(|first, second| certified_mount_order(&first.1, &second.1));

    let mut global = CertifiedGlobalBudget::with_report_count(rotating.len() + 1);
    let (mut measured_mounts, mut all_mount_union) = if inputs_valid {
        let mut measured_mounts = Vec::with_capacity(rotating.len());
        for (index, mount) in rotating.iter().copied() {
            let mut budget = CertifiedEvaluationBudget::new(&mut global);
            let intervals = certified_partition_intervals_without_events(
                IntervalSubject::Mount(&mount),
                path,
                self_occlusion_boxes,
                &mut budget,
            );
            measured_mounts.push((index, mount.id, intervals));
        }

        let canonical_mounts: Vec<HardpointDefinition> =
            rotating.iter().map(|(_, mount)| *mount).collect();
        let all_mount_union = {
            let mut budget = CertifiedEvaluationBudget::new_union(&mut global);
            certified_partition_intervals_without_events(
                IntervalSubject::Union(&canonical_mounts),
                path,
                self_occlusion_boxes,
                &mut budget,
            )
        };
        (measured_mounts, all_mount_union)
    } else {
        // Keine Zell-/Budgetauswertung nach einem Boundary-Fehler.
        // Metadaten und Partitionstruktur bleiben erhalten, alle Aussagen sind
        // jedoch vollständig Unresolved.
        let measured_mounts = rotating
            .iter()
            .copied()
            .map(|(index, mount)| (index, mount.id, unresolved_interval_partition()))
            .collect();
        (measured_mounts, unresolved_interval_partition())
    };
    let measurement = global.measurement();

    // Ein Boundary-Fehler, globaler Abbruch oder eine Vertragsverletzung macht
    // den gesamten Aufruf nachtraeglich default-deny, inklusive frueherer
    // Mount-Reports.
    if !inputs_valid || measurement.global_budget_exhausted || measurement.report_count_exceeded {
        for (_, _, intervals) in &mut measured_mounts {
            for interval in intervals {
                interval.status = TurretIntervalStatus::Unresolved;
            }
        }
        for interval in &mut all_mount_union {
            interval.status = TurretIntervalStatus::Unresolved;
        }
    }

    if path.is_pole {
        let expected = certified_pole_union_status(
            measured_mounts
                .iter()
                .map(|(_, _, intervals)| intervals.as_slice()),
        );
        let actual = certified_uniform_resolved_status(&all_mount_union);
        // Lokale Unknown-/Budget-Ergebnisse sind bereits in ihrer eigenen
        // Pole-Partition vollständig invalidiert und belegen keinen resolved
        // Widerspruch.  Nur zwei unterschiedlich resolved Uniformbefunde
        // rechtfertigen eine weiterreichende Default-deny-Invalidierung.
        if let (Some(expected), Some(actual)) = (expected, actual)
            && expected != actual
        {
            for (_, _, intervals) in &mut measured_mounts {
                for interval in intervals {
                    interval.status = TurretIntervalStatus::Unresolved;
                }
            }
            for interval in &mut all_mount_union {
                interval.status = TurretIntervalStatus::Unresolved;
            }
        }
    }

    // Snapshots werden erst nach allen finalen Partitionen erzeugt.
    let mount_reports: Vec<TurretMountIntervalReport> = measured_mounts
        .into_iter()
        .map(
            |(mount_index, mount_id, intervals)| TurretMountIntervalReport {
                mount_index,
                mount_id,
                certified_intervals: intervals.clone(),
                certified_mount_index: mount_index,
                certified_mount_id: mount_id,
                intervals,
                api_mode: IntervalApiMode::Certified,
                is_pole: path.is_pole,
                certified_api_mode: IntervalApiMode::Certified,
                certified_is_pole: path.is_pole,
            },
        )
        .collect();
    let rotating_mounts = rotating.len();
    let certified = CertifiedReport {
        elevation_radians,
        is_pole: path.is_pole,
        rotating_mounts,
        mounts: mount_reports.clone(),
        all_mount_union: all_mount_union.clone(),
        api_mode: IntervalApiMode::Certified,
        measurement: Some(measurement),
    };
    TurretIntervalReport {
        elevation_radians,
        is_pole: path.is_pole,
        rotating_mounts,
        mounts: mount_reports,
        all_mount_union,
        certified,
        api_mode: IntervalApiMode::Certified,
    }
}

/// Klassenwrapper ausschließlich für den neuen root-freien Kern.
pub fn measure_combined_turret_intervals_certified(
    class: &ShipClassDefinition,
    elevation_radians: f64,
) -> TurretIntervalReport {
    measure_turret_intervals_certified(
        class.hardpoint_definitions,
        class.self_occlusion_boxes,
        elevation_radians,
    )
}

/// Horizontale certified Messung ausschließlich über den neuen Combined-Wrapper.
pub fn measure_horizontal_turret_intervals_certified(
    class: &ShipClassDefinition,
) -> TurretIntervalReport {
    measure_combined_turret_intervals_certified(class, 0.0)
}

#[cfg(test)]
mod review2_regressions {
    use super::*;

    fn root_equation(constant: f64) -> Sinusoid {
        Sinusoid {
            sin_coefficient: 1.0,
            cos_coefficient: 0.0,
            constant,
            exact: false,
        }
    }

    #[test]
    fn review2_normalize_preserves_nonzero_seam_ambiguity() {
        for azimuth in [-1e-20, -f64::from_bits(1)] {
            assert_eq!(normalize_interval_azimuth(azimuth), None, "{azimuth}");
        }
        for azimuth in [1e-20, f64::from_bits(1)] {
            assert_eq!(normalize_interval_azimuth(azimuth), Some(azimuth));
        }
        for azimuth in [0.0, -0.0, INTERVAL_TAU, -INTERVAL_TAU] {
            assert_eq!(normalize_interval_azimuth(azimuth), Some(0.0));
        }
    }

    #[test]
    fn review2_root_normalization_preserves_nonzero_seam_ambiguity() {
        for constant in [1e-20, f64::from_bits(1)] {
            let mut builder = EventBuilder::new();
            builder.push_roots(root_equation(constant), 0.0);
            assert!(!builder.finish().valid, "constant {constant}");
        }

        for constant in [-1e-20, -f64::from_bits(1)] {
            let mut builder = EventBuilder::new();
            builder.push_roots(root_equation(constant), 0.0);
            let events = builder.finish();
            assert!(events.valid, "constant {constant}");
            assert!(
                events
                    .angles
                    .iter()
                    .any(|event| { event.geometric && event.angle > 0.0 && event.angle < 1e-19 })
            );
        }

        let mut exact_seam = EventBuilder::new();
        exact_seam.push_roots(root_equation(0.0), 0.0);
        let events = exact_seam.finish();
        assert!(events.valid);
        assert!(
            events
                .angles
                .iter()
                .any(|event| event.geometric && event.angle == 0.0)
        );
    }

    fn assert_review3_nonzero_roots_are_not_collapsed(
        phase_name: &str,
        sin_coefficient: f64,
        constant: f64,
    ) {
        let epsilon = f64::from_bits(1);
        // Independent cardinal recalculation for b=0: sin(0)=sin(pi)=0 and
        // cos(0)=-cos(pi)=1.  Neither cardinal point solves the equation.
        // The ratio is +epsilon in both phases, hence the real roots are
        // alpha=asin(epsilon) and pi-alpha with 0<alpha<pi/2, not 0 or pi.
        let ratio = -constant / sin_coefficient;
        assert_eq!(ratio, epsilon, "{phase_name}");
        let alpha = ratio.asin();
        assert!(alpha > 0.0 && alpha < INTERVAL_FRAC_PI_2, "{phase_name}");
        assert_ne!(constant, 0.0, "{phase_name} value at zero");
        assert_ne!(constant, 0.0, "{phase_name} value at pi");

        for exact_provenance in [false, true] {
            let mut builder = EventBuilder::new();
            builder.push_roots(
                Sinusoid {
                    sin_coefficient,
                    cos_coefficient: 0.0,
                    constant,
                    exact: exact_provenance,
                },
                0.0,
            );
            let events = builder.finish();
            assert!(
                events.valid,
                "{phase_name}, exact={exact_provenance}: {:?}",
                events.angles
            );
            let collapsed: Vec<f64> = events
                .angles
                .iter()
                .filter(|event| {
                    event.geometric && (event.angle == 0.0 || event.angle == INTERVAL_PI)
                })
                .map(|event| event.angle)
                .collect();
            assert!(
                collapsed.is_empty(),
                "{phase_name}, exact={exact_provenance}: nonzero roots collapsed to exact cardinal events: {collapsed:?}; all={:?}",
                events.angles
            );
            let geometric = geometric_events(&events);
            for cardinal in [0.0, INTERVAL_PI] {
                assert!(
                    uncertain_event_point(&geometric, cardinal),
                    "{phase_name}, exact={exact_provenance}: cardinal {cardinal} lost its ambiguity guard"
                );
            }
        }
    }

    #[test]
    fn review3_root_phase_zero_preserves_intermediate_rounding_ambiguity() {
        let epsilon = f64::from_bits(1);
        assert_review3_nonzero_roots_are_not_collapsed("phase=0", 1.0, -epsilon);
    }

    #[test]
    fn review3_root_phase_pi_preserves_intermediate_rounding_ambiguity() {
        let epsilon = f64::from_bits(1);
        assert_review3_nonzero_roots_are_not_collapsed("phase=pi", -1.0, epsilon);
    }

    #[test]
    fn review3_productive_far_bound_matches_independent_closed_form() {
        let mut mount = crate::definitions::STANDARD_HARDPOINTS[2];
        mount.local_position = Vec3::new(0.0, -1.5, 0.0);
        mount.local_up = Vec3::Y;
        let boxes = [LocalAabb::new(
            Vec3::new(-1.0, -1.0, -11.0),
            Vec3::new(1.0, 1.0, -10.0),
        )];
        let near = 0.35f32 as f64;
        let expected = 129.6875f64.sqrt() + near;
        let actual = interval_far_bound(&mount, &boxes).expect("finite productive far bound");
        assert_eq!(actual.to_bits(), expected.to_bits(), "actual={actual}");
        assert!((actual - 11.73804196797).abs() < 1e-9, "{actual}");

        let decimal_near = f64::from_bits(0x3fd6_6666_6666_6666);
        let decimal_expected = 129.6875f64.sqrt() + decimal_near;
        assert!(actual < decimal_expected);
        assert!((decimal_expected - 11.73804197393).abs() < 1e-9);
    }

    fn review4_two_sum_residual(first: f64, second: f64, sum: f64) -> f64 {
        let second_virtual = sum - first;
        (first - (sum - second_virtual)) + (second - second_virtual)
    }

    fn assert_review4_inner_root_normalization(exact_provenance: bool) {
        let p = f64::from_bits(0x4011_0ba2_8639_fee8);
        let q = f64::from_bits(0x4014_a756_782c_44bc);
        let rounded = [p, q];
        let expected_raw_bits = [0xc000_2cb1_9c14_5c5f, 0xbff1_ea93_705f_a172];
        let expected_event_bits = [0x4011_0ba2_8639_fee8, 0x4014_a756_782c_44bc];
        let expected_residual_bits = [0x3cc0_0000_0000_0000, 0xbcc0_0000_0000_0000];
        let equation = Sinusoid {
            sin_coefficient: -1.0,
            cos_coefficient: 0.0,
            constant: -0.9,
            exact: exact_provenance,
        };

        // Independent recalculation of the review fixture, not a call into
        // EventBuilder or its arithmetic_exact bookkeeping.
        let radius = equation.sin_coefficient.hypot(equation.cos_coefficient);
        let ratio = -equation.constant / radius;
        assert_eq!(ratio.to_bits(), 0x3fec_cccc_cccc_cccd);
        let phase = equation.cos_coefficient.atan2(equation.sin_coefficient);
        assert_eq!(phase, INTERVAL_PI);
        let base = ratio.asin();
        assert_eq!(base.to_bits(), 0x3ff1_ea93_705f_a172);
        let second_intermediate = INTERVAL_PI - base;
        let raw = [base - phase, second_intermediate - phase];
        for index in 0..2 {
            assert_eq!(raw[index].to_bits(), expected_raw_bits[index]);
        }
        assert_eq!(review4_two_sum_residual(base, -phase, raw[0]), 0.0);
        assert_eq!(
            review4_two_sum_residual(INTERVAL_PI, -base, second_intermediate),
            0.0
        );
        assert_eq!(
            review4_two_sum_residual(second_intermediate, -phase, raw[1]),
            0.0
        );

        for index in 0..2 {
            let remainder = raw[index] % INTERVAL_TAU;
            assert_eq!(remainder, raw[index]);
            let normalized = raw[index].rem_euclid(INTERVAL_TAU);
            assert_eq!(normalized, rounded[index]);
            assert_eq!(normalized.to_bits(), expected_event_bits[index]);
            let residual = review4_two_sum_residual(remainder, INTERVAL_TAU, normalized);
            // The error-free TwoSum identity makes the exact sum
            // normalized+residual.  Thus the exact normalized roots are
            // p+2^-51 and q-2^-51, while rem_euclid returned p and q.
            assert_eq!(residual.to_bits(), expected_residual_bits[index]);
            assert!(!interval_azimuth_normalization_is_exact(
                raw[index], normalized
            ));
        }

        // Positive remainders do not need the final TAU addition.  Check that
        // path separately, together with an exactly representable negative
        // control, so the fix cannot degenerate into blanket Unresolved.
        for positive_raw in [p, q, p + INTERVAL_TAU, q + INTERVAL_TAU] {
            let normalized =
                normalize_interval_azimuth(positive_raw).expect("finite positive raw angle");
            let remainder = positive_raw % INTERVAL_TAU;
            assert!(remainder >= 0.0);
            assert_eq!(normalized, remainder);
            assert!(interval_azimuth_normalization_is_exact(
                positive_raw,
                normalized
            ));
        }
        let exact_negative = 5.0 - INTERVAL_TAU;
        assert!(interval_azimuth_normalization_is_exact(exact_negative, 5.0));

        let mut builder = EventBuilder::new();
        builder.push_roots(equation, 0.0);
        let events = builder.finish();
        assert!(events.valid, "exact={exact_provenance}");
        let geometric = geometric_events(&events);
        let rounded_events: Vec<u64> = geometric
            .iter()
            .filter(|angle| rounded.contains(angle))
            .map(|angle| angle.to_bits())
            .collect();
        assert!(
            rounded_events.is_empty(),
            "exact={exact_provenance}: inexact normalization emitted exact inner events {rounded_events:#x?}"
        );

        let mount = crate::definitions::STANDARD_HARDPOINTS[2];
        let path = DirectionPath::new(0.0);
        let subject = IntervalSubject::Mount(&mount);
        for angle in rounded {
            let lower = next_down(angle);
            let upper = next_up(angle);
            assert!(geometric.contains(&lower), "exact={exact_provenance}");
            assert!(geometric.contains(&upper), "exact={exact_provenance}");
            assert!(uncertain_event_point(&geometric, angle));
            let exact_event = geometric
                .iter()
                .any(|event| circular_angle_distance(angle, *event) == 0.0);
            assert!(!exact_event, "exact={exact_provenance}");

            // The adjacent cuts are exact events themselves, but the cluster
            // guard must still win before exact_event can certify a status.
            for adjacent in [lower, upper] {
                assert!(uncertain_event_point(&geometric, adjacent));
                assert!(
                    geometric
                        .iter()
                        .any(|event| circular_angle_distance(adjacent, *event) == 0.0)
                );
            }
            for candidate in [angle, lower, upper] {
                assert_eq!(
                    partition_point_status(&events, &geometric, subject, path, &[], candidate),
                    TurretIntervalStatus::Unresolved,
                    "exact={exact_provenance}, angle={candidate:?}"
                );
            }
        }

        // Public partition/status countercheck using the private root fixture.
        // No final false Covered is inferred from the private example.
        let intervals = partition_intervals(&events, subject, path, &[]);
        assert!(turret_interval_partition_is_valid(&intervals, false));
        for angle in rounded {
            assert!(!intervals.iter().any(|interval| {
                interval.kind == TurretIntervalKind::Point && interval.start_radians == angle
            }));
            for candidate in [angle, next_down(angle), next_up(angle)] {
                assert_eq!(
                    turret_interval_status_at(&intervals, false, candidate),
                    Some(TurretIntervalStatus::Unresolved),
                    "exact={exact_provenance}, public angle={candidate:?}"
                );
            }
        }
    }

    #[test]
    fn review4_inner_root_normalization_exact_false() {
        assert_review4_inner_root_normalization(false);
    }

    #[test]
    fn review4_inner_root_normalization_exact_true() {
        assert_review4_inner_root_normalization(true);
    }

    fn assert_review5_root_ambiguity(
        exact_provenance: bool,
        equation: Sinusoid,
        rounded: f64,
        neighbor_bits: [u64; 2],
        exact_control: Option<f64>,
    ) {
        let mut builder = EventBuilder::new();
        builder.push_roots(equation, 0.0);
        let events = builder.finish();
        assert!(events.valid, "exact={exact_provenance}");
        let geometric = geometric_events(&events);
        let event_bits: Vec<u64> = geometric.iter().map(|angle| angle.to_bits()).collect();
        let lower = next_down(rounded);
        let upper = next_up(rounded);
        assert_eq!(lower.to_bits(), neighbor_bits[0]);
        assert_eq!(upper.to_bits(), neighbor_bits[1]);
        let rounded_present = geometric.contains(&rounded);
        let neighbors_present = geometric.contains(&lower) && geometric.contains(&upper);
        assert!(
            !rounded_present && neighbors_present,
            "exact={exact_provenance}, rounded={:#x}: rounded_event_present={rounded_present}, neighbors_present={neighbors_present}, events={event_bits:#x?}",
            rounded.to_bits()
        );

        if let Some(control) = exact_control {
            assert!(
                geometric.contains(&control),
                "exact={exact_provenance}: exact local root {control:?} lost its existing path"
            );
        }
        assert!(uncertain_event_point(&geometric, rounded));
        let exact_event = geometric
            .iter()
            .any(|event| circular_angle_distance(rounded, *event) == 0.0);
        assert!(!exact_event, "exact={exact_provenance}");
        for adjacent in [lower, upper] {
            assert!(uncertain_event_point(&geometric, adjacent));
            assert!(
                geometric
                    .iter()
                    .any(|event| circular_angle_distance(adjacent, *event) == 0.0)
            );
        }

        let mount = crate::definitions::STANDARD_HARDPOINTS[2];
        let path = DirectionPath::new(0.0);
        let subject = IntervalSubject::Mount(&mount);
        for candidate in [rounded, lower, upper] {
            assert_eq!(
                partition_point_status(&events, &geometric, subject, path, &[], candidate),
                TurretIntervalStatus::Unresolved,
                "exact={exact_provenance}, angle={candidate:?}"
            );
        }

        // Public countercheck only; no final false Covered is inferred.
        let intervals = partition_intervals(&events, subject, path, &[]);
        assert!(turret_interval_partition_is_valid(&intervals, false));
        assert!(!intervals.iter().any(|interval| {
            interval.kind == TurretIntervalKind::Point && interval.start_radians == rounded
        }));
        for candidate in [rounded, lower, upper] {
            assert_eq!(
                turret_interval_status_at(&intervals, false, candidate),
                Some(TurretIntervalStatus::Unresolved),
                "exact={exact_provenance}, public angle={candidate:?}"
            );
        }
    }

    fn assert_review5_positive_raw(exact_provenance: bool) {
        let equation = Sinusoid {
            sin_coefficient: 1.0,
            cos_coefficient: 0.0,
            constant: -0.5,
            exact: exact_provenance,
        };
        let radius = equation.sin_coefficient.hypot(equation.cos_coefficient);
        let ratio = -equation.constant / radius;
        assert_eq!(ratio.to_bits(), 0x3fe0_0000_0000_0000);
        let phase = equation.cos_coefficient.atan2(equation.sin_coefficient);
        assert_eq!(phase.to_bits(), 0);
        let base = ratio.asin();
        assert_eq!(base.to_bits(), 0x3fe0_c152_382d_7366);
        let second_intermediate = INTERVAL_PI - base;
        let raw = second_intermediate - phase;
        assert_eq!(raw.to_bits(), 0x4004_f1a6_c638_d03e);

        // The exact intermediate is raw+2^-52.  The last subtraction and the
        // positive normalization are exact, but the combined raw arithmetic
        // is therefore inexact and must not emit an exact inner event.
        let residual = review4_two_sum_residual(INTERVAL_PI, -base, second_intermediate);
        assert_eq!(residual.to_bits(), 0x3cb0_0000_0000_0000);
        assert_eq!(
            review4_two_sum_residual(second_intermediate, -phase, raw).to_bits(),
            0
        );
        let normalized = raw.rem_euclid(INTERVAL_TAU);
        assert_eq!(normalized, raw);
        assert!(interval_azimuth_normalization_is_exact(raw, normalized));
        assert!(raw > 0.0 && raw < INTERVAL_TAU && raw != INTERVAL_PI);

        assert_review5_root_ambiguity(
            exact_provenance,
            equation,
            raw,
            [0x4004_f1a6_c638_d03d, 0x4004_f1a6_c638_d03f],
            Some(base),
        );
    }

    fn assert_review5_negative_raw(exact_provenance: bool) {
        let equation = Sinusoid {
            sin_coefficient: -1.0,
            cos_coefficient: 0.0,
            constant: -0.5,
            exact: exact_provenance,
        };
        let radius = equation.sin_coefficient.hypot(equation.cos_coefficient);
        let ratio = -equation.constant / radius;
        assert_eq!(ratio.to_bits(), 0x3fe0_0000_0000_0000);
        let phase = equation.cos_coefficient.atan2(equation.sin_coefficient);
        assert_eq!(phase, INTERVAL_PI);
        let base = ratio.asin();
        assert_eq!(base.to_bits(), 0x3fe0_c152_382d_7366);
        let raw = base - phase;
        assert_eq!(raw.to_bits(), 0xc004_f1a6_c638_d03e);
        let raw_residual = review4_two_sum_residual(base, -phase, raw);
        assert_eq!(raw_residual.to_bits(), 0xbcb0_0000_0000_0000);

        let normalized = raw.rem_euclid(INTERVAL_TAU);
        let expected = f64::from_bits(0x400d_524f_e24f_89f2);
        assert_eq!(normalized, expected);
        assert_eq!(normalized.to_bits(), 0x400d_524f_e24f_89f2);
        let remainder = raw % INTERVAL_TAU;
        assert_eq!(remainder, raw);
        let normalization_residual = review4_two_sum_residual(remainder, INTERVAL_TAU, normalized);
        assert_eq!(normalization_residual.to_bits(), 0);
        assert!(interval_azimuth_normalization_is_exact(raw, normalized));
        assert!(normalized > 0.0 && normalized < INTERVAL_TAU && normalized != INTERVAL_PI);
        // Raw residual -2^-52 plus zero normalization residual makes the
        // exact normalized root s-2^-52, although the emitted angle is s.
        assert_review5_root_ambiguity(
            exact_provenance,
            equation,
            normalized,
            [0x400d_524f_e24f_89f1, 0x400d_524f_e24f_89f3],
            None,
        );
    }

    #[test]
    fn review5_positive_raw_sinusoid_exact_false() {
        assert_review5_positive_raw(false);
    }

    #[test]
    fn review5_positive_raw_sinusoid_exact_true() {
        assert_review5_positive_raw(true);
    }

    #[test]
    fn review5_negative_raw_sinusoid_exact_false() {
        assert_review5_negative_raw(false);
    }

    #[test]
    fn review5_negative_raw_sinusoid_exact_true() {
        assert_review5_negative_raw(true);
    }
}

#[cfg(test)]
mod certified_root_free_regressions {
    use super::*;

    fn cardinal_full_arc_mount() -> HardpointDefinition {
        let mut mount = crate::definitions::STANDARD_HARDPOINTS[2];
        mount.local_position = Vec3::new(0.0, 8.5, 0.0);
        mount.local_direction = Vec3::NEG_Z;
        mount.local_up = Vec3::Y;
        mount.firing_arc = crate::definitions::FiringArc {
            min_range: 0.0,
            max_range: 1_000.0,
            yaw_half_angle: core::f32::consts::PI,
            pitch_half_angle: core::f32::consts::FRAC_PI_2,
            min_pitch: Some(-core::f32::consts::FRAC_PI_2),
        };
        mount.rotation_speed = 1.0;
        mount
    }

    #[test]
    fn certified_exact_mul_rejects_underflow_and_keeps_cardinal_controls() {
        let tiny = f64::from_bits(1);
        assert_eq!(tiny, 2f64.powi(-1074));
        assert_eq!(tiny * tiny, 0.0);
        assert_eq!(tiny.mul_add(tiny, -(tiny * tiny)), 0.0);
        assert_eq!(exact_mul(tiny, tiny), None);
        assert_eq!(exact_mul(tiny, 1.0), None);
        assert_eq!(exact_mul(0.0, tiny), Some(0.0));
        assert_eq!(exact_mul(1.0, 1.0), Some(1.0));
        assert_eq!(exact_mul(-1.0, 1.0), Some(-1.0));
        assert_eq!(exact_mul(1.0, -1.0), Some(-1.0));
        assert_eq!(exact_mul(0.0, 0.0), Some(0.0));
        assert_eq!(exact_mul(0.0, f64::MAX), Some(0.0));
        assert_eq!(
            exact_mul(-0.0, f64::MAX).map(|value| value.to_bits()),
            Some((-0.0f64).to_bits())
        );

        // Reviewer-Gegenfall: normales Produkt und FMA-Residual null, aber
        // exaktes rationales Residuum 2^-1126.
        let first = f64::from_bits(0x3ffd2f0fc9f63ac9);
        let second = f64::from_bits(0x0139ce00d90ff79);
        let product = first * second;
        assert_eq!(product.to_bits(), 0x021e30322b0a430);
        assert!(product.is_normal());
        assert!(product.abs() >= 2.0 * f64::MIN_POSITIVE);
        assert_eq!(first.mul_add(second, -product).to_bits(), 0);
        assert_eq!(exact_mul(first, second), None);

        let small_integer_limit = 67_108_864.0; // 2^26
        assert_eq!(
            exact_mul(small_integer_limit, small_integer_limit),
            Some(4_503_599_627_370_496.0) // 2^52
        );
        assert_eq!(exact_mul(small_integer_limit + 1.0, 1.0), None);
        assert_eq!(exact_mul(1.5, 1.0), None);
    }

    #[test]
    fn certified_exact_add_checks_finite_and_subnormal_boundaries() {
        let tiny = f64::from_bits(1);
        assert_eq!(exact_add(1.0, 2.0), Some(3.0));
        assert_eq!(exact_add(1.0, -1.0), Some(0.0));
        assert_eq!(exact_add(tiny, -tiny), Some(0.0));
        assert_eq!(exact_add(f64::MAX, f64::MAX), None);
        assert_eq!(exact_add(f64::NAN, 0.0), None);
        assert_eq!(exact_add(f64::INFINITY, 0.0), None);
        assert_eq!(exact_add(tiny, 1.0), None);
    }

    #[test]
    fn certified_cell_guard_rejects_nan_full_arc_before_mount_evaluation() {
        let mount = cardinal_full_arc_mount();
        let mut global = CertifiedGlobalBudget::new();
        let mut budget = CertifiedEvaluationBudget::new(&mut global);
        let status = certified_cell_status_without_events(
            IntervalSubject::Mount(&mount),
            DirectionPath::new(f64::NAN),
            &[],
            0.0,
            0.0,
            &mut budget,
        );
        assert_eq!(status, TurretIntervalStatus::Unresolved);
        assert_eq!(budget.point_evaluations, 0);
        assert_eq!(budget.open_evaluations, 0);
    }

    #[test]
    fn certified_cell_guard_rejects_invalid_cells_and_near_poles() {
        let mount = cardinal_full_arc_mount();
        let invalid_cells = [
            (f64::NAN, 0.0),
            (0.0, f64::NAN),
            (f64::INFINITY, f64::INFINITY),
            (-f64::from_bits(1), 0.0),
            (0.0, next_up(INTERVAL_TAU)),
            (1.0, 0.0),
        ];
        for (start, end) in invalid_cells {
            let mut global = CertifiedGlobalBudget::new();
            let mut budget = CertifiedEvaluationBudget::new(&mut global);
            let status = certified_cell_status_without_events(
                IntervalSubject::Union(core::slice::from_ref(&mount)),
                DirectionPath::new(0.0),
                &[],
                start,
                end,
                &mut budget,
            );
            assert_eq!(status, TurretIntervalStatus::Unresolved, "[{start}, {end}]");
            assert_eq!(budget.point_evaluations + budget.open_evaluations, 0);
        }

        let mut global = CertifiedGlobalBudget::new();
        let mut budget = CertifiedEvaluationBudget::new(&mut global);
        let near_pole = DirectionPath::new(INTERVAL_FRAC_PI_2 - 1e-12);
        assert!(near_pole.near_pole);
        let status = certified_cell_status_without_events(
            IntervalSubject::Union(core::slice::from_ref(&mount)),
            near_pole,
            &[],
            0.0,
            0.0,
            &mut budget,
        );
        assert_eq!(status, TurretIntervalStatus::Unresolved);
        assert_eq!(budget.point_evaluations + budget.open_evaluations, 0);
    }

    #[test]
    fn certified_cell_guard_keeps_a_valid_cardinal_control() {
        let mount = cardinal_full_arc_mount();
        let mut global = CertifiedGlobalBudget::new();
        let mut budget = CertifiedEvaluationBudget::new(&mut global);
        let status = certified_cell_status_without_events(
            IntervalSubject::Mount(&mount),
            DirectionPath::new(0.0),
            &[],
            0.0,
            0.0,
            &mut budget,
        );
        assert_eq!(status, TurretIntervalStatus::Covered);
        assert_eq!(budget.point_evaluations, 1);
        assert_eq!(budget.open_evaluations, 0);
    }

    #[test]
    fn certified_point_open_conflicts_are_conservative_and_asymmetric() {
        use TurretIntervalStatus::{Covered, Unresolved};

        let mut unknown_point = vec![
            point_interval(0.0, Unresolved),
            open_interval(0.0, INTERVAL_PI, Covered),
            point_interval(INTERVAL_PI, Covered),
            open_interval(INTERVAL_PI, INTERVAL_TAU, Covered),
        ];
        certified_mark_point_open_conflicts(&mut unknown_point);
        let statuses: Vec<_> = unknown_point
            .iter()
            .map(|interval| interval.status)
            .collect();
        assert_eq!(statuses, [Unresolved, Unresolved, Covered, Unresolved]);

        let mut unknown_open = vec![
            point_interval(0.0, Covered),
            open_interval(0.0, INTERVAL_PI, Unresolved),
            point_interval(INTERVAL_PI, Covered),
            open_interval(INTERVAL_PI, INTERVAL_TAU, Covered),
        ];
        certified_mark_point_open_conflicts(&mut unknown_open);
        let statuses: Vec<_> = unknown_open
            .iter()
            .map(|interval| interval.status)
            .collect();
        assert_eq!(statuses, [Covered, Unresolved, Covered, Covered]);
    }

    fn assert_review3_zero_evaluations(report: &TurretIntervalReport) {
        let measurement = report
            .certified
            .measurement
            .expect("certified measurement must be present");
        assert_eq!(measurement.point_evaluations, 0);
        assert_eq!(measurement.open_evaluations, 0);
        assert_eq!(measurement.box_visits, 0);
    }

    #[test]
    fn certified_review3_boundary_empty_box_counters_are_zero() {
        let mut invalid = crate::definitions::HAULER_SELF_OCCLUSION[0];
        invalid.min.x = f32::NAN;
        let report = measure_turret_intervals_certified(&[], &[invalid], 0.0);
        assert_review3_zero_evaluations(&report);
    }

    #[test]
    fn certified_review3_boundary_ignored_geometry_counters_are_zero() {
        let valid = cardinal_full_arc_mount();
        let mut invalid = valid;
        invalid.hardpoint_type = crate::definitions::HardpointType::FixedForward;
        invalid.rotation_speed = 0.0;
        invalid.local_up = invalid.local_direction;
        let report = measure_turret_intervals_certified(&[invalid, valid], &[], 0.0);
        assert_review3_zero_evaluations(&report);
    }

    #[test]
    fn certified_review3_boundary_accepts_current_content() {
        let mut classes = 0;
        let mut mounts = 0;
        let mut boxes = 0;
        for class in crate::definitions::SHIP_CLASSES {
            assert!(
                certified_boundary_inputs_valid(
                    class.hardpoint_definitions,
                    class.self_occlusion_boxes,
                ),
                "current class {} fails the two-stage boundary",
                class.name
            );
            classes += 1;
            mounts += class.hardpoint_definitions.len();
            boxes += class.self_occlusion_boxes.len();
        }
        assert_eq!((classes, mounts, boxes), (26, 92, 187));

        let station_defense = crate::station_modules::STATION_DEFENSE_HARDPOINT;
        assert!(certified_boundary_inputs_valid(
            core::slice::from_ref(&station_defense),
            &[],
        ));
        let mut station_mounts = 1;
        for size in [
            crate::definitions::ModuleSize::Small,
            crate::definitions::ModuleSize::Medium,
            crate::definitions::ModuleSize::Large,
        ] {
            for y in [1.0, -1.0] {
                let mount = crate::station_layout::TurretMount {
                    size,
                    position: Vec3::new(0.0, y, 0.0),
                };
                let definition = crate::station_turrets::turret_hardpoint(&mount);
                assert!(
                    certified_boundary_inputs_valid(core::slice::from_ref(definition), &[]),
                    "station mount {size:?} y={y} fails the two-stage boundary"
                );
                station_mounts += 1;
            }
        }
        assert_eq!(station_mounts, 7);
        println!(
            "REVIEW3_CONTENT_PREFLIGHT|classes={classes}|mounts={mounts}|boxes={boxes}|station_mounts={station_mounts}"
        );
    }
}

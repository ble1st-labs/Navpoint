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
                if interval.end_radians <= interval.start_radians {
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

/// Interval partition for one rotating mount.  The private snapshot prevents
/// a caller from mutating a certified report into a different continuous
/// claim without invalidating its predicates.
#[derive(Debug, Clone, PartialEq)]
pub struct TurretMountIntervalReport {
    pub mount_index: usize,
    pub mount_id: &'static str,
    pub intervals: Vec<TurretInterval>,
    certified_intervals: Vec<TurretInterval>,
}

impl TurretMountIntervalReport {
    fn is_untampered(&self) -> bool {
        self.intervals == self.certified_intervals
            && turret_interval_partition_is_valid(&self.intervals, false)
    }

    pub fn status_at(&self, azimuth_radians: f64) -> Option<TurretIntervalStatus> {
        if !self.is_untampered() {
            return None;
        }
        interval_status_at(&self.intervals, azimuth_radians)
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
}

impl TurretIntervalReport {
    fn is_untampered(&self) -> bool {
        self.elevation_radians.to_bits() == self.certified.elevation_radians.to_bits()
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
        interval_status_at(&self.all_mount_union, azimuth_radians)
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
    let normalized = azimuth_radians.rem_euclid(INTERVAL_TAU);
    Some(if normalized >= INTERVAL_TAU {
        0.0
    } else {
        normalized
    })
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
    let azimuth = normalize_interval_azimuth(azimuth_radians)?;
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
        if nearby.iter().any(|other| other.status != point.status) {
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

    fn invalid() -> Self {
        Self {
            lo: f64::NAN,
            hi: f64::NAN,
        }
    }

    fn is_valid(self) -> bool {
        self.lo.is_finite() && self.hi.is_finite() && self.lo <= self.hi
    }

    fn sub(self, other: Self) -> Self {
        if !self.is_valid() || !other.is_valid() {
            return Self::invalid();
        }
        Self::new(self.lo - other.hi, self.hi - other.lo)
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
}

impl Sinusoid {
    fn scaled(self, factor: f64) -> Self {
        Self {
            sin_coefficient: self.sin_coefficient * factor,
            cos_coefficient: self.cos_coefficient * factor,
            constant: self.constant * factor,
        }
    }

    fn add(self, other: Self) -> Self {
        Self {
            sin_coefficient: self.sin_coefficient + other.sin_coefficient,
            cos_coefficient: self.cos_coefficient + other.cos_coefficient,
            constant: self.constant + other.constant,
        }
    }

    fn sub(self, other: Self) -> Self {
        self.add(other.scaled(-1.0))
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
        if radius == 0.0 {
            if extra_padding == 0.0 {
                return Interval::exact(self.constant);
            }
            return Interval::new(self.constant - extra_padding, self.constant + extra_padding);
        }
        let padding = INTERVAL_TRIG_ABS_ERROR * (1.0 + a.abs() + b.abs() + radius) + extra_padding;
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

#[derive(Debug, Clone, Copy)]
struct DirectionPath {
    sin_elevation: f64,
    cos_elevation: f64,
    is_pole: bool,
    near_pole: bool,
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
                valid: false,
            };
        }
        let (sin_elevation, cos_elevation) = if elevation_radians == 0.0 {
            (0.0, 1.0)
        } else {
            elevation_radians.sin_cos()
        };
        // Deliberately no epsilon snapping: only the exact API constants are
        // poles.  The documented near-pole counterexample stays a small circle.
        let is_pole =
            elevation_radians == INTERVAL_FRAC_PI_2 || elevation_radians == -INTERVAL_FRAC_PI_2;
        let near_pole = !is_pole && cos_elevation.abs() < INTERVAL_NEAR_POLE_COSINE;
        Self {
            sin_elevation,
            cos_elevation,
            is_pole,
            near_pole,
            valid: true,
        }
    }

    fn component(self, axis: usize) -> Sinusoid {
        match axis {
            0 => Sinusoid {
                sin_coefficient: self.cos_elevation,
                cos_coefficient: 0.0,
                constant: 0.0,
            },
            1 => Sinusoid {
                sin_coefficient: 0.0,
                cos_coefficient: 0.0,
                constant: self.sin_elevation,
            },
            2 => Sinusoid {
                sin_coefficient: 0.0,
                cos_coefficient: -self.cos_elevation,
                constant: 0.0,
            },
            _ => unreachable!("only three direction axes exist"),
        }
    }

    fn component_interval(self, axis: usize, start: f64, end: f64) -> Interval {
        if self.is_pole {
            return Interval::exact(match axis {
                0 | 2 => 0.0,
                1 => self.sin_elevation,
                _ => unreachable!(),
            });
        }
        self.component(axis).interval(start, end)
    }

    fn linear(self, vector: DVec3) -> Sinusoid {
        Sinusoid {
            sin_coefficient: self.cos_elevation * vector.x,
            cos_coefficient: -self.cos_elevation * vector.z,
            constant: self.sin_elevation * vector.y,
        }
    }

    fn linear_interval(self, vector: DVec3, start: f64, end: f64) -> Interval {
        if self.is_pole {
            let direction = DVec3 {
                x: 0.0,
                y: self.sin_elevation,
                z: 0.0,
            };
            return Interval::exact(direction.dot(vector));
        }
        self.linear(vector).interval(start, end)
    }
}

#[derive(Debug, Clone, Copy)]
struct IntervalFrame {
    right: DVec3,
    up: DVec3,
    forward: DVec3,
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
    let frame = IntervalFrame { right, up, forward };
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
        for raw in [base - phase, INTERVAL_PI - base - phase] {
            let angle = raw.rem_euclid(INTERVAL_TAU);
            if !angle.is_finite() {
                self.valid = false;
                return;
            }
            self.angles.push(EventAngle {
                angle: if angle >= INTERVAL_TAU { 0.0 } else { angle },
                geometric: true,
            });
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

fn interval_boxes_valid(boxes: &[LocalAabb]) -> bool {
    boxes.iter().all(|aabb| {
        aabb.min.is_finite()
            && aabb.max.is_finite()
            && aabb.min.x <= aabb.max.x
            && aabb.min.y <= aabb.max.y
            && aabb.min.z <= aabb.max.z
    })
}

fn add_arc_events(path: DirectionPath, mount: &HardpointDefinition, events: &mut EventBuilder) {
    let Some(frame) = interval_frame(mount) else {
        events.valid = false;
        return;
    };
    let right_path = path.linear(frame.right);
    let up_path = path.linear(frame.up);
    let forward_path = path.linear(frame.forward);
    let arc = mount.firing_arc;
    let yaw_limit = arc.yaw_half_angle as f64;

    if (0.0..INTERVAL_PI).contains(&yaw_limit) {
        let (sin_yaw, cos_yaw) = yaw_limit.sin_cos();
        let sin_forward = forward_path.scaled(sin_yaw);
        events.push_roots(sin_forward.sub(right_path.scaled(cos_yaw)), 0.0);
        events.push_roots(sin_forward.add(right_path.scaled(cos_yaw)), 0.0);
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

/// Integration point: this far-bound calculation mirrors the current private
/// weapon_geometry helper in the explicit f64 model.  It must move to a shared
/// helper with the runtime implementation before runtime parity is claimed.
fn interval_far_bound(mount: &HardpointDefinition, boxes: &[LocalAabb]) -> Option<f64> {
    let origin = interval_occlusion_origin(mount);
    let near = INTERVAL_OCCLUSION_MIN_T_F32 as f64;
    let mut max_distance = near;
    for aabb in boxes {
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
    let up = path.linear_interval(frame.up, start, end);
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

    let forward = path.linear_interval(frame.forward, start, end);
    let (sin_yaw, cos_yaw) = yaw_limit.sin_cos();
    let (first, second) = if path.is_pole {
        // At an exact pole every azimuth is the same cartesian direction.
        // Do not evaluate a nearly-zero sinusoid over the whole azimuth row.
        let direction = DVec3 {
            x: 0.0,
            y: path.sin_elevation,
            z: 0.0,
        };
        let forward_component = direction.dot(frame.forward);
        let right_component = direction.dot(frame.right);
        (
            Interval::exact(sin_yaw * forward_component - cos_yaw * right_component),
            Interval::exact(sin_yaw * forward_component + cos_yaw * right_component),
        )
    } else {
        let forward_sinusoid = path.linear(frame.forward);
        let right_sinusoid = path.linear(frame.right);
        let right = right_sinusoid.interval(start, end);
        let first_sinusoid = forward_sinusoid
            .scaled(sin_yaw)
            .sub(right_sinusoid.scaled(cos_yaw));
        let second_sinusoid = forward_sinusoid
            .scaled(sin_yaw)
            .add(right_sinusoid.scaled(cos_yaw));
        let coefficient_padding = if yaw_limit == 0.0 {
            0.0
        } else {
            INTERVAL_TRIG_ABS_ERROR
                * (forward.lo.abs().max(forward.hi.abs()) + right.lo.abs().max(right.hi.abs()))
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
) -> OcclusionState {
    if boxes.is_empty() {
        return OcclusionState::Clear;
    }
    let origin = interval_occlusion_origin(mount);
    let mut all_clear = true;
    for aabb in boxes {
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
) -> MountState {
    if !interval_mount_geometry_valid(mount) || !interval_boxes_valid(boxes) {
        return MountState::Unknown;
    }
    let Some(frame) = interval_frame(mount) else {
        return MountState::Unknown;
    };
    match certified_arc_state(path, frame, mount.firing_arc, start, end) {
        Truth::False => MountState::Outside,
        Truth::Unknown => MountState::Unknown,
        Truth::True => {
            let Some(far) = interval_far_bound(mount, boxes) else {
                return MountState::Unknown;
            };
            match certified_mount_occlusion(path, mount, boxes, far, start, end) {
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
) -> TurretIntervalStatus {
    match subject {
        IntervalSubject::Mount(mount) => {
            match certified_mount_state(path, mount, boxes, start, end) {
                MountState::Outside => TurretIntervalStatus::OutsideAllArcs,
                MountState::Covered => TurretIntervalStatus::Covered,
                MountState::Occluded => TurretIntervalStatus::SelfOccluded,
                MountState::Unknown => TurretIntervalStatus::Unresolved,
            }
        }
        IntervalSubject::Union(mounts) => {
            let rotating: Vec<&HardpointDefinition> =
                mounts.iter().filter(|mount| mount.is_rotating()).collect();
            if rotating
                .iter()
                .any(|mount| !interval_mount_geometry_valid(mount))
                || (!rotating.is_empty() && !interval_boxes_valid(boxes))
            {
                return TurretIntervalStatus::Unresolved;
            }
            if rotating.is_empty() {
                return TurretIntervalStatus::OutsideAllArcs;
            }
            let mut any_occluded = false;
            let mut any_unknown = false;
            for mount in rotating {
                match certified_mount_state(path, mount, boxes, start, end) {
                    MountState::Covered => return TurretIntervalStatus::Covered,
                    MountState::Occluded => any_occluded = true,
                    MountState::Unknown => any_unknown = true,
                    MountState::Outside => {}
                }
            }
            if any_unknown {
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
    certified_subject_status(subject, path, boxes, start, end)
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
            if let Some(cut) = normalized_cut(angle) {
                cuts.push(cut);
            }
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

/// Measure certified fixed-elevation azimuth intervals for arbitrary mounts.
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
                intervals,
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
    };
    TurretIntervalReport {
        elevation_radians,
        is_pole: path.is_pole,
        rotating_mounts: rotating_indices.len(),
        mounts: mount_reports,
        all_mount_union,
        certified,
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

/// Measure the initial certified horizontal row (`direction.y == 0`).
pub fn measure_horizontal_turret_intervals(class: &ShipClassDefinition) -> TurretIntervalReport {
    measure_combined_turret_intervals(class, 0.0)
}

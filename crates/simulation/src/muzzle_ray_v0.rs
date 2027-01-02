//! Reine, seiteneffektfreie Ray-/AABB-Geometrie nach MUZZLE-Ray V0.
//!
//! Öffentliche `t`-Werte sind durchgehend World Units. Der private Parameter
//! `q = t / N` wird erst nach den rohen Slabs mit `t = q * N` umgerechnet.
//! ECS, Swept, Coverage, Persistenz und produktive Schussentscheidungen sind
//! ausdrücklich nicht Bestandteil dieses Moduls.

use core::cmp::Ordering;

use bevy_math::DVec3;

use crate::muzzle_contract_v0::MuzzlePose;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldAabb {
    pub min: DVec3,
    pub max: DVec3,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CheckedF64 {
    lower: f64,
    upper: f64,
}

impl CheckedF64 {
    pub fn lower(&self) -> f64 {
        self.lower
    }

    pub fn upper(&self) -> f64 {
        self.upper
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RayInterval {
    Empty,
    Point(CheckedF64),
    Span { enter: CheckedF64, exit: CheckedF64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartPosition {
    Outside,
    Inside,
    Boundary,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RaySlab {
    pub raw: RayInterval,
    pub accepted: RayInterval,
    pub start: StartPosition,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RayOutcome {
    Hit(RaySlab),
    Miss(RaySlab),
    Tangency(RaySlab),
    Unresolved(UnresolvedReason),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnresolvedReason {
    RawIntervalCertificate,
    AcceptedIntervalCertificate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RayError {
    NonFiniteInput,
    ZeroDirection,
    InvalidTRange,
    InvalidAabb,
    DerivedOverflow,
    DerivedUnderflow,
    NonFiniteDerived,
    InvariantViolation,
}

#[derive(Clone, Copy, Debug)]
pub struct Ray {
    origin: DVec3,
    direction: DVec3,
    min_t: f64,
    max_t: f64,
    norm: Certificate,
    normalized: [Certificate; 3],
    norm_squared: Option<Rational>,
}

// Reduced binary rational with a deliberately bounded private representation.
// Range loss only removes an exact certificate; it never changes f64 scanning.
#[derive(Clone, Copy, Debug)]
struct Rational {
    numerator: i128,
    denominator: i128,
}

fn gcd_u128(mut left: u128, mut right: u128) -> u128 {
    while right != 0 {
        let remainder = left % right;
        left = right;
        right = remainder;
    }
    left
}

fn power_of_two(exponent: u32) -> Option<i128> {
    if exponent >= 127 {
        None
    } else {
        Some(1_i128 << exponent)
    }
}

impl Rational {
    fn new(numerator: i128, denominator: i128) -> Option<Self> {
        if denominator == 0 {
            return None;
        }
        let (numerator, denominator) = if denominator < 0 {
            (numerator.checked_neg()?, denominator.checked_neg()?)
        } else {
            (numerator, denominator)
        };
        if numerator == 0 {
            return Some(Self {
                numerator: 0,
                denominator: 1,
            });
        }
        let divisor = gcd_u128(numerator.unsigned_abs(), denominator.unsigned_abs());
        let divisor = i128::try_from(divisor).ok()?;
        Some(Self {
            numerator: numerator.checked_div(divisor)?,
            denominator: denominator.checked_div(divisor)?,
        })
    }

    fn zero() -> Self {
        Self {
            numerator: 0,
            denominator: 1,
        }
    }

    fn from_f64(value: f64) -> Option<Self> {
        if !value.is_finite() {
            return None;
        }
        let bits = value.to_bits();
        let negative = bits >> 63 != 0;
        let exponent = ((bits >> 52) & 0x7ff) as i32;
        let fraction = bits & ((1_u64 << 52) - 1);
        if exponent == 0 && fraction == 0 {
            return Some(Self::zero());
        }
        let (mut significand, binary_exponent) = if exponent == 0 {
            (fraction, -1074)
        } else {
            (fraction | (1_u64 << 52), exponent - 1023 - 52)
        };
        if binary_exponent >= 0 {
            let mut numerator = i128::from(significand);
            if negative {
                numerator = numerator.checked_neg()?;
            }
            numerator = numerator.checked_mul(power_of_two(binary_exponent as u32)?)?;
            Self::new(numerator, 1)
        } else {
            let mut denominator_exponent = binary_exponent.unsigned_abs();
            let cancel = significand.trailing_zeros().min(denominator_exponent);
            significand >>= cancel;
            denominator_exponent -= cancel;
            let mut numerator = i128::from(significand);
            if negative {
                numerator = numerator.checked_neg()?;
            }
            Self::new(numerator, power_of_two(denominator_exponent)?)
        }
    }

    fn add(self, other: Self) -> Option<Self> {
        let numerator = self
            .numerator
            .checked_mul(other.denominator)?
            .checked_add(other.numerator.checked_mul(self.denominator)?)?;
        let denominator = self.denominator.checked_mul(other.denominator)?;
        Self::new(numerator, denominator)
    }

    fn sub(self, other: Self) -> Option<Self> {
        self.add(Self::new(
            other.numerator.checked_neg()?,
            other.denominator,
        )?)
    }

    fn mul(self, other: Self) -> Option<Self> {
        Self::new(
            self.numerator.checked_mul(other.numerator)?,
            self.denominator.checked_mul(other.denominator)?,
        )
    }

    fn div(self, other: Self) -> Option<Self> {
        if other.numerator == 0 {
            return None;
        }
        Self::new(
            self.numerator.checked_mul(other.denominator)?,
            self.denominator.checked_mul(other.numerator)?,
        )
    }

    fn square(self) -> Option<Self> {
        self.mul(self)
    }

    fn sign(self) -> i8 {
        match self.numerator.cmp(&0) {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        }
    }

    fn cmp(self, other: Self) -> Option<Ordering> {
        match (self.sign(), other.sign()) {
            (left, right) if left != right => Some(left.cmp(&right)),
            (0, 0) => Some(Ordering::Equal),
            (1, 1) => Some(
                self.numerator
                    .checked_mul(other.denominator)?
                    .cmp(&other.numerator.checked_mul(self.denominator)?),
            ),
            (-1, -1) => Some(
                self.numerator
                    .checked_mul(other.denominator)?
                    .cmp(&other.numerator.checked_mul(self.denominator)?),
            ),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum ExactT {
    Rational(Rational),
    Root { q: Rational, norm_squared: Rational },
}

impl ExactT {
    fn sign(self) -> i8 {
        match self {
            Self::Rational(value) => value.sign(),
            Self::Root { q, .. } => q.sign(),
        }
    }

    fn squared(self) -> Option<Rational> {
        match self {
            Self::Rational(value) => value.square(),
            Self::Root { q, norm_squared } => q.square()?.mul(norm_squared),
        }
    }

    fn cmp(self, other: Self) -> Option<Ordering> {
        match (self, other) {
            (Self::Rational(left), Self::Rational(right)) => left.cmp(right),
            (
                Self::Root {
                    q: left_q,
                    norm_squared: left_s,
                },
                Self::Root {
                    q: right_q,
                    norm_squared: right_s,
                },
            ) if left_s.cmp(right_s) == Some(Ordering::Equal) => left_q.cmp(right_q),
            (Self::Rational(_), Self::Root { .. }) => {
                compare_by_sign_and_square(other, self).map(Ordering::reverse)
            }
            _ => compare_by_sign_and_square(self, other),
        }
    }
}

fn compare_by_sign_and_square(left: ExactT, right: ExactT) -> Option<Ordering> {
    let left_sign = left.sign();
    let right_sign = right.sign();
    match left_sign.cmp(&right_sign) {
        Ordering::Equal if left_sign == 0 => Some(Ordering::Equal),
        Ordering::Equal => {
            let ordering = left.squared()?.cmp(right.squared()?)?;
            Some(if left_sign < 0 {
                ordering.reverse()
            } else {
                ordering
            })
        }
        ordering => Some(ordering),
    }
}

#[derive(Clone, Copy, Debug)]
struct Certificate {
    primary: f64,
    lower: f64,
    upper: f64,
    exact_zero: Option<bool>,
    evaluable: bool,
}

impl Certificate {
    fn input(value: f64) -> Self {
        Self {
            primary: value,
            lower: value,
            upper: value,
            exact_zero: Some(value == 0.0),
            evaluable: true,
        }
    }

    fn checked(self) -> CheckedF64 {
        CheckedF64 {
            lower: self.lower,
            upper: self.upper,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct ErrorSet {
    non_finite: bool,
    overflow: bool,
    underflow: bool,
    missing_certificate: bool,
}

impl ErrorSet {
    fn selected(self) -> Option<RayError> {
        if self.non_finite {
            Some(RayError::NonFiniteDerived)
        } else if self.overflow {
            Some(RayError::DerivedOverflow)
        } else if self.underflow {
            Some(RayError::DerivedUnderflow)
        } else {
            None
        }
    }

    fn record_nonfinite(&mut self, value: f64) -> bool {
        if value.is_nan() {
            self.non_finite = true;
            false
        } else if value.is_infinite() {
            self.overflow = true;
            false
        } else {
            true
        }
    }

    fn inspect_primary(&mut self, value: f64, exact_zero: Option<bool>) {
        if value.is_nan() {
            self.non_finite = true;
        } else if value.is_infinite() {
            self.overflow = true;
        } else if (value != 0.0 && value.abs() < f64::MIN_POSITIVE)
            || (value == 0.0 && exact_zero != Some(true))
        {
            self.underflow = true;
        }
    }

    fn inspect_bound(&mut self, value: f64) {
        let _ = self.record_nonfinite(value);
    }

    fn finish(
        &mut self,
        primary: f64,
        mut lower: f64,
        mut upper: f64,
        exact_zero: Option<bool>,
    ) -> Certificate {
        // Primärwert, untere Grenze, obere Grenze: diese Reihenfolge ist
        // verbindlich, auch wenn die öffentliche Auswahl später global erfolgt.
        self.inspect_primary(primary, exact_zero);
        self.inspect_bound(lower);
        self.inspect_bound(upper);
        let evaluable =
            primary.is_finite() && lower.is_finite() && upper.is_finite() && lower <= upper;
        if primary.is_finite() && lower.is_finite() && upper.is_finite() && lower > upper {
            self.missing_certificate = true;
        }
        if exact_zero == Some(true) && primary == 0.0 && evaluable {
            // Eine nachgewiesene exakte Null braucht keine künstliche Verbreiterung.
            lower = 0.0;
            upper = 0.0;
        }
        Certificate {
            primary,
            lower,
            upper,
            exact_zero,
            evaluable,
        }
    }

    fn unavailable(&mut self) -> Certificate {
        self.missing_certificate = true;
        Certificate {
            primary: f64::NAN,
            lower: f64::NAN,
            upper: f64::NAN,
            exact_zero: None,
            evaluable: false,
        }
    }

    fn abs(&mut self, value: f64) -> Certificate {
        let primary = value.abs();
        self.finish(primary, primary, primary, Some(value == 0.0))
    }

    fn add(&mut self, left: Certificate, right: Certificate) -> Certificate {
        if !left.evaluable || !right.evaluable {
            return self.unavailable();
        }
        let exact_zero = add_nonnegative_zero(left.exact_zero, right.exact_zero);
        let primary = left.primary + right.primary;
        let lower = next_down(left.lower + right.lower);
        let upper = next_up(left.upper + right.upper);
        self.finish(primary, lower, upper, exact_zero)
    }

    fn sub(
        &mut self,
        left: Certificate,
        right: Certificate,
        exact_zero: Option<bool>,
    ) -> Certificate {
        if !left.evaluable || !right.evaluable {
            return self.unavailable();
        }
        let primary = left.primary - right.primary;
        let lower = next_down(left.lower - right.upper);
        let upper = next_up(left.upper - right.lower);
        self.finish(primary, lower, upper, exact_zero)
    }

    fn mul(&mut self, left: Certificate, right: Certificate) -> Certificate {
        if !left.evaluable || !right.evaluable {
            return self.unavailable();
        }
        let exact_zero = mul_zero(left.exact_zero, right.exact_zero);
        let primary = left.primary * right.primary;
        let left_values = [left.lower, left.upper];
        let right_values = [right.lower, right.upper];
        let mut raw_products = [0.0; 4];
        let mut lower = f64::INFINITY;
        let mut finite = true;
        let mut index = 0;
        for left_value in left_values {
            for right_value in right_values {
                let product = left_value * right_value;
                raw_products[index] = product;
                finite &= self.record_nonfinite(product);
                lower = lower.min(next_down(product));
                index += 1;
            }
        }
        let mut upper = f64::NEG_INFINITY;
        for product in raw_products {
            let bound = next_up(product);
            finite &= self.record_nonfinite(bound);
            upper = upper.max(bound);
        }
        let result = self.finish(primary, lower, upper, exact_zero);
        Certificate {
            evaluable: result.evaluable && finite,
            ..result
        }
    }

    fn div(&mut self, left: Certificate, right: Certificate) -> Certificate {
        if !left.evaluable || !right.evaluable {
            return self.unavailable();
        }
        let exact_zero = if right.exact_zero == Some(false) {
            left.exact_zero
        } else {
            None
        };
        let primary = left.primary / right.primary;
        if right.lower <= 0.0 && right.upper >= 0.0 {
            self.inspect_primary(primary, exact_zero);
            self.overflow = true;
            return self.unavailable();
        }
        let left_values = [left.lower, left.upper];
        let right_values = [right.lower, right.upper];
        let mut raw_quotients = [0.0; 4];
        let mut lower = f64::INFINITY;
        let mut finite = true;
        let mut index = 0;
        for left_value in left_values {
            for right_value in right_values {
                let quotient = left_value / right_value;
                raw_quotients[index] = quotient;
                finite &= self.record_nonfinite(quotient);
                lower = lower.min(next_down(quotient));
                index += 1;
            }
        }
        let mut upper = f64::NEG_INFINITY;
        for quotient in raw_quotients {
            let bound = next_up(quotient);
            finite &= self.record_nonfinite(bound);
            upper = upper.max(bound);
        }
        let result = self.finish(primary, lower, upper, exact_zero);
        Certificate {
            evaluable: result.evaluable && finite,
            ..result
        }
    }

    fn sqrt_nonnegative(&mut self, value: Certificate) -> Certificate {
        if !value.evaluable {
            return self.unavailable();
        }
        let primary = value.primary.sqrt();
        // Die Summe der Quadrate ist exakt nichtnegativ. Eine allenfalls
        // negative äußere Intervallgrenze wird daher durch die bewiesene
        // mathematische Schranke null ersetzt, nicht durch Geometrie-Clamping.
        let lower = if value.lower <= 0.0 {
            0.0
        } else {
            next_down(value.lower.sqrt())
        };
        let upper = next_up(value.upper.sqrt());
        self.finish(primary, lower, upper, value.exact_zero)
    }

    fn require_positive(&mut self, value: Certificate) {
        if value.evaluable && value.lower <= 0.0 {
            self.underflow = true;
        }
    }
}

fn add_nonnegative_zero(left: Option<bool>, right: Option<bool>) -> Option<bool> {
    match (left, right) {
        (Some(true), Some(true)) => Some(true),
        (Some(false), _) | (_, Some(false)) => Some(false),
        _ => None,
    }
}

fn mul_zero(left: Option<bool>, right: Option<bool>) -> Option<bool> {
    match (left, right) {
        (Some(true), _) | (_, Some(true)) => Some(true),
        (Some(false), Some(false)) => Some(false),
        _ => None,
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

#[derive(Clone, Copy, Debug)]
struct ConstructorNumbers {
    norm: Certificate,
    normalized: [Certificate; 3],
}

fn constructor_scan(direction: [f64; 3]) -> (ErrorSet, ConstructorNumbers) {
    let mut errors = ErrorSet::default();
    let inputs = direction.map(Certificate::input);

    // (a) s, mit Komponentenscan X, Y, Z.
    let mut scale = errors.abs(direction[0]);
    for component in direction.iter().skip(1) {
        let value = errors.abs(*component);
        if value.primary > scale.primary {
            scale = value;
        }
    }
    scale.exact_zero = Some(false);
    errors.require_positive(scale);

    // (b) r_x, r_y, r_z.
    let mut scaled = [Certificate::input(0.0); 3];
    for axis in 0..3 {
        scaled[axis] = errors.div(inputs[axis], scale);
        scaled[axis].exact_zero = Some(direction[axis] == 0.0);
    }
    // (c) square_x, square_y, square_z.
    let mut squares = [Certificate::input(0.0); 3];
    for axis in 0..3 {
        squares[axis] = errors.mul(scaled[axis], scaled[axis]);
        squares[axis].exact_zero = scaled[axis].exact_zero;
    }
    // (d) sum_xy, danach sum.
    let sum_xy = errors.add(squares[0], squares[1]);
    let sum = errors.add(sum_xy, squares[2]);
    // (e) n, (f) N und (g) u_x, u_y, u_z.
    let n = errors.sqrt_nonnegative(sum);
    errors.require_positive(n);
    let norm = errors.mul(scale, n);
    errors.require_positive(norm);
    let mut normalized = [Certificate::input(0.0); 3];
    for axis in 0..3 {
        normalized[axis] = errors.div(scaled[axis], n);
    }
    (errors, ConstructorNumbers { norm, normalized })
}

fn exact_norm_squared(direction: [f64; 3]) -> Option<Rational> {
    let direction = direction.map(Rational::from_f64);
    direction[0]?
        .square()?
        .add(direction[1]?.square()?)?
        .add(direction[2]?.square()?)
}

fn exact_q(numerator: f64, origin: f64, direction: f64) -> Option<Rational> {
    Rational::from_f64(numerator)?
        .sub(Rational::from_f64(origin)?)?
        .div(Rational::from_f64(direction)?)
}

#[derive(Clone, Copy, Debug)]
struct QValue {
    certificate: Certificate,
    exact: Option<Rational>,
}

#[derive(Clone, Copy, Debug)]
struct TValue {
    certificate: Certificate,
    exact: Option<ExactT>,
}

impl TValue {
    fn input(value: f64) -> Self {
        Self {
            certificate: Certificate::input(value),
            exact: Rational::from_f64(value).map(ExactT::Rational),
        }
    }
}

fn compare_q(left: QValue, right: QValue) -> Option<Ordering> {
    if !left.certificate.evaluable || !right.certificate.evaluable {
        return None;
    }
    if let (Some(left_exact), Some(right_exact)) = (left.exact, right.exact)
        && let Some(ordering) = left_exact.cmp(right_exact)
    {
        return Some(ordering);
    }
    if left.certificate.upper < right.certificate.lower {
        Some(Ordering::Less)
    } else if left.certificate.lower > right.certificate.upper {
        Some(Ordering::Greater)
    } else {
        None
    }
}

fn compare_t(left: TValue, right: TValue) -> Option<Ordering> {
    if !left.certificate.evaluable || !right.certificate.evaluable {
        return None;
    }
    if let (Some(left_exact), Some(right_exact)) = (left.exact, right.exact)
        && let Some(ordering) = left_exact.cmp(right_exact)
    {
        return Some(ordering);
    }
    if left.certificate.upper < right.certificate.lower {
        Some(Ordering::Less)
    } else if left.certificate.lower > right.certificate.upper {
        Some(Ordering::Greater)
    } else {
        None
    }
}

fn select_max_q(errors: &mut ErrorSet, left: QValue, right: QValue) -> QValue {
    match compare_q(left, right) {
        Some(Ordering::Less) => right,
        Some(Ordering::Equal | Ordering::Greater) => left,
        None => QValue {
            certificate: errors.unavailable(),
            exact: None,
        },
    }
}

fn select_min_q(errors: &mut ErrorSet, left: QValue, right: QValue) -> QValue {
    match compare_q(left, right) {
        Some(Ordering::Greater) => right,
        Some(Ordering::Equal | Ordering::Less) => left,
        None => QValue {
            certificate: errors.unavailable(),
            exact: None,
        },
    }
}

fn select_max_t(errors: &mut ErrorSet, left: TValue, right: TValue) -> TValue {
    match compare_t(left, right) {
        Some(Ordering::Less) => right,
        Some(Ordering::Equal | Ordering::Greater) => left,
        None => TValue {
            certificate: errors.unavailable(),
            exact: None,
        },
    }
}

fn select_min_t(errors: &mut ErrorSet, left: TValue, right: TValue) -> TValue {
    match compare_t(left, right) {
        Some(Ordering::Greater) => right,
        Some(Ordering::Equal | Ordering::Less) => left,
        None => TValue {
            certificate: errors.unavailable(),
            exact: None,
        },
    }
}

impl Ray {
    pub fn new(origin: DVec3, direction: DVec3, min_t: f64, max_t: f64) -> Result<Self, RayError> {
        let origin_components = origin.to_array();
        let direction_components = direction.to_array();
        if !origin_components
            .iter()
            .chain(direction_components.iter())
            .all(|value| value.is_finite())
            || !min_t.is_finite()
            || !max_t.is_finite()
        {
            return Err(RayError::NonFiniteInput);
        }
        if direction_components.iter().all(|value| *value == 0.0) {
            return Err(RayError::ZeroDirection);
        }
        if min_t < 0.0 || max_t < min_t {
            return Err(RayError::InvalidTRange);
        }

        let (errors, numbers) = constructor_scan(direction_components);
        if let Some(error) = errors.selected() {
            return Err(error);
        }
        if errors.missing_certificate
            || !numbers.norm.evaluable
            || numbers.normalized.iter().any(|value| !value.evaluable)
        {
            return Err(RayError::InvariantViolation);
        }
        Ok(Self {
            origin,
            direction,
            min_t,
            max_t,
            norm: numbers.norm,
            normalized: numbers.normalized,
            norm_squared: exact_norm_squared(direction_components),
        })
    }

    pub fn from_muzzle(pose: &MuzzlePose, min_t: f64, max_t: f64) -> Result<Self, RayError> {
        Self::new(pose.position, pose.direction, min_t, max_t)
    }

    pub fn normalized_direction(&self) -> [CheckedF64; 3] {
        self.normalized.map(Certificate::checked)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IntervalKind {
    Empty,
    Point,
    Span,
}

#[derive(Clone, Copy, Debug)]
enum CertificateInterval<T> {
    Empty,
    Point(T, T),
    Span(T, T),
    Unknown,
}

impl<T> CertificateInterval<T> {
    fn kind(&self) -> Option<IntervalKind> {
        match self {
            Self::Empty => Some(IntervalKind::Empty),
            Self::Point(_, _) => Some(IntervalKind::Point),
            Self::Span(_, _) => Some(IntervalKind::Span),
            Self::Unknown => None,
        }
    }
}

type QInterval = CertificateInterval<QValue>;
type TInterval = CertificateInterval<TValue>;

fn start_position(origin: [f64; 3], minimum: [f64; 3], maximum: [f64; 3]) -> StartPosition {
    if (0..3).any(|axis| origin[axis] < minimum[axis] || origin[axis] > maximum[axis]) {
        return StartPosition::Outside;
    }
    if (0..3).all(|axis| minimum[axis] < origin[axis] && origin[axis] < maximum[axis]) {
        StartPosition::Inside
    } else {
        StartPosition::Boundary
    }
}

fn scan_raw_q(errors: &mut ErrorSet, ray: &Ray, aabb: &WorldAabb) -> QInterval {
    let origin = ray.origin.to_array();
    let direction = ray.direction.to_array();
    let minimum = aabb.min.to_array();
    let maximum = aabb.max.to_array();
    let mut enter: Option<QValue> = None;
    let mut exit: Option<QValue> = None;
    let mut parallel_outside = false;

    // Achsen ausnahmslos X, Y, Z; parallel-outside ist kein Early-out.
    for axis in 0..3 {
        if direction[axis] == 0.0 {
            if origin[axis] < minimum[axis] || origin[axis] > maximum[axis] {
                parallel_outside = true;
            }
            continue;
        }
        let numerator_min = errors.sub(
            Certificate::input(minimum[axis]),
            Certificate::input(origin[axis]),
            Some(minimum[axis] == origin[axis]),
        );
        let numerator_max = errors.sub(
            Certificate::input(maximum[axis]),
            Certificate::input(origin[axis]),
            Some(maximum[axis] == origin[axis]),
        );
        let first = QValue {
            certificate: errors.div(numerator_min, Certificate::input(direction[axis])),
            exact: exact_q(minimum[axis], origin[axis], direction[axis]),
        };
        let second = QValue {
            certificate: errors.div(numerator_max, Certificate::input(direction[axis])),
            exact: exact_q(maximum[axis], origin[axis], direction[axis]),
        };
        // Das Vorzeichen des exakten Nenners beweist die Achsenordnung.
        let (axis_enter, axis_exit) = if direction[axis] > 0.0 {
            (first, second)
        } else {
            (second, first)
        };
        enter = Some(match enter {
            None => axis_enter,
            Some(current) => select_max_q(errors, current, axis_enter),
        });
        exit = Some(match exit {
            None => axis_exit,
            Some(current) => select_min_q(errors, current, axis_exit),
        });
    }

    if parallel_outside {
        return CertificateInterval::Empty;
    }
    let (Some(enter), Some(exit)) = (enter, exit) else {
        return CertificateInterval::Unknown;
    };
    match compare_q(enter, exit) {
        Some(Ordering::Greater) => CertificateInterval::Empty,
        Some(Ordering::Equal) => CertificateInterval::Point(enter, exit),
        Some(Ordering::Less) => CertificateInterval::Span(enter, exit),
        None => CertificateInterval::Unknown,
    }
}

fn convert_q(errors: &mut ErrorSet, ray: &Ray, value: QValue) -> TValue {
    let exact = match (value.exact, ray.norm_squared) {
        (Some(q), Some(norm_squared)) => Some(ExactT::Root { q, norm_squared }),
        _ => None,
    };
    let certificate = if value.certificate.evaluable && ray.norm.evaluable {
        errors.mul(value.certificate, ray.norm)
    } else {
        errors.unavailable()
    };
    TValue { certificate, exact }
}

fn convert_raw_t(errors: &mut ErrorSet, ray: &Ray, raw: QInterval) -> TInterval {
    match raw {
        CertificateInterval::Empty => CertificateInterval::Empty,
        CertificateInterval::Unknown => CertificateInterval::Unknown,
        CertificateInterval::Point(enter, exit) => {
            // Auch bei einem Punkt werden E*N und danach X*N vollständig gescannt.
            let enter = convert_q(errors, ray, enter);
            let exit = convert_q(errors, ray, exit);
            if enter.certificate.evaluable && exit.certificate.evaluable {
                CertificateInterval::Point(enter, exit)
            } else {
                CertificateInterval::Unknown
            }
        }
        CertificateInterval::Span(enter, exit) => {
            let enter = convert_q(errors, ray, enter);
            let exit = convert_q(errors, ray, exit);
            if enter.certificate.evaluable && exit.certificate.evaluable {
                CertificateInterval::Span(enter, exit)
            } else {
                CertificateInterval::Unknown
            }
        }
    }
}

fn certify_accepted_order(enter: TValue, exit: TValue) -> TInterval {
    match compare_t(enter, exit) {
        Some(Ordering::Greater) => CertificateInterval::Empty,
        Some(Ordering::Equal) => CertificateInterval::Point(enter, exit),
        Some(Ordering::Less) => CertificateInterval::Span(enter, exit),
        None => CertificateInterval::Unknown,
    }
}

fn resolve_raw_point_accepted(
    enter: TValue,
    exit: TValue,
    minimum: TValue,
    maximum: TValue,
    generic: TInterval,
) -> TInterval {
    let point = enter;
    if compare_t(point, minimum) == Some(Ordering::Less)
        || compare_t(point, maximum) == Some(Ordering::Greater)
    {
        return CertificateInterval::Empty;
    }
    let at_least_minimum =
        compare_t(point, minimum).is_some_and(|ordering| ordering != Ordering::Less);
    let at_most_maximum =
        compare_t(point, maximum).is_some_and(|ordering| ordering != Ordering::Greater);
    let interval_fully_inside = point.certificate.evaluable
        && point.certificate.lower >= minimum.certificate.primary
        && point.certificate.upper <= maximum.certificate.primary;
    if (at_least_minimum && at_most_maximum) || interval_fully_inside {
        CertificateInterval::Point(enter, exit)
    } else {
        generic
    }
}

fn scan_accepted(errors: &mut ErrorSet, ray: &Ray, raw: TInterval) -> (TInterval, bool) {
    let (enter, exit, raw_kind) = match raw {
        CertificateInterval::Empty => {
            return (CertificateInterval::Empty, false);
        }
        CertificateInterval::Unknown => {
            return (CertificateInterval::Unknown, false);
        }
        CertificateInterval::Point(enter, exit) => (enter, exit, IntervalKind::Point),
        CertificateInterval::Span(enter, exit) => (enter, exit, IntervalKind::Span),
    };
    let minimum = TValue::input(ray.min_t);
    let maximum = TValue::input(ray.max_t);
    // Accepted Enter und Exit sind voneinander unabhängige Pflichtscans.
    let accepted_enter = select_max_t(errors, enter, minimum);
    let accepted_exit = select_min_t(errors, exit, maximum);
    let generic = certify_accepted_order(accepted_enter, accepted_exit);
    let resolved = match raw_kind {
        IntervalKind::Point => resolve_raw_point_accepted(enter, exit, minimum, maximum, generic),
        IntervalKind::Span if ray.min_t == ray.max_t => {
            let bound = TValue::input(ray.min_t);
            let contains_lower =
                compare_t(enter, bound).is_some_and(|ordering| ordering != Ordering::Greater);
            let contains_upper =
                compare_t(bound, exit).is_some_and(|ordering| ordering != Ordering::Greater);
            if contains_lower && contains_upper {
                CertificateInterval::Point(bound, bound)
            } else {
                generic
            }
        }
        IntervalKind::Span | IntervalKind::Empty => generic,
    };
    let invariant = match (generic.kind(), resolved.kind()) {
        (Some(left), Some(right)) => left != right,
        _ => false,
    };
    (resolved, invariant)
}

fn common_point(left: Certificate, right: Certificate) -> Option<CheckedF64> {
    if !left.evaluable || !right.evaluable {
        return None;
    }
    let lower = left.lower.max(right.lower);
    let upper = left.upper.min(right.upper);
    if lower.is_finite() && upper.is_finite() && lower <= upper {
        Some(CheckedF64 { lower, upper })
    } else {
        None
    }
}

fn public_t_interval(interval: &TInterval) -> Option<RayInterval> {
    match interval {
        CertificateInterval::Empty => Some(RayInterval::Empty),
        CertificateInterval::Point(enter, exit) => {
            common_point(enter.certificate, exit.certificate).map(RayInterval::Point)
        }
        CertificateInterval::Span(enter, exit) => Some(RayInterval::Span {
            enter: enter.certificate.checked(),
            exit: exit.certificate.checked(),
        }),
        CertificateInterval::Unknown => None,
    }
}

fn public_interval_valid(interval: &RayInterval) -> bool {
    let values: &[CheckedF64] = match interval {
        RayInterval::Empty => &[],
        RayInterval::Point(value) => core::slice::from_ref(value),
        RayInterval::Span { enter, exit } => {
            return [enter, exit].iter().all(|value| {
                value.lower.is_finite() && value.upper.is_finite() && value.lower <= value.upper
            });
        }
    };
    values.iter().all(|value| {
        value.lower.is_finite() && value.upper.is_finite() && value.lower <= value.upper
    })
}

pub fn intersect_ray_aabb(ray: &Ray, aabb: &WorldAabb) -> Result<RayOutcome, RayError> {
    let minimum = aabb.min.to_array();
    let maximum = aabb.max.to_array();
    if !minimum
        .iter()
        .chain(maximum.iter())
        .all(|value| value.is_finite())
    {
        return Err(RayError::NonFiniteInput);
    }
    if (0..3).any(|axis| minimum[axis] > maximum[axis]) {
        return Err(RayError::InvalidAabb);
    }
    let start = start_position(ray.origin.to_array(), minimum, maximum);

    let mut errors = ErrorSet::default();
    let raw_q = scan_raw_q(&mut errors, ray, aabb);
    let raw_t = convert_raw_t(&mut errors, ray, raw_q);
    let (accepted, invariant) = scan_accepted(&mut errors, ray, raw_t);

    // Erst nach dem totalen Scan werden Fehler, Invarianten und Zertifikate
    // in ihrer verbindlichen globalen Reihenfolge ausgewählt.
    if let Some(error) = errors.selected() {
        return Err(error);
    }
    let mut invariant = invariant;
    let raw_public = public_t_interval(&raw_t);
    let accepted_public = public_t_interval(&accepted);
    if (raw_t.kind().is_some() && raw_public.is_none())
        || (accepted.kind().is_some() && accepted_public.is_none())
        || raw_public
            .as_ref()
            .is_some_and(|interval| !public_interval_valid(interval))
        || accepted_public
            .as_ref()
            .is_some_and(|interval| !public_interval_valid(interval))
    {
        invariant = true;
    }
    // Auch ein beim öffentlichen Endpunktbau entdeckter Widerspruch hat
    // Vorrang vor beiden Unresolved-Varianten.
    if invariant {
        return Err(RayError::InvariantViolation);
    }
    let Some(raw_kind) = raw_t.kind() else {
        return Ok(RayOutcome::Unresolved(
            UnresolvedReason::RawIntervalCertificate,
        ));
    };
    let Some(accepted_kind) = accepted.kind() else {
        return Ok(RayOutcome::Unresolved(
            UnresolvedReason::AcceptedIntervalCertificate,
        ));
    };
    let (Some(raw), Some(accepted)) = (raw_public, accepted_public) else {
        return Err(RayError::InvariantViolation);
    };

    let slab = RaySlab {
        raw,
        accepted,
        start,
    };
    match (raw_kind, accepted_kind) {
        (IntervalKind::Empty, IntervalKind::Empty)
        | (IntervalKind::Point | IntervalKind::Span, IntervalKind::Empty) => {
            Ok(RayOutcome::Miss(slab))
        }
        (IntervalKind::Point, IntervalKind::Point) => Ok(RayOutcome::Tangency(slab)),
        (IntervalKind::Span, IntervalKind::Point | IntervalKind::Span) => Ok(RayOutcome::Hit(slab)),
        _ => Err(RayError::InvariantViolation),
    }
}

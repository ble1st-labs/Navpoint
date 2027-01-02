//! Headless Ray-V0 tests with a test-local exact rational/algebraic oracle.
//!
//! No production geometry or certificate helper is used by the oracle.  The
//! arbitrary-precision integer below exists only because no dependency may be
//! added for exact binary-f64 rational arithmetic.

use std::cmp::Ordering;

use bevy_math::DVec3;
use navpoint_simulation::muzzle_contract_v0::MuzzlePose;
use navpoint_simulation::muzzle_ray_v0::{
    CheckedF64, Ray, RayError, RayInterval, RayOutcome, RaySlab, StartPosition, UnresolvedReason,
    WorldAabb, intersect_ray_aabb,
};

#[derive(Clone, Debug, Eq, PartialEq)]
struct BigInt {
    negative: bool,
    limbs: Vec<u32>,
}

impl BigInt {
    fn zero() -> Self {
        Self {
            negative: false,
            limbs: Vec::new(),
        }
    }

    fn one() -> Self {
        Self::from_u64(1)
    }

    fn from_u64(value: u64) -> Self {
        let mut result = Self {
            negative: false,
            limbs: vec![value as u32, (value >> 32) as u32],
        };
        result.normalize();
        result
    }

    fn from_i64(value: i64) -> Self {
        let mut result = Self::from_u64(value.unsigned_abs());
        result.negative = value < 0 && !result.is_zero();
        result
    }

    fn from_magnitude(negative: bool, magnitude: Self) -> Self {
        let mut result = magnitude;
        result.negative = negative && !result.is_zero();
        result
    }

    fn normalize(&mut self) {
        while self.limbs.last() == Some(&0) {
            self.limbs.pop();
        }
        if self.limbs.is_empty() {
            self.negative = false;
        }
    }

    fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }

    fn abs(&self) -> Self {
        Self::from_magnitude(false, self.clone())
    }

    fn negated(&self) -> Self {
        Self::from_magnitude(!self.negative, self.clone())
    }

    fn cmp_abs(&self, other: &Self) -> Ordering {
        match self.limbs.len().cmp(&other.limbs.len()) {
            Ordering::Equal => self.limbs.iter().rev().cmp(other.limbs.iter().rev()),
            ordering => ordering,
        }
    }

    fn add_abs(&self, other: &Self) -> Self {
        let length = self.limbs.len().max(other.limbs.len());
        let mut limbs = Vec::with_capacity(length + 1);
        let mut carry = 0_u64;
        for index in 0..length {
            let value = self.limbs.get(index).copied().unwrap_or(0) as u64
                + other.limbs.get(index).copied().unwrap_or(0) as u64
                + carry;
            limbs.push(value as u32);
            carry = value >> 32;
        }
        if carry != 0 {
            limbs.push(carry as u32);
        }
        let mut result = Self {
            negative: false,
            limbs,
        };
        result.normalize();
        result
    }

    /// Subtracts magnitudes; `self >= other` is a precondition.
    fn sub_abs(&self, other: &Self) -> Self {
        debug_assert!(self.cmp_abs(other) != Ordering::Less);
        let mut limbs = Vec::with_capacity(self.limbs.len());
        let mut borrow = 0_i64;
        for (index, &limb) in self.limbs.iter().enumerate() {
            let mut value =
                limb as i64 - other.limbs.get(index).copied().unwrap_or(0) as i64 - borrow;
            if value < 0 {
                value += 1_i64 << 32;
                borrow = 1;
            } else {
                borrow = 0;
            }
            limbs.push(value as u32);
        }
        debug_assert_eq!(borrow, 0);
        let mut result = Self {
            negative: false,
            limbs,
        };
        result.normalize();
        result
    }

    fn add(&self, other: &Self) -> Self {
        if self.is_zero() {
            return other.clone();
        }
        if other.is_zero() {
            return self.clone();
        }
        if self.negative == other.negative {
            return Self::from_magnitude(self.negative, self.add_abs(other));
        }
        match self.cmp_abs(other) {
            Ordering::Equal => Self::zero(),
            Ordering::Greater => Self::from_magnitude(self.negative, self.sub_abs(other)),
            Ordering::Less => Self::from_magnitude(other.negative, other.sub_abs(self)),
        }
    }

    fn mul(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::zero();
        }
        let mut limbs = vec![0_u32; self.limbs.len() + other.limbs.len()];
        for (i, &left) in self.limbs.iter().enumerate() {
            let mut carry = 0_u64;
            for (j, &right) in other.limbs.iter().enumerate() {
                let index = i + j;
                let value = limbs[index] as u64 + left as u64 * right as u64 + carry;
                limbs[index] = value as u32;
                carry = value >> 32;
            }
            let mut index = i + other.limbs.len();
            while carry != 0 {
                let value = limbs[index] as u64 + carry;
                limbs[index] = value as u32;
                carry = value >> 32;
                index += 1;
            }
        }
        let mut result = Self {
            negative: self.negative != other.negative,
            limbs,
        };
        result.normalize();
        result
    }

    fn shl_bits(&self, shift: usize) -> Self {
        if self.is_zero() {
            return Self::zero();
        }
        let word_shift = shift / 32;
        let bit_shift = shift % 32;
        let mut limbs = vec![0_u32; word_shift + self.limbs.len() + 1];
        let mut carry = 0_u64;
        for (index, &limb) in self.limbs.iter().enumerate() {
            let value = ((limb as u64) << bit_shift) | carry;
            limbs[index + word_shift] = value as u32;
            carry = value >> 32;
        }
        limbs[word_shift + self.limbs.len()] = carry as u32;
        let mut result = Self {
            negative: self.negative,
            limbs,
        };
        result.normalize();
        result
    }

    fn shr_bits(&self, shift: usize) -> Self {
        let word_shift = shift / 32;
        let bit_shift = shift % 32;
        if self.is_zero() || word_shift >= self.limbs.len() {
            return Self::zero();
        }
        let length = self.limbs.len() - word_shift;
        let mut limbs = vec![0_u32; length];
        for (index, limb) in limbs.iter_mut().enumerate() {
            let source = index + word_shift;
            let low = (self.limbs[source] as u64) >> bit_shift;
            let high = if bit_shift != 0 && source + 1 < self.limbs.len() {
                (self.limbs[source + 1] as u64) << (32 - bit_shift)
            } else {
                0
            };
            *limb = (low | high) as u32;
        }
        let mut result = Self {
            negative: self.negative,
            limbs,
        };
        result.normalize();
        result
    }

    fn trailing_zeros(&self) -> usize {
        for (index, &limb) in self.limbs.iter().enumerate() {
            if limb != 0 {
                return index * 32 + limb.trailing_zeros() as usize;
            }
        }
        0
    }

    fn bit_len(&self) -> usize {
        self.limbs.last().map_or(0, |limb| {
            (self.limbs.len() - 1) * 32 + (32 - limb.leading_zeros() as usize)
        })
    }

    fn bit(&self, index: usize) -> bool {
        self.limbs
            .get(index / 32)
            .is_some_and(|limb| limb & (1_u32 << (index % 32)) != 0)
    }

    fn set_bit(&mut self, index: usize) {
        let limb = index / 32;
        if self.limbs.len() <= limb {
            self.limbs.resize(limb + 1, 0);
        }
        self.limbs[limb] |= 1_u32 << (index % 32);
    }

    /// Positive bitwise long division. Test-oracle sizes are small enough that
    /// this deliberately simple implementation is preferable to unsafe code.
    fn div_mod_positive(&self, divisor: &Self) -> (Self, Self) {
        assert!(!self.negative && !divisor.negative && !divisor.is_zero());
        let mut quotient = Self::zero();
        let mut remainder = Self::zero();
        for index in (0..self.bit_len()).rev() {
            remainder = remainder.shl_bits(1);
            if self.bit(index) {
                remainder.set_bit(0);
            }
            if remainder.cmp_abs(divisor) != Ordering::Less {
                remainder = remainder.sub_abs(divisor);
                quotient.set_bit(index);
            }
        }
        quotient.normalize();
        remainder.normalize();
        (quotient, remainder)
    }

    fn div_exact_positive(&self, divisor: &Self) -> Self {
        let (quotient, remainder) = self.div_mod_positive(divisor);
        assert!(remainder.is_zero(), "inexact test-oracle division");
        quotient
    }

    fn gcd(&self, other: &Self) -> Self {
        let mut left = self.abs();
        let mut right = other.abs();
        if left.is_zero() {
            return right;
        }
        if right.is_zero() {
            return left;
        }
        let common_twos = left.trailing_zeros().min(right.trailing_zeros());
        left = left.shr_bits(left.trailing_zeros());
        right = right.shr_bits(right.trailing_zeros());
        while left != right {
            if left.cmp_abs(&right) == Ordering::Greater {
                left = left.sub_abs(&right);
                left = left.shr_bits(left.trailing_zeros());
            } else {
                right = right.sub_abs(&left);
                right = right.shr_bits(right.trailing_zeros());
            }
        }
        left.shl_bits(common_twos)
    }

    fn integer_sqrt(&self) -> Self {
        assert!(!self.negative);
        if self.cmp_abs(&Self::from_u64(2)) == Ordering::Less {
            return self.clone();
        }
        let mut estimate = Self::one().shl_bits(self.bit_len().div_ceil(2));
        loop {
            let quotient = self.div_mod_positive(&estimate).0;
            let next = estimate.add(&quotient).shr_bits(1);
            if next.cmp_abs(&estimate) != Ordering::Less {
                return estimate;
            }
            estimate = next;
        }
    }

    fn is_perfect_square(&self) -> bool {
        if self.negative {
            return false;
        }
        let root = self.integer_sqrt();
        root.mul(&root) == *self
    }
}

impl Ord for BigInt {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.negative, other.negative) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => self.cmp_abs(other),
            (true, true) => self.cmp_abs(other).reverse(),
        }
    }
}

impl PartialOrd for BigInt {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Debug)]
struct Fraction {
    numerator: BigInt,
    denominator: BigInt,
}

impl Fraction {
    fn new(numerator: BigInt, denominator: BigInt) -> Self {
        assert!(!denominator.is_zero());
        let negative = numerator.negative != denominator.negative;
        let numerator_magnitude = numerator.abs();
        let denominator_magnitude = denominator.abs();
        let divisor = numerator_magnitude.gcd(&denominator_magnitude);
        let numerator_magnitude = if divisor.is_zero() {
            numerator_magnitude
        } else {
            numerator_magnitude.div_exact_positive(&divisor)
        };
        let denominator_magnitude = denominator_magnitude.div_exact_positive(&divisor);
        Self {
            numerator: BigInt::from_magnitude(negative, numerator_magnitude),
            denominator: denominator_magnitude,
        }
    }

    fn zero() -> Self {
        Self::from_i64(0)
    }

    fn one() -> Self {
        Self::from_i64(1)
    }

    fn from_i64(value: i64) -> Self {
        Self {
            numerator: BigInt::from_i64(value),
            denominator: BigInt::one(),
        }
    }

    fn from_f64(value: f64) -> Self {
        assert!(value.is_finite());
        let bits = value.to_bits();
        let negative = bits >> 63 != 0;
        let exponent = ((bits >> 52) & 0x7ff) as i32;
        let fraction = bits & ((1_u64 << 52) - 1);
        if exponent == 0 && fraction == 0 {
            return Self::zero();
        }
        let (significand, binary_exponent) = if exponent == 0 {
            (fraction, -1074)
        } else {
            (fraction | (1_u64 << 52), exponent - 1023 - 52)
        };
        let mut numerator = BigInt::from_u64(significand);
        numerator.negative = negative;
        let denominator = if binary_exponent >= 0 {
            numerator = numerator.shl_bits(binary_exponent as usize);
            BigInt::one()
        } else {
            BigInt::one().shl_bits((-binary_exponent) as usize)
        };
        Self::new(numerator, denominator)
    }

    fn add(&self, other: &Self) -> Self {
        Self::new(
            self.numerator
                .mul(&other.denominator)
                .add(&other.numerator.mul(&self.denominator)),
            self.denominator.mul(&other.denominator),
        )
    }

    fn sub(&self, other: &Self) -> Self {
        self.add(&other.negated())
    }

    fn negated(&self) -> Self {
        Self::new(self.numerator.negated(), self.denominator.clone())
    }

    fn mul(&self, other: &Self) -> Self {
        Self::new(
            self.numerator.mul(&other.numerator),
            self.denominator.mul(&other.denominator),
        )
    }

    fn div(&self, other: &Self) -> Self {
        Self::new(
            self.numerator.mul(&other.denominator),
            self.denominator.mul(&other.numerator),
        )
    }

    fn square(&self) -> Self {
        self.mul(self)
    }

    fn sign(&self) -> i8 {
        if self.numerator.is_zero() {
            0
        } else if self.numerator.negative {
            -1
        } else {
            1
        }
    }

    fn cmp(&self, other: &Self) -> Ordering {
        self.numerator
            .mul(&other.denominator)
            .cmp(&other.numerator.mul(&self.denominator))
    }

    fn is_rational_square(&self) -> bool {
        self.sign() >= 0
            && self.numerator.is_perfect_square()
            && self.denominator.is_perfect_square()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum IntervalCard {
    Empty,
    Point,
    Span,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ExactOutcome {
    Hit,
    Miss,
    Tangency,
}

#[derive(Clone, Debug)]
enum ExactT {
    Rational(Fraction),
    Root { q: Fraction, norm_squared: Fraction },
}

impl ExactT {
    fn rational(value: f64) -> Self {
        Self::Rational(Fraction::from_f64(value))
    }

    fn root(q: Fraction, norm_squared: &Fraction) -> Self {
        Self::Root {
            q,
            norm_squared: norm_squared.clone(),
        }
    }

    fn sign(&self) -> i8 {
        match self {
            Self::Rational(value) => value.sign(),
            Self::Root { q, .. } => q.sign(),
        }
    }

    fn squared(&self) -> Fraction {
        match self {
            Self::Rational(value) => value.square(),
            Self::Root { q, norm_squared } => q.square().mul(norm_squared),
        }
    }

    fn cmp(&self, other: &Self) -> Ordering {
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
            ) if left_s.cmp(right_s) == Ordering::Equal => left_q.cmp(right_q),
            (Self::Root { .. }, Self::Root { .. }) => compare_by_sign_and_square(self, other),
            (Self::Root { .. }, Self::Rational(_)) => compare_by_sign_and_square(self, other),
            (Self::Rational(_), Self::Root { .. }) => {
                compare_by_sign_and_square(other, self).reverse()
            }
        }
    }
}

fn compare_by_sign_and_square(left: &ExactT, right: &ExactT) -> Ordering {
    let left_sign = left.sign();
    let right_sign = right.sign();
    match left_sign.cmp(&right_sign) {
        Ordering::Equal if left_sign == 0 => Ordering::Equal,
        Ordering::Equal => {
            let ordering = left.squared().cmp(&right.squared());
            if left_sign < 0 {
                ordering.reverse()
            } else {
                ordering
            }
        }
        ordering => ordering,
    }
}

#[derive(Clone, Debug)]
struct ExactInterval {
    card: IntervalCard,
    enter: Option<ExactT>,
    exit: Option<ExactT>,
}

impl ExactInterval {
    fn empty() -> Self {
        Self {
            card: IntervalCard::Empty,
            enter: None,
            exit: None,
        }
    }

    fn point(value: ExactT) -> Self {
        Self {
            card: IntervalCard::Point,
            enter: Some(value),
            exit: None,
        }
    }

    fn span(enter: ExactT, exit: ExactT) -> Self {
        Self {
            card: IntervalCard::Span,
            enter: Some(enter),
            exit: Some(exit),
        }
    }
}

#[derive(Clone, Debug)]
struct ExactGeometry {
    raw: ExactInterval,
    accepted: ExactInterval,
    outcome: ExactOutcome,
    start: StartPosition,
}

#[derive(Clone, Copy, Debug)]
struct Fixture {
    origin: [f64; 3],
    direction: [f64; 3],
    min_t: f64,
    max_t: f64,
    aabb_min: [f64; 3],
    aabb_max: [f64; 3],
}

impl Fixture {
    fn new(
        origin: [f64; 3],
        direction: [f64; 3],
        min_t: f64,
        max_t: f64,
        aabb_min: [f64; 3],
        aabb_max: [f64; 3],
    ) -> Self {
        Self {
            origin,
            direction,
            min_t,
            max_t,
            aabb_min,
            aabb_max,
        }
    }

    fn ray(&self) -> Result<Ray, RayError> {
        Ray::new(
            DVec3::from_array(self.origin),
            DVec3::from_array(self.direction),
            self.min_t,
            self.max_t,
        )
    }

    fn aabb(&self) -> WorldAabb {
        WorldAabb {
            min: DVec3::from_array(self.aabb_min),
            max: DVec3::from_array(self.aabb_max),
        }
    }

    fn intersect(&self) -> Result<RayOutcome, RayError> {
        let ray = self.ray()?;
        intersect_ray_aabb(&ray, &self.aabb())
    }
}

fn exact_start(fixture: &Fixture) -> StartPosition {
    let outside = (0..3).any(|axis| {
        fixture.origin[axis] < fixture.aabb_min[axis]
            || fixture.origin[axis] > fixture.aabb_max[axis]
    });
    if outside {
        return StartPosition::Outside;
    }
    let inside = (0..3).all(|axis| {
        fixture.aabb_min[axis] < fixture.origin[axis]
            && fixture.origin[axis] < fixture.aabb_max[axis]
    });
    if inside {
        StartPosition::Inside
    } else {
        StartPosition::Boundary
    }
}

/// Exact geometry oracle. `norm_squared` is never square-rooted or approximated.
fn exact_geometry(fixture: &Fixture) -> ExactGeometry {
    let origin = fixture.origin.map(Fraction::from_f64);
    let direction = fixture.direction.map(Fraction::from_f64);
    let box_min = fixture.aabb_min.map(Fraction::from_f64);
    let box_max = fixture.aabb_max.map(Fraction::from_f64);
    let norm_squared = direction[0]
        .square()
        .add(&direction[1].square())
        .add(&direction[2].square());
    assert!(norm_squared.sign() > 0);

    let mut enter: Option<Fraction> = None;
    let mut exit: Option<Fraction> = None;
    let mut parallel_outside = false;
    for axis in 0..3 {
        if fixture.direction[axis] == 0.0 {
            if fixture.origin[axis] < fixture.aabb_min[axis]
                || fixture.origin[axis] > fixture.aabb_max[axis]
            {
                parallel_outside = true;
            }
            continue;
        }
        let first = box_min[axis].sub(&origin[axis]).div(&direction[axis]);
        let second = box_max[axis].sub(&origin[axis]).div(&direction[axis]);
        let (axis_enter, axis_exit) = if first.cmp(&second) == Ordering::Greater {
            (second, first)
        } else {
            (first, second)
        };
        enter = Some(match enter {
            None => axis_enter.clone(),
            Some(current) if current.cmp(&axis_enter) == Ordering::Less => axis_enter.clone(),
            Some(current) => current,
        });
        exit = Some(match exit {
            None => axis_exit.clone(),
            Some(current) if current.cmp(&axis_exit) == Ordering::Greater => axis_exit.clone(),
            Some(current) => current,
        });
    }

    let raw = if parallel_outside {
        ExactInterval::empty()
    } else {
        let enter = enter.expect("a nonzero direction has a nonparallel axis");
        let exit = exit.expect("a nonzero direction has a nonparallel axis");
        match enter.cmp(&exit) {
            Ordering::Greater => ExactInterval::empty(),
            Ordering::Equal => ExactInterval::point(ExactT::root(enter, &norm_squared)),
            Ordering::Less => ExactInterval::span(
                ExactT::root(enter, &norm_squared),
                ExactT::root(exit, &norm_squared),
            ),
        }
    };

    let minimum = ExactT::rational(fixture.min_t);
    let maximum = ExactT::rational(fixture.max_t);
    let accepted = match raw.card {
        IntervalCard::Empty => ExactInterval::empty(),
        IntervalCard::Point => {
            let point = raw.enter.as_ref().expect("exact point endpoint");
            if point.cmp(&minimum) == Ordering::Less || point.cmp(&maximum) == Ordering::Greater {
                ExactInterval::empty()
            } else {
                ExactInterval::point(point.clone())
            }
        }
        IntervalCard::Span => {
            let raw_enter = raw.enter.as_ref().expect("exact raw enter");
            let raw_exit = raw.exit.as_ref().expect("exact raw exit");
            let accepted_enter = if raw_enter.cmp(&minimum) == Ordering::Less {
                minimum
            } else {
                raw_enter.clone()
            };
            let accepted_exit = if raw_exit.cmp(&maximum) == Ordering::Greater {
                maximum
            } else {
                raw_exit.clone()
            };
            match accepted_enter.cmp(&accepted_exit) {
                Ordering::Greater => ExactInterval::empty(),
                Ordering::Equal => ExactInterval::point(accepted_enter),
                Ordering::Less => ExactInterval::span(accepted_enter, accepted_exit),
            }
        }
    };

    let outcome = match (raw.card, accepted.card) {
        (IntervalCard::Empty, IntervalCard::Empty)
        | (IntervalCard::Point | IntervalCard::Span, IntervalCard::Empty) => ExactOutcome::Miss,
        (IntervalCard::Point, IntervalCard::Point) => ExactOutcome::Tangency,
        (IntervalCard::Span, IntervalCard::Point | IntervalCard::Span) => ExactOutcome::Hit,
        _ => panic!("contradictory exact oracle cardinality"),
    };
    ExactGeometry {
        raw,
        accepted,
        outcome,
        start: exact_start(fixture),
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct ErrorFlags {
    non_finite: bool,
    overflow: bool,
    underflow: bool,
}

impl ErrorFlags {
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
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LocalCategory {
    NonFinite,
    Overflow,
    Underflow,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LocalError {
    operation: String,
    category: LocalCategory,
}

#[derive(Debug, Default)]
struct DerivedScan {
    errors: ErrorFlags,
    missing_certificate: bool,
    locals: Vec<LocalError>,
}

impl DerivedScan {
    fn record(&mut self, operation: &str, category: LocalCategory) {
        match category {
            LocalCategory::NonFinite => self.errors.non_finite = true,
            LocalCategory::Overflow => self.errors.overflow = true,
            LocalCategory::Underflow => self.errors.underflow = true,
        }
        self.locals.push(LocalError {
            operation: operation.to_owned(),
            category,
        });
    }

    fn inspect_primary(&mut self, operation: &str, value: f64, exact_zero: Option<bool>) {
        if value.is_nan() {
            self.record(operation, LocalCategory::NonFinite);
        } else if value.is_infinite() {
            self.record(operation, LocalCategory::Overflow);
        } else if (value != 0.0 && value.abs() < f64::MIN_POSITIVE)
            || (value == 0.0 && exact_zero != Some(true))
        {
            self.record(operation, LocalCategory::Underflow);
        }
    }

    fn inspect_bound(&mut self, operation: &str, value: f64) {
        if value.is_nan() {
            self.record(operation, LocalCategory::NonFinite);
        } else if value.is_infinite() {
            self.record(operation, LocalCategory::Overflow);
        }
    }

    fn inspect_candidate(&mut self, operation: &str, value: f64) -> bool {
        if value.is_nan() {
            self.record(operation, LocalCategory::NonFinite);
            false
        } else if value.is_infinite() {
            self.record(operation, LocalCategory::Overflow);
            false
        } else {
            true
        }
    }

    fn finish(
        &mut self,
        operation: &str,
        primary: f64,
        mut lower: f64,
        mut upper: f64,
        exact_zero: Option<bool>,
    ) -> ScanNum {
        self.inspect_primary(operation, primary, exact_zero);
        self.inspect_bound(operation, lower);
        self.inspect_bound(operation, upper);
        let evaluable =
            primary.is_finite() && lower.is_finite() && upper.is_finite() && lower <= upper;
        if primary.is_finite() && lower.is_finite() && upper.is_finite() && lower > upper {
            self.missing_certificate = true;
        }
        if exact_zero == Some(true) && primary == 0.0 && evaluable {
            lower = 0.0;
            upper = 0.0;
        }
        ScanNum {
            primary,
            lower,
            upper,
            exact_zero,
            evaluable,
        }
    }

    fn unavailable(&mut self) -> ScanNum {
        self.missing_certificate = true;
        ScanNum {
            primary: f64::NAN,
            lower: f64::NAN,
            upper: f64::NAN,
            exact_zero: None,
            evaluable: false,
        }
    }

    fn abs(&mut self, operation: &str, value: f64) -> ScanNum {
        let primary = value.abs();
        self.finish(operation, primary, primary, primary, Some(value == 0.0))
    }

    fn add(&mut self, operation: &str, left: ScanNum, right: ScanNum) -> ScanNum {
        if !left.evaluable || !right.evaluable {
            return self.unavailable();
        }
        let exact_zero = add_nonnegative_zero(left.exact_zero, right.exact_zero);
        let primary = left.primary + right.primary;
        let lower = next_down(left.lower + right.lower);
        let upper = next_up(left.upper + right.upper);
        self.finish(operation, primary, lower, upper, exact_zero)
    }

    fn sub(
        &mut self,
        operation: &str,
        left: ScanNum,
        right: ScanNum,
        exact_zero: Option<bool>,
    ) -> ScanNum {
        if !left.evaluable || !right.evaluable {
            return self.unavailable();
        }
        let primary = left.primary - right.primary;
        let lower = next_down(left.lower - right.upper);
        let upper = next_up(left.upper - right.lower);
        self.finish(operation, primary, lower, upper, exact_zero)
    }

    fn mul(&mut self, operation: &str, left: ScanNum, right: ScanNum) -> ScanNum {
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
                finite &= self.inspect_candidate(operation, product);
                lower = lower.min(next_down(product));
                index += 1;
            }
        }
        let mut upper = f64::NEG_INFINITY;
        for product in raw_products {
            let bound = next_up(product);
            finite &= self.inspect_candidate(operation, bound);
            upper = upper.max(bound);
        }
        let result = self.finish(operation, primary, lower, upper, exact_zero);
        ScanNum {
            evaluable: result.evaluable && finite,
            ..result
        }
    }

    fn div(&mut self, operation: &str, left: ScanNum, right: ScanNum) -> ScanNum {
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
            self.inspect_primary(operation, primary, exact_zero);
            self.record(operation, LocalCategory::Overflow);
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
                finite &= self.inspect_candidate(operation, quotient);
                lower = lower.min(next_down(quotient));
                index += 1;
            }
        }
        let mut upper = f64::NEG_INFINITY;
        for quotient in raw_quotients {
            let bound = next_up(quotient);
            finite &= self.inspect_candidate(operation, bound);
            upper = upper.max(bound);
        }
        let result = self.finish(operation, primary, lower, upper, exact_zero);
        ScanNum {
            evaluable: result.evaluable && finite,
            ..result
        }
    }

    fn sqrt_nonnegative(&mut self, operation: &str, value: ScanNum) -> ScanNum {
        if !value.evaluable {
            return self.unavailable();
        }
        let primary = value.primary.sqrt();
        let lower = if value.lower <= 0.0 {
            0.0
        } else {
            next_down(value.lower.sqrt())
        };
        let upper = next_up(value.upper.sqrt());
        self.finish(operation, primary, lower, upper, value.exact_zero)
    }

    fn require_positive(&mut self, operation: &str, value: ScanNum) {
        if value.evaluable && value.lower <= 0.0 {
            self.record(operation, LocalCategory::Underflow);
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct ScanNum {
    primary: f64,
    lower: f64,
    upper: f64,
    exact_zero: Option<bool>,
    evaluable: bool,
}

impl ScanNum {
    fn input(value: f64) -> Self {
        Self {
            primary: value,
            lower: value,
            upper: value,
            exact_zero: Some(value == 0.0),
            evaluable: true,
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
    norm: ScanNum,
}

fn constructor_scan(direction: [f64; 3]) -> (DerivedScan, ConstructorNumbers) {
    let mut scan = DerivedScan::default();
    let inputs = direction.map(ScanNum::input);
    let mut scale = scan.abs("abs_x", direction[0]);
    for (axis, name) in [(1, "abs_y"), (2, "abs_z")] {
        let value = scan.abs(name, direction[axis]);
        if value.primary > scale.primary {
            scale = value;
        }
    }
    scale.exact_zero = Some(false);
    scan.require_positive("s_positive", scale);

    let mut scaled = [ScanNum::input(0.0); 3];
    for axis in 0..3 {
        scaled[axis] = scan.div(&format!("r_{axis}"), inputs[axis], scale);
        scaled[axis].exact_zero = Some(direction[axis] == 0.0);
    }
    let mut squares = [ScanNum::input(0.0); 3];
    for axis in 0..3 {
        squares[axis] = scan.mul(&format!("square_{axis}"), scaled[axis], scaled[axis]);
        squares[axis].exact_zero = scaled[axis].exact_zero;
    }
    let sum_xy = scan.add("sum_xy", squares[0], squares[1]);
    let sum = scan.add("sum", sum_xy, squares[2]);
    let n = scan.sqrt_nonnegative("n", sum);
    scan.require_positive("n_positive", n);
    let norm = scan.mul("N", scale, n);
    scan.require_positive("N_positive", norm);
    for (axis, component) in scaled.iter().enumerate() {
        let _ = scan.div(&format!("u_{axis}"), *component, n);
    }
    (scan, ConstructorNumbers { norm })
}

#[derive(Clone, Debug)]
struct ScanQ {
    number: ScanNum,
    exact: Fraction,
}

fn select_max_q(left: ScanQ, right: ScanQ) -> ScanQ {
    if left.exact.cmp(&right.exact) == Ordering::Less {
        right
    } else {
        left
    }
}

fn select_min_q(left: ScanQ, right: ScanQ) -> ScanQ {
    if left.exact.cmp(&right.exact) == Ordering::Greater {
        right
    } else {
        left
    }
}

#[allow(clippy::too_many_lines)]
fn intersection_scan(fixture: &Fixture, constructor: ConstructorNumbers) -> DerivedScan {
    let mut scan = DerivedScan::default();
    let origin = fixture.origin.map(ScanNum::input);
    let direction = fixture.direction.map(ScanNum::input);
    let box_min = fixture.aabb_min.map(ScanNum::input);
    let box_max = fixture.aabb_max.map(ScanNum::input);
    let exact_origin = fixture.origin.map(Fraction::from_f64);
    let exact_direction = fixture.direction.map(Fraction::from_f64);
    let exact_min = fixture.aabb_min.map(Fraction::from_f64);
    let exact_max = fixture.aabb_max.map(Fraction::from_f64);
    let norm_squared = exact_direction[0]
        .square()
        .add(&exact_direction[1].square())
        .add(&exact_direction[2].square());

    let mut enter: Option<ScanQ> = None;
    let mut exit: Option<ScanQ> = None;
    let mut parallel_outside = false;
    for axis in 0..3 {
        if fixture.direction[axis] == 0.0 {
            if fixture.origin[axis] < fixture.aabb_min[axis]
                || fixture.origin[axis] > fixture.aabb_max[axis]
            {
                parallel_outside = true;
            }
            continue;
        }
        let numerator_min = scan.sub(
            &format!("axis{axis}_num_min"),
            box_min[axis],
            origin[axis],
            Some(fixture.aabb_min[axis] == fixture.origin[axis]),
        );
        let numerator_max = scan.sub(
            &format!("axis{axis}_num_max"),
            box_max[axis],
            origin[axis],
            Some(fixture.aabb_max[axis] == fixture.origin[axis]),
        );
        let first = scan.div(&format!("axis{axis}_a"), numerator_min, direction[axis]);
        let second = scan.div(&format!("axis{axis}_b"), numerator_max, direction[axis]);
        let exact_first = exact_min[axis]
            .sub(&exact_origin[axis])
            .div(&exact_direction[axis]);
        let exact_second = exact_max[axis]
            .sub(&exact_origin[axis])
            .div(&exact_direction[axis]);
        let (axis_enter, axis_exit) = if exact_first.cmp(&exact_second) == Ordering::Greater {
            (
                ScanQ {
                    number: second,
                    exact: exact_second,
                },
                ScanQ {
                    number: first,
                    exact: exact_first,
                },
            )
        } else {
            (
                ScanQ {
                    number: first,
                    exact: exact_first,
                },
                ScanQ {
                    number: second,
                    exact: exact_second,
                },
            )
        };
        enter = Some(match enter {
            None => axis_enter,
            Some(current) => select_max_q(current, axis_enter),
        });
        exit = Some(match exit {
            None => axis_exit,
            Some(current) => select_min_q(current, axis_exit),
        });
    }

    if parallel_outside {
        return scan;
    }
    let (Some(enter), Some(exit)) = (enter, exit) else {
        scan.missing_certificate = true;
        return scan;
    };
    if enter.exact.cmp(&exit.exact) == Ordering::Greater {
        return scan;
    }

    let enter_t = scan.mul("E*N", enter.number, constructor.norm);
    let exit_t = scan.mul("X*N", exit.number, constructor.norm);
    let exact_enter = ExactT::root(enter.exact, &norm_squared);
    let exact_exit = ExactT::root(exit.exact, &norm_squared);
    let minimum = ExactT::rational(fixture.min_t);
    let maximum = ExactT::rational(fixture.max_t);

    let accepted_enter = if enter_t.evaluable {
        if exact_enter.cmp(&minimum) == Ordering::Less {
            ScanNum::input(fixture.min_t)
        } else {
            enter_t
        }
    } else {
        scan.unavailable()
    };
    let accepted_exit = if exit_t.evaluable {
        if exact_exit.cmp(&maximum) == Ordering::Greater {
            ScanNum::input(fixture.max_t)
        } else {
            exit_t
        }
    } else {
        scan.unavailable()
    };
    let _ = (accepted_enter, accepted_exit);
    scan
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum MutationClass {
    G,
    I,
    D,
}

#[derive(Debug)]
struct Classification {
    class: MutationClass,
    error: Option<RayError>,
    geometry: Option<ExactGeometry>,
}

impl Classification {
    fn invalid(error: RayError) -> Self {
        Self {
            class: MutationClass::I,
            error: Some(error),
            geometry: None,
        }
    }

    fn derived(error: RayError) -> Self {
        Self {
            class: MutationClass::D,
            error: Some(error),
            geometry: None,
        }
    }
}

fn finite_fixture_ray(fixture: &Fixture) -> bool {
    fixture.origin.iter().all(|value| value.is_finite())
        && fixture.direction.iter().all(|value| value.is_finite())
        && fixture.min_t.is_finite()
        && fixture.max_t.is_finite()
}

fn finite_fixture_aabb(fixture: &Fixture) -> bool {
    fixture.aabb_min.iter().all(|value| value.is_finite())
        && fixture.aabb_max.iter().all(|value| value.is_finite())
}

/// Independent phase and DerivedError classification from §§5.1–5.3.
fn classify(fixture: &Fixture) -> Classification {
    if !finite_fixture_ray(fixture) {
        return Classification::invalid(RayError::NonFiniteInput);
    }
    if fixture.direction.iter().all(|value| *value == 0.0) {
        return Classification::invalid(RayError::ZeroDirection);
    }
    if fixture.min_t < 0.0 || fixture.max_t < fixture.min_t {
        return Classification::invalid(RayError::InvalidTRange);
    }
    let (constructor, numbers) = constructor_scan(fixture.direction);
    if let Some(error) = constructor.errors.selected() {
        return Classification::derived(error);
    }
    if !finite_fixture_aabb(fixture) {
        return Classification::invalid(RayError::NonFiniteInput);
    }
    if (0..3).any(|axis| fixture.aabb_min[axis] > fixture.aabb_max[axis]) {
        return Classification::invalid(RayError::InvalidAabb);
    }
    let intersection = intersection_scan(fixture, numbers);
    if let Some(error) = intersection.errors.selected() {
        return Classification::derived(error);
    }
    Classification {
        class: MutationClass::G,
        error: None,
        geometry: Some(exact_geometry(fixture)),
    }
}

fn production_card(interval: &RayInterval) -> IntervalCard {
    match interval {
        RayInterval::Empty => IntervalCard::Empty,
        RayInterval::Point(_) => IntervalCard::Point,
        RayInterval::Span { .. } => IntervalCard::Span,
    }
}

fn production_outcome(outcome: &RayOutcome) -> Option<(ExactOutcome, &RaySlab)> {
    match outcome {
        RayOutcome::Hit(slab) => Some((ExactOutcome::Hit, slab)),
        RayOutcome::Miss(slab) => Some((ExactOutcome::Miss, slab)),
        RayOutcome::Tangency(slab) => Some((ExactOutcome::Tangency, slab)),
        RayOutcome::Unresolved(_) => None,
    }
}

fn assert_checked_finite(value: CheckedF64, context: &str) {
    assert!(
        value.lower().is_finite() && value.upper().is_finite(),
        "nonfinite endpoint in {context}: {value:?}"
    );
    assert!(
        value.lower() <= value.upper(),
        "reversed endpoint in {context}: {value:?}"
    );
}

fn assert_endpoint_enclosure(value: CheckedF64, exact: &ExactT, context: &str) {
    assert_checked_finite(value, context);
    let lower = ExactT::rational(value.lower());
    let upper = ExactT::rational(value.upper());
    assert!(
        lower.cmp(exact) != Ordering::Greater,
        "lower endpoint does not enclose exact value in {context}: {value:?}"
    );
    assert!(
        exact.cmp(&upper) != Ordering::Greater,
        "upper endpoint does not enclose exact value in {context}: {value:?}"
    );
}

fn assert_fraction_enclosure(value: CheckedF64, exact: &Fraction, context: &str) {
    assert_endpoint_enclosure(value, &ExactT::Rational(exact.clone()), context);
}

fn assert_interval_matches(production: &RayInterval, exact: &ExactInterval, context: &str) {
    assert_eq!(
        production_card(production),
        exact.card,
        "cardinality in {context}"
    );
    match (production, &exact.enter, &exact.exit) {
        (RayInterval::Empty, None, None) => {}
        (RayInterval::Point(value), Some(exact_point), None) => {
            assert_endpoint_enclosure(*value, exact_point, context);
        }
        (
            RayInterval::Span {
                enter: production_enter,
                exit: production_exit,
            },
            Some(exact_enter),
            Some(exact_exit),
        ) => {
            assert_endpoint_enclosure(*production_enter, exact_enter, context);
            assert_endpoint_enclosure(*production_exit, exact_exit, context);
        }
        _ => panic!("endpoint shape mismatch in {context}"),
    }
}

fn assert_geometric_matches(outcome: &RayOutcome, exact: &ExactGeometry, context: &str) {
    let (actual_outcome, slab) = production_outcome(outcome).expect("geometric outcome required");
    assert_eq!(actual_outcome, exact.outcome, "outcome in {context}");
    assert_eq!(slab.start, exact.start, "start position in {context}");
    assert_interval_matches(&slab.raw, &exact.raw, &format!("{context}/raw"));
    assert_interval_matches(
        &slab.accepted,
        &exact.accepted,
        &format!("{context}/accepted"),
    );
}

fn assert_resolved_fixture(fixture: &Fixture, context: &str) {
    let classification = classify(fixture);
    assert_eq!(classification.class, MutationClass::G, "class in {context}");
    let exact = classification
        .geometry
        .as_ref()
        .expect("G classification has exact geometry");
    let outcome = fixture
        .intersect()
        .unwrap_or_else(|error| panic!("unexpected Err({error:?}) in {context}"));
    assert!(
        !matches!(outcome, RayOutcome::Unresolved(_)),
        "required fixture stayed unresolved in {context}: {outcome:?}"
    );
    assert_geometric_matches(&outcome, exact, context);
}

fn assert_expected_error(fixture: &Fixture, context: &str) -> MutationClass {
    let classification = classify(fixture);
    let expected = classification
        .error
        .unwrap_or_else(|| panic!("error expected in {context}"));
    let actual = fixture
        .intersect()
        .expect_err("geometric outcome returned instead of expected error");
    assert_eq!(actual, expected, "error in {context}");
    classification.class
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ConservativeContact {
    Contact,
    NoContact,
    Unknown,
}

fn conservative_adapter(result: &Result<RayOutcome, RayError>) -> ConservativeContact {
    match result {
        Ok(RayOutcome::Hit(_) | RayOutcome::Tangency(_)) => ConservativeContact::Contact,
        Ok(RayOutcome::Miss(_)) => ConservativeContact::NoContact,
        Ok(RayOutcome::Unresolved(_)) | Err(_) => ConservativeContact::Unknown,
    }
}

fn assert_fixed_interval(
    production: &RayInterval,
    card: IntervalCard,
    expected: &[f64],
    context: &str,
) {
    assert_eq!(production_card(production), card, "fixed card in {context}");
    match production {
        RayInterval::Empty => assert!(expected.is_empty(), "fixed Empty in {context}"),
        RayInterval::Point(value) => {
            assert_eq!(expected.len(), 1, "fixed Point in {context}");
            assert_fraction_enclosure(*value, &Fraction::from_f64(expected[0]), context);
        }
        RayInterval::Span { enter, exit } => {
            assert_eq!(expected.len(), 2, "fixed Span in {context}");
            assert_fraction_enclosure(*enter, &Fraction::from_f64(expected[0]), context);
            assert_fraction_enclosure(*exit, &Fraction::from_f64(expected[1]), context);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn assert_fixed_fixture(
    fixture: &Fixture,
    expected_outcome: ExactOutcome,
    raw_card: IntervalCard,
    raw_expected: &[f64],
    accepted_card: IntervalCard,
    accepted_expected: &[f64],
    expected_start: StartPosition,
    context: &str,
) {
    let outcome = fixture
        .intersect()
        .unwrap_or_else(|error| panic!("unexpected Err({error:?}) in {context}"));
    let (actual_outcome, slab) = production_outcome(&outcome)
        .unwrap_or_else(|| panic!("Unresolved in fixed fixture {context}: {outcome:?}"));
    assert_eq!(
        actual_outcome, expected_outcome,
        "fixed outcome in {context}"
    );
    assert_eq!(slab.start, expected_start, "fixed start in {context}");
    assert_fixed_interval(&slab.raw, raw_card, raw_expected, &format!("{context}/raw"));
    assert_fixed_interval(
        &slab.accepted,
        accepted_card,
        accepted_expected,
        &format!("{context}/accepted"),
    );
    assert_geometric_matches(
        &outcome,
        classify(fixture)
            .geometry
            .as_ref()
            .expect("fixed fixture is class G"),
        &format!("{context}/oracle"),
    );
}

fn span_fixture() -> Fixture {
    Fixture::new(
        [0.0, 0.0, 0.0],
        [3.0, 4.0, 0.0],
        6.0,
        9.0,
        [3.0, 4.0, -1.0],
        [9.0, 8.0, 1.0],
    )
}

fn tangency_fixture() -> Fixture {
    Fixture::new(
        [0.0, 0.0, 0.0],
        [3.0, 4.0, 0.0],
        0.0,
        20.0,
        [3.0, 8.0, -1.0],
        [6.0, 12.0, 1.0],
    )
}

fn inside_fixture() -> Fixture {
    Fixture::new(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        0.0,
        2.0,
        [-1.0, -1.0, -1.0],
        [1.0, 1.0, 1.0],
    )
}

fn boundary_fixture() -> Fixture {
    Fixture::new(
        [-1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        0.0,
        2.0,
        [-1.0, -1.0, -1.0],
        [1.0, 1.0, 1.0],
    )
}

fn parallel_fixture(y: f64) -> Fixture {
    Fixture::new(
        [0.0, y, 0.0],
        [1.0, 0.0, 0.0],
        0.0,
        3.0,
        [1.0, 0.0, -1.0],
        [2.0, 1.0, 1.0],
    )
}

fn small_component_fixture() -> Fixture {
    let epsilon = 2_f64.powi(-40);
    Fixture::new(
        [0.0, 1.0 + epsilon, 0.0],
        [1.0, -epsilon, 0.0],
        0.0,
        3.0,
        [1.0, 0.0, -1.0],
        [2.0, 1.0, 1.0],
    )
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Field {
    Origin(usize),
    Direction(usize),
    MinT,
    MaxT,
    AabbMin(usize),
    AabbMax(usize),
}

const ALL_FIELDS: [Field; 14] = [
    Field::Origin(0),
    Field::Origin(1),
    Field::Origin(2),
    Field::Direction(0),
    Field::Direction(1),
    Field::Direction(2),
    Field::MinT,
    Field::MaxT,
    Field::AabbMin(0),
    Field::AabbMin(1),
    Field::AabbMin(2),
    Field::AabbMax(0),
    Field::AabbMax(1),
    Field::AabbMax(2),
];

fn field_value(fixture: &Fixture, field: Field) -> f64 {
    match field {
        Field::Origin(axis) => fixture.origin[axis],
        Field::Direction(axis) => fixture.direction[axis],
        Field::MinT => fixture.min_t,
        Field::MaxT => fixture.max_t,
        Field::AabbMin(axis) => fixture.aabb_min[axis],
        Field::AabbMax(axis) => fixture.aabb_max[axis],
    }
}

fn set_field(fixture: &mut Fixture, field: Field, value: f64) {
    match field {
        Field::Origin(axis) => fixture.origin[axis] = value,
        Field::Direction(axis) => fixture.direction[axis] = value,
        Field::MinT => fixture.min_t = value,
        Field::MaxT => fixture.max_t = value,
        Field::AabbMin(axis) => fixture.aabb_min[axis] = value,
        Field::AabbMax(axis) => fixture.aabb_max[axis] = value,
    }
}

fn mutate(fixture: &Fixture, field: Field, delta: i8) -> Fixture {
    let mut result = *fixture;
    let value = field_value(fixture, field);
    let mutated = match delta {
        -1 => next_down(value),
        0 => value,
        1 => next_up(value),
        _ => unreachable!(),
    };
    set_field(&mut result, field, mutated);
    result
}

fn mutation_fixtures() -> [(&'static str, Fixture); 6] {
    let mut entry = span_fixture();
    entry.max_t = 20.0;
    let mut exit = span_fixture();
    exit.min_t = 0.0;
    [
        ("entry", entry),
        ("exit", exit),
        ("tangency", tangency_fixture()),
        ("start-boundary", boundary_fixture()),
        ("parallel-face", parallel_fixture(1.0)),
        ("small-nonnull", small_component_fixture()),
    ]
}

fn exact_norm_squared(direction: [f64; 3]) -> Fraction {
    let direction = direction.map(Fraction::from_f64);
    direction[0]
        .square()
        .add(&direction[1].square())
        .add(&direction[2].square())
}

fn assert_normalized_matches_exact(ray: &Ray, direction: [f64; 3], context: &str) {
    let norm_squared = exact_norm_squared(direction);
    let exact_direction = direction.map(Fraction::from_f64);
    let normalized = ray.normalized_direction();
    for axis in 0..3 {
        let q = exact_direction[axis].div(&norm_squared);
        let exact = ExactT::root(q, &norm_squared);
        assert_endpoint_enclosure(
            normalized[axis],
            &exact,
            &format!("{context}/normalized[{axis}]"),
        );
    }
}

#[test]
fn cardinal_and_behind_origin_fixtures() {
    let front = Fixture::new(
        [0.0, 0.0, 0.0],
        [0.0, 0.0, -1.0],
        0.0,
        10.0,
        [-1.0, -1.0, -5.0],
        [1.0, 1.0, -2.0],
    );
    assert_fixed_fixture(
        &front,
        ExactOutcome::Hit,
        IntervalCard::Span,
        &[2.0, 5.0],
        IntervalCard::Span,
        &[2.0, 5.0],
        StartPosition::Outside,
        "cardinal-front",
    );
    let behind = Fixture::new(
        [0.0, 0.0, 0.0],
        [0.0, 0.0, -1.0],
        0.0,
        10.0,
        [-1.0, -1.0, 2.0],
        [1.0, 1.0, 5.0],
    );
    assert_fixed_fixture(
        &behind,
        ExactOutcome::Miss,
        IntervalCard::Span,
        &[-5.0, -2.0],
        IntervalCard::Empty,
        &[],
        StartPosition::Outside,
        "cardinal-behind",
    );
}

#[test]
fn normalized_noncardinal_scaling_and_irrational_norms() {
    let base = span_fixture();
    assert_fixed_fixture(
        &base,
        ExactOutcome::Hit,
        IntervalCard::Span,
        &[5.0, 10.0],
        IntervalCard::Span,
        &[6.0, 9.0],
        StartPosition::Outside,
        "normalized-3-4",
    );
    let ray = base.ray().expect("valid base ray");
    let normalized = ray.normalized_direction();
    assert_fraction_enclosure(
        normalized[0],
        &Fraction::new(BigInt::from_i64(3), BigInt::from_i64(5)),
        "normalized-x=3/5",
    );
    assert_fraction_enclosure(
        normalized[1],
        &Fraction::new(BigInt::from_i64(4), BigInt::from_i64(5)),
        "normalized-y=4/5",
    );
    assert_fraction_enclosure(normalized[2], &Fraction::zero(), "normalized-z=0");
    assert_normalized_matches_exact(&ray, base.direction, "normalized-3-4");

    for scale in [1.0, 2_f64.powi(100), 2_f64.powi(-100)] {
        let mut scaled = base;
        scaled.direction = [30.0 * scale, 40.0 * scale, 0.0];
        let context = format!("power-scaling-{scale:?}");
        assert_fixed_fixture(
            &scaled,
            ExactOutcome::Hit,
            IntervalCard::Span,
            &[5.0, 10.0],
            IntervalCard::Span,
            &[6.0, 9.0],
            StartPosition::Outside,
            &context,
        );
        assert_normalized_matches_exact(
            &scaled.ray().expect("valid scaled ray"),
            scaled.direction,
            &context,
        );
    }

    for scale in [3.0, 0.1, 7.0] {
        let mut scaled = base;
        scaled.direction = [3.0 * scale, 4.0 * scale, 0.0];
        let context = format!("non-power-scaling-{scale:?}");
        let classification = classify(&scaled);
        assert_eq!(classification.class, MutationClass::G, "{context}");
        let exact = classification.geometry.as_ref().expect("G geometry");
        assert_eq!(exact.outcome, ExactOutcome::Hit, "{context}");
        assert_eq!(exact.accepted.card, IntervalCard::Span, "{context}");
        assert_resolved_fixture(&scaled, &context);
        assert_normalized_matches_exact(
            &scaled.ray().expect("valid scaled ray"),
            scaled.direction,
            &context,
        );
    }

    let mut binary_normalized = base;
    binary_normalized.direction = [0.6_f64, 0.8_f64, 0.0];
    assert_ne!(
        exact_norm_squared(binary_normalized.direction).cmp(&Fraction::one()),
        Ordering::Equal,
        "binary f64 input must not be assumed to have exact norm one"
    );
    assert_resolved_fixture(&binary_normalized, "binary-normalized-0.6-0.8");
    let outcome = binary_normalized.intersect().expect("valid binary ray");
    let (actual, slab) = production_outcome(&outcome).expect("resolved binary ray");
    assert_eq!(actual, ExactOutcome::Hit);
    assert_eq!(production_card(&slab.raw), IntervalCard::Span);
    assert_eq!(production_card(&slab.accepted), IntervalCard::Span);
    match &slab.accepted {
        RayInterval::Span { enter, exit } => {
            assert_fraction_enclosure(
                *enter,
                &Fraction::from_f64(6.0),
                "binary-normalized/accepted-enter=6",
            );
            assert_fraction_enclosure(
                *exit,
                &Fraction::from_f64(9.0),
                "binary-normalized/accepted-exit=9",
            );
        }
        other => panic!("binary-normalized accepted Span expected: {other:?}"),
    }
    assert_normalized_matches_exact(
        &binary_normalized.ray().expect("valid binary ray"),
        binary_normalized.direction,
        "binary-normalized",
    );
}

#[test]
fn tangency_and_accepted_point_cardinality() {
    let tangent = tangency_fixture();
    assert_fixed_fixture(
        &tangent,
        ExactOutcome::Tangency,
        IntervalCard::Point,
        &[10.0],
        IntervalCard::Point,
        &[10.0],
        StartPosition::Outside,
        "rational-tangency",
    );
    for (minimum, maximum, name) in [(0.0, 9.0, "before"), (11.0, 20.0, "after")] {
        let mut outside = tangent;
        outside.min_t = minimum;
        outside.max_t = maximum;
        assert_fixed_fixture(
            &outside,
            ExactOutcome::Miss,
            IntervalCard::Point,
            &[10.0],
            IntervalCard::Empty,
            &[],
            StartPosition::Outside,
            &format!("tangency-{name}"),
        );
    }

    let mut accepted_point = span_fixture();
    accepted_point.min_t = 7.0;
    accepted_point.max_t = 7.0;
    assert_fixed_fixture(
        &accepted_point,
        ExactOutcome::Hit,
        IntervalCard::Span,
        &[5.0, 10.0],
        IntervalCard::Point,
        &[7.0],
        StartPosition::Outside,
        "accepted-point-is-hit",
    );
}

#[test]
fn start_inside_and_boundary_have_no_override() {
    let inside = inside_fixture();
    assert_fixed_fixture(
        &inside,
        ExactOutcome::Hit,
        IntervalCard::Span,
        &[-1.0, 1.0],
        IntervalCard::Span,
        &[0.0, 1.0],
        StartPosition::Inside,
        "inside-zero",
    );
    let mut later = inside;
    later.min_t = 0.5;
    assert_fixed_fixture(
        &later,
        ExactOutcome::Hit,
        IntervalCard::Span,
        &[-1.0, 1.0],
        IntervalCard::Span,
        &[0.5, 1.0],
        StartPosition::Inside,
        "inside-positive-min",
    );
    let mut beyond = inside;
    beyond.min_t = 2.0;
    beyond.max_t = 3.0;
    assert_fixed_fixture(
        &beyond,
        ExactOutcome::Miss,
        IntervalCard::Span,
        &[-1.0, 1.0],
        IntervalCard::Empty,
        &[],
        StartPosition::Inside,
        "inside-beyond-exit",
    );

    let boundary = boundary_fixture();
    assert_fixed_fixture(
        &boundary,
        ExactOutcome::Hit,
        IntervalCard::Span,
        &[-2.0, 0.0],
        IntervalCard::Point,
        &[0.0],
        StartPosition::Boundary,
        "boundary-outward",
    );
    let mut outward_later = boundary;
    outward_later.min_t = 0.5;
    assert_fixed_fixture(
        &outward_later,
        ExactOutcome::Miss,
        IntervalCard::Span,
        &[-2.0, 0.0],
        IntervalCard::Empty,
        &[],
        StartPosition::Boundary,
        "boundary-outward-later",
    );
    let mut inward = boundary;
    inward.direction = [1.0, 0.0, 0.0];
    assert_fixed_fixture(
        &inward,
        ExactOutcome::Hit,
        IntervalCard::Span,
        &[0.0, 2.0],
        IntervalCard::Span,
        &[0.0, 2.0],
        StartPosition::Boundary,
        "boundary-inward",
    );
}

#[test]
fn parallel_faces_and_small_nonzero_component() {
    for (y, outcome, raw_card, name) in [
        (0.5, ExactOutcome::Hit, IntervalCard::Span, "inside"),
        (2.0, ExactOutcome::Miss, IntervalCard::Empty, "outside"),
        (1.0, ExactOutcome::Hit, IntervalCard::Span, "face"),
    ] {
        let fixture = parallel_fixture(y);
        let expected: &[f64] = if raw_card == IntervalCard::Empty {
            &[]
        } else {
            &[1.0, 2.0]
        };
        assert_fixed_fixture(
            &fixture,
            outcome,
            raw_card,
            expected,
            raw_card,
            expected,
            StartPosition::Outside,
            &format!("parallel-{name}"),
        );
    }

    let small = small_component_fixture();
    assert_resolved_fixture(&small, "small-nonnull");
    let exact = classify(&small).geometry.expect("small G geometry");
    assert_eq!(exact.outcome, ExactOutcome::Hit);
    assert_eq!(exact.raw.card, IntervalCard::Span);
    assert_eq!(exact.accepted.card, IntervalCard::Span);
    let zero = ExactT::rational(0.0);
    let three = ExactT::rational(3.0);
    for endpoint in [&exact.raw.enter, &exact.raw.exit] {
        let endpoint = endpoint.as_ref().expect("raw endpoint");
        assert_eq!(endpoint.cmp(&zero), Ordering::Greater);
        assert_eq!(endpoint.cmp(&three), Ordering::Less);
    }
    assert_eq!(
        exact
            .raw
            .enter
            .as_ref()
            .expect("raw enter")
            .cmp(exact.accepted.enter.as_ref().expect("accepted enter")),
        Ordering::Equal
    );
    assert_eq!(
        exact
            .raw
            .exit
            .as_ref()
            .expect("raw exit")
            .cmp(exact.accepted.exit.as_ref().expect("accepted exit")),
        Ordering::Equal
    );
}

#[test]
fn nonfinite_zero_range_and_aabb_validation() {
    let base = span_fixture();
    let mut nonfinite_cases = 0;
    for field in ALL_FIELDS {
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut fixture = base;
            set_field(&mut fixture, field, value);
            let context = format!("nonfinite-{field:?}-{value:?}");
            assert_eq!(
                assert_expected_error(&fixture, &context),
                MutationClass::I,
                "{context}"
            );
            nonfinite_cases += 1;
        }
    }
    assert_eq!(nonfinite_cases, 42);

    for x_bits in [0x0000_0000_0000_0000, 0x8000_0000_0000_0000] {
        for y_bits in [0x0000_0000_0000_0000, 0x8000_0000_0000_0000] {
            for z_bits in [0x0000_0000_0000_0000, 0x8000_0000_0000_0000] {
                let mut fixture = base;
                fixture.direction = [
                    f64::from_bits(x_bits),
                    f64::from_bits(y_bits),
                    f64::from_bits(z_bits),
                ];
                assert_eq!(
                    assert_expected_error(&fixture, "zero-direction"),
                    MutationClass::I
                );
            }
        }
    }

    let mut negative_minimum = base;
    negative_minimum.min_t = next_down(0.0);
    assert_eq!(negative_minimum.min_t.to_bits(), 0x8000_0000_0000_0001);
    assert_eq!(
        assert_expected_error(&negative_minimum, "next-down-zero-min-t"),
        MutationClass::I
    );
    let mut reversed_range = base;
    reversed_range.min_t = 10.0;
    reversed_range.max_t = 9.0;
    assert_eq!(
        assert_expected_error(&reversed_range, "reversed-t-range"),
        MutationClass::I
    );

    for axis in 0..3 {
        let mut invalid = base;
        invalid.aabb_min[axis] = next_up(invalid.aabb_max[axis]);
        assert_eq!(
            assert_expected_error(&invalid, &format!("invalid-aabb-{axis}")),
            MutationClass::I
        );
    }
    let mut degenerate_invalid = base;
    degenerate_invalid.aabb_min = [1.0, 0.0, 0.0];
    degenerate_invalid.aabb_max = [1.0, 0.0, 0.0];
    degenerate_invalid.aabb_min[0] = next_up(1.0);
    assert_eq!(
        assert_expected_error(&degenerate_invalid, "degenerate-invalid-x"),
        MutationClass::I
    );
}

#[test]
fn degenerate_valid_boxes_use_the_same_cardinality_rules() {
    let point = Fixture::new(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        0.0,
        2.0,
        [1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
    );
    assert_fixed_fixture(
        &point,
        ExactOutcome::Tangency,
        IntervalCard::Point,
        &[1.0],
        IntervalCard::Point,
        &[1.0],
        StartPosition::Outside,
        "degenerate-point-box",
    );

    let face = Fixture::new(
        [0.0, 0.5, 0.0],
        [1.0, 0.0, 0.0],
        0.0,
        2.0,
        [1.0, 0.0, -1.0],
        [1.0, 1.0, 1.0],
    );
    assert_fixed_fixture(
        &face,
        ExactOutcome::Tangency,
        IntervalCard::Point,
        &[1.0],
        IntervalCard::Point,
        &[1.0],
        StartPosition::Outside,
        "degenerate-face-box",
    );
}

#[test]
fn derived_overflow_underflow_and_no_early_out() {
    let mut maximum = span_fixture();
    maximum.direction = [f64::MAX, f64::MAX, f64::MAX];
    assert_eq!(
        assert_expected_error(&maximum, "maximum-direction"),
        MutationClass::D
    );

    let mut tiny = span_fixture();
    tiny.direction = [f64::from_bits(1), 0.0, 0.0];
    assert_eq!(
        assert_expected_error(&tiny, "minimum-subnormal-direction"),
        MutationClass::D
    );

    let early_out = Fixture::new(
        [-f64::MAX, 2.0, 0.0],
        [1.0, 0.0, 0.0],
        0.0,
        1.0,
        [f64::MAX, 0.0, -1.0],
        [f64::MAX, 1.0, 1.0],
    );
    let classification = classify(&early_out);
    assert_eq!(classification.class, MutationClass::D);
    assert_eq!(classification.error, Some(RayError::DerivedOverflow));
    assert_eq!(
        early_out.intersect().expect_err("overflow expected"),
        RayError::DerivedOverflow
    );

    let quotient_underflow = Fixture::new(
        [0.0, 0.0, 0.0],
        [1e308, 0.0, 0.0],
        0.0,
        1.0,
        [f64::MIN_POSITIVE, 0.0, 0.0],
        [f64::MIN_POSITIVE, 0.0, 0.0],
    );
    assert_eq!(
        assert_expected_error(&quotient_underflow, "quotient-underflow"),
        MutationClass::D
    );
}

#[test]
fn mixed_derived_errors_use_global_priority() {
    let maximum = f64::from_bits(0x7fef_ffff_ffff_ffff);
    let minimum_positive = f64::from_bits(0x0010_0000_0000_0000);
    let dx = f64::from_bits(0x7fe1_ccf3_85eb_c8a0);
    let dy = f64::from_bits(0x7c90_0889_6bcf_54fa);
    let fixture = Fixture::new(
        [-maximum, 0.0, 0.0],
        [dx, dy, 0.0],
        0.0,
        1.0,
        [maximum, minimum_positive, -1.0],
        [maximum, 1.0, 1.0],
    );

    let (constructor, numbers) = constructor_scan(fixture.direction);
    assert_eq!(constructor.errors, ErrorFlags::default());
    assert!(constructor.locals.is_empty());
    assert!(numbers.norm.evaluable);
    assert!(numbers.norm.lower > 0.0);

    assert!((maximum - (-maximum)).is_infinite());
    let quotient = minimum_positive / dy;
    assert_eq!(quotient.to_bits(), 0x0000_0000_0000_0000);
    let exact_quotient = Fraction::from_f64(minimum_positive).div(&Fraction::from_f64(dy));
    assert!(exact_quotient.sign() > 0);

    let intersection = intersection_scan(&fixture, numbers);
    assert!(intersection.errors.overflow);
    assert!(intersection.errors.underflow);
    assert!(!intersection.errors.non_finite);
    assert!(intersection.locals.iter().any(|local| {
        local.operation == "axis0_num_min" && local.category == LocalCategory::Overflow
    }));
    assert!(intersection.locals.iter().any(|local| {
        local.operation == "axis1_a" && local.category == LocalCategory::Underflow
    }));
    assert_eq!(
        intersection.errors.selected(),
        Some(RayError::DerivedOverflow)
    );
    assert_eq!(
        fixture.intersect().expect_err("mixed error expected"),
        RayError::DerivedOverflow
    );

    let reverse_order = ErrorFlags {
        underflow: true,
        overflow: true,
        non_finite: false,
    };
    let nonfinite_first = ErrorFlags {
        non_finite: true,
        overflow: true,
        underflow: true,
    };
    assert_eq!(reverse_order.selected(), Some(RayError::DerivedOverflow));
    assert_eq!(nonfinite_first.selected(), Some(RayError::NonFiniteDerived));
}

#[test]
fn validation_phase_priority_is_total() {
    let mut constructor_before_aabb = span_fixture();
    constructor_before_aabb.direction = [f64::MAX; 3];
    constructor_before_aabb.aabb_min[0] = f64::NAN;
    assert_eq!(
        constructor_before_aabb
            .intersect()
            .expect_err("constructor error precedes AABB validation"),
        RayError::DerivedOverflow
    );

    let mut nonfinite_before_zero = span_fixture();
    nonfinite_before_zero.direction = [0.0, 0.0, 0.0];
    nonfinite_before_zero.min_t = f64::NAN;
    assert_eq!(
        nonfinite_before_zero.intersect().expect_err("NaN priority"),
        RayError::NonFiniteInput
    );

    let mut zero_before_range = span_fixture();
    zero_before_range.direction = [0.0; 3];
    zero_before_range.min_t = -1.0;
    assert_eq!(
        zero_before_range.intersect().expect_err("zero priority"),
        RayError::ZeroDirection
    );

    let mut range_before_derived = span_fixture();
    range_before_derived.direction = [f64::from_bits(1), 0.0, 0.0];
    range_before_derived.min_t = -1.0;
    assert_eq!(
        range_before_derived
            .intersect()
            .expect_err("range precedes derived scan"),
        RayError::InvalidTRange
    );

    let mut aabb_before_intersection = Fixture::new(
        [0.0, 0.0, 0.0],
        [1e308, 0.0, 0.0],
        0.0,
        1.0,
        [f64::MIN_POSITIVE, 0.0, 0.0],
        [f64::MIN_POSITIVE, 0.0, 0.0],
    );
    aabb_before_intersection.aabb_min[1] = 2.0;
    aabb_before_intersection.aabb_max[1] = 1.0;
    assert_eq!(
        aabb_before_intersection
            .intersect()
            .expect_err("AABB error precedes intersection scan"),
        RayError::InvalidAabb
    );
}

#[test]
fn from_muzzle_forwards_only_position_and_direction() {
    let fixture = span_fixture();
    let pose = MuzzlePose {
        position: DVec3::from_array(fixture.origin),
        direction: DVec3::from_array(fixture.direction),
    };
    let from_muzzle =
        Ray::from_muzzle(&pose, fixture.min_t, fixture.max_t).expect("valid muzzle ray");
    let direct = fixture.ray().expect("valid direct ray");
    for axis in 0..3 {
        let left = from_muzzle.normalized_direction()[axis];
        let right = direct.normalized_direction()[axis];
        assert_eq!(left.lower().to_bits(), right.lower().to_bits());
        assert_eq!(left.upper().to_bits(), right.upper().to_bits());
    }
    let outcome = intersect_ray_aabb(&from_muzzle, &fixture.aabb()).expect("valid query");
    assert_geometric_matches(
        &outcome,
        classify(&fixture).geometry.as_ref().expect("G geometry"),
        "from-muzzle",
    );
}

fn assert_mutation_classification(
    fixture: &Fixture,
    context: &str,
) -> (MutationClass, ConservativeContact) {
    let classification = classify(fixture);
    let result = fixture.intersect();
    match classification.class {
        MutationClass::G => {
            let exact = classification
                .geometry
                .as_ref()
                .expect("G classification has geometry");
            match &result {
                Ok(RayOutcome::Unresolved(_)) => {}
                Ok(outcome) => assert_geometric_matches(outcome, exact, context),
                Err(error) => panic!("class-G fixture returned Err({error:?}) in {context}"),
            }
        }
        MutationClass::I | MutationClass::D => {
            let expected = classification.error.expect("I/D classification has error");
            assert_eq!(
                result.as_ref().expect_err("I/D must not return geometry"),
                &expected,
                "classified error in {context}"
            );
        }
    }
    let adapted = conservative_adapter(&result);
    if matches!(result, Ok(RayOutcome::Unresolved(_)) | Err(_)) {
        assert_eq!(
            adapted,
            ConservativeContact::Unknown,
            "adapter in {context}"
        );
    }
    (classification.class, adapted)
}

#[test]
fn full_required_ulp_mutation_matrix() {
    let mut counts = [0_usize; 3];
    let mut total = 0_usize;
    let mut g_unresolved = 0_usize;
    for (name, base) in mutation_fixtures() {
        for field in ALL_FIELDS {
            for delta in [-1_i8, 0, 1] {
                let fixture = mutate(&base, field, delta);
                let context = format!(
                    "{name}/{field:?}/{delta}/bits={:016x}",
                    field_value(&fixture, field).to_bits()
                );
                let (class, adapted) = assert_mutation_classification(&fixture, &context);
                if class == MutationClass::G && adapted == ConservativeContact::Unknown {
                    g_unresolved += 1;
                }
                let index = match class {
                    MutationClass::G => 0,
                    MutationClass::I => 1,
                    MutationClass::D => 2,
                };
                counts[index] += 1;
                total += 1;
            }
        }
    }
    println!(
        "Ray V0 ULP mutations: total={total}, G={}, I={}, D={}, G_unresolved={g_unresolved}",
        counts[0], counts[1], counts[2]
    );
    assert_eq!(total, 6 * 14 * 3);
    assert!(counts.iter().all(|count| *count > 0), "counts={counts:?}");
}

#[test]
fn algebraic_tangency_mutations_and_interval_counterproof() {
    for (dx, expected_bits, expected_outcome, expected_raw, expected_accepted) in [
        (
            next_down(3.0),
            0x4007_ffff_ffff_ffff,
            ExactOutcome::Hit,
            IntervalCard::Span,
            IntervalCard::Span,
        ),
        (
            next_up(3.0),
            0x4008_0000_0000_0001,
            ExactOutcome::Miss,
            IntervalCard::Empty,
            IntervalCard::Empty,
        ),
    ] {
        assert_eq!(dx.to_bits(), expected_bits);
        let mut fixture = tangency_fixture();
        fixture.direction[0] = dx;
        let context = format!("tangency-dx-{expected_bits:016x}");
        let classification = classify(&fixture);
        assert_eq!(classification.class, MutationClass::G, "{context}");
        let exact = classification.geometry.as_ref().expect("G geometry");
        assert_eq!(exact.outcome, expected_outcome, "{context}");
        assert_eq!(exact.raw.card, expected_raw, "{context}");
        assert_eq!(exact.accepted.card, expected_accepted, "{context}");
        assert!(
            !exact_norm_squared(fixture.direction).is_rational_square(),
            "S must be irrational in {context}"
        );

        let exact_dx = Fraction::from_f64(dx);
        let exact_two = Fraction::from_i64(2);
        let x_enter = Fraction::from_i64(3).div(&exact_dx);
        let x_exit = Fraction::from_i64(6).div(&exact_dx);
        let y_enter = Fraction::from_i64(2);
        let y_exit = Fraction::from_i64(3);
        let raw_enter = if x_enter.cmp(&y_enter) == Ordering::Greater {
            x_enter
        } else {
            y_enter
        };
        let raw_exit = if x_exit.cmp(&y_exit) == Ordering::Less {
            x_exit
        } else {
            y_exit
        };
        assert_eq!(raw_enter.cmp(&exact_two), Ordering::Equal, "{context}");
        assert_eq!(raw_exit.cmp(&exact_two), {
            if expected_outcome == ExactOutcome::Hit {
                Ordering::Greater
            } else {
                Ordering::Less
            }
        });

        // One-element numerators and outward division alone still overlap.
        let rounded_exit = 6.0 / dx;
        let enter_lower = next_down(2.0);
        let enter_upper = next_up(2.0);
        let exit_lower = next_down(rounded_exit);
        let exit_upper = next_up(rounded_exit);
        assert!(enter_lower <= exit_upper && exit_lower <= enter_upper);
        assert!(
            enter_upper.partial_cmp(&exit_lower) != Some(Ordering::Less)
                && enter_lower.partial_cmp(&exit_upper) != Some(Ordering::Greater),
            "outward intervals must not strictly decide {context}"
        );

        let result = fixture.intersect();
        match &result {
            Ok(RayOutcome::Unresolved(_)) => {}
            Ok(outcome) => {
                assert_geometric_matches(outcome, exact, &context);
                let (actual, _) = production_outcome(outcome).expect("geometric outcome");
                assert_eq!(actual, expected_outcome, "{context}");
            }
            Err(error) => panic!("tangency mutation returned Err({error:?}) in {context}"),
        }
        assert_eq!(
            conservative_adapter(&result),
            if matches!(result, Ok(RayOutcome::Unresolved(_))) {
                ConservativeContact::Unknown
            } else if expected_outcome == ExactOutcome::Miss {
                ConservativeContact::NoContact
            } else {
                ConservativeContact::Contact
            }
        );
    }
}

#[test]
fn conservative_adapter_never_promotes_unknown_to_contact_or_clear() {
    let unresolved_raw = Ok(RayOutcome::Unresolved(
        UnresolvedReason::RawIntervalCertificate,
    ));
    let unresolved_accepted = Ok(RayOutcome::Unresolved(
        UnresolvedReason::AcceptedIntervalCertificate,
    ));
    let error = Err(RayError::DerivedOverflow);
    assert_eq!(
        conservative_adapter(&unresolved_raw),
        ConservativeContact::Unknown
    );
    assert_eq!(
        conservative_adapter(&unresolved_accepted),
        ConservativeContact::Unknown
    );
    assert_eq!(conservative_adapter(&error), ConservativeContact::Unknown);

    let hit = span_fixture().intersect();
    let tangency = tangency_fixture().intersect();
    let miss = Fixture::new(
        [0.0, 0.0, 0.0],
        [0.0, 0.0, -1.0],
        0.0,
        10.0,
        [-1.0, -1.0, 2.0],
        [1.0, 1.0, 5.0],
    )
    .intersect();
    assert!(hit.is_ok() && tangency.is_ok() && miss.is_ok());
    assert_eq!(conservative_adapter(&hit), ConservativeContact::Contact);
    assert_eq!(
        conservative_adapter(&tangency),
        ConservativeContact::Contact
    );
    assert_eq!(conservative_adapter(&miss), ConservativeContact::NoContact);
}

#[test]
fn exact_oracle_arithmetic_self_checks() {
    let half = Fraction::new(BigInt::from_i64(1), BigInt::from_i64(2));
    assert_eq!(Fraction::from_f64(0.5).cmp(&half), Ordering::Equal);
    assert_eq!(next_down(3.0).to_bits(), 0x4007_ffff_ffff_ffff);
    assert_eq!(next_up(3.0).to_bits(), 0x4008_0000_0000_0001);

    let two = Fraction::from_i64(2);
    let one = Fraction::one();
    let sqrt_two = ExactT::root(one.clone(), &two);
    assert_eq!(
        sqrt_two.cmp(&ExactT::Rational(one.clone())),
        Ordering::Greater
    );
    let negative_sqrt_two = ExactT::root(one.negated(), &two);
    assert_eq!(
        negative_sqrt_two.cmp(&ExactT::Rational(one.negated())),
        Ordering::Less
    );
    assert_eq!(
        ExactT::root(Fraction::zero(), &two).cmp(&ExactT::rational(0.0)),
        Ordering::Equal
    );

    let large = BigInt::one().shl_bits(130).add(&BigInt::from_u64(17));
    let divisor = BigInt::from_u64(17);
    let (quotient, remainder) = large.div_mod_positive(&divisor);
    assert!(quotient.mul(&divisor).add(&remainder) == large);
    assert!(remainder.cmp_abs(&divisor) == Ordering::Less);
    assert!(BigInt::from_u64(144).is_perfect_square());
    assert!(!BigInt::from_u64(145).is_perfect_square());
}

fn equal_bound_span_fixture(minimum_x: f64, maximum_x: f64, bound: f64) -> Fixture {
    Fixture::new(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        bound,
        bound,
        [minimum_x, -1.0, -1.0],
        [maximum_x, 1.0, 1.0],
    )
}

fn assert_equal_bound_case(
    fixture: &Fixture,
    expected_outcome: ExactOutcome,
    raw_card: IntervalCard,
    raw_expected: &[f64],
    accepted_card: IntervalCard,
    accepted_expected: &[f64],
    context: &str,
) {
    assert_fixed_fixture(
        fixture,
        expected_outcome,
        raw_card,
        raw_expected,
        accepted_card,
        accepted_expected,
        StartPosition::Outside,
        context,
    );
}

#[test]
fn equal_bound_post_exit_minimal_regression() {
    let fixture = equal_bound_span_fixture(1.0, 2.0, 3.0);
    assert_equal_bound_case(
        &fixture,
        ExactOutcome::Miss,
        IntervalCard::Span,
        &[1.0, 2.0],
        IntervalCard::Empty,
        &[],
        "equal-bound/minimal-post-exit",
    );
}

#[test]
fn equal_bound_negative_raw_behind_origin_control() {
    let fixture = equal_bound_span_fixture(-2.0, -1.0, 0.0);
    assert_equal_bound_case(
        &fixture,
        ExactOutcome::Miss,
        IntervalCard::Span,
        &[-2.0, -1.0],
        IntervalCard::Empty,
        &[],
        "equal-bound/negative-raw-behind-origin",
    );
}

#[test]
fn equal_bound_raw_span_endpoint_matrix() {
    for (bound, expected_outcome, accepted_card, accepted_expected, name) in [
        (
            0.0,
            ExactOutcome::Miss,
            IntervalCard::Empty,
            &[][..],
            "before-enter",
        ),
        (
            1.0,
            ExactOutcome::Hit,
            IntervalCard::Point,
            &[1.0][..],
            "at-enter",
        ),
        (
            1.5,
            ExactOutcome::Hit,
            IntervalCard::Point,
            &[1.5][..],
            "inside",
        ),
        (
            2.0,
            ExactOutcome::Hit,
            IntervalCard::Point,
            &[2.0][..],
            "at-exit",
        ),
        (
            3.0,
            ExactOutcome::Miss,
            IntervalCard::Empty,
            &[][..],
            "after-exit",
        ),
    ] {
        let fixture = equal_bound_span_fixture(1.0, 2.0, bound);
        assert_equal_bound_case(
            &fixture,
            expected_outcome,
            IntervalCard::Span,
            &[1.0, 2.0],
            accepted_card,
            accepted_expected,
            &format!("equal-bound/span-{name}"),
        );
    }
}

#[test]
fn equal_bound_raw_point_controls() {
    for (bound, expected_outcome, accepted_card, accepted_expected, name) in [
        (
            0.0,
            ExactOutcome::Miss,
            IntervalCard::Empty,
            &[][..],
            "before",
        ),
        (
            1.0,
            ExactOutcome::Tangency,
            IntervalCard::Point,
            &[1.0][..],
            "at-point",
        ),
        (
            2.0,
            ExactOutcome::Miss,
            IntervalCard::Empty,
            &[][..],
            "after",
        ),
    ] {
        let fixture = equal_bound_span_fixture(1.0, 1.0, bound);
        assert_equal_bound_case(
            &fixture,
            expected_outcome,
            IntervalCard::Point,
            &[1.0],
            accepted_card,
            accepted_expected,
            &format!("equal-bound/raw-point-{name}"),
        );
    }
}

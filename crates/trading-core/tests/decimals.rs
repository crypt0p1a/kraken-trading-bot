//! What the proofs assume of `rust_decimal` (`src/decimal.rs`), checked

use rust_decimal::{Decimal, RoundingStrategy};

/// Deterministic random numbers (xorshift64*)
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }

    /// Up to eight digits, up to ten decimals, sometimes negative
    fn decimal(&mut self) -> Decimal {
        let digits = (self.next() % 10u64.pow(1 + (self.next() % 8) as u32)) as i64;
        let sign = if self.next().is_multiple_of(4) { -1 } else { 1 };
        Decimal::new(sign * digits, (self.next() % 11) as u32)
    }
}

/// The same number as an integer of 10^-20
fn exact(value: Decimal) -> i128 {
    assert!(value.scale() <= 20);
    value.mantissa() * 10i128.pow(20 - value.scale())
}

#[test]
fn the_constants_are_the_ones_assumed() {
    assert_eq!(exact(Decimal::ZERO), 0);
    assert_eq!(exact(Decimal::ONE), 10i128.pow(20));
    assert_eq!(exact(Decimal::ONE_HUNDRED), 10i128.pow(22));
}

#[test]
fn the_operations_are_the_ones_assumed() {
    let mut random = Random(7);
    for _ in 0..100_000 {
        let (a, b) = (random.decimal(), random.decimal());
        let (x, y) = (exact(a), exact(b));

        assert_eq!(exact(a + b), x + y, "{a} + {b}");
        assert_eq!(exact(a - b), x - y, "{a} - {b}");
        let product = a.mantissa() * b.mantissa() * 10i128.pow(20 - a.scale() - b.scale());
        assert_eq!(exact(a * b), product, "{a} * {b}");
        assert_eq!(exact(a.normalize()), x, "{a}");
        assert_eq!((a < b, a <= b), (x < y, x <= y), "{a}, {b}");
        assert_eq!((a > b, a >= b, a == b), (x > y, x >= y, x == y), "{a}, {b}");

        let mut assigned = a;
        assigned += b;
        assert_eq!(assigned, a + b);
        assigned = a;
        assigned -= b;
        assert_eq!(assigned, a - b);
        assigned = a;
        assigned *= b;
        assert_eq!(assigned, a * b);
    }
}

#[test]
fn the_roundings_are_the_ones_assumed() {
    let mut random = Random(11);
    for _ in 0..100_000 {
        let value = random.decimal();
        let decimals = (random.next() % 11) as u32;
        let (x, unit) = (exact(value), 10i128.pow(20 - decimals));

        let down = value.round_dp_with_strategy(decimals, RoundingStrategy::ToNegativeInfinity);
        let up = value.round_dp_with_strategy(decimals, RoundingStrategy::ToPositiveInfinity);
        assert!(
            exact(down) <= x && x < exact(down) + unit,
            "{value}: {down}"
        );
        assert!(x <= exact(up) && exact(up) < x + unit, "{value}: {up}");
        assert!(x < 0 || exact(down) >= 0);
    }
}

/// The one operation which isn't exact: a division keeps 28 digits
#[test]
fn a_division_is_exact_to_its_last_digits() {
    let mut random = Random(13);
    let tolerance = Decimal::new(1, 15);
    for _ in 0..100_000 {
        let (a, b) = (random.decimal(), random.decimal());
        if b.is_zero() {
            continue;
        }
        let error = ((a / b) * b - a).abs();
        assert!(error <= tolerance, "{a} / {b}: {error}");
    }
}

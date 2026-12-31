//! What the proofs assume of `rust_decimal`: exact numbers which never overflow. Seen by Verus only,
//! checked on random values by `tests/decimals.rs`

use core::cmp::Ordering;
use core::ops::{Add, AddAssign, Div, Mul, MulAssign, Sub, SubAssign};
use rust_decimal::{Decimal, RoundingStrategy};
use vstd::prelude::*;
use vstd::std_specs::cmp::*;
use vstd::std_specs::ops::*;

verus! {

#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExDecimal(Decimal);

#[verifier::external_type_specification]
#[allow(deprecated)]
pub struct ExRoundingStrategy(RoundingStrategy);

pub uninterp spec fn number(value: Decimal) -> real;

/// `value@`: the number, for the proofs
pub trait Number {
    spec fn view(&self) -> real;
}

impl Number for Decimal {
    open spec fn view(&self) -> real { number(*self) }
}

/// 10^-decimals
pub uninterp spec fn unit(decimals: u32) -> real;

pub axiom fn unit_of_no_decimals()
    ensures unit(0) == 1real;

pub assume_specification[ Decimal::ZERO ] -> (r: Decimal) ensures r@ == 0real;

pub assume_specification[ Decimal::ONE ] -> (r: Decimal) ensures r@ == 1real;

pub assume_specification[ Decimal::ONE_HUNDRED ] -> (r: Decimal) ensures r@ == 100real;

pub assume_specification[ Decimal::round_dp_with_strategy ](
    value: &Decimal, decimals: u32, strategy: RoundingStrategy,
) -> (r: Decimal)
    ensures
        strategy is ToNegativeInfinity ==> r@ <= value@ && value@ < r@ + unit(decimals),
        strategy is ToPositiveInfinity ==> value@ <= r@ && r@ < value@ + unit(decimals),
        value@ >= 0real ==> r@ >= 0real;

pub assume_specification[ Decimal::normalize ](value: &Decimal) -> (r: Decimal)
    ensures r@ == value@;

pub assume_specification[ <Decimal as Add<Decimal>>::add ](a: Decimal, b: Decimal) -> (r: Decimal)
    ensures r@ == a@ + b@;

pub assume_specification[ <Decimal as Sub<Decimal>>::sub ](a: Decimal, b: Decimal) -> (r: Decimal)
    ensures r@ == a@ - b@;

pub assume_specification[ <Decimal as Mul<Decimal>>::mul ](a: Decimal, b: Decimal) -> (r: Decimal)
    ensures r@ == a@ * b@;

pub assume_specification[ <Decimal as Div<Decimal>>::div ](a: Decimal, b: Decimal) -> (r: Decimal)
    ensures r@ == a@ / b@;

pub assume_specification[ <Decimal as AddAssign<Decimal>>::add_assign ](a: &mut Decimal, b: Decimal)
    ensures final(a)@ == old(a)@ + b@;

pub assume_specification[ <Decimal as SubAssign<Decimal>>::sub_assign ](a: &mut Decimal, b: Decimal)
    ensures final(a)@ == old(a)@ - b@;

pub assume_specification[ <Decimal as MulAssign<Decimal>>::mul_assign ](a: &mut Decimal, b: Decimal)
    ensures final(a)@ == old(a)@ * b@;

/// Allowed on any numbers
pub broadcast axiom fn adds(a: Decimal, b: Decimal)
    ensures #[trigger] a.add_req(b);

pub broadcast axiom fn subs(a: Decimal, b: Decimal)
    ensures #[trigger] a.sub_req(b);

pub broadcast axiom fn muls(a: Decimal, b: Decimal)
    ensures #[trigger] a.mul_req(b);

pub broadcast axiom fn adds_in_place(a: Decimal, b: Decimal)
    ensures #[trigger] a.add_assign_req(b);

pub broadcast axiom fn subs_in_place(a: Decimal, b: Decimal)
    ensures #[trigger] a.sub_assign_req(b);

pub broadcast axiom fn muls_in_place(a: Decimal, b: Decimal)
    ensures #[trigger] a.mul_assign_req(b);

/// Dividing by zero panics: the proofs must show it never happens
pub broadcast axiom fn divs(a: Decimal, b: Decimal)
    ensures #[trigger] a.div_req(b) == (b@ != 0real);

pub broadcast axiom fn comparisons(a: Decimal, b: Decimal)
    ensures
        <Decimal as PartialOrdSpec<Decimal>>::obeys_partial_cmp_spec(),
        #[trigger] a.partial_cmp_spec(&b) == Some(
            if a@ < b@ { Ordering::Less } else if a@ == b@ { Ordering::Equal } else { Ordering::Greater }
        );

pub broadcast group operations {
    adds, subs, muls, divs, adds_in_place, subs_in_place, muls_in_place, comparisons,
}

} // verus!

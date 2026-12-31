//! Prices and amounts of the limit orders, following the constraints of the pair. The fee rates are
//! ratios: 0.0025 for 0.25%

#[cfg(verus_keep_ghost)]
use crate::spec::*;
use rust_decimal::{Decimal, RoundingStrategy};
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
verus! { broadcast use crate::decimal::operations; }

/// The constraints of a pair on the orders
#[cfg_attr(verus_keep_ghost, verus_verify)]
#[derive(Clone, Copy)]
pub struct Limits {
    /// Decimals of the price
    pub price_decimals: u32,
    /// Increment of the price
    pub tick_size: Decimal,
    /// Decimals of the volume
    pub lot_decimals: u32,
    /// Minimum volume of an order, in the base
    pub ordermin: Decimal,
    /// Minimum cost of an order, in the quote
    pub costmin: Decimal,
}

/// `value`% as a ratio: 1.5 -> 0.015
#[cfg_attr(verus_keep_ghost, verus_verify, verus_spec(r =>
    ensures r@ == value@ / 100real
))]
pub fn percent(value: Decimal) -> Decimal {
    value / Decimal::ONE_HUNDRED
}

#[cfg_attr(verus_keep_ghost, verus_verify, verus_spec(r =>
    requires limits.tick_size@ > 0real
    ensures
        strategy is ToNegativeInfinity ==> r@ <= price@
            && price@ < r@ + unit(limits.price_decimals) + limits.tick_size@,
        strategy is ToPositiveInfinity ==> price@ <= r@
            && r@ < price@ + unit(limits.price_decimals) + limits.tick_size@,
))]
fn round_price(price: Decimal, limits: &Limits, strategy: RoundingStrategy) -> Decimal {
    let rounded = price.round_dp_with_strategy(limits.price_decimals, strategy);
    let ticks = (rounded / limits.tick_size).round_dp_with_strategy(0, strategy);
    #[cfg(verus_keep_ghost)]
    proof! {
        unit_of_no_decimals();
        in_ticks(rounded@, limits.tick_size@, ticks@);
    }
    (ticks * limits.tick_size).normalize()
}

/// The reference price minus `buy_below`%, rounded down
#[cfg_attr(verus_keep_ghost, verus_verify, verus_spec(r =>
    requires limits.tick_size@ > 0real
    ensures
        r@ <= reference@ * (1real - buy_below@ / 100real),
        reference@ * (1real - buy_below@ / 100real)
            < r@ + unit(limits.price_decimals) + limits.tick_size@,
))]
pub fn buy_price(reference: Decimal, buy_below: Decimal, limits: &Limits) -> Decimal {
    round_price(
        reference * (Decimal::ONE - percent(buy_below)),
        limits,
        RoundingStrategy::ToNegativeInfinity,
    )
}

/// Price at which selling `amount` brings back, fees deducted, at least `position_cost` plus
/// `sell_above`%: what couldn't be sold because of the rounding of the pair is paid as well.
/// Rounded up, to never get less
#[cfg_attr(verus_keep_ghost, verus_verify, verus_spec(r =>
    requires limits.tick_size@ > 0real, amount@ > 0real, fee_rate@ < 1real
    ensures
        amount@ * r@ * (1real - fee_rate@) >= position_cost@ * (1real + sell_above@ / 100real),
))]
pub fn sell_price(
    position_cost: Decimal,
    amount: Decimal,
    sell_above: Decimal,
    fee_rate: Decimal,
    limits: &Limits,
) -> Decimal {
    let wanted = position_cost * (Decimal::ONE + percent(sell_above));
    let kept = amount * (Decimal::ONE - fee_rate);
    #[cfg(verus_keep_ghost)]
    proof! { product_is_positive(amount@, 1real - fee_rate@); }
    let price = round_price(wanted / kept, limits, RoundingStrategy::ToPositiveInfinity);
    #[cfg(verus_keep_ghost)]
    proof! { price_pays(wanted@, amount@, 1real - fee_rate@, price@); }
    price
}

/// Amount of base to buy at `price` with `quote`, fees included, None when the pair doesn't
/// allow it
#[cfg_attr(verus_keep_ghost, verus_verify, verus_spec(r =>
    requires fee_rate@ >= 0real
    ensures r matches Some(amount) ==>
        amount@ * price@ * (1real + fee_rate@) <= quote@ && valid(amount@, price@, *limits),
))]
pub fn buy_amount(
    quote: Decimal,
    price: Decimal,
    fee_rate: Decimal,
    limits: &Limits,
) -> Option<Decimal> {
    if price <= Decimal::ZERO || quote <= Decimal::ZERO {
        return None;
    }
    let paid = price * (Decimal::ONE + fee_rate);
    #[cfg(verus_keep_ghost)]
    proof! {
        product_is_positive(price@, 1real + fee_rate@);
        quotient_is_positive(quote@, paid@);
    }
    let amount = round_amount(quote / paid, limits);
    #[cfg(verus_keep_ghost)]
    proof! { amount_is_paid(quote@, price@, 1real + fee_rate@, amount@); }
    if is_valid(amount, price, limits) {
        Some(amount)
    } else {
        None
    }
}

/// Rounds down `amount` to the decimals of the volume of the pair
#[cfg_attr(verus_keep_ghost, verus_verify, verus_spec(r =>
    ensures
        r@ >= 0real,
        amount@ >= 0real ==> r@ <= amount@,
        amount@ <= 0real ==> r@ == 0real,
))]
pub fn round_amount(amount: Decimal, limits: &Limits) -> Decimal {
    if amount <= Decimal::ZERO {
        return Decimal::ZERO;
    }
    amount
        .round_dp_with_strategy(limits.lot_decimals, RoundingStrategy::ToNegativeInfinity)
        .normalize()
}

/// Whether an order of `amount` at `price` respects the minimums of the pair
#[cfg_attr(verus_keep_ghost, verus_verify, verus_spec(r =>
    ensures r == valid(amount@, price@, *limits)
))]
pub fn is_valid(amount: Decimal, price: Decimal, limits: &Limits) -> bool {
    amount > Decimal::ZERO
        && price > Decimal::ZERO
        && amount >= limits.ordermin
        && amount * price >= limits.costmin
}

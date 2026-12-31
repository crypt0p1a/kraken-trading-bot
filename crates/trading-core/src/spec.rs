//! The words of the guarantees, and the steps of arithmetic Verus is told. Seen by Verus only

pub use crate::decimal::*;
use crate::ledger::{Execution, Side, Totals};
use crate::planner::Limits;
use crate::strategy::Decision;
use vstd::prelude::*;

verus! {

pub open spec fn valid(amount: real, price: real, limits: Limits) -> bool {
    amount > 0real && price > 0real && amount >= limits.ordermin@
        && amount * price >= limits.costmin@
}

/// A buy: by an active manager, without another open order, under the market, with its own money
pub open spec fn buy_is_right(d: Decision, amount: real, price: real) -> bool {
    &&& !d.has_open_order
    &&& d.active
    &&& valid(amount, price, d.limits)
    &&& price <= d.reference@ * (1real - d.buy_below@ / 100real)
    &&& amount * price * (1real + d.fee_rate@) <= d.quote@
}

/// A sell: never more than what is held, for what it cost + `sell_above`%, fees deducted
pub open spec fn sell_is_right(d: Decision, amount: real, price: real) -> bool {
    &&& !d.has_open_order
    &&& valid(amount, price, d.limits)
    &&& amount <= d.base@
    &&& d.position_cost@ > 0real
    &&& amount * price * (1real - d.fee_rate@)
        >= d.position_cost@ * (1real + d.sell_above@ / 100real)
}

/// No open order, no debt
pub open spec fn settled(t: Totals) -> bool {
    &&& t.quote_in_buy_order@ == 0real
    &&& t.base_in_sell_order@ == 0real
    &&& t.position_base@ == t.base@
    &&& t.quote@ >= 0real
    &&& t.base@ >= 0real
    &&& t.position_cost@ >= 0real
}

/// The money of a manager, what it holds counted for what it cost
pub open spec fn equity(t: Totals) -> real {
    t.quote@ + t.position_cost@
}

/// What an order still holds
pub open spec fn held(o: Execution) -> real {
    if o.is_final || o.volume@ - o.executed@ <= 0real { 0real } else { o.volume@ - o.executed@ }
}

/// `after` is `before` and the order
pub open spec fn counted(before: Totals, o: Execution, after: Totals) -> bool {
    match o.side {
        Side::Buy => {
            &&& after.quote@ == before.quote@ - (o.cost@ + o.fee@) - held(o) * o.limit@
            &&& after.quote_in_buy_order@ == before.quote_in_buy_order@ + held(o) * o.limit@
            &&& after.base@ == before.base@ + o.executed@
            &&& after.base_in_sell_order@ == before.base_in_sell_order@
            &&& after.position_base@ == before.position_base@ + o.executed@
            &&& after.position_cost@ == before.position_cost@ + (o.cost@ + o.fee@)
        },
        Side::Sell => {
            &&& after.quote@ == before.quote@ + (o.cost@ - o.fee@)
            &&& after.quote_in_buy_order@ == before.quote_in_buy_order@
            &&& after.base@ == before.base@ - o.executed@ - held(o)
            &&& after.base_in_sell_order@ == before.base_in_sell_order@ + held(o)
            &&& if o.executed@ >= before.position_base@ {
                after.position_base@ == 0real && after.position_cost@ == 0real
            } else if o.executed@ > 0real {
                &&& after.position_base@ == before.position_base@ - o.executed@
                &&& after.position_cost@ == before.position_cost@
                    * ((before.position_base@ - o.executed@) / before.position_base@)
            } else {
                &&& after.position_base@ == before.position_base@
                &&& after.position_cost@ == before.position_cost@
            }
        },
    }
}

pub proof fn product_is_positive(a: real, b: real)
    requires a > 0real, b > 0real
    ensures a * b > 0real
{
    assert(a * b > 0real) by (nonlinear_arith) requires a > 0real, b > 0real;
}

pub proof fn quotient_is_positive(a: real, b: real)
    requires a > 0real, b > 0real
    ensures a / b > 0real
{
    assert(a / b > 0real) by (nonlinear_arith) requires a > 0real, b > 0real;
}

/// `ticks` is `price / tick` rounded: in ticks or not, the same side and less than a tick away
pub proof fn in_ticks(price: real, tick: real, ticks: real)
    requires tick > 0real
    ensures
        ticks <= price / tick ==> ticks * tick <= price,
        price / tick < ticks + 1real ==> price < ticks * tick + tick,
        price / tick <= ticks ==> price <= ticks * tick,
        ticks < price / tick + 1real ==> ticks * tick < price + tick,
{
    let q = price / tick;
    assert(q * tick == price) by (nonlinear_arith) requires tick > 0real, q == price / tick;
    assert(ticks <= q ==> ticks * tick <= q * tick) by (nonlinear_arith) requires tick > 0real;
    assert(q < ticks + 1real ==> q * tick < ticks * tick + tick) by (nonlinear_arith) requires tick > 0real;
    assert(q <= ticks ==> q * tick <= ticks * tick) by (nonlinear_arith) requires tick > 0real;
    assert(ticks < q + 1real ==> ticks * tick < q * tick + tick) by (nonlinear_arith) requires tick > 0real;
}

pub proof fn price_pays(wanted: real, amount: real, kept: real, price: real)
    requires amount > 0real, kept > 0real, wanted / (amount * kept) <= price
    ensures amount * price * kept >= wanted
{
    product_is_positive(amount, kept);
    let d = amount * kept;
    let q = wanted / d;
    assert(q * d == wanted) by (nonlinear_arith) requires d > 0real, q == wanted / d;
    assert(q * d <= price * d) by (nonlinear_arith) requires d > 0real, q <= price;
    assert(amount * price * kept == price * d) by (nonlinear_arith) requires d == amount * kept;
}

pub proof fn amount_is_paid(quote: real, price: real, paid: real, amount: real)
    requires price > 0real, paid > 0real, amount <= quote / (price * paid)
    ensures amount * price * paid <= quote
{
    product_is_positive(price, paid);
    let d = price * paid;
    let q = quote / d;
    assert(q * d == quote) by (nonlinear_arith) requires d > 0real, q == quote / d;
    assert(amount * d <= q * d) by (nonlinear_arith) requires d > 0real, amount <= q;
    assert(amount * price * paid == amount * d) by (nonlinear_arith) requires d == price * paid;
}

} // verus!

//! A manager never loses, whatever the number of its orders. This calls the functions the bot runs
//! (`decide`, `Totals::apply`), and knows of them only what they guarantee. Seen by Verus only
//!
//! The money of a manager is its quote, plus what it holds counted for what it cost: a price going
//! down isn't a loss until something is sold.

use crate::ledger::{Execution, Side, Totals};
use crate::planner::Limits;
use crate::spec::*;
use crate::strategy::{Decision, Step, decide};
use rust_decimal::Decimal;
use vstd::prelude::*;

verus! {

/// What the bot reads before it decides
pub struct Market {
    pub active: bool,
    pub buy_below: Decimal,
    pub sell_above: Decimal,
    pub reference: Decimal,
    pub fee_rate: Decimal,
    pub limits: Limits,
}

pub open spec fn market_is_right(m: Market) -> bool {
    &&& m.limits.tick_size@ > 0real
    &&& 0real <= m.fee_rate@ < 1real
    &&& m.sell_above@ >= 0real
}

/// A limit order which closed, filled entirely, partially or not at all
pub open spec fn closed(o: Execution, amount: real) -> bool {
    &&& o.is_final
    &&& 0real <= o.executed@ <= amount
    &&& o.cost@ >= 0real
    &&& o.fee@ >= 0real
}

/// Bought at the limit or lower, for the fee expected or less
pub open spec fn bought(o: Execution, amount: real, price: real, m: Market) -> bool {
    &&& closed(o, amount)
    &&& o.side is Buy
    &&& o.cost@ <= o.executed@ * price
    &&& o.fee@ <= o.cost@ * m.fee_rate@
}

/// Sold at the limit or higher. The fee may be higher than expected, as long as `sell_above` covers
/// the rise
pub open spec fn sold(o: Execution, amount: real, price: real, m: Market) -> bool {
    &&& closed(o, amount)
    &&& o.side is Sell
    &&& o.cost@ >= o.executed@ * price
    &&& (o.cost@ - o.fee@) * (1real + m.sell_above@ / 100real) >= o.cost@ * (1real - m.fee_rate@)
}

/// Kraken: any prices and any executions, within what a limit order allows
pub trait Exchange {
    fn market(&mut self) -> (m: Market)
        ensures market_is_right(m);

    fn buy(&mut self, amount: Decimal, price: Decimal, m: &Market) -> (o: Execution)
        ensures bought(o, amount@, price@, *m);

    fn sell(&mut self, amount: Decimal, price: Decimal, m: &Market) -> (o: Execution)
        ensures sold(o, amount@, price@, *m);
}

/// A buy is paid with the money of the manager
proof fn buy_is_paid(quote: real, amount: real, price: real, rate: real, done: real, cost: real, fee: real)
    requires
        price > 0real, rate >= 0real, 0real <= done <= amount,
        cost <= done * price, fee <= cost * rate,
        amount * price * (1real + rate) <= quote,
    ensures cost + fee <= quote
{
    let kept = 1real + rate;
    assert(cost + fee <= cost * kept) by (nonlinear_arith)
        requires fee <= cost * rate, kept == 1real + rate;
    assert(done * price <= amount * price) by (nonlinear_arith)
        requires price > 0real, done <= amount;
    assert(cost * kept <= (amount * price) * kept) by (nonlinear_arith)
        requires cost <= amount * price, kept >= 1real;
}

/// A sale, even partial, brings back at least what the part sold cost
proof fn sale_pays(
    held: real, spent: real, amount: real, price: real, kept: real, margin: real,
    done: real, cost: real, net: real,
)
    requires
        0real < amount <= held, 0real <= done <= amount, spent > 0real,
        kept > 0real, margin >= 1real,
        cost >= done * price,
        net * margin >= cost * kept,
        amount * price * kept >= spent * margin,
    ensures
        net >= 0real,
        net >= spent - spent * ((held - done) / held),
        done >= held ==> net >= spent,
        done < held ==> spent * ((held - done) / held) >= 0real,
{
    assert(cost * kept >= (done * price) * kept) by (nonlinear_arith)
        requires cost >= done * price, kept > 0real;
    assert((net * margin) * amount >= ((done * price) * kept) * amount) by (nonlinear_arith)
        requires net * margin >= (done * price) * kept, amount > 0real;
    assert(((done * price) * kept) * amount == done * (amount * price * kept)) by (nonlinear_arith);
    assert(done * (amount * price * kept) >= done * (spent * margin)) by (nonlinear_arith)
        requires done >= 0real, amount * price * kept >= spent * margin;
    assert((net * amount) * margin == (net * margin) * amount) by (nonlinear_arith);
    assert((done * spent) * margin == done * (spent * margin)) by (nonlinear_arith);
    assert(net * amount >= done * spent) by (nonlinear_arith)
        requires (net * amount) * margin >= (done * spent) * margin, margin >= 1real;
    assert(done * spent >= 0real) by (nonlinear_arith) requires done >= 0real, spent > 0real;
    assert(net >= 0real) by (nonlinear_arith) requires net * amount >= 0real, amount > 0real;
    assert(net * held >= net * amount) by (nonlinear_arith) requires net >= 0real, held >= amount;

    let left = (held - done) / held;
    assert(left * held == held - done) by (nonlinear_arith)
        requires held > 0real, left == (held - done) / held;
    assert((spent - spent * left) * held == spent * done) by (nonlinear_arith)
        requires left * held == held - done;
    assert(spent * done == done * spent) by (nonlinear_arith);
    assert(net >= spent - spent * left) by (nonlinear_arith)
        requires net * held >= (spent - spent * left) * held, held > 0real;
    if done >= held {
        assert(net >= spent) by (nonlinear_arith)
            requires net * held >= done * spent, done == held, held > 0real;
    } else {
        assert(left >= 0real) by (nonlinear_arith) requires left * held > 0real, held > 0real;
        assert(spent * left >= 0real) by (nonlinear_arith) requires left >= 0real, spent > 0real;
    }
}

/// `turns` decisions of a manager and the orders they place, one after the other
pub fn never_loses<E: Exchange>(
    exchange: &mut E,
    budget: Decimal,
    holding: Option<Decimal>,
    turns: u64,
) -> (after: Totals)
    requires
        budget@ >= 0real,
        holding matches Some(held) ==> held@ >= 0real,
    ensures
        settled(after),
        equity(after) >= budget@,
{
    let mut totals = Totals::start(budget, holding);
    let mut left = turns;
    while left > 0
        invariant
            settled(totals),
            equity(totals) >= budget@,
        decreases left
    {
        left = left - 1;
        let m = exchange.market();
        let decision = Decision {
            quote: totals.quote,
            base: totals.base,
            position_cost: totals.position_cost,
            has_open_order: false,
            active: m.active,
            buy_below: m.buy_below,
            sell_above: m.sell_above,
            reference: m.reference,
            fee_rate: m.fee_rate,
            limits: m.limits,
        };
        match decide(&decision) {
            Step::Buy { amount, price } => {
                let order = exchange.buy(amount, price, &m);
                proof {
                    buy_is_paid(totals.quote@, amount@, price@, m.fee_rate@,
                        order.executed@, order.cost@, order.fee@);
                    assert(held(order) * order.limit@ == 0real) by (nonlinear_arith)
                        requires held(order) == 0real;
                }
                totals.apply(&order);
            }
            Step::Sell { amount, price } => {
                let order = exchange.sell(amount, price, &m);
                proof {
                    sale_pays(totals.base@, totals.position_cost@, amount@, price@,
                        1real - m.fee_rate@, 1real + m.sell_above@ / 100real,
                        order.executed@, order.cost@, order.cost@ - order.fee@);
                }
                totals.apply(&order);
            }
            _ => {}
        }
    }
    totals
}

} // verus!

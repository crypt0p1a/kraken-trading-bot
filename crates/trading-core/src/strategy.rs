//! What a manager does next

use crate::planner::{self, Limits};
#[cfg(verus_keep_ghost)]
use crate::spec::*;
use rust_decimal::Decimal;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
verus! { broadcast use crate::decimal::operations; }

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub enum Step {
    /// An order of the manager is open: nothing to do until it closes
    Wait,
    /// A closing manager has nothing to sell
    Closed,
    /// The minimums of the pair don't allow a buy at this price
    TooSmall {
        price: Decimal,
    },
    Buy {
        amount: Decimal,
        price: Decimal,
    },
    Sell {
        amount: Decimal,
        price: Decimal,
    },
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub struct Decision {
    /// What the manager has to buy with
    pub quote: Decimal,
    /// What it has to sell, and what it cost
    pub base: Decimal,
    pub position_cost: Decimal,
    pub has_open_order: bool,
    /// False for a closing manager: it sells what it holds but doesn't buy
    pub active: bool,
    pub buy_below: Decimal,
    pub sell_above: Decimal,
    /// Last price of the pair
    pub reference: Decimal,
    pub fee_rate: Decimal,
    pub limits: Limits,
}

/// Waits for its open order, sells what it holds or buys with everything it has
#[cfg_attr(verus_keep_ghost, verus_verify, verus_spec(r =>
    requires
        decision.limits.tick_size@ > 0real,
        0real <= decision.fee_rate@ < 1real,
    ensures
        decision.has_open_order ==> r is Wait,
        r matches Step::Buy { amount, price } ==> buy_is_right(*decision, amount@, price@),
        r matches Step::Sell { amount, price } ==> sell_is_right(*decision, amount@, price@),
))]
pub fn decide(decision: &Decision) -> Step {
    if decision.has_open_order {
        return Step::Wait;
    }

    if decision.base > Decimal::ZERO && decision.position_cost > Decimal::ZERO {
        let amount = planner::round_amount(decision.base, &decision.limits);
        if amount > Decimal::ZERO {
            let price = planner::sell_price(
                decision.position_cost,
                amount,
                decision.sell_above,
                decision.fee_rate,
                &decision.limits,
            );
            if planner::is_valid(amount, price, &decision.limits) {
                return Step::Sell { amount, price };
            }
        }
        // otherwise, too small to be sold: buying more
    }

    if !decision.active {
        return Step::Closed;
    }

    let price = planner::buy_price(decision.reference, decision.buy_below, &decision.limits);
    match planner::buy_amount(decision.quote, price, decision.fee_rate, &decision.limits) {
        Some(amount) => Step::Buy { amount, price },
        None => Step::TooSmall { price },
    }
}

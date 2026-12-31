//! What a manager has, order after order. The fees are in the quote (`fciq`)

#[cfg(verus_keep_ghost)]
use crate::spec::*;
use rust_decimal::Decimal;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
verus! { broadcast use crate::decimal::operations; }

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[derive(Clone, Copy)]
pub enum Side {
    Buy,
    Sell,
}

/// An order, what was executed of it
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub struct Execution {
    pub side: Side,
    pub volume: Decimal,
    pub executed: Decimal,
    /// Quote paid (buy) or received (sell), fees excluded
    pub cost: Decimal,
    pub fee: Decimal,
    /// Price of the order, 0 when unknown
    pub limit: Decimal,
    /// The order won't change anymore
    pub is_final: bool,
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub struct Totals {
    /// Quote available to buy, not including what an open buy order holds
    pub quote: Decimal,
    pub quote_in_buy_order: Decimal,
    /// Base available to sell, not including what an open sell order holds
    pub base: Decimal,
    pub base_in_sell_order: Decimal,
    /// What has been bought and not sold yet, with what it cost, fees included
    pub position_base: Decimal,
    pub position_cost: Decimal,
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
impl Totals {
    /// A manager starting with its budget, or with `holding` of the base bought with all of it
    #[cfg_attr(verus_keep_ghost, verus_spec(r =>
        requires budget@ >= 0real, holding matches Some(held) ==> held@ >= 0real
        ensures settled(r), equity(r) == budget@
    ))]
    pub fn start(budget: Decimal, holding: Option<Decimal>) -> Self {
        let (quote, base, position_cost) = match holding {
            Some(held) => (Decimal::ZERO, held, budget),
            None => (budget, Decimal::ZERO, Decimal::ZERO),
        };
        Self {
            quote,
            quote_in_buy_order: Decimal::ZERO,
            base,
            base_in_sell_order: Decimal::ZERO,
            position_base: base,
            position_cost,
        }
    }

    /// Counts the next order
    #[cfg_attr(verus_keep_ghost, verus_spec(
        ensures counted(*old(self), *order, *final(self))
    ))]
    pub fn apply(&mut self, order: &Execution) {
        let executed = order.executed;

        match order.side {
            Side::Buy => {
                let spent = order.cost + order.fee;
                self.quote -= spent;
                self.base += executed;
                self.position_base += executed;
                self.position_cost += spent;
            }
            Side::Sell => {
                self.quote += order.cost - order.fee;
                self.base -= executed;

                if executed >= self.position_base {
                    self.position_base = Decimal::ZERO;
                    self.position_cost = Decimal::ZERO;
                } else if executed > Decimal::ZERO {
                    self.position_cost *= (self.position_base - executed) / self.position_base;
                    self.position_base -= executed;
                }
            }
        }

        if !order.is_final {
            let remaining = order.volume - executed;
            if remaining > Decimal::ZERO {
                match order.side {
                    Side::Buy => {
                        let held = remaining * order.limit;
                        self.quote -= held;
                        self.quote_in_buy_order += held;
                    }
                    Side::Sell => {
                        self.base -= remaining;
                        self.base_in_sell_order += remaining;
                    }
                }
            }
        }
    }
}

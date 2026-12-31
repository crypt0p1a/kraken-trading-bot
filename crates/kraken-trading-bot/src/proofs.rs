//! Proofs on the Rust itself, by Kani: every value of the ranges below, no example. The ranges are
//! small and the pair is one: the decimals are too heavy for more, the prices for any. The proofs
//! on every value are the ones of `trading-core`, by Verus
//!
//!     cargo kani -p kraken-trading-bot

use crate::ledger::Balances;
use crate::pair::PairRules;
use crate::planner::{is_valid, round_amount};
use crate::strategy::{Action, Decision, decide};
use rust_decimal::Decimal;

fn rules() -> PairRules {
    PairRules {
        key: String::new(),
        altname: String::new(),
        base_asset: String::new(),
        quote_asset: String::new(),
        price_decimals: 1,
        tick_size: Decimal::new(1, 1),
        lot_decimals: 2,
        ordermin: Decimal::new(1, 2),
        costmin: Decimal::new(5, 1),
    }
}

fn any(scale: u32) -> Decimal {
    Decimal::new(i64::from(kani::any::<i16>()), scale)
}

/// An order without an amount, without a price or under the minimum volume is never valid
#[kani::proof]
#[kani::unwind(6)]
fn a_valid_order_has_an_amount_and_a_price() {
    let (amount, price) = (any(2), any(1));
    if is_valid(amount, price, &rules()) {
        assert!(amount > Decimal::ZERO);
        assert!(price > Decimal::ZERO);
        assert!(amount >= rules().ordermin);
    }
}

/// An amount is never rounded up: nothing is sold which isn't held
#[kani::proof]
#[kani::unwind(6)]
fn an_amount_is_never_rounded_up() {
    let amount = any(4);
    let rounded = round_amount(amount, &rules());
    assert!(rounded >= Decimal::ZERO);
    assert!(rounded <= amount.max(Decimal::ZERO));
}

/// Whatever the manager has and the market does, no order while one is open
#[kani::proof]
#[kani::unwind(6)]
fn no_second_order_while_one_is_open() {
    let balances = Balances {
        quote_available: any(2),
        quote_in_buy_order: any(2),
        base_available: any(4),
        base_in_sell_order: any(4),
        position_cost: any(2),
        entry_price: None,
    };
    let action = decide(&Decision {
        balances: &balances,
        has_open_order: true,
        active: kani::any(),
        buy_below: any(2),
        sell_above: any(2),
        reference: any(1),
        fee_rate: any(4),
        rules: &rules(),
    });
    assert!(matches!(action, Action::Wait));
}

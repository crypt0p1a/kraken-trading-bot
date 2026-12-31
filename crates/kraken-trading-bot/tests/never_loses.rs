//! What `trading-core` proves on exact numbers, on the bot and the real `rust_decimal`: random markets
//! and executions

use kraken_spot_api::trading::{OrderSide, OrderStatus};
use kraken_trading_bot::ledger::{self, Balances};
use kraken_trading_bot::order::BotOrder;
use kraken_trading_bot::pair::PairRules;
use kraken_trading_bot::planner;
use kraken_trading_bot::strategy::{Action, Decision, decide};
use rust_decimal::{Decimal, RoundingStrategy};

/// An integer, with `decimals` decimals
fn n(text: &str, decimals: u32) -> Decimal {
    Decimal::from_i128_with_scale(text.parse().expect(text), decimals)
}

fn rules(price_decimals: u32, ticks: i64, lot_decimals: u32) -> PairRules {
    PairRules {
        key: "XXBTZEUR".into(),
        altname: "XBTEUR".into(),
        base_asset: "XXBT".into(),
        quote_asset: "ZEUR".into(),
        price_decimals,
        tick_size: Decimal::new(ticks, price_decimals),
        lot_decimals,
        ordermin: Decimal::ZERO,
        costmin: Decimal::ZERO,
    }
}

/// side, volume, executed, cost, fee, limit, whether it's final
fn order(time: usize, text: &str) -> BotOrder {
    let fields: Vec<&str> = text.split(',').collect();
    let [side, volume, executed, cost, fee, limit, is_final] = fields[..] else {
        panic!("{text}");
    };
    BotOrder {
        txid: format!("O{time}"),
        manager_id: 1,
        pair: "XBTEUR".into(),
        side: match side {
            "buy" => OrderSide::Buy,
            "sell" => OrderSide::Sell,
            other => panic!("{other}"),
        },
        // a final order is one whatever ended it
        status: match (is_final, time % 3) {
            ("0", _) => OrderStatus::Open,
            (_, 0) => OrderStatus::Closed,
            (_, 1) => OrderStatus::Canceled,
            _ => OrderStatus::Expired,
        },
        volume: n(volume, 8),
        volume_executed: n(executed, 8),
        cost: n(cost, 14),
        fee: n(fee, 8),
        limit_price: Some(n(limit, 6)),
        average_price: None,
        open_time: time as f64,
        close_time: None,
        expire_time: None,
    }
}

/// In [from, until], with `decimals` decimals
fn random(random: &mut fastrand::Rng, from: i64, until: i64, decimals: u32) -> Decimal {
    Decimal::new(random.i64(from..=until), decimals)
}

fn equity(balances: &Balances) -> Decimal {
    balances.quote_available + balances.position_cost
}

/// `never_loses` on the decimals of the bot, which the proof has exact: 28 digits,
/// the last one rounded. 400 managers, 60 orders each, on any market
#[test]
fn a_manager_never_loses_whatever_the_market_and_the_executions() {
    let mut rng = fastrand::Rng::with_seed(20261231);
    // what the roundings of 60 orders can cost, far under a hundred-millionth
    let rounding = Decimal::new(1, 15);
    let mut sells = 0;
    for manager in 0..400 {
        let (decimals, ticks, lots, price) = *rng
            .choice(&[
                (1, 1, 8, 50_000),
                (2, 1, 8, 2_000),
                (2, 5, 8, 80),
                (5, 1, 8, 1),
            ])
            .unwrap();
        let rules = PairRules {
            costmin: Decimal::new(5, 1),
            ..rules(decimals, ticks, lots)
        };
        let budget = random(&mut rng, 1_000, 20_000, 2);
        let mut reference = Decimal::from(price);
        let mut orders: Vec<BotOrder> = Vec::new();
        let mut before = ledger::compute(budget, &orders);

        for time in 0..60 {
            reference = (reference * random(&mut rng, 8_000, 12_500, 4))
                .round_dp(6)
                .clamp(Decimal::new(price, 1), Decimal::from(price * 10));
            let fee_rate = random(&mut rng, 0, 90, 4);
            let (side, amount, limit) = match decide(&Decision {
                balances: &before,
                has_open_order: false,
                active: true,
                buy_below: random(&mut rng, 0, 80_000, 4),
                sell_above: random(&mut rng, 1, 60_000, 4),
                reference,
                fee_rate,
                rules: &rules,
            }) {
                Action::Buy { amount, price } => (OrderSide::Buy, amount, price),
                Action::Sell { amount, price } => (OrderSide::Sell, amount, price),
                _ => continue,
            };
            let executed = match rng.u8(0..4) {
                0 => Decimal::ZERO,
                1 => planner::round_amount(amount * random(&mut rng, 1, 999, 3), &rules),
                _ => amount,
            };
            let cost = executed * limit;
            orders.push(BotOrder {
                side,
                status: OrderStatus::Closed,
                volume: amount,
                volume_executed: executed,
                cost,
                fee: (cost * fee_rate).round_dp_with_strategy(8, RoundingStrategy::ToZero),
                limit_price: Some(limit),
                ..order(time, "buy,0,0,0,0,0,1")
            });

            let after = ledger::compute(budget, &orders);
            let context = format!("manager {manager}, order {time}: {before:?} -> {after:?}");
            assert!(after.quote_available >= -rounding, "{context}");
            assert!(after.base_available >= Decimal::ZERO, "{context}");
            assert!(equity(&after) >= equity(&before) - rounding, "{context}");
            sells += usize::from(side == OrderSide::Sell && executed > Decimal::ZERO);
            before = after;
        }
        assert!(equity(&before) >= budget - rounding);
    }
    assert!(sells > 1_000, "{sells}");
}

/// What an open buy holds is still the manager's
#[test]
fn an_open_order_changes_nothing_of_what_a_manager_is_worth() {
    let price = Decimal::from(50_000);
    let budget = Decimal::from(100);
    let open = [order(
        1,
        "buy,100000,40000,2000000000000000,5000000,50000000000,0",
    )];
    let balances = ledger::compute(budget, &open);
    assert!(balances.quote_in_buy_order > Decimal::ZERO);
    // 20 bought at the price of the market, for a fee of 0.05
    assert_eq!(balances.value(price), budget - Decimal::new(5, 2));
}

/// Even for a pair without minimums
#[test]
fn nothing_is_never_a_valid_order() {
    let rules = rules(1, 1, 8);
    assert!(!planner::is_valid(Decimal::ZERO, Decimal::ONE, &rules));
    assert!(!planner::is_valid(Decimal::ONE, Decimal::ZERO, &rules));
    assert!(planner::is_valid(Decimal::ONE, Decimal::ONE, &rules));
}

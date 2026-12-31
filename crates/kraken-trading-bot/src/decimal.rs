//! Exact decimals: the amounts of the bot are computed with [`rust_decimal::Decimal`], never with floats. The
//! models of `kraken-spot-api` already hold exact decimals, parsed from the strings of Kraken

pub use trading_core::planner::percent;

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;
    use std::str::FromStr;

    #[test]
    fn computes_the_percents() {
        assert_eq!(
            percent(Decimal::from_str("1.5").unwrap()),
            Decimal::from_str("0.015").unwrap()
        );
    }
}

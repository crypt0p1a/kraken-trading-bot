//! What a manager buys, sells and counts: the calculations of the bot which move money, and nothing
//! else. No network, no database, no text.
//!
//! What each function guarantees is written on it (`verus_spec`) and proved by
//! [Verus](https://github.com/verus-lang/verus) for every value, on this code: `scripts/verus.sh`. A
//! normal build doesn't see any of it. What the proofs assume: `doc/formal-verification.md`.

#[cfg(verus_keep_ghost)]
pub mod decimal;
pub mod ledger;
#[cfg(verus_keep_ghost)]
pub mod never_loses;
pub mod planner;
#[cfg(verus_keep_ghost)]
pub mod spec;
pub mod strategy;

pub use ledger::{Execution, Side, Totals};
pub use planner::Limits;
pub use strategy::{Decision, Step};

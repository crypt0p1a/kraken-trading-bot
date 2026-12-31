# Formal verification

What is proved of the bot, for every value and not for examples; what is only tested. The proofs are
in the Rust, on the functions which run: there is no model, no copy.

## What is proved

[`trading-core`](../crates/trading-core) holds the calculations which move money. The guarantees are
written on its functions, and [Verus](https://github.com/verus-lang/verus) proves them on their body:

| Function | Guarantees |
|----------|------------|
| `buy_price` | `buy_below`% under the reference or lower, and less than a decimal and a tick from it |
| `sell_price` | selling at this price pays, fees deducted, for the cost + `sell_above`% |
| `buy_amount` | never more than the money given, fees included; the minimums of the pair |
| `round_amount` | never more than the amount, never negative |
| `decide` | nothing while an order is open; a buy only by an active manager, under the market, with its own money; a sell never of more than what is held, for its cost + `sell_above`% |
| `Totals::apply` | exactly what the order changes, for each total |
| `Totals::start` | the budget, without debt nor open order |
| **`never_loses`** | whatever the market does, whatever part of each order is executed, over any number of orders: a manager has no debt and never less than its budget, **what it holds counted for what it cost** |

No division by zero either: it must be proved before each one.

`never_loses` calls `decide` and `Totals::apply`, and knows of them only their guarantees. They are
**transitive**: a crate which depends on `trading-core` can rely on them the same way, if Verus checks
it too. `kraken-trading-bot` isn't checked by Verus: that it calls these functions as they ask (a tick
above 0, a fee rate from 0 to 1) and what it does of their result is tested, not proved.

The bot pays nothing for it: a normal build doesn't see the guarantees, nor `vstd`.

[Kani](https://github.com/model-checking/kani) proves three simpler properties with the real
`rust_decimal`, on small ranges and one pair: [`proofs.rs`](../crates/kraken-trading-bot/src/proofs.rs).

## What is assumed

- **The numbers are exact and never overflow**: [`decimal.rs`](../crates/trading-core/src/decimal.rs),
  the only file Verus takes at its word. `tests/decimals.rs` checks it on 100,000 random values an
  operation. **Division isn't exact**: it keeps 28 digits, so that a guarantee can be missed by the
  last of them.
- **Kraken keeps its word**: a limit order is never executed at a worse price than its limit, and
  the balances and executions it tells are right.
- **The fee of a buy is at most its rate**, and the fee of a sell doesn't rise beyond `sell_above`
  while it's open: `(1 - new fee) × (1 + sell_above) ≥ 1 - old fee`. With 0.8% and a fee of 0.40%, it
  would have to go over 1.19%.
- **Nobody touches the account**: crypto sold or withdrawn by hand leaves the managers with positions
  which don't exist anymore, their sells refused at each tick.
- `never_loses` takes the orders one after the other, once closed: the money an open order holds is in
  the guarantee of `apply`, not in the loop.

## What it doesn't say

- **Not that the bot makes money.** A position is counted for what it cost: when the market falls,
  it's worth less, and its sell can wait forever.
- Nothing of the network, the database, the synchronization with Kraken, the money of the account
  shared between the buys of a tick, the trailing of the buys, the virtual managers, the notifications,
  the dashboard: tested only.

## Do the proofs see a bug?

Six put on purpose in a copy were all refused: a sell price rounded down, the fee left out of a buy, or
of a sell, an order while one is open, a closing manager which buys, a fee without a limit. So was
"false", asked from what is assumed.

## Running it

```sh
scripts/verus.sh                          # the proofs
cargo kani -p kraken-trading-bot --lib    # the three of Kani, a minute or two
```

#!/bin/sh
# The proofs on the calculations the bot runs, written in crates/trading-core. To run after a change of
# this crate. Needs cargo-verus in the PATH, and the toolchain it asks for
# (https://github.com/verus-lang/verus/releases), glibc 2.39 or later: Debian 13, Ubuntu 24.04.
set -eu

cd "$(dirname "$0")/.."
exec cargo verus verify --locked -p trading-core --features proofs "$@"

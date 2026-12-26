#!/bin/bash
# Does a library whose file is taken away ask the cache again? Run: ask-again-trial.sh <sccache> <empty scratch dir>
# Two crates, `up` built on `low`, compiled into a cache of their own; then `low`'s file taken away, with the cache whole and with it
# emptied. Each line's hits and misses are that build's.
S=$1 D=$2
mkdir -p "$D/w/low/src" "$D/w/up/src" && cd "$D/w" || exit 1
printf '[workspace]\nmembers = ["low", "up"]\nresolver = "2"\n' > Cargo.toml
printf '[package]\nname = "low"\nversion = "0.1.0"\n' > low/Cargo.toml
printf '[package]\nname = "up"\nversion = "0.1.0"\n[dependencies]\nlow = { path = "../low" }\n' > up/Cargo.toml
echo 'pub fn low() -> u8 { 1 }' > low/src/lib.rs
echo 'pub fn up() -> u8 { low::low() }' > up/src/lib.rs
export SCCACHE_DIR=$D/c SCCACHE_SERVER_UDS=$D/s SCCACHE_CLIENT_SIDE=1 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=$D/t
build() {
  "$S" --start-server > /dev/null 2>&1
  RUSTC_WRAPPER=$S cargo build --offline --quiet --lib --examples -p low -p up
  echo "$1: $("$S" --show-stats | grep -E '^Cache (hits|misses) +[0-9]' | tr -s ' ' | tr '\n' ' ')$(ls "$D"/t/debug/deps/liblow-*.rlib | wc -l) file of low"
  "$S" --stop-server > /dev/null 2>&1
}
build "first"
build "nothing moved"
rm "$D"/t/debug/deps/liblow-*.rlib; build "file away, cache whole"
rm "$D"/t/debug/deps/liblow-*.rlib; rm -r "$D"/c/?; build "file away, cache emptied"

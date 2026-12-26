#!/usr/bin/env bash
# build.sh <opt>...: the seven guard crates at that level: their libraries, then each one's test build, from nothing (outside libraries kept)
set -uo pipefail
K=/diagram/.git/l7r-tmp-kept/builders/standalone-s1906-w; W=$K/src; T=/diagram/.worktrees/b9
. $T/scripts/hooks/lib/build-slot.sh
cargo=$HOME/.cargo/bin/cargo; build_slot_cargo $cargo
export CARGO_TARGET_DIR=$K/target
TIMEFORMAT='wall %R user %U sys %S'
C="run_state upkeep session builders questions tree_rules ."
cd $W/rust || exit 1
for o in "$@"; do
cfg=(); for p in l7r_guard l7r_guard_{run_state,upkeep,session,builders,questions,tree_rules}; do cfg+=(--config "profile.dev.package.$p.opt-level=$o"); done
BUILD_SLOT_TARGET=$K/target/debug build_slot_take "standalone-s1906 measure" "" "$T" s1906-measure build
# everything once, so that what follows compiles these crates alone
[ -e $K/warm-$o ] || { $cargo test -q --no-run --lib --manifest-path guard/Cargo.toml "${cfg[@]}" 2>&1 | tail -3; touch $K/warm-$o; }
rm -rf $K/target/debug/incremental/l7r_guard* ; find $K/target/debug/deps $K/target/debug/.fingerprint -maxdepth 1 -name '*l7r_guard*' ! -name '*command_rules*' -exec rm -rf {} +
echo "== o$o load $(cut -d' ' -f1-3 /proc/loadavg)"
echo -n "libraries "; time $cargo build -q --lib --manifest-path guard/Cargo.toml "${cfg[@]}" 2>>$K/err
for c in $C; do echo -n "$c "; time $cargo test -q --no-run --lib --manifest-path guard/$c/Cargo.toml "${cfg[@]}" 2>>$K/err; done
mkdir -p $K/bin-$o; for c in $C; do n=l7r_guard; [ $c = . ] || n=l7r_guard_$c
 cp "$(ls -t $K/target/debug/deps/$n-* | grep -E "/$n-[0-9a-f]+$" | head -1)" $K/bin-$o/$n; done
build_slot_drop
done
echo DONE load "$(cut -d' ' -f1-3 /proc/loadavg)"

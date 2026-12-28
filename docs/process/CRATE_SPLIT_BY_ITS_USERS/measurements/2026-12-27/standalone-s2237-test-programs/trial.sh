#!/bin/bash
# The crate's test programs built after an edit, before the cut and after it (S2237): `trial.sh <tree with the cut> <commit before it> <scratch dir>`.
# One clone, one target of its own, a compiler place taken as any build takes one; three edits each of a function's body in a flow case and in the lane's own code. Printed: the seconds
# waited, the processor seconds, how many units cargo compiled, and the load.
set -u
tree=$1 before=$2 K=$3; rm -rf "$K"; mkdir -p "$K"
git clone -q --shared --no-checkout "$tree" "$K/src"; git -C "$K/src" checkout -q --detach "$before"
. "$tree/scripts/hooks/lib/build-slot.sh"
cargo=$HOME/.cargo/bin/cargo; build_slot_cargo "$cargo"
export CARGO_TARGET_DIR=$K/target CARGO_INCREMENTAL=1; cd "$K/src"
BUILD_SLOT_TARGET=$K/target/debug build_slot_take "standalone-s2237 measure" "" "$tree" s2237-measure build
build() { "$cargo" test --manifest-path rust/Cargo.toml --offline --tests --no-run "${P[@]}" 2>&1; }
one() { # <label> <file> <n>
    printf 'fn trial_%s() -> usize { [%s_usize, 2].iter().sum() }\n#[test]\nfn trial_t%s() { assert!(trial_%s() > 0); }\n' "$3" "$3" "$3" "$3" >> "$2"
    local t; TIMEFORMAT='%R waited, %U processor'
    { time n=$(build | grep -c '^ *Compiling' || true); } 2> "$K/t"; [ "$n" -gt 0 ] || { echo "$1: nothing compiled, no figure"; exit 1; }; echo "$1: $(cat "$K/t") s, $n compiled, load $(cut -d' ' -f1 /proc/loadavg)"
}
side() { # <name> <flow dir>
    build > "$K/$1.log" || { tail -20 "$K/$1.log"; exit 1; }
    for i in 1 2 3; do one "$1, a flow case edited" "$2/src/flow/tests/tick.rs" "$i"; done
    for i in 4 5 6; do one "$1, the lane's own test edited" rust/gate/crates/lane/src/quiet_job/tests.rs "$i"; done
}
G=rust/gate/crates
P=(-p l7r_gate_lane); side "before the cut" $G/lane
git checkout -q -- . ; rm -rf rust; tar -C "$tree" --exclude=rust/target -cf - rust | tar -xmf -
P=(-p l7r_gate_lane -p l7r_gate_lane_flow); build > "$K/both.log" || { tail -20 "$K/both.log"; exit 1; }
P=(-p l7r_gate_lane_flow); build >/dev/null; for i in 1 2 3; do one "after it, a flow case edited" $G/lane_flow/src/flow/tests/tick.rs "$i"; done
P=(-p l7r_gate_lane); build >/dev/null; for i in 4 5 6; do one "after it, the lane's own test edited" $G/lane/src/quiet_job/tests.rs "$i"; done
build_slot_drop
rm -rf "$K"

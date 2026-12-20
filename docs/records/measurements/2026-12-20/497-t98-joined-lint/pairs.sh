#!/usr/bin/env bash
# `lint --fix`'s clippy calls over one family's crates, crate by crate (each: two fix passes, two strict ones) against joined: the same
# four passes in one call each, then each crate's own strict passes. Both arms of a pair under one slot hold with the machine's token
# pool: pairs.sh <out file>   (from the tree's root). The edit is a touch of `plan`, which every other crate here builds on.
out=$1; export PATH="$HOME/.cargo/bin:$PATH" CARGO_TARGET_DIR="$HOME/.cache/l7r-cargo-target/${PWD##*/}"
. scripts/hooks/lib/build-slot.sh
trap build_slot_drop EXIT
G=rust/gate/crates; C=(plan reviews task lane_base lane_batch lane_watch); J=--message-format=json-render-diagnostics
FIX=(--fix --allow-dirty --allow-staged); STRICT=(-- -D warnings --no-deps)
units() { python3 -I -c '
import json, sys
got = set()
for line in sys.stdin:
    try: v = json.loads(line)
    except ValueError: continue
    if v.get("reason") == "compiler-artifact" and v.get("fresh") is False: got.add((v["package_id"], v["target"]["name"], str(v["profile"]), str(v["features"])))
print(len(got))'; }
lint() { cargo clippy --quiet --all-targets "$@" >>"$out.json" 2>>"$out.err" || rc=1; }
own() { local c; for c in "${C[@]}"; do lint $J --manifest-path $G/$c/Cargo.toml "${STRICT[@]}"; lint --all-features $J --manifest-path $G/$c/Cargo.toml "${STRICT[@]}"; done; }
arm() { # <each|joined>
  local rc=0 t0 t1 t2 a=- b c l0 p=(); touch $G/plan/src/lib.rs; : > "$out.json"; l0=$(cut -d' ' -f1 /proc/loadavg); t0=$EPOCHREALTIME
  if [ $1 = each ]; then
    for c in "${C[@]}"; do lint "${FIX[@]}" --manifest-path $G/$c/Cargo.toml; lint --all-features "${FIX[@]}" --manifest-path $G/$c/Cargo.toml
      lint $J --manifest-path $G/$c/Cargo.toml "${STRICT[@]}"; lint --all-features $J --manifest-path $G/$c/Cargo.toml "${STRICT[@]}"; done
    t1=$EPOCHREALTIME; t2=$t1
  else
    for c in "${C[@]}"; do p+=(-p l7r_gate_$c); done
    lint "${FIX[@]}" "${p[@]}" --manifest-path $G/plan/Cargo.toml; lint --all-features "${FIX[@]}" "${p[@]}" --manifest-path $G/plan/Cargo.toml
    lint --keep-going $J "${p[@]}" --manifest-path $G/plan/Cargo.toml "${STRICT[@]}"
    lint --keep-going --all-features $J "${p[@]}" --manifest-path $G/plan/Cargo.toml "${STRICT[@]}"
    t1=$EPOCHREALTIME; a=$(units < "$out.json"); : > "$out.json"; own; t2=$EPOCHREALTIME
  fi
  b=$(units < "$out.json")
  python3 -I -c "print('%-6s crates ${#C[@]}  first %6.1f s  own after %5.1f s  joined units $a  own units $b  rc $rc  load $l0' % ('$1', $t1-$t0, $t2-$t1))" >> "$out"
}
: > "$out"; : > "$out.err"
hold() { build_slot_take "${PWD##*/} (pid $$): 497 T98 measurement, $1" "" "$PWD" t98-pairs build 2>>"$out.err"; }
hold "the warm-up"; arm joined; arm joined; build_slot_drop; echo "(warm-up above)" >> "$out"
for pair in "each joined" "joined each"; do hold "a pair"; for m in $pair; do arm $m; done; build_slot_drop; done
echo done >> "$out"

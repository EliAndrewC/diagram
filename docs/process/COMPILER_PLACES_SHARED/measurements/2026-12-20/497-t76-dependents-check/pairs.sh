#!/usr/bin/env bash
# One edit's `cargo check --all-targets`, crate by crate (each) against one joined call and then each crate's own after it (joined), both
# arms of a pair under one slot hold with the machine's token pool: pairs.sh <out file>   (from the tree's root). The edit is a touch.
out=$1; export PATH="$HOME/.cargo/bin:$PATH" CARGO_TARGET_DIR="$HOME/.cache/l7r-cargo-target/${PWD##*/}"
. scripts/hooks/lib/build-slot.sh
trap build_slot_drop EXIT
G=rust/gate/crates
closure() { python3 -I - "$1" <<'PY'
import glob, re, sys
deps = {p.split('/')[-2]: set(re.findall(r'path = "\.\./(\w+)"', open(p).read())) for p in glob.glob('rust/gate/crates/*/Cargo.toml')}
got = {sys.argv[1]}
while True:
    new = got | {c for c, d in deps.items() if d & got}
    if new == got:
        break
    got = new
print(*sorted(got, key=lambda c: (c != sys.argv[1], c)))
PY
}
count() { python3 -I -c '
import json, sys
units = set()
for line in sys.stdin:
    try: v = json.loads(line)
    except ValueError: continue
    if v.get("reason") == "compiler-artifact" and v.get("fresh") is False: units.add((v["package_id"], v["target"]["name"], str(v["profile"])))
print(len(units))'; }
each() { local c; for c in "$@"; do cargo "${args[@]}" --manifest-path $G/$c/Cargo.toml >>"$out.json" 2>>"$out.err" || rc=1; done; }
arm() { # <each|joined> <case> <crates...>
  local mode=$1 name=$2 rc=0 t0 t1 t2 c own=- l0 args=(check --all-targets --quiet --message-format=json) p=(); shift 2
  touch $G/$name/src/lib.rs; : > "$out.json"; l0=$(cut -d' ' -f1 /proc/loadavg); t0=$EPOCHREALTIME
  if [ $mode = each ]; then each "$@"; t1=$EPOCHREALTIME; t2=$t1; c=$(count < "$out.json")
  else for c in "$@"; do p+=(-p l7r_gate_$c); done
    cargo "${args[@]}" "${p[@]}" --manifest-path $G/$1/Cargo.toml >>"$out.json" 2>>"$out.err" || rc=1
    t1=$EPOCHREALTIME; mv "$out.json" "$out.first"; : > "$out.json"; each "$@"; t2=$EPOCHREALTIME
    c=$(count < "$out.first"); own=$(count < "$out.json"); fi
  python3 -I -c "print('%s %-5s %-6s crates %2d  first %6.1f s  own after %5.1f s  units %s  own units %s  rc %s  load %s' % ('$(date -u +%T)', '$name', '$mode', $#, $t1-$t0, $t2-$t1, '$c', '$own', $rc, '$l0'))" >> "$out"
}
hold() { build_slot_take "${PWD##*/} (pid $$): 497 T76 measurement, $1" "" "$PWD" t76-pairs build 2>>"$out.err"; }
pair() { local c; c=$(closure $1); hold "a pair"; for m in $2 $3; do arm $m $1 $c; done; build_slot_drop; }
: > "$out"; : > "$out.err"
hold "the warm-up"; for c in plan task; do arm joined $c $(closure $c); done; build_slot_drop; echo "(warm-up above)" >> "$out"
pair task each joined; pair plan joined each; pair task joined each; pair plan each joined
echo done >> "$out"

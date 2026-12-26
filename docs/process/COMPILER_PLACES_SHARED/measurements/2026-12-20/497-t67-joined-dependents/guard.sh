#!/usr/bin/env bash
# After one joined test build of the guard's family, what does each crate's own build compile? Counts units, times nothing.
# guard.sh <out file>, from the tree's root; it takes a build slot and the machine's compiler tokens.
out=$1; export PATH="$HOME/.cargo/bin:$PATH" CARGO_TARGET_DIR="$HOME/.cache/l7r-cargo-target/${PWD##*/}"
. scripts/hooks/lib/build-slot.sh
words=(test --no-run --message-format=json --quiet)
count() { python3 -I -c '
import json, sys
names = []
for line in sys.stdin:
    try:
        v = json.loads(line)
    except ValueError:
        continue
    if v.get("reason") == "compiler-artifact" and v.get("fresh") is False:
        names.append(v["target"]["name"])
print(len(names), *sorted(set(names))[:6])'; }
mapfile -t manifests < <(find rust/guard -name Cargo.toml -not -path '*/target/*' | sort | xargs grep -l '^\[package\]')
joined=()
for m in "${manifests[@]}"; do joined+=(-p "$(sed -n 's/^name *= *"\([^"]*\)".*/\1/p' "$m" | head -1)"); done
: > "$out"
build_slot_take "${PWD##*/} (pid $$): 497 T67, the guard's joined build" "" "$PWD" t67-guard build 2>>"$out.err"
cargo "${words[@]}" "${joined[@]}" --manifest-path "${manifests[0]}" > "$out.json" 2>>"$out.err"
echo "joined ${#manifests[@]} crates: rc $? compiled $(count < "$out.json")" >> "$out"
for m in "${manifests[@]}"; do
  cargo "${words[@]}" --manifest-path "$m" > "$out.json" 2>>"$out.err"
  echo "$m: rc $? compiled $(count < "$out.json")" >> "$out"
done
build_slot_drop
echo done >> "$out"

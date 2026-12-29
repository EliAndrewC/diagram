#!/usr/bin/env bash
# The rule: `outside_by_setting`.
# by-turns.sh [<rounds, 10>] [<crate dir, rust/gate/crates/lane>]: one crate's test programs compiled again and again, its target folder on
# the laptop's drive and on the external one by turns, with no sccache: the drive is all that differs between the two sides.
# Each round compiles once on each side, and the side that goes first changes from round to round. Before each compile the source gets a new
# last line and the crate's incremental folder is removed, so that the crate is compiled whole; the libraries under it are built before, once.
# It prints a line a compile, then for each side the middle seconds, the middle half and the ends, the MB a compile wrote and the wait of a
# write on that drive while the trial ran; last, the middle of the rounds' ratios, outside to laptop, and in how many rounds outside was slower.
# Its three folders are its own, by its process number, and are removed at its end. It needs the external drive
# (OUTSIDE=, the folder that `builds-outside-at` names; /ext/builds).
# The build slot's library is not written for `set -e`, so each step that may fail says so itself.
set -uo pipefail
rounds=${1:-10} crate=${2:-rust/gate/crates/lane}
tree=$(git rev-parse --show-toplevel) name=by-turns-$$
out_at=${OUTSIDE:-/ext/builds}
[ -e "$out_at/.l7r-drive-present" ] || { echo "by-turns.sh: no external drive at $out_at" >&2; exit 1; }
src=$out_at/scratch/$name-src rows=$(mktemp) said=$(mktemp)
declare -A at=([laptop]=$HOME/.cache/l7r-cargo-target/$name [outside]=$out_at/scratch/$name)
. "$tree/scripts/hooks/lib/build-slot.sh"
cargo=$HOME/.cargo/bin/cargo; build_slot_cargo "$cargo"
trap 'build_slot_drop || true; rm -rf "$rows" "$said" "$src" "${at[laptop]}" "${at[outside]}"' EXIT
unset RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER CARGO_BUILD_RUSTC_WRAPPER
git clone -q --shared "$tree" "$src" && cd "$src" || exit 1
package=$(sed -n 's/^name = "\(.*\)"/\1/p' "$crate/Cargo.toml" | head -1)
source=$crate/src/lib.rs; [ -e "$source" ] || source=$crate/src/main.rs
BUILD_SLOT_TARGET=${at[outside]}/debug build_slot_take "$name measure" "" "$tree" by-turns build
# compile <side>: its seconds, processor seconds and the 512-byte blocks it wrote
compile() {
  CARGO_TARGET_DIR=${at[$1]} /usr/bin/time -a -o "$rows" -f "%e %U %S %O" \
    "$cargo" test --offline --quiet --no-run --tests --manifest-path "$crate/Cargo.toml" 2> "$said" ||
    { cat "$said" >&2; echo "by-turns.sh: the compile on $1 failed" >&2; exit 1; }
}
# written <side>: the writes and the milliseconds they waited, on the side's drive
written() { awk -v d="$(basename "$(findmnt -no SOURCE -T "${at[$1]}" | sed 's/\[.*//')")" '$3 == d {print $8, $11}' /proc/diskstats; }
for side in laptop outside; do
  mkdir -p "${at[$side]}"; compile "$side"
  echo "libraries and all, once, $side: $(tail -1 "$rows" | cut -d' ' -f1) s"
done
: > "$rows"; echo "$package, $rounds rounds, from $(date -u +%FT%TZ)"
declare -A was=([laptop]=$(written laptop) [outside]=$(written outside))
log=$(mktemp -p "${at[outside]}")
for ((i = 1; i <= rounds; i++)); do
  order="laptop outside"; ((i % 2)) || order="outside laptop"
  for side in $order; do
    printf '\n// %s %s\n' "$i" "$side" >> "$source"
    rm -rf "${at[$side]}"/debug/incremental/"${package//-/_}"-*
    load=$(cut -d' ' -f1 /proc/loadavg); compile "$side"
    tail -1 "$rows" | sed "s/^/$i $side /; s/\$/ $load/" >> "$log"
    tail -1 "$log" | awk '{printf "%s\t%s\t%.1f s\tprocessor %.1f s\twrote %.0f MB\tload %s\n", $1, $2, $3, $4 + $5, $6 * 512 / 1e6, $7}'
  done
done
echo "to $(date -u +%FT%TZ)"
for side in laptop outside; do
  awk -v s=$side '$2 == s {print $3, $6 * 512 / 1e6}' "$log" | sort -n | awk -v s=$side -v was="${was[$side]}" -v is="$(written $side)" '
    {t[NR] = $1; mb += $2}
    function q(p,  k) { k = 1 + (NR - 1) * p; return t[int(k)] + (k - int(k)) * (t[int(k) + (k > int(k))] - t[int(k)]) }
    END { split(was, a, " "); split(is, b, " "); n = b[1] - a[1]
      printf "%s\tmiddle %.1f s, middle half %.1f to %.1f, ends %.1f and %.1f; wrote %.0f MB a compile; a write on the drive waited %.1f ms\n",
        s, q(.5), q(.25), q(.75), t[1], t[NR], mb / NR, n ? (b[2] - a[2]) / n : 0 }'
done
awk '{t[$1, $2] = $3; if ($1 > n) n = $1} END {for (i = 1; i <= n; i++) print t[i, "outside"] / t[i, "laptop"]}' "$log" | sort -n | awk '
  {r[NR] = $1; slow += $1 > 1}
  END {printf "outside to laptop: middle of the rounds %.2f, ends %.2f and %.2f; outside slower in %d of %d\n", (r[int((NR + 1) / 2)] + r[int(NR / 2) + 1]) / 2, r[1], r[NR], slow, NR}'

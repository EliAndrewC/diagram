#!/bin/sh
# 461 T261: ONE COLD lint of a crate - its clippy passes in a target directory with no check units at all (every dependency,
# registry crates too, checked from nothing), through the gate and its slots as any builder's lint (since 461 T258 every pass takes
# the small lane), its own process tree sampled by pass every 20 ms (451 T355's lint-sample.py: RssAnon and VmRSS summed over the
# run's session, clippy-driver and rustc counted), and beside it the container's anon + kernel from memory.stat each second
# (never memory.current, which counts the page cache). The target directory is a new one under the home cache (disk, not the
# tmpfs scratchpad, whose pages would be charged to the container) and is removed after.
# usage: cold-run.sh <out dir> <crate dir>      (from the tree's root)
out="$1"; crate="$2"; here="$(dirname "$0")"
tag="$out/t261-$(echo "$crate" | tr / _)"
tgt="$HOME/.cache/l7r-cargo-target/t261-cold-$$"
rm -rf "$tgt"; mkdir -p "$tgt"
trap 'rm -rf "$tgt"' EXIT INT TERM
( while :; do printf '%s %s\n' "$(date +%s.%N)" "$(awk '/^anon /{a=$2}/^kernel /{k=$2}END{printf "%d %d", a, k}' /sys/fs/cgroup/memory.stat)"; sleep 1; done ) > "$tag.cg.txt" &
cg=$!
printf '%s cold, load=%s: ' "$crate" "$(cut -d' ' -f1 /proc/loadavg)"
CARGO_TARGET_DIR="$tgt" python3 "$here/../../2026-11-27/lint-memory/lint-sample.py" "$tag.tsv" -- scripts/gates/l7r-gate.sh rust lint --crate "$crate" > "$tag.log" 2>&1
kill "$cg"
grep -h '^rc=\|^  ' "$tag.log"
grep -h 'rust-checks:\|slot' "$tag.log" | tail -4
awk 'NR==1{a0=$2;k0=$3} {if($2+$3>m){m=$2+$3;ma=$2;mk=$3}} END{printf "container anon+kernel: at start %.2f GiB, max %.2f GiB (anon %.2f, kernel %.2f), %d reads\n", (a0+k0)/2^30, m/2^30, ma/2^30, mk/2^30, NR}' "$tag.cg.txt"

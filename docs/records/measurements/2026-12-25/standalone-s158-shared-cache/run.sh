#!/bin/bash
# standalone-s158-run.sh <label> <tree a|b> <target name> <keep|cold> <crates, comma-separated> [ENV=VAL ...]
# raw.tsv: label tree target mode crates rc wall build-seconds(net of slot waits, the gate's own Phase rows) cpu-seconds(gate and children + the sccache server and its) load env
label=$1 t=$2 tgt=$3 mode=$4 cr=$5; shift 5
W=/tmp/standalone-s158; S=$W-dl/bin23/sccache-v0.23.0-x86_64-unknown-linux-musl/sccache
TREE=$W-$t; T=$HOME/.cache/l7r-cargo-target/standalone-s158-$tgt; cd "$TREE" || exit 2
[ "$mode" = cold ] && rm -rf "$T"
args=(); for c in ${cr//,/ }; do args+=(--crate "$c"); done
export SCCACHE_DIR=$W-cache SCCACHE_SERVER_UDS=$W-sock
srv=$(pgrep -f 's158-dl/bin23/.*/sccache$' | head -1)
scpu() { awk '{print ($14+$15+$16+$17)/100}' "/proc/$srv/stat"; }
[ -n "$*" ] && $S --zero-stats >/dev/null 2>&1
load=$(cut -d' ' -f1 /proc/loadavg); log=$W-log-$label.txt; c0=$(scpu); iso=$(date -u +%Y-%m-%dT%H:%M:%S); t0=$(date +%s.%N)
/usr/bin/env time -f '%U %S' -o $W-time env "$@" CARGO_TARGET_DIR="$T" L7R_RUST_FRESH=1 scripts/gates/l7r-gate.sh rust test "${args[@]}" >"$log" 2>&1; rc=$?
t1=$(date +%s.%N); cpu=$(echo "$(tail -1 $W-time | tr ' ' +) + $(scpu) - $c0" | bc)
printf '%s\t%s\t%s\t%s\t%s\trc=%s\twall=%.1f\tcpu=%.1f\tload=%s\t%s\t%s\n' "$label" "$t" "$tgt" "$mode" "$cr" "$rc" "$(echo "$t1-$t0"|bc)" "$cpu" "$load" "$iso" "$*" | tee -a $W-raw.tsv
[ -n "$*" ] && $S --show-stats > $W-stats-$label.txt && grep -E "requests exec|hits  |misses  |Non-|errors|crate-type|incremental|^[a-z-]+ +[0-9]" $W-stats-$label.txt
exit 0

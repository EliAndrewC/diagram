#!/usr/bin/env bash
# 463-t136: warm step 7's trees in turn, one build at a time (D4): the tool build (l7r-gate, l7r-rust) then the guard's test build
# (make rust-test CRATE=rust/guard with a name filter that matches nothing: the test binaries built, none of their tests run).
# Each build waits while the sampler's last sample is past the handout line (mem_use.used > mem_use.line) and is skipped where the
# disk's free space after it (free less the build's expected size) would fall under L7R_DISK_FLOOR_GB (15).
# Usage: warm.sh <out.tsv> <role> ...
set -u
D=${0%/*}; OUT=$1; shift
FLOOR=${L7R_DISK_FLOOR_GB:-15}
export SPECIFY_FEATURE=463-develop-branch-layout SPECIFY_FEATURE_DIRECTORY=specs/463-develop-branch-layout
[ -s "$OUT" ] || printf 'role\tbuild\tstart_utc\tseconds\texit\twaited_s\tload_at_start\tfree_gb_before\tcache_mb_after\tnote\n' > "$OUT"
waitmem() { local w=0; while [ "$("$D/memline.sh" | awk '{print $4}')" != ok ]; do sleep 15; w=$((w+15)); done; echo $w; }
freegb() { df -B1G --output=avail /diagram | tail -1 | tr -d ' '; }
run() { # role label expected_gb cmd...
  local role=$1 label=$2 exp=$3; shift 3
  local tree=/diagram/.worktrees/$role cache=$HOME/.cache/l7r-cargo-target/$role
  local free; free=$(freegb)
  if [ $((free - exp)) -lt "$FLOOR" ]; then
    printf '%s\t%s\t%s\t-\tskipped\t0\t-\t%s\t-\tdisk floor: %s GB free less %s GB expected is under %s\n' "$role" "$label" "$(date -u +%FT%TZ)" "$free" "$free" "$exp" "$FLOOR" >> "$OUT"; return
  fi
  local waited; waited=$(waitmem)
  local load t0 t1 rc start mb
  load=$(cut -d' ' -f1 /proc/loadavg); start=$(date -u +%FT%TZ); t0=$(date +%s.%N)
  ( cd "$tree" && "$@" ) > "$D/$role-$label.log" 2>&1; rc=$?
  t1=$(date +%s.%N)
  mb=$(du -s --block-size=1M "$cache" 2>/dev/null | cut -f1)
  printf '%s\t%s\t%s\t%.1f\t%s\t%s\t%s\t%s\t%s\t%s\n' "$role" "$label" "$start" "$(echo "$t1 - $t0" | bc)" "$rc" "$waited" "$load" "$free" "${mb:-0}" "tool/: $(ls "$cache/tool" 2>/dev/null | grep -c '^l7r-') binaries" >> "$OUT"
}
for role in "$@"; do
  run "$role" tool-gate 3 scripts/gates/l7r-gate.sh layout shape
  run "$role" tool-rust 1 scripts/gates/l7r-gate.sh rust
  run "$role" guard-test 9 make rust-test CRATE=rust/guard ONLY="t136_warm_builds_no_test"
done
echo "done $*" >> "$OUT.done"

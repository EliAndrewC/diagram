#!/usr/bin/env bash
# t568 trial: the git-heaviest hook suites, each run ALONE (one suite at a time, as `hookrun.sh` runs it: its own fresh TMPDIR, an
# empty stdin), alternately with git's default fsync (off) and with `core.fsync=none` through GIT_CONFIG_* (on) - the environment
# hookrun.sh gives a suite since 462 T568. The runner itself is not in the loop, so both arms run from one tree.
# Appends a row a run to OUT: round, arm, suite, seconds, exit, 1-minute load, io-pressure some avg10, jbd2 commits requested over the run.
# Usage: t568-trial.sh <tree> <out.tsv> <rounds> <suite>...     (round 0 is a warm-up, written as round 0 and left out of the means)
set -u
TREE=${1:?}; OUT=${2:?}; ROUNDS=${3:?}; shift 3
J=$(ls /proc/fs/jbd2/*/info 2>/dev/null | head -1)
req() { [ -n "$J" ] && sed -n 's/.*(\([0-9]*\) requested).*/\1/p' "$J" || echo 0; }
psi() { sed -n 's/^some avg10=\([0-9.]*\).*/\1/p' /proc/pressure/io; }
BASE=$(mktemp -d "${TMPDIR:-/tmp}/t568-trial.XXXXXX"); trap 'rm -rf "$BASE"' EXIT
one() { # <round> <arm> <suite>
  local tmp l p q0 t0 t1 rc
  tmp=$(mktemp -d "$BASE/s.XXXXXX"); l=$(cut -d' ' -f1 /proc/loadavg); p=$(psi); q0=$(req); t0=${EPOCHREALTIME/,/.}
  if [ "$2" = on ]; then
    env -u GIT_CONFIG_KEY_0 -u GIT_CONFIG_VALUE_0 TMPDIR="$tmp" GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsync GIT_CONFIG_VALUE_0=none "$TREE/tests/hooks/$3" < /dev/null > "$tmp.log" 2>&1; rc=$?
  else
    env -u GIT_CONFIG_COUNT -u GIT_CONFIG_KEY_0 -u GIT_CONFIG_VALUE_0 TMPDIR="$tmp" "$TREE/tests/hooks/$3" < /dev/null > "$tmp.log" 2>&1; rc=$?
  fi
  t1=${EPOCHREALTIME/,/.}
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$1" "$2" "$3" "$(awk -v a="$t0" -v b="$t1" 'BEGIN { printf "%.1f", b - a }')" "$rc" "$l" "$p" $(($(req) - q0)) >> "$OUT"
  [ "$rc" -eq 0 ] || cp "$tmp.log" "$OUT.$1.$2.$3.fail.log"
  rm -rf "$tmp" "$tmp.log"
}
for s in "$@"; do one 0 off "$s"; done
for r in $(seq "$ROUNDS"); do
  # the order of the arms alternates by round, so neither arm always runs second
  if [ $((r % 2)) -eq 1 ]; then arms="off on"; else arms="on off"; fi
  for s in "$@"; do for a in $arms; do one "$r" "$a" "$s"; done; done
done

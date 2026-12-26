#!/usr/bin/env bash
# 491 T02: every tests/hooks/test-*.sh suite through suite-cases.sh, one at a time, but the three that are only a cargo test of
# l7r_guard (repo-safety-hooks, shell-check-hooks, source-block-hooks, as 477 T624 left them), each row with the 1-minute load
# before and after it. Usage: suites.sh <out dir>   (writes <out>/suites.tsv: suite, rc, wall s, load before, load after)
out=$1; here=$(dirname "$0"); tree=/diagram/.worktrees/b3; mkdir -p "$out"
for s in "$tree"/tests/hooks/test-*.sh; do
  n=$(basename "$s" .sh); n=${n#test-}
  case $n in repo-safety-hooks|shell-check-hooks|source-block-hooks) continue;; esac
  l0=$(cut -d' ' -f1 /proc/loadavg)
  bash "$here/suite-cases.sh" "$s" "$out/$n"
  l1=$(cut -d' ' -f1 /proc/loadavg); read -r _ rc _ wall < "$out/$n.wall"
  printf '%s\t%s\t%s\t%s\t%s\n' "$n" "$rc" "$wall" "$l0" "$l1" >> "$out/suites.tsv"
  rm -f "$out/$n.trace" "$out/$n.out"
done

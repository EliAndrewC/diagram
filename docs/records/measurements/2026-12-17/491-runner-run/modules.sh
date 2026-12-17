#!/usr/bin/env bash
# 491 T02 (plan D2): the census's serial seconds summed by module from tests.tsv (tests-tsv.sh's rows: crate, binary, test,
# event, seconds). A module is the test path's first two segments, cut at its first `tests` segment (`runner::run::tests::x`
# is `runner::run`, `hand_in::tests::x` is `hand_in`), within its crate. Usage: modules.sh <tests.tsv>   (crate, module, tests, s)
awk -F'\t' '$5 >= 0 { n=split($3, p, "::"); m=""; for (i=1; i<=n-1 && i<=2; i++) { if (p[i]=="tests") break; m = m (m=="" ? "" : "::") p[i] }
  if (m=="") m="(top)"; k=$1 "\t" m; c[k]++; s[k]+=$5 } END { for (k in s) printf "%s\t%d\t%.1f\n", k, c[k], s[k] }' "$1" | sort -t$'\t' -k4,4nr

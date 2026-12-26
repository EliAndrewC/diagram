#!/bin/bash
# 477 T694: one row a correctness-tier snapshot - id, start, wall minutes, before/after 477 T689 (its commit an ancestor of the
# snapshot), compile seconds (the union of the check tree's `build` and `tool-build` Phase intervals inside the snapshot's window),
# crates compiled, Phase lines counted. Usage: S=<scratch dir> table.sh, where <scratch dir> holds
#   checks.jsonl: jq -c 'select(.tier=="check" and (.event=="snapshot" or .event=="run"))|{utc,event,id,snapshot,code,minutes,red}' \
#                 <git common dir>/l7r-lane/lane.jsonl
#   phases.jsonl: grep -h '"ev":"Phase"' <git common dir>/l7r-events/*.jsonl
S=${S:?the scratch directory holding checks.jsonl and phases.jsonl}
T689=5431865400
TREE=$(git rev-parse --show-toplevel)
jq -r 'select(.event=="snapshot")|[.id,.utc,.snapshot]|@tsv' "$S/checks.jsonl" | while IFS=$'\t' read -r id t0 sha; do
  run=$(jq -r --arg id "$id" 'select(.event=="run" and .id==$id)|[.utc,.minutes,.code]|@tsv' "$S/checks.jsonl" | head -1)
  [ -z "$run" ] && continue
  t1=$(cut -f1 <<<"$run"); min=$(cut -f2 <<<"$run")
  if git -C "$TREE" merge-base --is-ancestor "$T689" "$sha" 2>/dev/null; then side=after; else side=before; fi
  jq -r --arg a "$t0" --arg b "${t1%Z}.999Z" '
    def s: sub("\\.[0-9]+Z$";"Z")|fromdate;
    select(.make=="check-tier" and .clone=="/diagram/.worktrees/check" and (.step=="build" or .step=="tool-build")
           and .t0>=$a and .t0<=$b)|[(.t0|s),(.t1|s),(.compiled//0)]|@tsv' "$S/phases.jsonl" | sort -n |
    awk -F'\t' -v id="$id" -v t0="$t0" -v min="$min" -v side="$side" '
      { c+=$3; n++; if (have && $1<=e) { if ($2>e) e=$2 } else { if (have) tot+=e-b; b=$1; e=$2; have=1 } }
      END { if (have) tot+=e-b; printf "%s\t%s\t%s\t%s\t%d\t%d\t%d\n", id, t0, min, side, tot, c, n }'
done

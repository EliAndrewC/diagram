#!/usr/bin/env bash
# 468 T235: each lane fix-up's (pool log `brief` with kind fixup) window on its tree, from its brief to that tree's next
# `release`, and in it: the first `make crate-checks` cover-build Phase line (crates, compiled, seconds), every cover-build
# line, and the pre-warm's own builds (Phase make=prewarm step=prewarm: count, crates).
# usage: fixups.sh [since ISO, default 2026-12-05T00:00]   (reads <git common dir>/builder-pool.log and l7r-events/*.jsonl)
set -u
since=${1:-2026-12-05T00:00}
g=$(git -C /diagram/.worktrees/b1 rev-parse --git-common-dir)
ev=$(mktemp)
cat "$g"/l7r-events/*.jsonl | jq -cR --arg s "$since" 'fromjson? | select(.ev=="Phase" and (.t0//"") >= $s
  and ((.step=="cover-build" and .make=="crate-checks") or (.make=="prewarm" and .step=="prewarm")))
  | {t0, t1, clone, step, n:(.crates|length), cr:(.crates|join(",")), compiled, code}' | sort -u > "$ev"
jq -cR --arg s "$since" 'fromjson? | select(.utc >= $s and (.event=="brief" or .event=="release" or .event=="prewarm"))
  | {utc, event, tree, kind, repair, detail}' "$g/builder-pool.log" |
jq -rs '
  def secs: sub("\\.[0-9]+Z$";"Z") | fromdate;
  . as $all
  | [ .[] | select(.event=="brief" and .kind=="fixup") ] [] as $b
  | ($all | map(select(.event=="release" and .tree==$b.tree and .utc > $b.utc)) | first | .utc // "open") as $end
  | ($all | map(select(.event=="prewarm" and .tree==$b.tree and .utc == $b.utc)) | first | .detail // "-") as $pw
  | [$b.repair, $b.tree, $b.utc, $end, $pw] | @tsv' | while IFS=$'\t' read -r rep tree start end pw; do
    e=$end; [ "$e" = open ] && e=9999
    printf '%s\t%s\t%s..%s\tprewarm: %s\n' "$rep" "${tree##*/}" "$start" "$end" "$pw"
    jq -r --arg c "$tree" --arg a "$start" --arg b "$e" '
      def secs: sub("\\.[0-9]+Z$";"Z") | fromdate;
      select(.clone==$c and .t0 >= $a and .t0 <= $b)
      | "  \(.step)\t\(.t0[11:19])\tcrates=\(.n)\tcompiled=\(.compiled)\tsecs=\((.t1|secs)-(.t0|secs))\tcode=\(.code)\t\(.cr)"' "$ev"
  done
rm -f "$ev"

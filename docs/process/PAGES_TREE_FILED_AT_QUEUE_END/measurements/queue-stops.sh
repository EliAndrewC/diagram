#!/bin/bash
# Each queue's end stopped on a conflict: what its filing stopped on, and what git's merge of the whole tree with staging would still
# leave in conflict: queue-stops.sh <since YYYY-MM-DD> <until YYYY-MM-DD, that day included>
set -eu
# git runs in the checkout, whose .gitattributes says which files merge by union
top=$(git rev-parse --show-toplevel)
cd "$(git rev-parse --path-format=absolute --git-common-dir)/page-sessions"
kinds() {
  sed -E 's|^docs/records/review-ledger/.*|review-ledger|; s|^research/sources/010-works-cited/.*|works-cited|
    s|^research/questions/.*|question|; s|^research/archive/.*|archive-row|; s|^research/to-download/.*|to-download|
    s|^.*/glossary\.json$|glossary.json|; s|^.*/glossary-variants\.txt$|glossary-variants|; s|^specs/.*/tasks\.md$|tasks.md|
    s|^specs/.*|spec-file|' | sort -u | paste -sd+
}
printf 'day\trun\tstopped_on\ttook_staging_in\twhole_merge_leaves\n'
for f in run-*.log; do
  day=$(date -u -r "$f" +%F)
  if [[ $day < $1 || $day > $2 ]]; then continue; fi
  line=$(grep -m1 -E '^filed rc=.*STOPPED - refs/heads/staging unmoved' "$f") || continue
  head=$(grep -oP 'at its commit \K[0-9a-f]+' <<<"$line" | head -1)
  # staging's tip when the log was last written, from its reflog
  tip=$(git -C "$top" reflog show --date=unix --format='%H %gd' refs/heads/staging |
    awk -v t="$(date -r "$f" +%s)" '!hit && match($2, /@\{[0-9]+/) && substr($2, RSTART+2, RLENGTH-2)+0 <= t {hit=1; print $1}')
  on=$(sed 's/.*stops on //; s/ - merge it by hand.*//' <<<"$line" | tr ';' '\n' | sed -E 's/^ *//; s/ \(.*//' | kinds)
  if git -C "$top" rev-list --first-parent "$head" | grep -x "$(git -C "$top" merge-base "$tip" "$head")" >/dev/null; then took=no; else took=yes; fi
  left=$(git -C "$top" merge-tree --write-tree --name-only --no-messages "$tip" "$head" | tail -n +2 | kinds) || true
  printf '%s\t%s\t%s\t%s\t%s\n' "$day" "${f%.log}" "$on" "$took" "${left:-nothing}"
done | sort

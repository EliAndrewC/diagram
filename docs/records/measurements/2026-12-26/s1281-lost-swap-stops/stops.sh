#!/usr/bin/env bash
# stops.sh <from> <to>: each task whose hand-in lost 11 swaps of `staging` running (HAND_IN_TRIES + 1, a stop), with the swap it won
# next, and each task whose last swap in the span was lost; from the `Phase` lines of l7r-events/ (UTC). A tree and a session (the first
# eight characters of its id) stand beside each time: the same session at the stop and at the win is the builder running it again itself.
set -euo pipefail
cd "$(git rev-parse --path-format=absolute --git-common-dir)/l7r-events"
grep -ah '"src":"hand-in"' ./*.jsonl | grep -aE '"step":"(swap|end)"' | jq -Rr --arg a "$1" --arg b "$2" '
  fromjson? | select(.t0>=$a and .t0<$b)
  | [.feature[0:3]+" "+(.task//""), .t0, .step, (.code|tostring), (.clone|sub(".*/";"")), (.sid//"")[0:8]] | @tsv' \
  | sort -u | sort -t$'\t' -k1,1 -k2,2 | awk -F'\t' '
  function out() { if (name!="" && (stop!="" || open)) printf "%s: stopped%s; next won%s%s\n",name,(stop==""?" never":stop),(win==""?" -":win),(open?"; last swap lost "last:"") }
  $1!=name { out(); name=$1; run=0; open=0; wait=0; stop=""; win="" }
  $3=="swap" && $4!=0 { lost++; run++; open=1; last=$2; if (run==11) { stops++; stop=stop" "$2" ("$5" "$6")"; wait=1 } }
  $3=="swap" && $4==0 { won++; run=0; open=0; if (wait) { win=win" "$2" ("$5" "$6")"; wait=0 } }
  $3=="end" { run=0 }
  END { out(); printf "swaps won %d, lost %d; stops %d\n",won,lost,stops }'

#!/usr/bin/env bash
# 492 T40: 477 T486's after-reading, read-only. 477 T421's wakes.sh run whole for a window, then what its two greps blur, set apart:
# the ticks counted from subjects that ARE a tick ("<ids> ticked..."), each task once, split by whether the runner dispatched it
# and when it was handed in; its "background: other" and "other" kinds by summary; the lane log's owed lines waking and not.
# Run: A=<ISO UTC> B=<ISO UTC> [TRANSCRIPT=<coordinator .jsonl>] bash after.sh   (from any tree of the repo)
set -euo pipefail
A=${A:?start, ISO UTC}; B=${B:?end, ISO UTC}; export A B
export TRANSCRIPT=${TRANSCRIPT:-$HOME/.claude/projects/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51.jsonl}
TOP=$(git rev-parse --show-toplevel)
LANE=$(cd "$TOP" && cd "$(git rev-parse --git-common-dir)" && pwd)/l7r-lane/lane.jsonl
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
bash "$TOP/specs/closed/features/477-lane-builder-followups/measurements/2026-12-13/477-t421-run-dispatch-wakes/wakes.sh" | sed '/^-- develop.s promotions/,$d'
echo "-- background and hook notices by summary"
grep '"type":"user"' "$TRANSCRIPT" | jq -r --arg a "$A" --arg b "$B" 'select(.type=="user" and .timestamp>=$a and .timestamp<$b)
  | (if (.message.content|type)=="string" then .message.content else ([.message.content[]|select(.type=="text")|.text]|join(" ")) end)
  | select(startswith("<task-notification>")) | capture("<summary>(?<s>[^<]*)").s // empty | select(startswith("Agent ")|not)' \
  | sed -E 's/[0-9]+/N/g' | cut -c1-90 | sort | uniq -c | sort -rn
echo "-- distinct tasks ticked on origin/main, by subjects that are a tick"
git -C "$TOP" log origin/main --since="$A" --until="$B" --format=%s \
  | { grep -E '^([0-9]{3} T[0-9]+, )*[0-9]{3} T[0-9]+ ticked' || true; } | sed 's/ ticked.*//' | tr ',' '\n' | sed 's/^ *//' | sort -u > "$T/ticked"
jq -r --arg b "$B" 'select(.event=="move" and .move=="run-dispatch" and .utc<$b) | .task' "$LANE" | sort -u > "$T/run"
jq -r --arg a "$A" 'select(.event=="move" and .move=="run-dispatch" and .utc<$a) | .task' "$LANE" | sort -u > "$T/before"
jq -r --arg a "$A" --arg b "$B" 'select(.event=="move" and .move=="run-dispatch" and .utc>=$a and .utc<$b) | .task' "$LANE" | sort -u > "$T/within"
echo "   $(wc -l < "$T/ticked") tasks; $(comm -12 "$T/ticked" "$T/run" | wc -l) the runner dispatched; $(comm -12 "$T/ticked" "$T/within" | wc -l) of them dispatched inside the window"
echo "-- owed lines: waking or info, by why"
jq -r --arg a "$A" --arg b "$B" 'select(.event=="owed" and .utc>=$a and .utc<$b)
  | (if .info==true then "info" else "WAKE" end) + " " + ((.why // "a batch line")|tostring)' "$LANE" | sort | uniq -c | sort -rn
echo "-- the run list's own lines by form"
jq -r --arg a "$A" --arg b "$B" 'select(.event=="owed" and .utc>=$a and .utc<$b and .why=="run")
  | (if .info==true then "info " else "WAKE " end) + (.line|if test("did not start") then "brief refused" elif test("FOR THE SESSION: +\\(") then "end, heading blank"
     elif test("handed in, nothing owed") then "end, nothing owed" elif test("wrote no report") then "end, no report" elif test("FOR THE SESSION") then "end, owes" elif test("run list") and test("ticked") then "list ticked whole" else .[0:90] end)' "$LANE" | sort | uniq -c | sort -rn
echo "-- run moves"
jq -r --arg a "$A" --arg b "$B" 'select(.event=="move" and .utc>=$a and .utc<$b and (.move|test("^run-"))) | .move + (if .move=="run-ended" then " owes "+(.owes|tostring) else "" end)' "$LANE" | sort | uniq -c
echo "-- refused tasks: refusals, and whether dispatched after the last (any later time)"
jq -r --arg a "$A" --arg b "$B" 'select(.event=="move" and .utc>=$a and .utc<$b and .move=="run-refused")|[.task,.utc]|@tsv' "$LANE" | sort > "$T/ref"
jq -r 'select(.event=="move" and (.move|test("dispatch$"))) | [(.task|tostring),.utc]|@tsv' "$LANE" > "$T/disp"
awk -F'\t' 'NR==FNR {n[$1]++; if ($2>l[$1]) l[$1]=$2; next} ($1 in l) && $2>l[$1] && !($1 in d) {d[$1]=$2}
  END {for (t in n) print "   " t " x" n[t] ", last " l[t] ", next dispatch: " ((t in d) ? d[t] : "none")}' "$T/ref" "$T/disp" | sort
echo "-- the lane's wakes (lane wait or watchdog), each by the whys of the waking owed lines since the one before"
grep '"type":"user"' "$TRANSCRIPT" | jq -r --arg a "$A" --arg b "$B" 'select(.type=="user" and .timestamp>=$a and .timestamp<$b)
  | .timestamp as $t | (if (.message.content|type)=="string" then .message.content else ([.message.content[]|select(.type=="text")|.text]|join(" ")) end)
  | select(startswith("<task-notification>") and test("lane wake-up|lane-wait|stall watchdog|<summary>Stop hook")) | $t[0:19]+"Z\tZ"' > "$T/w"
jq -r --arg a "$A" --arg b "$B" 'select(.event=="owed" and .info!=true and .utc>=$a and .utc<$b) | .utc+"\t"+((.why//"batch")|tostring)' "$LANE" >> "$T/w"
sort "$T/w" | awk -F'\t' '$2!="Z" {if (!($2 in s)) {s[$2]=1; o[++k]=$2}; next}
  {n=k; for (i=2;i<=n;i++) for (j=i; j>1 && o[j-1]>o[j]; j--) {x=o[j]; o[j]=o[j-1]; o[j-1]=x} r=""; for (i=1;i<=n;i++) r=r (i>1?"+":"") o[i]; print (r==""?"(no waking line)":r); delete s; delete o; k=0}' | sort | uniq -c | sort -rn

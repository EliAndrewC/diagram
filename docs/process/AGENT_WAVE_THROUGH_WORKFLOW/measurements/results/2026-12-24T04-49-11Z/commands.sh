#!/bin/bash
# AGENT_WAVE_THROUGH_WORKFLOW's measurement, from the repository root: over the span of the last N landed tasks (the distinct
# `<feature> T<n>:` subjects on develop), the hand waves the agent-prefix guard refused and the headless ones it passed, and what
# the Workflow guard refused. One hand wave refuses each launch past its third, so firings of one type less than 10 s apart are one
# wave. A firing names no task, so each wave is taken as a task of its own.
set -u
N=${N:-200}
R=${R:-develop}
start=$(git log "$R" --format='%ct %s' | awk -v n="$N" '$2 ~ /^[0-9][0-9][0-9]$/ && $3 ~ /^T[0-9]+:$/ && !(($2 $3) in s) {s[$2 $3]=1; t=$1; if (++c==n) exit} END {print t, c}')
from=$(date -u -d "@${start% *}" +%Y-%m-%dT%H:%M:%S)
echo "window: the last ${start#* } landed tasks on $R, since $from (UTC)"
make -s guard-log GUARD=agent-prefix SINCE="${from%T*}" FULL=1 | TZ=UTC awk -v from="$from" '
  /^20[0-9][0-9]-/ {at=$1; next}
  /^ *command: / && at >= from {
    if (/a 4th /) {what="refused"; match($0, /a 4th [^ ]+/); kind=substr($0, RSTART+6, RLENGTH-6)}
    else if (/a headless page session/) {what="headless"; match($0, /session.s [^ ]+/); kind=substr($0, RSTART+10, RLENGTH-10)}
    else next
    t=at; gsub(/[-T:]/, " ", t); sub(/[^0-9 ].*$/, "", t); s=mktime(t)
    launches[what]++
    k=what "|" kind
    gap=s-last[k]; if (gap<0) gap=-gap
    if (!(k in last) || gap >= 10) {waves[what]++; by[k]++}
    last[k]=s}
  END {
    printf "hand waves refused: %d (%d launches)", waves["refused"], launches["refused"]
    for (k in by) if (k ~ /^refused/) printf " (%s %d)", substr(k, 9), by[k]; print ""
    printf "headless waves passed: %d (%d launches)\n", waves["headless"], launches["headless"]}'
make -s guard-log GUARD=workflow SINCE="${from%T*}" FULL=1 | awk -v from="$from" '
  /^20[0-9][0-9]-/ {at=$1; next}
  /^ *command: / && at >= from {
    if ($2 ~ /^(GUARDED|UNTYPED|UNIT|JOB|SCRIPT|ARGS)$/) seen[$2]++
    else if (/an untyped agent/) seen["GP_OK"]++}
  END {
    printf "the Workflow guard:"; n=split("GUARDED UNTYPED UNIT JOB SCRIPT ARGS GP_OK", o, " ")
    for (i=1; i<=n; i++) printf " %s %d", o[i], seen[o[i]]; print ""}'

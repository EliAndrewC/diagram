#!/bin/bash
# AGENT_SHARED_PROMPT_IN_FILE's measurement, from the repository root: over the span of the last N landed tasks (the distinct
# `<feature> T<n>:` subjects on develop), the agent-prefix guard's refusals and escapes of a repeated block, by agent type and
# apart from the wave rule's firings, which the same guard logs. An escape names no task, so each is taken as a task of its own.
set -u
N=${N:-200}
R=${R:-develop}
start=$(git log "$R" --format='%ct %s' | awk -v n="$N" '$2 ~ /^[0-9][0-9][0-9]$/ && $3 ~ /^T[0-9]+:$/ && !(($2 $3) in s) {s[$2 $3]=1; t=$1; if (++c==n) exit} END {print t, c}')
from=$(date -u -d "@${start% *}" +%Y-%m-%dT%H:%M:%S)
echo "window: the last ${start#* } landed tasks on $R, since $from (UTC)"
make -s guard-log GUARD=agent-prefix SINCE="${from%T*}" FULL=1 | awk -v from="$from" '
  /^20[0-9][0-9]-/ {at=$1; next}
  /^ *command: / && at >= from {
    if (/repeat an earlier/) {refused++; split($0, p, "`"); kind[p[2]]++}
    else if (/^ *command: a shared block/) escaped++
    else wave++}
  END {
    printf "repeated block refused: %d", refused+0; for (k in kind) printf " (%s %d)", k, kind[k]; print ""
    printf "repeated block passed on AGENT_PREFIX_OK: %d\n", escaped+0
    printf "the wave rule'"'"'s firings, not counted here: %d\n", wave+0}'

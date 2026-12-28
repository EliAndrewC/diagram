#!/bin/bash
# The page sessions started since $1 (a date `find -newermt` reads): how many, the median tokens the first request of each wrote to the
# cache, and how many left no result, or one that says it is an error.
set -uo pipefail
logs=$(git rev-parse --path-format=absolute --git-common-dir)/page-sessions
started=0; bad=0; wrote=()
while read -r sid; do
    started=$((started + 1))
    [ "$(jq -r .is_error "$logs/$sid/result.json" 2>/dev/null)" = false ] || bad=$((bad + 1))
    n=$(cat ~/.claude/projects/*/"$sid".jsonl 2>/dev/null | grep -m1 '"usage"' | jq -r .message.usage.cache_creation_input_tokens)
    [ -z "$n" ] || wrote+=("$n")
done < <(find "$logs" -mindepth 1 -maxdepth 1 -type d -newermt "$1" -printf '%f\n')
median=$(printf '%s\n' "${wrote[@]}" | sort -n | awk '{ a[NR] = $1 } END { print a[int((NR + 1) / 2)] }')
echo "started $started; median written ${median:-none}; no good result $bad"

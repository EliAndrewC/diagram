#!/usr/bin/env bash
# count.sh <since, epoch seconds> [<the shared git directory>]: each checkout of the coordinator's tree since then that left commits the
# new HEAD does not hold. `held-by-change`: the new HEAD had every change of them under another id. `KEPT hand|tool <n> <subject>`: it
# lacked <n>; `hand` is a checkout that names refs/heads/staging, `tool` one that names an id, as a filing's own does.
since=$1 G=${2:-/diagram/.git}
awk -F'\t' -v s="$since" '{n=split($1,b," "); if (b[n-1]>=s && $2 ~ /^checkout:/) print b[1],b[2],b[n-1],$2}' "$G/worktrees/coordinator/logs/HEAD" |
while read -r o n t why; do
  git --git-dir="$G" merge-base --is-ancestor "$o" "$n" 2>/dev/null && continue
  l=$(git --git-dir="$G" cherry "$n" "$o" | grep -c '^+')
  at=$(date -d "@$t" +%m-%dT%H:%M:%S)
  [ "$l" -gt 0 ] || { echo "$at held-by-change"; continue; }
  k=tool; case "$why" in *"to refs/heads/staging") k=hand;; esac
  echo "$at KEPT $k $l $(git --git-dir="$G" log -1 --format='%h %s' "$o" | cut -c1-100)"
done

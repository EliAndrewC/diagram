#!/usr/bin/env bash
# The merges of `develop` and `staging` whose two sides both changed one plan file (`plan.md` or a numbered part), each file merged again
# twice: by the driver, and by git's text merge as the driver's fallback runs it.
# Run: bash plan-merges.sh <since, ISO UTC> <until, ISO UTC> <commit>...     LIST=1 names each file the driver left, with its words
# A row: files merged, those git's text merge leaves in conflict, those the driver settles, those in conflict that it settles.
set -euo pipefail
top=$(git rev-parse --show-toplevel)
gate=$(cd "$top" && L7R_GATE_STALE_OK=1 L7R_GATE_PRINT_FRESH=1 scripts/gates/l7r-gate.sh | head -1)
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
git clone -q --shared --no-checkout "$(git rev-parse --path-format=absolute --git-common-dir)" "$work/r"
cd "$work/r"
plans=('specs/**/plan.md' 'specs/**/plan/[0-9]*.md')
files=0 text=0 driver=0 both=0
while read -r one two _; do
  bases=$(git merge-base --all "$one" "$two"); base=${bases%%$'\n'*}
  while read -r path; do
    [ -n "$path" ] || continue
    git show "$base:$path" > o 2>/dev/null || continue
    git show "$one:$path" > a 2>/dev/null && git show "$two:$path" > b 2>/dev/null || continue
    files=$((files + 1)) conflict=0
    git merge-file -p --diff-algorithm histogram a o b > /dev/null 2>&1 || { conflict=1; text=$((text + 1)); }
    git update-ref --no-deref HEAD "$one"
    if said=$(env "GITHEAD_$two=theirs" "$gate" land --merge-plan o a b "$path" 2>&1); then
      driver=$((driver + 1)) both=$((both + conflict))
    elif [ -n "${LIST:-}" ]; then printf 'left\t%s\t%s\ttext conflict %s\t%s\n' "${one:0:10}" "${two:0:10}" "$conflict" "$said"; fi
  done < <(comm -12 <(git diff --name-only "$base" "$one" -- "${plans[@]/#/:(glob)}" | sort) \
                    <(git diff --name-only "$base" "$two" -- "${plans[@]/#/:(glob)}" | sort))
done < <(git -C "$top" log --merges --since="$1" --until="$2" --format=%P "${@:3}")
printf '%s\t%s\t%s\t%s\n' "$files" "$text" "$driver" "$both"

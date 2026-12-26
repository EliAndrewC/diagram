#!/usr/bin/env bash
# Usage: scan.sh <since, ISO time> > cmds.tsv. Every Bash command (file, time, first 2,000 characters) of each session transcript kept
# whose text names a `make ... done`, in order; tally.awk counts them. Read-only.
one() {
  grep -qE '"name":"Bash".*make [^"]*done' "$1" || exit 0
  jq -r --arg s "$S" --arg f "$(basename "$1")" 'select(.type=="assistant" and .timestamp>=$s) | .timestamp as $t
    | .message.content[]? | select(.type=="tool_use" and .name=="Bash")
    | [$f,$t,(.input.command|gsub("[\n\t]";" ; ")|.[0:2000])] | @tsv' "$1" >"$O/$(md5sum <<<"$1" | cut -c1-12)" 2>/dev/null
}
export -f one
S=$1 O=$(mktemp -d)
export S O
find "$HOME/.claude/projects" -name '*.jsonl' -print0 | xargs -0 -P 8 -I{} bash -c 'one "$1"' _ {}
cat "$O"/*

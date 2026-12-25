#!/usr/bin/env bash
# PROCESS: SPEC_AMENDMENT_ONE_CYCLE.request_frozen
# 477 T391: each spec-cycle run with REQUEST_AT=<START> (477 T389), from its own transcript - its prompts (the launch and each
# session message resuming it), its one-line replies (STOPPED, FAITHFUL, with the later-words clause), and the spec-amend and
# spec-fidelity agents it dispatched, each its first and last timestamped record.
# Usage: cycles.sh [projects dir, default ~/.claude/projects] [since, default 2026-12-12 12:00, local]
# Prints tab-separated: time (UTC), event (PROMPT, REPLY, or the dispatched agent's type), seconds (dispatches), the text's opening.
set -euo pipefail
root=${1:-$HOME/.claude/projects}
since=${2:-2026-12-12 12:00}
find "$root" -path '*subagents*' -name '*.meta.json' -newermt "$since" -print0 |
  xargs -0 grep -l '"agentType":"spec-cycle"' 2>/dev/null |
  while read -r m; do
    t=${m%.meta.json}.jsonl
    [ -f "$t" ] || continue
    grep -q 'REQUEST_AT=' "$t" || continue
    echo "# $(basename "$t")"
    jq -r 'select(.type=="user" and (.message.content|type)=="string")
      | [.timestamp, "PROMPT", "", (.message.content | gsub("\n"; " ") | .[0:140])] | @tsv' "$t"
    jq -r 'select(.type=="assistant") | .timestamp as $s | .message.content[]? | select(.type=="text")
      | select(.text|test("^spec-cycle [0-9]+:")) | [$s, "REPLY", "", (.text | gsub("\n"; " ") | .[0:400])] | @tsv' "$t"
    dir=$(dirname "$t")
    jq -r 'select(.type=="user") | .message.content[]? | select(.type=="tool_result") | .content
      | if type=="array" then (.[0].text // "") else . end | tostring
      | capture("agentId: (?<id>a[0-9a-f]+)")?.id // empty' "$t" | sort -u |
      while read -r id; do
        a=$dir/agent-$id.jsonl
        [ -f "$a" ] || continue
        kind=$(jq -r .agentType "$dir/agent-$id.meta.json" 2>/dev/null || echo "?")
        jq -r -s --arg k "$kind" 'def ts: sub("\\.[0-9]+Z$";"Z")|fromdateiso8601;
          [.[] | select(.timestamp != null)] as $r
          | [$r[0].timestamp, $k, (($r[-1].timestamp|ts) - ($r[0].timestamp|ts)), $r[-1].timestamp] | @tsv' "$a"
      done
  done

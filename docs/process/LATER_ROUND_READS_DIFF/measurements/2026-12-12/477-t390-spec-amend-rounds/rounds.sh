#!/usr/bin/env bash
# PROCESS: SPEC_AMENDMENT_ONE_CYCLE.one_drafter_kept
# 477 T390: each spec-amend agent's wall time, by the round it ran, from its own transcript (first to last timestamped record).
# Usage: rounds.sh [projects dir, default ~/.claude/projects] [since, default 2026-11-28]
# Prints: start, end, seconds, kind (DRAFT, LATER: a verdict applied, RECORD: FAITHFUL recorded), prompts in the transcript,
# the first prompt's opening. A resumed agent (prompts > 1) is one row; its later rounds are the spans from each later prompt
# to the next final reply: RESUMED=1 prints one row for each later prompt in spec-cycle.md's resume forms (harness notices skipped).
set -euo pipefail
root=${1:-$HOME/.claude/projects}
since=${2:-2026-11-28}
find "$root" -path '*subagents*' -name '*.meta.json' -newermt "$since" -print0 |
  xargs -0 grep -l '"agentType":"spec-amend"' 2>/dev/null |
  while read -r m; do
    t=${m%.meta.json}.jsonl
    [ -f "$t" ] || continue
    if [ "${RESUMED:-0}" = 1 ]; then
      jq -r -s 'def ts: sub("\\.[0-9]+Z$";"Z")|fromdateiso8601;
        [.[] | select(.timestamp != null)] as $r
        | [range(0; $r|length) | select($r[.].type=="user" and ($r[.].message.content|type)=="string")] as $p
        | [$p[1:][] | select($r[.].message.content|test("^(Apply this spec-fidelity verdict|spec-fidelity returned FAITHFUL)"))] as $later
        | $later[] as $i
        | ([$r[$i:][] | select(.type=="assistant" and any(.message.content[]?; .type=="text" and (.text|test("(^|\n)(COMMIT|NOT SETTLED):"))))][0].timestamp // null) as $e
        | select($e != null)
        | [$r[$i].timestamp, $e, (($e|ts) - ($r[$i].timestamp|ts)), "RESUMED", ($r[$i].message.content[0:70])] | @tsv' "$t"
    else
      jq -r -s 'def ts: sub("\\.[0-9]+Z$";"Z")|fromdateiso8601;
        [.[] | select(.timestamp != null)] as $r
        | [.[] | select(.type=="user" and (.message.content|type)=="string")] as $u
        | ($u[0].message.content) as $p
        | [$r[0].timestamp, $r[-1].timestamp, (($r[-1].timestamp|ts) - ($r[0].timestamp|ts)),
           ($p | if test("apply this spec-fidelity verdict") then "LATER" elif test("returned FAITHFUL") then "RECORD" else "DRAFT" end),
           ($u|length), ($p[0:70])] | @tsv' "$t"
    fi
  done | sort

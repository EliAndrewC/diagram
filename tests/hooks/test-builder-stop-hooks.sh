#!/usr/bin/env bash
# Tests for builder-stop-hooks (feature 451 T84): a builder the session dispatched for a started task (its brief `451 T84: ...`) stops
# only once the gate says its plan section is decided - `karo-gate plan decided <root> <feature> <task>`, a stand-in gate script here -
# else its SubagentStop is answered `decision: block` naming `make decide` and the review to dispatch; the main session, a defined
# agent and `STOP_OK="<reason>"` in its final message pass.
# Run: tests/hooks/test-builder-stop-hooks.sh   (exit 0 = all green)
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/task-files.sh"  # task_files, task_done: a list's open tasks as files (S1950)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOOK="$HERE/builder-stop-hooks.sh"
PASS=0; FAIL=0
T=$(mktemp -d); export GUARD_LOG_DIR="$T/guard-log"
trap 'rm -rf "$T"' EXIT
ok() { echo "  ok      $1"; PASS=$((PASS+1)); }
no() { echo "  FAIL    $1 ${2:-}"; FAIL=$((FAIL+1)); }

C="$T/clone"; S="$T/p/sess.jsonl"; OWN="$T/p/sess/subagents/agent-a1.jsonl"
mkdir -p "$C/.git" "$C/.claude/agents" "$C/specs/open/features/451-x" "$C/scripts/gates" "$(dirname "$OWN")"
printf 'agent\n' > "$C/.claude/agents/spec-fidelity.md"
printf -- '- [ ] T84 the stop\n' > "$C/specs/open/features/451-x/tasks.md" && task_files "$C/specs/open/features/451-x"
printf '{"feature": "451-x", "task": "T84"}\n' > "$C/.git/task-starts.jsonl"
# review-tier `builder`, where the section is owed (464 T117: past it nothing is)
mkdir -p "$C/.settings" && printf '[review-tier]\nstate = "builder"\n' > "$C/.settings/switches.toml"
: > "$S"; : > "$OWN"
printf '{"agentType":"general-purpose","description":"451 T84: the stop","spawnDepth":1}\n' > "${OWN%.jsonl}.meta.json"
gate() {  # gate <exit> <text>: the stand-in gate's answer, its text kept in a file so its backticks are never run
  printf '%s\n' "$2" > "$C/gate-said"
  printf 'cat "%s"\nexit %s\n' "$C/gate-said" "$1" > "$C/scripts/gates/karo-gate.sh"
}
stop() {  # stop <agent_type> <final message> [main]: OUT and RC
  local p; p=$(jq -nc --arg c "$C" --arg s "$S" --arg t "$1" --arg m "$2" \
    '{hook_event_name: "SubagentStop", agent_id: "a1", agent_type: $t, cwd: $c, transcript_path: $s, last_assistant_message: $m}')
  [ "${3:-}" = main ] && p=$(jq -c 'del(.agent_id)' <<<"$p")
  OUT=$(printf '%s' "$p" | "$HOOK" SubagentStop 2>&1); RC=$?
}

echo "== a builder whose section is not decided is held"
# the gate's why as karo-gate plan decided words it (rust/gate/crates/plan/src/plan/task.rs), so the block renders as sessions read it
gate 1 '451-x T84: its plan section carries no current CLEAR verdict - run `make decide F=451 T=T84` and dispatch the MODE 4 review it prints yourself, then fix what it finds'
stop general-purpose "done"
# Asserts BUILDER_STOPS_READY_TO_LAND.not_ready_held.
if grep -q '"decision"' <<<"$OUT" && grep -q 'block' <<<"$OUT" && grep -q 'make decide F=451 T=T84' <<<"$OUT"; then ok "held, told the decide and the review"; else no "held" "rc=$RC $OUT"; fi
# 451 T177 (message-check): the why carries the decide and the review, so the block says them once
# Asserts BUILDER_STOPS_READY_TO_LAND.not_ready_held.
[ "$(grep -o 'make decide' <<<"$OUT" | wc -l)" = 1 ] && ok "...said once" || no "...said once" "$OUT"
# Asserts BUILDER_STOPS_READY_TO_LAND.not_ready_held.
grep -q '"blocked"' "$GUARD_LOG_DIR"/* 2>/dev/null && ok "the hold recorded" || no "the hold recorded"

echo "== the stops that pass"
stop general-purpose "done" main
# Asserts BUILDER_STOPS_READY_TO_LAND.not_ready_held.
[ -z "$OUT" ] && [ "$RC" = 0 ] && ok "the main session" || no "the main session" "rc=$RC $OUT"
stop spec-fidelity "done"
# Asserts BUILDER_STOPS_READY_TO_LAND.not_ready_held.
[ -z "$OUT" ] && [ "$RC" = 0 ] && ok "a defined agent" || no "a defined agent" "rc=$RC $OUT"
stop general-purpose 'handoff written. STOP_OK="the context cap is near"'
# Asserts BUILDER_STOPS_READY_TO_LAND.escapes_apart.
[ -z "$OUT" ] && [ "$RC" = 0 ] && ok "STOP_OK with a reason" || no "STOP_OK" "rc=$RC $OUT"
gate 0 ""
stop general-purpose "done"
# Asserts BUILDER_STOPS_READY_TO_LAND.not_ready_held.
[ -z "$OUT" ] && [ "$RC" = 0 ] && ok "a decided section" || no "a decided section" "rc=$RC $OUT"
# 464 T117: at review-tier develop-to-main a builder owes no section, so an undecided one holds nothing
gate 1 '451-x T84: its plan section carries no current CLEAR verdict - run `make decide F=451 T=T84` and dispatch the MODE 4 review it prints yourself, then fix what it finds'
mkdir -p "$C/.settings" && printf '[review-tier]\nstate = "develop-to-main"\n' > "$C/.settings/switches.toml"
stop general-purpose "done"
# Asserts BUILDER_STOPS_READY_TO_LAND.builder_tier_only.
[ -z "$OUT" ] && [ "$RC" = 0 ] && ok "past review-tier builder, no section owed" || no "past review-tier builder" "rc=$RC $OUT"

echo "== an agent's own live background shell holds its stop (489 T78)"
B="$T/tasks/bhung.output"; mkdir -p "$T/tasks"
tail -f /dev/null > "$B" 2>&1 & LIVE=$!
jq -nc --arg o "$B" '{type: "user", message: {content: [{type: "tool_result", tool_use_id: "t1", content: "Command running in background with ID: bhung. Output is being written to: \($o). You will be notified when it completes."}]}}' > "$OWN"
printf '{"agentType":"measure-reader","description":"task breakdown","spawnDepth":1}\n' > "${OWN%.jsonl}.meta.json"
stop spec-fidelity "report written"
# Asserts BUILDER_STOPS_READY_TO_LAND.background_held.
if grep -q '"decision"' <<<"$OUT" && grep -q "tail --pid=$LIVE " <<<"$OUT" && grep -q "kill $LIVE" <<<"$OUT"; then ok "held, told the wait and the kill"; else no "held" "rc=$RC $OUT"; fi
kill "$LIVE"; wait "$LIVE" 2>/dev/null
stop spec-fidelity "report written"
# Asserts BUILDER_STOPS_READY_TO_LAND.background_held.
[ -z "$OUT" ] && [ "$RC" = 0 ] && ok "passes once it has ended" || no "passes once it has ended" "rc=$RC $OUT"

echo; echo "builder-stop-hooks: $PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]

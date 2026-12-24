#!/usr/bin/env bash
# test-agent-stall-hooks.sh - prove agent-stall-hooks.sh reports a stalled subagent and stays quiet otherwise.
# (GUARD_EDIT_OK: the companion of a NEW guard, feature 143)
set -u
HOOK="$(cd "$(dirname "$0")" && pwd)/agent-stall-hooks.sh"
pass=0 fail=0
ok() { pass=$((pass+1)); }
bad() { fail=$((fail+1)); echo "FAIL: $1"; }
TMP=$(mktemp -d); trap 'rm -rf "$TMP"' EXIT
# GUARD_EDIT_OK: feature 168 - the `prompt` branch now records a stall, so it records into TMP and
# the trap above cleans it; the session's real log stays a record of what happened to a session.
export GUARD_LOG_DIR="$TMP/guard-log"
D="$TMP/sess/subagents"; mkdir -p "$D"
rec() { printf '{"type":"%s","message":{"role":"%s","content":"x"}}\n' "$1" "$1"; }
# --- 1 to 4. what a check of the directory reports
# 1. stalled: last record `user`, mtime 10 min old
{ rec assistant; rec user; } > "$D/agent-stall1.jsonl"; touch -d '-600 seconds' "$D/agent-stall1.jsonl"
# 2. finished: last record `assistant`, mtime 10 min old
{ rec user; rec assistant; } > "$D/agent-done1.jsonl"; touch -d '-600 seconds' "$D/agent-done1.jsonl"
# 3. alive: last record `user` but fresh
{ rec assistant; rec user; } > "$D/agent-live1.jsonl"
# 4. ancient: last record `user`, 3 days old - ignored
# Asserts AGENT_STALL_REPORTED.stall_shape.
# Asserts AGENT_STALL_REPORTED.stall_reported.
{ rec assistant; rec user; } > "$D/agent-old1.jsonl"; touch -d '-3 days' "$D/agent-old1.jsonl"
out=$("$HOOK" check "$D")
grep -q "STALLED stall1" <<<"$out" && ok || bad "the stalled agent is reported"
grep -q "done1" <<<"$out" && bad "a finished agent is not reported" || ok
grep -q "live1" <<<"$out" && bad "a fresh agent is not reported" || ok
grep -q "old1" <<<"$out" && bad "an ancient transcript is ignored" || ok
grep -q "TaskStop" <<<"$out" && ok || bad "the report says what to do"
# --- 5. prompt mode reads transcript_path from the hook JSON and derives the subagents dir
# Asserts AGENT_STALL_REPORTED.stall_reported.
out=$(printf '{"transcript_path":"%s/sess.jsonl","session_id":"sess"}' "$TMP" | "$HOOK" prompt)
grep -q "STALLED stall1" <<<"$out" && ok || bad "prompt mode finds the session's subagents dir"
# --- 6. prompt mode is silent with no stalls
# Asserts AGENT_STALL_REPORTED.stall_reported.
rm "$D/agent-stall1.jsonl"; out=$(printf '{"transcript_path":"%s/sess.jsonl"}' "$TMP" | "$HOOK" prompt)
[ -z "$out" ] && ok || bad "prompt mode is silent when nothing is stalled"
# --- 7. prompt mode with no transcript_path exits 0 silently
# Asserts AGENT_STALL_REPORTED.stall_reported.
out=$(printf '{}' | "$HOOK" prompt); rc=$?; [ $rc -eq 0 ] && [ -z "$out" ] && ok || bad "no transcript_path: silent, rc 0"
# --- 8. the stale threshold is honored
# Asserts AGENT_STALL_REPORTED.stall_shape.
{ rec assistant; rec user; } > "$D/agent-stall2.jsonl"; touch -d '-100 seconds' "$D/agent-stall2.jsonl"
out=$("$HOOK" check "$D"); grep -q stall2 <<<"$out" && bad "100 s is under the 300 s threshold" || ok
out=$(AGENT_STALE_S=60 "$HOOK" check "$D"); grep -q stall2 <<<"$out" && ok || bad "AGENT_STALE_S lowers the threshold"
# --- 9. watch mode reports once, then goes quiet (two ticks)
# Asserts AGENT_STALL_REPORTED.watched_midturn.
out=$(AGENT_STALE_S=60 AGENT_TICK_S=0.2 timeout 1 "$HOOK" watch "$D"); n=$(grep -c "STALLED stall2" <<<"$out")
[ "$n" -eq 1 ] && ok || bad "watch reports a stall exactly once (got $n)"
# --- 10. an acknowledged stall is never reported again
# Asserts AGENT_STALL_REPORTED.ack_ends_it.
"$HOOK" ack "$D" stall2; out=$(AGENT_STALE_S=60 "$HOOK" check "$D"); grep -q stall2 <<<"$out" && bad "an acked stall is silent" || ok
# --- 11. GUARD_EDIT_OK: hook timeout 2026-10-03 - a session with hundreds of subagents is scanned inside the
# UserPromptSubmit hook's 15 s timeout (a per-transcript python3 took 24 s on 567 and the check was discarded)
# Asserts AGENT_STALL_REPORTED.stall_shape.
# Asserts AGENT_STALL_REPORTED.pending_listed.
B="$TMP/big/subagents"; mkdir -p "$B"
for i in $(seq 1 600); do { rec assistant; rec user; } > "$B/agent-b$i.jsonl"; done; touch -d '-600 seconds' "$B"/agent-b*.jsonl
s=$(date +%s%N); out=$("$HOOK" check "$B"); ms=$(( ($(date +%s%N) - s) / 1000000 ))
[ "$(grep -c STALLED <<<"$out")" -eq 600 ] && ok || bad "every stalled transcript of 600 is reported"
[ "$ms" -lt 5000 ] && ok || bad "600 transcripts scanned in ${ms} ms; the hook times out at 15 s - read them in one process"
[ "$("$HOOK" pending "$B" | wc -l)" -eq 600 ] && ok || bad "pending lists all 600 awaiting a reply"
# --- 12. an agent a workflow launched, under workflows/<run>/, is reported at a prompt with its run; one that gave its
# structured answer is not (GUARD_EDIT_OK: 502 T62)
# Asserts AGENT_STALL_REPORTED.stall_reported.
# Asserts AGENT_STALL_REPORTED.stall_shape.
W="$TMP/flow/subagents/workflows/wf_1a2b3c4d-5e6"; mkdir -p "$W"
{ rec assistant; rec user; } > "$W/agent-hung1.jsonl"
{ rec assistant; printf '{"type":"user","toolEndsTurn":true,"message":{"role":"user","content":[]}}\n'; } > "$W/agent-answered1.jsonl"
touch -d '-600 seconds' "$W"/agent-*.jsonl
out=$(printf '{"transcript_path":"%s/flow.jsonl","session_id":"flow"}' "$TMP" | "$HOOK" prompt)
grep -q "STALLED hung1.*resumeFromRunId wf_1a2b3c4d-5e6" <<<"$out" && ok || bad "a workflow's stalled agent is reported with its run"
grep -q "answered1" <<<"$out" && bad "a workflow's agent that gave its answer is not reported" || ok
echo "agent-stall-hooks: $pass passed, $fail failed"; [ $fail -eq 0 ]

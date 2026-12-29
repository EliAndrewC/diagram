#!/usr/bin/env bash
# Every guard that acts writes the guard log's entry for it, under the event and the rule that acted (523 T47). Run:
# tests/hooks/test-guard-log.sh   (exit 0 = all green)
#
# Each case hands a real payload to the real guard, through its link `tests/hooks/<guard>.sh`, in a throwaway world with a log of its
# own, and reads the entry that lands: a grep of the source proves that a call stands there and never that it fires. A guard whose
# refusals are unlogged reads in `make audit` as one that is always escaped.
#
# EVERY GUARD HAS A CASE: `every_guard_has_its_row_in_the_firing_log_suite` (`rust/guard/src/lib.rs`) reads this file and refuses a guard
# with no line that opens `fires <guard> `, so a case is called at the start of its line. The other branches of a guard are its own suite's.
# Asserts GUARD_FIRINGS_LOGGED.act_logged.
# Asserts GUARD_FIRINGS_LOGGED.rule_named.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/task-files.sh"  # task_files, task_done: a list's open tasks as files (S1950)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PASS=0; FAIL=0
T=$(mktemp -d); T=$(cd "$T" && pwd -P)
# the watchdog and the sweep that two of the guards start are detached; both work in $T alone, and the watchdog ends after one pass
cleanup() { local p; p=$(cat "$T/stall/pid" 2>/dev/null); [ -n "$p" ] && kill "$p" 2>/dev/null; rm -rf "$T"; }
trap cleanup EXIT
# a suite run by a headless builder reads as the main session's, as `hookrun.sh` makes it: a guard that speaks to that session alone is
# silent under these
unset L7R_LANE_AGENT CLAUDE_CODE_CHILD_SESSION CLAUDE_CODE_ENTRYPOINT
# PROCESS: GUARD_MESSAGE_TERSE.review_owed
# this suite reads the log and not the words: a guard's wordings are reviewed as its own suite renders them (GUARD_MESSAGE_TERSE.review_owed),
# so what these payloads render goes to a corpus of this run's own and never to the store `make guard-messages` judges
CORPUS=${L7R_MESSAGE_CORPUS:-}; export L7R_MESSAGE_CORPUS="$T/messages"
unset CLONE_MAIN L7R_EVENTS_DIR L7R_FEATURE_DIRECTORY SPECIFY_FEATURE SPECIFY_FEATURE_DIRECTORY COORDINATOR_ROOT
export HOME="$T/home" CLONE_SESSIONS_DIR="$T/sessions" GUARD_LOG_DIR="$T/log"
mkdir -p "$HOME" "$CLONE_SESSIONS_DIR"

# fires <guard> <event> <rule> <mode> <payload> [NAME=value ...]: the payload handed to the guard in the directory $AT, with the variables
# named, writes an entry of that guard, event and rule. $WAIT is the seconds the entry may take, for a guard that acts in a detached process.
fires() {
  local g=$1 event=$2 rule=$3 mode=$4 payload=$5 log n; shift 5
  log=$(mktemp -d -p "$T"); LOG=$log
  OUT=$(cd "$AT" && env GUARD_LOG_DIR="$log" "$@" "$HERE/$g.sh" "$mode" <<< "$payload" 2>&1)
  for ((n = 0; n <= ${WAIT:-0} * 10; n++)); do
    if cat "$log"/*.json 2>/dev/null | jq -es --arg g "${g%-hooks}" --arg e "$event" --arg r "$rule" \
      'any(.[]; .guard == $g and .event == $e and .rule == $r)' >/dev/null; then PASS=$((PASS+1)); return; fi
    [ "${WAIT:-0}" -gt 0 ] && sleep 0.1
  done
  FAIL=$((FAIL+1))
  printf 'FAIL  %s: wanted an entry (%s, %s); its log holds: %s\n      it said: %.400s\n' "$g" "$event" "$rule" \
    "$(cat "$log"/*.json 2>/dev/null | jq -rs 'map("(\(.event), \(.rule))") | join(" ")')" "$OUT"
}
# entry_holds <label> <jq test> [jq args]: the log of the last case holds one entry, and the test is true of it
entry_holds() {
  local label=$1 test=$2; shift 2
  if cat "$LOG"/*.json 2>/dev/null | jq -es "$@" "length == 1 and (.[0] | $test)" >/dev/null; then PASS=$((PASS+1)); return; fi
  FAIL=$((FAIL+1)); printf 'FAIL  %s: its log holds: %s\n' "$label" "$(cat "$LOG"/*.json 2>/dev/null)"
}
# call <tool> <tool_input json> [more fields json]: a tool call's payload, in the directory $AT
call() { jq -nc --arg t "$1" --argjson i "$2" --argjson x "${3:-{\}}" --arg c "$AT" '{session_id: "t", cwd: $c, tool_name: $t, tool_use_id: "toolu_1", tool_input: $i} + $x'; }
bash_in() { call Bash "$(jq -nc --arg c "$1" '{command: $c}')" "${2:-{\}}"; }
edit_in() { call "${3:-Edit}" "$(jq -nc --arg f "$1" --arg n "$2" '{file_path: $f, old_string: "a", new_string: $n, content: $n}')" "${4:-{\}}"; }
agent_in() { call Agent "$(jq -nc --arg t "$1" --arg p "$2" '{subagent_type: $t, prompt: $p, description: "x"}')" "${3:-{\}}"; }
g() { git -c user.name=t -c user.email=t@t -c init.defaultBranch=main -c commit.gpgsign=false "$@"; }

# the plain world: a repository of one commit, which is no session's tree
R="$T/repo"; mkdir -p "$R"; g init -q "$R"; echo a > "$R/dirty.md"; g -C "$R" add -A; g -C "$R" commit -qm base; echo b >> "$R/dirty.md"
AT=$R

echo "1. calls judged by their words alone"
fires no-poll-hooks blocked busy-wait-loop pretool "$(bash_in 'while :; do sleep 5; done')"
entry_holds "a session whose tree does not resolve is logged by its id" '.session_name == "t"'
fires no-poll-hooks blocked disguised-sleep pretool "$(bash_in 'command sleep 30')"
fires no-poll-hooks escaped poll-ok pretool "$(bash_in 'make done  # POLL_OK: an external port')"
fires no-poll-hooks rewrote escaped-self-match pretool "$(bash_in 'POLL_OK="waits on a detached daemon"; until ! pgrep -f "cherryd --serve" >/dev/null; do sleep 5; done')"
fires no-poll-hooks rewrote self-match pretool "$(bash_in 'pgrep -f "cherryd"')"
fires no-poll-hooks rewrote escaped-self-match-scoped pretool "$(bash_in 'POLL_OK="waits on a detached run"; until ! pgrep -f "make page-check" >/dev/null; do sleep 5; done')"
fires no-poll-hooks rewrote self-match-scoped pretool "$(bash_in 'pgrep -f "make done"')"
fires no-poll-hooks rewrote backgrounded-file-wait pretool "$(bash_in "until grep -q 'gate green' /tmp/gate.log; do sleep 10; done")"
fires make-only-hooks blocked engine-entry-point pretool "$(bash_in 'python3 -m l7r.diagram.tools.pack_audit')"
fires make-only-hooks rewrote entry-point pretool "$(bash_in 'python3 -m l7r.diagram.switches show')"
fires make-only-hooks blocked foreign-makefile pretool "$(bash_in 'make -f /tmp/other.mk all')"
fires no-branch-hooks blocked branch-creation pretool "$(bash_in 'git checkout -b side')"
fires no-branch-hooks escaped no-branch-ok pretool "$(bash_in 'git checkout -b side  # NO_BRANCH_OK: a throwaway bisect')"
fires repo-safety-hooks blocked force-push pretool "$(bash_in 'git push --force origin main')"
fires repo-safety-hooks blocked history-rewrite pretool "$(bash_in 'git rebase origin/main')"
fires shell-check-hooks blocked parse pretool "$(bash_in 'if true; then')"
fires shell-check-hooks blocked executing-backtick pretool "$(bash_in 'echo "use `make quick` first"')"
fires shell-check-hooks blocked commit-dash-m pretool "$(bash_in "git commit -m \"the pond's own \"center\" thing\"")"
fires shell-check-hooks rewrote commit-dash-m-heredoc pretool "$(bash_in 'git commit -m "one" -m "two"')"
fires shell-check-hooks blocked coauthor-address pretool "$(bash_in "git commit -m 'x' --trailer 'Co-authored-by: Someone <other@example.com>'")"
fires shell-check-hooks escaped shell-check-ok pretool "$(bash_in 'echo "a `span`"  # SHELL_CHECK_OK: quoting a transcript verbatim')"
fires house-style-hooks warned bash-payload pretool "$(bash_in "sed -i 's/centre/center/g' docs/a.md" '{"cwd": "/diagram"}')"
fires house-style-hooks rewrote corrected-command pretool "$(bash_in "echo 'the centre of it' >> docs/a.md" '{"cwd": "/diagram"}')"
fires gate-hooks escaped gate-ok pretool "$(bash_in 'make done # GATE_OK: the subset run answers another question')"
fires budget-change-hooks blocked no-words pretool "$(bash_in 'make budget-change PHASE=web TO=40')"
fires builder-pool-hooks blocked BUILDER_TREE_OK-no-reason pretool "$(bash_in 'git worktree remove /diagram/.worktrees/b1 # BUILDER_TREE_OK')"

echo "2. a file's path or an edit's text"
fires readme-hooks blocked readme-is-the-gm-s pretool "$(edit_in "$R/README.md" hello Write)" CLONE_MAIN="$R"
fires guard-file-hooks blocked recipe-comment-substitution pretool "$(edit_in /r/Makefile $'\t: "GUARD_EDIT_OK: `make done` in a recipe comment"')"
fires guard-file-hooks blocked no-marker pretool "$(edit_in /r/scripts/hooks/gate-hooks.sh x)"
fires guard-file-hooks escaped guard-edit-ok pretool "$(edit_in /r/scripts/hooks/gate-hooks.sh 'GUARD_EDIT_OK: fixing a guard that fires on correct work')"
fires guard-file-hooks blocked GUARD_EDIT_OK-no-reason pretool "$(edit_in /r/scripts/hooks/gate-hooks.sh 'GUARD_EDIT_OK: why')"
fires download-copy-hooks blocked the-gm-s-copy pretool "$(edit_in /host-l7r-repo/academic-sources/TO-DOWNLOAD.md x Write)"
fires gm-tree-hooks blocked write-in-gm-tree pretool "$(edit_in /host-l7r-repo/gm-assistant/setting/economics.md x)"
fires claims-file-hooks blocked hand-edit-of-claims-sheet pretool "$(edit_in /diagram/.worktrees/RESEARCH-CLAIMS.md x)"

echo "3. an agent's dispatch"
fires escalation-hooks armed review-dispatched pretool "$(agent_in settlement-review 'DELTA review of Inashiro')"
fires escalation-hooks permitted filter-ran pretool "$(agent_in escalation-check 'my draft writeup')"
fires escalation-hooks escaped escalation-ok pretool "$(agent_in settlement-review 'review X ESCALATION_OK="a confirmation pass, nothing relayed"')"
fires review-round-hooks permitted no-feature pretool "$(agent_in spec-fidelity 'MODE 2 review of specs/open/features/999-nowhere against request.md')"
fires review-round-hooks permitted other-mode pretool "$(agent_in spec-fidelity 'MODE 4: PLAN REVIEW of specs/open/features/999-nowhere')"
fires review-round-hooks escaped review-round-ok pretool "$(agent_in spec-fidelity 'MODE 3 of specs/open/features/999-nowhere REVIEW_ROUND_OK="a restructured spec, read it whole"')"
fires review-round-hooks blocked REVIEW_ROUND_OK-no-reason pretool "$(agent_in spec-fidelity 'MODE 3 of specs/open/features/999-nowhere REVIEW_ROUND_OK')"
fires agent-model-hooks blocked no-model pretool "$(agent_in general-purpose 'read three pages')"
fires agent-model-hooks permitted model-named pretool "$(call Agent '{"subagent_type": "general-purpose", "model": "sonnet", "prompt": "read three pages"}')"
fires agent-model-hooks permitted fork-inherits pretool "$(agent_in fork 'carry on')"
fires check-bundle-hooks blocked repo-path pretool "$(agent_in record-format 'check research/questions/0010-x.html')"
fires check-bundle-hooks permitted bundle-named pretool "$(agent_in record-format 'read /tmp/l7r-check/ways-010/MANIFEST.md')"
fires check-bundle-hooks escaped check-bundle-ok pretool "$(agent_in record-format 'read research/questions/0010-x.html CHECK_BUNDLE_OK="the term file itself is under review"')"
# a block two prompts share, each after words of its own
SHARED=$(for n in $(seq 40); do echo "Rule $n: judge the pop-up's form against the guideline of that number, and quote the words it breaks."; done)
"$HERE/agent-prefix-hooks.sh" pretool <<< "$(agent_in modal-form "Judge the byre's pop-up.
$SHARED")" >/dev/null 2>&1
fires agent-prefix-hooks blocked repeated-block pretool "$(agent_in modal-form "Judge the well's pop-up.
$SHARED")"
echo '{"hooks": {}}' > "$T/settings.json"
fires workflow-hooks blocked untyped pretool "$(call Workflow "$(jq -nc --arg s "const r = await agent('summarize the file', {label: 'a'})" '{script: $s}')")" WORKFLOW_SETTINGS="$T/settings.json"

echo "4. the repository the call stands in"
printf '<!-- SOURCE: GM %s -->\na\n<!-- END SOURCE -->\n' NOTES > "$R/notes.md"
fires source-block-hooks blocked gm-source-block-shell pretool "$(bash_in "sed -i 's/a/b/' notes.md")"
fires source-block-hooks blocked gm-source-block pretool "$(edit_in "$R/notes.md" reworded)"
entry_holds "a refused edit of the GM's own text names the file" '.detail == $f' --arg f "$R/notes.md"
fires source-block-hooks escaped source-edit-ok pretool "$(edit_in "$R/notes.md" 'SOURCE_EDIT_OK the GM told me to')"
fires discard-hooks blocked would-discard-dirty pretool "$(bash_in 'git checkout -- dirty.md')"
O=$(printf '<%.0s' {1..7}); M=$(printf '=%.0s' {1..7}); X=$(printf '>%.0s' {1..7})
printf '%s a\nx\n%s\ny\n%s b\n' "$O" "$M" "$X" > "$R/marked.md"
L="$T/listed"; mkdir -p "$L/.git" "$L/.settings/project"; echo '<<<' > "$L/.settings/project/guards.toml"
fires listed-hooks blocked list-broken pretool "$(bash_in 'ls' "$(jq -nc --arg c "$L" '{cwd: $c}')")"
fires conflict-marker-hooks blocked staged-conflict pretool "$(bash_in 'git add marked.md')"
mkdir -p "$R/specs/open/features/900-new"; printf '# 900\n\n**Status**: Draft\n' > "$R/specs/open/features/900-new/spec.md"
fires feature-approval-hooks blocked unapproved-feature pretool "$(bash_in 'git add specs/open/features/900-new/spec.md')"
fires ledger-hooks escaped ledger-lint-ok pretool "$(bash_in 'git commit -qm x # LEDGER_LINT_OK: a row the lint cannot read')"
URL=https://example.org/minka; uid=$(printf %s "$URL" | sha256sum | cut -c1-12); p=${uid:0:2}/$uid/20261002T120000Z
mkdir -p "$R/research/archive/${uid:0:2}" "$T/store/$p"; echo text > "$T/store/$p/text.txt"
jq -nc --arg u "$URL" --arg p "$p" '{url: $u, path: $p, captured: "2026-10-02T12:00:00+00:00"}' > "$R/research/archive/${uid:0:2}/$uid.json"
fires archive-first-hooks blocked archived-page pretool "$(call WebFetch "$(jq -nc --arg u "$URL" '{url: $u, prompt: "read"}')")" L7R_ARCHIVE_FIRST_STATE="$T/fetched" L7R_ARCHIVE_STORE="$T/store"
fires blocked-fetch-hooks blocked blocked-domain pretool "$(call WebFetch '{"url": "https://grokipedia.com/page/x", "prompt": "read"}')" L7R_ATTEMPTS_ROOT="$T/attempts" L7R_SOURCES_HOME="$T/home"
mkdir -p "$R/.settings" && printf '[research]\nstate = "deferred"\nwhy = "a fixture"\nwho = "E"\nutc = "2026-11-25T00:00:00Z"\n' > "$R/.settings/switches.toml"
fires research-switch-hooks blocked research-deferred pretool "$(agent_in research-pass 'search for byres')" CLONE_MAIN="$R"
Q="$R/research/questions"; mkdir -p "$Q" "$R/research/site/q"; printf 'the deck lands past the bank\n' | tee "$Q/0010-x.html" > "$R/research/site/q/x.html"
fires record-edit-hooks rewrote edit-moved-to-fragment pretool "$(call Edit "$(jq -nc --arg f "$R/research/site/q/x.html" '{file_path: $f, old_string: "the deck lands past the bank", new_string: "N"}')")"
mkdir -p "$R/map-data/water"; echo old > "$R/map-data/water/fields.rs"
printf -- '- [ ] T16 phase: field - rebuilt\n      phase: field\n' > "$R/specs/open/features/900-new/tasks.md" && task_files "$R/specs/open/features/900-new"
echo '{"feature": "900-new", "task": "T16", "phase": "field", "derivation": "d.md", "files": ["map-data/water/fields.rs"], "allow": []}' > "$R/.git/phase-sources.json"
fires phase-source-hooks blocked field pretool "$(call Read "$(jq -nc --arg f "$R/map-data/water/fields.rs" '{file_path: $f}')")" PHASE_SOURCE_GLOB="$R/.git/phase-sources.json"
# a plan section held while its review runs, changed by the call that has just ended
printf '# p\n\n## T01 x\n\nnow\n' > "$R/specs/open/features/900-new/plan.md"
jq -nc --argjson now "$(date +%s)" '{plan_holds: {h: {feature: "900-new", task: "T01", t: $now, state: "running", aid: "ag"}}, plan_snaps: {toolu_1: {h: ["## T01 x\n\nbefore\n"]}}}' > "$R/.git/plan-holds.json"
fires checks-hooks blocked held-text-restored after "$(bash_in 'true')"
rm "$R/.git/plan-holds.json"
fires measure-hooks escaped measure-ok pretool "$(bash_in 'make done FULL=1 # MEASURE_OK: the first run was cut')" MEASURE_STATE_DIR="$T/measure"
# three cheap reads one after another, by the guard's own clock, and the fourth
SLOW=(BATCH_STATE_DIR="$T/batch" BATCH_THRESHOLD=3 BATCH_WINDOW=6 BATCH_CHEAP_MS=2000 BATCH_SAME_TURN_MS=700 BATCH_CLOCK="$T/batch.clock")
READ=$(call Read '{"file_path": "/r/a"}'); mkdir -p "$T/batch"
for n in 1 2 3; do
  echo $((1000000 + n * 1500)) > "$T/batch.clock"
  for m in pretool posttool; do env "${SLOW[@]}" "$HERE/batching-hooks.sh" "$m" <<< "$READ" >/dev/null 2>&1; done
done
echo 1006000 > "$T/batch.clock"
fires batching-hooks blocked serial-recon pretool "$READ" "${SLOW[@]}"

echo "5. the develop branch layout: the main checkout, the coordinator's tree and a builder's"
. "$HERE/layout-world.sh"; layout_world "$T" || exit 1
N=$LW_MAIN; C=$LW_COORD; B=$LW_B1; F=451-x
printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": ""}, {"tree": "%s", "feature": "451", "tasks": ["T84"], "since": ""}]}\n' "$C" "$B" > "$N/.git/builder-pool.json"
for d in "$C" "$B"; do
  mkdir -p "$d/specs/open/features/$F" "$d/.claude/agents" "$d/.settings"
  printf -- '- [ ] T84 the stop\n' > "$d/specs/open/features/$F/tasks.md" && task_files "$d/specs/open/features/$F"; printf '# F\n\n**Status**: Draft\n' > "$d/specs/open/features/$F/spec.md"
  mkdir -p "$d/.settings" && printf '[review-tier]\nstate = "builder"\n' > "$d/.settings/switches.toml"
done
S="$T/proj/sess"; mkdir -p "$S/subagents"; TR=$(jq -nc --arg p "$S.jsonl" '{transcript_path: $p}'); : > "$S.jsonl"
A1=$(jq -c '. + {agent_id: "a1", agent_type: "builder"}' <<< "$TR")
BRIEF=$(jq -nc --arg b "BUILDER-BRIEF 451 T84 KIND=fix JOBS=1 TREE=$B" '{type: "user", message: {role: "user", content: $b}}')
echo "$BRIEF" > "$S/subagents/agent-a1.jsonl"
echo '{"agentType": "builder", "description": "451 T84: the stop", "spawnDepth": 1}' > "$S/subagents/agent-a1.meta.json"
echo '{"feature": "'$F'", "task": "T84", "utc": "2026-11-20T10:00:00Z"}' > "$N/.git/task-starts.jsonl"
# the gate as the builder's stop asks it, and the stand-in `make` of a tree whose slow checks are answered from their last run
mkdir -p "$C/scripts/gates" "$B/scripts/gates/last-run"; printf 'echo "451-x T84: its plan section carries no current CLEAR verdict"\nexit 1\n' | tee "$C/scripts/gates/l7r-gate.sh" > "$B/scripts/gates/l7r-gate.sh"
cp "$HERE/../../scripts/gates/last-run/make" "$B/scripts/gates/last-run/"
AT=$C
fires main-tree-hooks blocked named-main pretool "$(bash_in "git -C $N commit -am x")" CLONE_MAIN="$N"
# PROCESS: GUARD_FIRINGS_LOGGED.act_logged
# a mirror whose pool registry names the coordinator's tree; the same write by a session with no id has no tree to move to. The registry stays:
# a repository whose registry names no coordinator is no project, and the guard judges the checkout it serves in its place (S1413)
MIRROR="$T/mirror"; g init -q "$MIRROR"; echo a > "$MIRROR/f"; g -C "$MIRROR" add f; g -C "$MIRROR" commit -qm a; g -C "$MIRROR" worktree add -q --detach "$MIRROR/.worktrees/worker"
printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": ""}]}\n' "$MIRROR/.worktrees/worker" > "$MIRROR/.git/builder-pool.json"
LONG="git add -A && git commit -m $(printf 'x%.0s' $(seq 300))"
AT=$MIRROR
fires main-tree-hooks rewrote moved-to-clone pretool "$(bash_in "$LONG")"
entry_holds "a moved write's entry names the session, its place and the whole command, and its detail is the first 200 characters" \
  '.session == "t" and .session_name == "worker" and .cwd == $m and .tool == "Bash" and .command == $c and .detail == $c[:200]' \
  --arg m "$MIRROR" --arg c "$LONG"
entry_holds "a moved write's entry holds the verdict and the tree, and no copy of the payload" \
  '.context.verdict == "rewrite" and .context.context.clone == $w and (.context | has("hook") | not)' --arg w "$MIRROR/.worktrees/worker"
fires main-tree-hooks blocked clone-unresolved pretool "$(bash_in 'git commit -am x' '{"session_id": ""}')"
AT=$C
fires coordinator-hooks blocked spec pretool "$(edit_in "$C/specs/open/features/$F/spec.md" y)" COORDINATOR_ROOT="$C"
fires foreground-hooks rewrote quiet-job pretool "$(bash_in 'make file-staged MSG=x')" COORDINATOR_ROOT="$C"
fires foreground-hooks rewrote slow-target pretool "$(bash_in 'make wait-for COND=x')" COORDINATOR_ROOT="$C"
fires builder-brief-hooks blocked no-marker pretool "$(agent_in builder "Build feature 451 task T84 in the pool worktree $B (work ONLY there).")"
fires builder-confine-hooks blocked outside-tree pretool "$(edit_in "$C/rust/x.rs" x Write "$A1")"
# the warning the memory sampler leaves for the tree of a builder past its cap, printed at the end of that builder's call
mkdir -p "$N/.git/l7r-events/samples/over-memory"
# its command line the one the guard's own suite uses, so that the notice is a wording already reviewed
ARGS="python3 $(printf '/tmp/470-t06-%.0s' $(seq 19)) ..."
jq -nc --arg a "$ARGS" '{utc: "2026-12-22T21:01:06Z", gib: "3.52", cap: "3", pid: "2064924", args: $a, args_gib: "3.37"}' > "$N/.git/l7r-events/samples/over-memory/451-T84.json"
fires builder-memory-hooks reminded tree-past-cap posttool "$(bash_in true "$(jq -c '. + {hook_event_name: "PostToolUse"}' <<< "$A1")")"
fires new-file-hooks blocked unreserved pretool "$(edit_in "$C/map-data/interactive/assets/glossary/00000/0200-hitoyado.json" '{}' Write)"
g -C "$C" add -A; g -C "$C" commit -qm specs; mkdir -p "$C/specs/open/features/470-other"; echo changed | tee "$C/specs/open/features/470-other/spec.md" >> "$C/specs/open/features/$F/spec.md"; g -C "$C" add -A
fires spec-commit-hooks blocked outside-own-feature pretool "$(bash_in "git -C $C commit -m '451: the amendment'" '{"agent_type": "spec-amend", "agent_id": "a2"}')"
g -C "$C" commit -qm more
fires builder-stop-hooks blocked not-ready SubagentStop "$(jq -nc --arg c "$B" --argjson a "$A1" '{hook_event_name: "SubagentStop", cwd: $c, last_assistant_message: "done"} + $a')"
fires pair-hooks blocked review-without-gate pretool "$(agent_in settlement-review 'review pool/hamlets/sawada and pool/hamlets/inashiro' "$TR")"
printf '%s\n%s\n' '{"type":"user","message":{"content":"go"}}' '{"type":"user","message":{"content":[{"type":"tool_result"}]}}' > "$S/subagents/agent-r1.jsonl"
echo '{"agentType": "settlement-review"}' > "$S/subagents/agent-r1.meta.json"
fires engine-freeze-hooks blocked review-running pretool "$(edit_in "$C/rust/phases/src/ways.rs" b Edit "$TR")"
touch -d '-600 seconds' "$S/subagents/agent-r1.jsonl"
fires agent-stall-hooks reminded stalled-agent prompt "$TR"
rm "$S/subagents"/agent-r1.*
{ jq -nc '{type: "user", timestamp: "2026-12-02T11:22:33.000Z", message: {role: "user", content: "go"}}'
  jq -nc '{type: "attachment", timestamp: "2026-12-02T11:23:33.000Z", attachment: {type: "queued_command", origin: {kind: "human"}, prompt: "leaving"}}'; } > "$S.jsonl"
fires wake-calls-hooks reminded gm-mid-turn PreToolUse "$(bash_in true "$TR")" COORDINATOR_ROOT="$C" L7R_EVENTS_DIR="$T/events"
: > "$S.jsonl"
fires wakeup-hooks blocked outside-loop pretool "$(call ScheduleWakeup '{"delaySeconds": 1500, "reason": "r", "prompt": "Continue feature 262."}' "$TR")"
{ echo "$BRIEF"; echo '{"type":"assistant","message":{"id":"m","usage":{"input_tokens":2,"cache_read_input_tokens":349998,"cache_creation_input_tokens":0}}}'; } > "$S/subagents/agent-a1.jsonl"
fires context-cap-hooks blocked past-cap pretool "$(bash_in 'make quick' "$A1")"
echo "$BRIEF" > "$S/subagents/agent-a1.jsonl"
mkdir -p "$N/.git/l7r-events" "$C/.tooling"; echo '{"feature_directory": "specs/open/features/'$F'"}' > "$C/.tooling/feature.json"
for n in 1 2; do for e in PreToolUse PostToolUse; do echo '{"t": "2026-11-20T10:0'$n':00.000Z", "ev": "'$e'", "tool": "Bash", "id": "s'$n'", "make": "static", "task": "T84"}'; done; done > "$N/.git/l7r-events/$F.jsonl"
fires static-runs-hooks blocked third-static pretool "$(call Bash '{"command": "make static", "run_in_background": true}')"
fires last-run-hooks blocked LAST_RUN_OK-no-reason pretool "$(bash_in 'make rust-test CRATE=a # LAST_RUN_OK' "$A1")"

echo "6. a turn's end, a prompt, and the processes they start or find"
stop_in() { jq -nc --arg c "$AT" --argjson t "$TR" --argjson x "${1:-{\}}" '{hook_event_name: "Stop", session_id: "t", cwd: $c, last_assistant_message: "The builders are running."} + $t + $x'; }
fires set-down-hooks blocked not-set-down stop "$(stop_in '{"background_tasks": []}')" SET_DOWN_ROOT="$C" USAGE_CAP_DIR="$T/cap"
mkdir -p "$N/.git/l7r-lane"; echo '{"event": "batch", "batch": "461-1", "changes": ["abcdef1"]}' > "$N/.git/l7r-lane/lane.jsonl"
fires pool-idle-hooks blocked lane-unwatched stop "$(stop_in)" POOL_IDLE_ROOT="$C" POOL_IDLE_PROC="$T/no-proc"
rm "$N/.git/l7r-lane/lane.jsonl"
RUN="$N/.git/l7r-records/run-log/1.json"; mkdir -p "${RUN%/*}"
jq -nc --arg u "$(date -u -d '4 hours ago' +%Y-%m-%dT%H:%M:%SZ)" '{utc: $u, target: "done", scope: "reference", seconds: 212, result: "failed", commit: "abc1234"}' > "$RUN"
printf '%s' "$RUN" > "$(git -C "$C" rev-parse --absolute-git-dir)/last-run-record"
fires finished-run-hooks reminded finished-not-running prompt "$(stop_in)"
mkdir -p "$T/old/.tooling/session-claims"; g clone -q "$R" "$T/old/.clones/worker" 2>/dev/null
echo '{"id": "t", "name": "another"}' > "$CLONE_SESSIONS_DIR/t.json"
fires clone-sync-hooks blocked name-routing pretool "$(edit_in "$T/old/.clones/worker/a.txt" x)" CLONE_MAIN="$T/old"
AT=$R
printf 'done:\n\t@sleep 600\n' > "$R/Makefile"; (cd "$R" && exec make done) >/dev/null 2>&1 & MADE=$!
for _ in $(seq 300); do (cd "$R" && "$HERE/../../scripts/gates/l7r-gate.sh" own-make done) && break; sleep 0.1; done
fires gate-write-hooks blocked write-during-gate pretool "$(edit_in "$R/a.txt" b)"
pkill -P "$MADE"; kill "$MADE" 2>/dev/null
mkdir -p "$T/stall-sessions"
fires stall-watchdog-hooks started watchdog-started prompt '{}' STALL_STATE_DIR="$T/stall" STALL_PASSES=1 STALL_SESSIONS_DIR="$T/stall-sessions" STALL_PROJECTS_DIR="$T/none" STALL_CLONES_MAP="$T/none" STALL_MIRROR="$R" STALL_TMUX=true STALL_LEAK_AGE=1000000000000000
mkdir -p "$T/sweep/claude/-x/gone-session" "$T/sweep/proc"; touch -d '30 days ago' "$T/sweep/claude/-x/gone-session" "$T/sweep/claude/-x"
WAIT=30
fires scratch-sweep-hooks swept scratch-sweep prompt '{"session_id": "t"}' SCRATCH_SWEEP_STATE="$T/sweep/state" SCRATCH_SWEEP_ROOT="$T/sweep/claude" SCRATCH_SWEEP_PROC="$T/sweep/proc"

# Asserts GUARD_MESSAGE_TERSE.review_owed.
if [ -s "$T/messages/messages.jsonl" ] && { [ -z "$CORPUS" ] || [ ! -e "$CORPUS/messages.jsonl" ]; }; then PASS=$((PASS+1))
else FAIL=$((FAIL+1)); echo "FAIL  a rendering of this suite's own payloads reached the store of reviewed wordings ($CORPUS)"; fi

echo "test-guard-log: $PASS passed, $FAIL failed"
[ "$FAIL" -eq 0 ]


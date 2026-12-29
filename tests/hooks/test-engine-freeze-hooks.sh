#!/usr/bin/env bash
# test-engine-freeze-hooks.sh - prove engine-freeze-hooks.sh refuses an engine edit while a map review this session
# launched is unfinished (the 2026-09-27 feature 261 shape), stalled or not, and passes it once the review is done,
# stopped and acked, or when the edit, the agent or the tree is not the guard's business (feature 429).
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(cd "$HERE/../.." && pwd)"
HOOK="$HERE/engine-freeze-hooks.sh"
PASS=0; FAIL=0
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
export GUARD_LOG_DIR="$T/guard-log"

# A diagram-shaped tree in the new shape (476 T70): a checkout, the coordinator's tree under its `.worktrees/` with the registry naming
# it, and in the tree an engine module, a doc, a test.
g() { git -c user.name=Test -c user.email=test@example.invalid -c init.defaultBranch=main -c commit.gpgsign=false "$@"; }
N=$T/n; C=$N/.worktrees/coordinator
g init -q "$N" && echo .worktrees/ > "$N/.gitignore" && g -C "$N" add -A && g -C "$N" commit -qm base && g -C "$N" worktree add -q --detach "$C"
printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": ""}]}\n' "$C" > "$N/.git/builder-pool.json"
mkdir -p "$C/map-data/ci" "$C/docs" "$C/tests" "$C/pool/hamlets/sawada"
mkdir -p "$C/scripts/gates"; : > "$C/scripts/gates/karo-gate.sh"
SESSION=$T/proj/sess; SUB=$SESSION/subagents; mkdir -p "$SUB"

agent() { # agent <id> <type> <last record json> [finished]
  printf '{"agentType":"%s"%s}' "$2" "${4:+,\"finished\":true}" > "$SUB/agent-$1.meta.json"
  printf '{"type":"user","message":{"content":"go"}}\n%s\n' "$3" > "$SUB/agent-$1.jsonl"
}
MIDTOOL='{"type":"assistant","message":{"stop_reason":"tool_use","content":[{"type":"tool_use"}]}}'
RESULT='{"type":"user","message":{"content":[{"type":"tool_result"}]}}'
DONE='{"type":"assistant","message":{"stop_reason":"end_turn","content":[{"type":"text","text":"PASS"}]}}'

edit() { # edit <path> [tool]
  OUT=$(printf '{"session_id":"t","cwd":"%s","transcript_path":"%s.jsonl","tool_name":"%s","tool_input":{"file_path":"%s","old_string":"a","new_string":"b"}}' \
        "$C" "$SESSION" "${2:-Edit}" "$1" | "$HOOK" pretool 2>&1); RC=$?
}
check() { if [ "$2" = "$3" ]; then printf 'ok    %s (rc=%s)\n' "$1" "$3"; PASS=$((PASS+1));
          else printf 'FAIL  %s (expected rc=%s, got rc=%s)\n      out: %s\n' "$1" "$2" "$3" "$OUT"; FAIL=$((FAIL+1)); fi; }
says() { case "$OUT" in *"$2"*) printf 'ok    %s\n' "$1"; PASS=$((PASS+1));; *) printf 'FAIL  %s - text lacks: %s\n      out: %s\n' "$1" "$2" "$OUT"; FAIL=$((FAIL+1));; esac; }

# --- an engine edit waits for a running review
# Asserts REVIEWED_TREE_FROZEN.engine_edit_waits.
# the engine module a Rust stage (477 T697 dropped `.py` from the engine paths: 0 tracked under `l7r/` since 444 T39; repair r601)
mkdir -p "$C/rust/phases/src"
ENG=$C/rust/phases/src/lanes.rs
edit "$ENG";                                 check "no review running: an engine edit passes" 0 "$RC"

agent a1 glyph-check "$MIDTOOL"
edit "$ENG";                                  check "a glyph-check mid tool call refuses an engine edit" 2 "$RC"
says "the refusal names the running review" "a1 glyph-check live"
says "the refusal names the route" "once every review and roll has returned"
edit "$ENG" Write;                            check "Write is refused too" 2 "$RC"
edit "$C/pool/hamlets/sawada/sawada.spec.json"; check "a pool map's spec is engine: refused (its .gen.py gone, 449 T221)" 2 "$RC"
edit "$C/pool/magistracies/ubame/ubame.svg";  check "a hand sheet is engine: refused" 2 "$RC"
edit "$C/pool/hamlets/sawada/sawada.json";    check "a pool manifest is engine: refused" 2 "$RC"
edit "$C/rust/phases/src/field.rs"; check "a Rust phase is engine: refused (444 T17)" 2 "$RC"  # GUARD_EDIT_OK: feature 444 T17 - the .rs engine case
edit "$C/docs/guidance/maps/usage.md";                      check "a doc edit passes" 0 "$RC"
edit "$C/tests/test_lanes.py";                check "a test edit passes" 0 "$RC"
edit "$C/map-data/ci/state.py";            check "ci/ is not engine: passes" 0 "$RC"
edit "/tmp/scratch/lanes.rs";                check "a draft outside any tree passes" 0 "$RC"

# --- a review that ended holds nothing
# Asserts REVIEWED_TREE_FROZEN.review_unfinished.
agent a1 glyph-check "$DONE"
edit "$ENG";                                  check "the review ended its turn: the edit passes" 0 "$RC"
agent a1 glyph-check "$MIDTOOL" finished
edit "$ENG";                                  check "meta says finished: the edit passes" 0 "$RC"

# --- a stalled review holds until stopped and acknowledged
# Asserts REVIEWED_TREE_FROZEN.stalled_stopped_first.
agent a2 settlement-review "$RESULT"
edit "$ENG";                                  check "a review awaiting its next turn refuses" 2 "$RC"
touch -d '20 minutes ago' "$SUB/agent-a2.jsonl"
edit "$ENG";                                  check "a STALLED review still refuses" 2 "$RC"
says "a stalled review is named with the ack command" "agent-stall-hooks.sh ack $SUB a2"
mkdir -p "$SESSION/stall-ack"; touch "$SESSION/stall-ack/a2"
edit "$ENG";                                  check "stopped and acked: the edit passes" 0 "$RC"

# --- which agents hold, and for how long
# Asserts REVIEWED_TREE_FROZEN.review_unfinished.
agent a3 source-reader "$MIDTOOL"
edit "$ENG";                                  check "a non-review agent does not freeze the engine" 0 "$RC"
agent a4 fix-check "$MIDTOOL"; touch -d '3 days ago' "$SUB/agent-a4.jsonl"
edit "$ENG";                                  check "an unfinished review days old still refuses until acked" 2 "$RC"
touch "$SESSION/stall-ack/a4"
edit "$ENG";                                  check "...and passes once acked" 0 "$RC"
# --- a comment edit waits as a code edit does
# Asserts REVIEWED_TREE_FROZEN.engine_edit_waits.
# A DOCSTRING OR COMMENT EDIT WAITS TOO since feature 449 T247 (the GM, 2026-10-27, let one pass: the engine key a review is
# recorded against stripped a `.py` file's, by `codeid.py`'s AST id - deleted with the last engine Python, so the ruling has no
# subject; a `.rs` comment edit always waited); a code change waits as before. The interactive class docstring case went with its
# `.py` (477 T697: no `.py` is engine; repair r601)
edit2() { # edit2 <path> <old> <new>
  OUT=$(printf '{"session_id":"t","cwd":"%s","transcript_path":"%s.jsonl","tool_name":"Edit","tool_input":{"file_path":"%s","old_string":"%s","new_string":"%s"}}' \
        "$C" "$SESSION" "$1" "$2" "$3" | "$HOOK" pretool 2>&1); RC=$?
}
agent a5 glyph-check "$MIDTOOL"
printf '// alpha\nfn f() -> i32 {\n    return 1; // one\n}\n' > "$ENG"
edit2 "$ENG" "alpha" "beta, a second line";  check "a doc-comment-only edit waits for a running review" 2 "$RC"
edit2 "$ENG" "// one" "// two";               check "a comment-only edit waits" 2 "$RC"
edit2 "$ENG" "return 1" "return 2";           check "a code edit is still refused" 2 "$RC"
edit2 "$ENG" "nothing here" "x";              check "an edit whose old text is absent is refused (cannot judge)" 2 "$RC"
touch "$SESSION/stall-ack/a5"
# --- a roll freezes its tree
# Asserts REVIEWED_TREE_FROZEN.roll_freezes_tree.
# A RUST GATE, COHORT OR WORK-BUDGET ROLL IN THE TREE FREEZES THE ENGINE TOO (feature 444, 2026-11-05: a crate edit mid-gate rebuilt
# the engine under the rolls still to come); a roll in another tree does not. The roll is a launcher of the same name, known as the guard
# knows a real one: by the program and its words (526 T18)
mkdir -p "$T/fake"; printf 'sleep 30; :\n' > "$T/fake/karo-gate.sh"
printf 'fn f() -> i32 {\n    return 1;\n}\n' > "$ENG"
# a roll is waited for until /proc names it, never a fixed sleep: under a full hook run's load the subshell had not yet exec'd as the
# roll after 0.5 s, the guard saw no roll and three cases failed (feature 449, 2026-11-12, the suites run longest first); 5 s bound
rolling() { for _ in $(seq 50); do grep -q "$2" <<< "$(tr '\0' ' ' < "/proc/$1/cmdline" 2>/dev/null)" && return 0; sleep 0.1; done; return 1; }
(cd "$C" && exec bash "$T/fake/karo-gate.sh" hamlet --seeds pool.txt 200) & ROLL=$!
rolling "$ROLL" "hamlet --seeds"
edit2 "$ENG" "return 1" "return 2";           check "a Rust gate rolling in the tree refuses an engine edit" 2 "$RC"
says "the refusal names the roll" "Rust gate rolling"
says "the refusal says why" "rebuilt under the rolls still to come"
kill "$ROLL" 2>/dev/null; wait "$ROLL" 2>/dev/null
(cd "$T" && exec bash "$T/fake/karo-gate.sh" hamlet --cohort 1 48) & ROLL=$!
rolling "$ROLL" "hamlet --cohort"
edit2 "$ENG" "return 1" "return 2";           check "a roll in another tree does not freeze this tree" 0 "$RC"
kill "$ROLL" 2>/dev/null; wait "$ROLL" 2>/dev/null
# --- a review that reads its own tree holds that tree alone, a roll its own
# Asserts REVIEWED_TREE_FROZEN.own_tree_alone.
# Asserts REVIEWED_TREE_FROZEN.roll_freezes_tree.
# A REVIEW THAT READS ITS OWN REVIEW TREE HOLDS THAT TREE ALONE (451 T175; since 451 T164 a review reads its review tree, a worktree at a
# commit - `<checkout>/.worktrees/review` in the new shape - named by its prompt's `Review tree:` line, which an edit in the coordinator's
# tree cannot change - observed 2026-11-23, 451 T170's builder blocked on every rust/ edit by 449's building-reviews); a review naming no
# tree holds every tree, and a roll in the coordinator's tree still freezes it
RT=$N/.worktrees/review
g -C "$N" worktree add -q --detach "$RT"
mkdir -p "$RT/rust/phases/src" "$RT/scripts/gates"; : > "$RT/scripts/gates/karo-gate.sh"
printf 'fn f() -> i32 {\n    return 1;\n}\n' > "$RT/rust/phases/src/lanes.rs"
agent_tree() { # agent_tree <id> <type> <last record json> <review tree>
  printf '{"agentType":"%s"}' "$2" > "$SUB/agent-$1.meta.json"
  printf '{"type":"user","message":{"content":"UNIT: u\\nClone: %s ... Review tree: %s, a worktree at abc123def4, the bundle own work"}}\n%s\n' \
    "$C" "$4" "$3" > "$SUB/agent-$1.jsonl"
}
lacks() { case "$OUT" in *"$2"*) printf 'FAIL  %s - text has: %s\n      out: %s\n' "$1" "$2" "$OUT"; FAIL=$((FAIL+1));; *) printf 'ok    %s\n' "$1"; PASS=$((PASS+1));; esac; }
agent_tree a6 glyph-check "$MIDTOOL" "$RT"
edit2 "$ENG" "return 1" "return 2";           check "an edit in the coordinator's tree while the review reads its own review tree passes" 0 "$RC"
edit2 "$RT/rust/phases/src/lanes.rs" "return 1" "return 2"; check "an edit in the tree a live review reads is refused" 2 "$RC"
says "the refusal names the review reading that tree" "a6 glyph-check live"
agent a7 glyph-check "$MIDTOOL"
edit2 "$ENG" "return 1" "return 2";           check "a review with no review tree on record still freezes the coordinator's tree" 2 "$RC"
says "the refusal names the review with no tree" "a7 glyph-check live"
lacks "...and not the review reading its own tree" "a6 glyph-check"
touch "$SESSION/stall-ack/a7"
(cd "$C" && exec bash "$T/fake/karo-gate.sh" hamlet --seeds pool.txt 200) & ROLL=$!
rolling "$ROLL" "hamlet --seeds"
edit2 "$ENG" "return 1" "return 2";           check "a roll in the coordinator's tree still freezes it under a tree-reading review" 2 "$RC"
says "the refusal names the roll" "Rust gate rolling"
lacks "...and not the review reading its own tree" "a6 glyph-check"
kill "$ROLL" 2>/dev/null; wait "$ROLL" 2>/dev/null
touch "$SESSION/stall-ack/a6"
# Asserts GUARD_FIRINGS_LOGGED.act_logged.
# Asserts GUARD_FIRINGS_LOGGED.rule_named.
# (here and not in the factory's test-guard-log.sh, whose fixture is no tree of this project's: S2850)
OUT=$(cat "$GUARD_LOG_DIR"/*.json 2>/dev/null | jq -rs 'map("\(.guard) \(.event) \(.rule)") | unique | join(", ")')
check "firings are recorded, each under its guard, event and rule" "engine-freeze blocked review-running" "$OUT"

printf '\n%d passed, %d failed\n' "$PASS" "$FAIL"
[ "$FAIL" -eq 0 ]

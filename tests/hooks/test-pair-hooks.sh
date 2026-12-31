#!/usr/bin/env bash
# test-pair-hooks.sh - prove the gate/review pairing refuses each half alone, allows the pair, takes the
# override, and does NOT fire on a mention of the commands it guards.
# (GUARD_EDIT_OK: the companion of a NEW guard, feature 151, GM 2026-08-29)
set -u
unset KARO_EVENTS_DIR KARO_FEATURE_DIRECTORY SPECIFY_FEATURE SPECIFY_FEATURE_DIRECTORY  # a builder exports its own feature, which would stand over the fixture's (7 cases red, S1176)
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # seen VAR <grep args>: a run's text grepped from a here-string, never a pipe (451 T253)
source "$(dirname "${BASH_SOURCE[0]}")/task-files.sh"  # task_files, task_done: a list's open tasks as files (S1950)
source "$(dirname "${BASH_SOURCE[0]}")/under-make.sh"  # under_make: an operation that asks for make, run under one (S2159)
# feature 449 T006: the guard is Rust now - the link `pair-hooks.sh` beside this suite runs `karo-guard --only pair-hooks` through
# the wrapper (tests/hooks/guard-shim.sh), and every case below replays against it unchanged
HOOK="$(cd "$(dirname "$0")" && pwd)/pair-hooks.sh"
# GUARD_EDIT_OK: feature 164 - this guard RECORDS its firings now (feature 162's log), so the suite
# must write its fixtures to a throwaway directory. Without it the suite pollutes `make audit`, whose
# whole purpose is to price a guard from real firings: 24 fixture entries appeared there the first
# time these conversions ran their suites.
GUARD_LOG_ROOT=$(mktemp -d); export GUARD_LOG_DIR="$GUARD_LOG_ROOT"
trap 'rm -rf "$GUARD_LOG_ROOT"' EXIT

WATCH="$(cd "$(dirname "$0")" && pwd)/../../scripts/hooks/agent-stall-hooks.sh"
pass=0 fail=0
ok() { pass=$((pass+1)); }
bad() { fail=$((fail+1)); echo "FAIL: $1"; }
check() { if eval "$2"; then ok; else bad "$1"; fi; }

# one trap for both: a second `trap ... EXIT` replaces the first, which left the guard log behind (feature 449 T101)
TMP=$(mktemp -d); trap 'rm -rf "$GUARD_LOG_ROOT" "$TMP"' EXIT
# THE WORLD IS THE DEVELOP BRANCH LAYOUT (476 T65, step 11 unit R-X6; tests/hooks/layout-world.sh): a main checkout (MIRROR) holding
# the git common directory (G), its trees under .worktrees/, the registry naming the coordinator's - the session's tree (CLONE), by
# the registry's word and no claim map. Its records are the common directory's, but for the TREE's own (`layout::TREE_RECORDS`),
# in its own git directory (O).
source "$(dirname "$HOOK")/layout-world.sh"
mkdir -p "$TMP/w" && layout_world "$TMP/w" >/dev/null 2>&1 || { echo "FAIL: no layout world built in $TMP/w"; exit 1; }
CLONE=$LW_COORD; SKILL="$CLONE"; MIRROR=$LW_MAIN; G=$LW_MAIN/.git; O=$(git -C "$CLONE" rev-parse --absolute-git-dir)
mkdir -p "$CLONE/scripts" "$TMP/proj/sid-1/subagents"
: > "$TMP/proj/sid-1.jsonl"
KEY=deadbeefcafe0000  # the tree's engine key, which its stub launcher below answers: the test never keys the engine
cp -r "$(dirname "$HOOK")/../../scripts/." "$CLONE/scripts/"   # the real scripts/ tree: the guard asks agent-stall-hooks.sh whether an agent is pending, and the review scripts decide what is owed (2026-10-08: one copy of the tree, where the flat layout copied file by file)
DIR="$TMP/proj/sid-1/subagents"
# GUARD_EDIT_OK: feature 231 - THE TRIGGER IS SCRIPTED, so the fixture must say which world it is in. A
# review is owed only when a pool manifest moved against main (GM 2026-09-12), and the two scripts that
# decide it live beside the guard, so the fixture carries them and a moved manifest. `moved`/`unmoved`
# switch the world between cases; every case below section 1 runs in the world it names.
MAPDIR_F="$SKILL/pool/hamlets/testmap"
# GUARD_EDIT_OK: feature 240 - a settlement-review dispatch now asks `review_prereq` first (`karo-gate reviews prereq`, 449 T89), so the fixture
# carries it, spec-lint (whose figure pattern it imports), a stub gate stamp (green while `.git/stub-gate-green`
# exists) and a generation cache (`cached`, below), and a moved map is a WHOLE map.
# GUARD_EDIT_OK: feature 240 - spec-lint imports `_spec_figures` since feature 239 (the figure pattern's one home)
"$(dirname "$HOOK")/../../scripts/gates/karo-gate.sh" check spec-lint --figure-pattern > "$CLONE/figure-pattern"   # the one definition of a figure, the Rust spec lint's
REAL_GATE="$(cd "$(dirname "$HOOK")/../.." && pwd)/scripts/gates/karo-gate.sh"
# GUARD_EDIT_OK: 451 T170's landing - THE SUITE'S OWN PROBES RUN THE GUARD THE HOOK RUNS. `reviews prereq gate-state` asks the
# clone's copied `scripts/hooks/karo-guard.sh`, which finds its binary under KARO_GUARD_TARGET or else under the tree's own name
# (`l7r-cargo-target/clone`), where none is ever built: the fixture has no rust/ to build from. The hook's calls got the real
# target from guard-shim.sh; the suite's did not, so its poll read red every time (`live` failed open) and waited out its whole
# bound (the case below says what that cost; measured 2026-11-23).
REAL_TREE=${REAL_GATE%/scripts/gates/karo-gate.sh}
ACCOUNT=$(getent passwd "$(id -u)" | cut -d: -f6)
source "${KARO_SCRIPTS:-$ACCOUNT/.cache/l7r-tools/running/scripts}/hooks/lib/build-folder.sh"  # build_name: a tree of this project under .worktrees/ builds in `diagram.<tree>`; the bare name is karo's folder (S3191)
build_name "$REAL_TREE"
export KARO_GUARD_TARGET="${KARO_GUARD_TARGET:-$ACCOUNT/.cache/l7r-cargo-target/$BUILD_NAME}"
printf '#!/usr/bin/env bash\n[ "$1" = check ] && exec cat "%s/figure-pattern"\n[ "$1" = reviews ] && exec "%s" "$@"   # feature 449 T89: the reviews are the real gate binary (the checks door left with T132)\n[ "$*" = "delta key worktree" ] && { echo %s; exit 0; }\n[ "$1" = hamlet ] && { echo "%s/stand-in-hamlet"; exit 0; }\n[ -f "$(git rev-parse --path-format=absolute --git-common-dir)/stub-gate-green" ]\n' "$CLONE" "$REAL_GATE" "$KEY" "$CLONE" >"$CLONE/scripts/gates/karo-gate.sh"; chmod +x "$CLONE/scripts/gates/karo-gate.sh"
. "$(dirname "$HOOK")/fixture-lists.sh"; fixture_lists "$CLONE"  # this project's own lists (S3176)
# GUARD_EDIT_OK: feature 449 T221 - THE GENERATION CACHE IS RUST, asked in process by the review gate: the fixture's stub launcher names a
# stand-in hamlet engine (`karo-gate.sh hamlet`), and `cached` writes a real cache entry for each map - its engine id the stand-in's whole
# hash (no build-id note), its spec's stat and digest - so a map is current until its spec changes (the `<gen>.stale` stub before T221)
printf 'stand-in hamlet engine\n' > "$CLONE/stand-in-hamlet"
cached() { python3 - "$SKILL" <<'PY'
import hashlib, json, os, sys
root = sys.argv[1]
eng = "sha256:" + hashlib.sha256(open(os.path.join(root, "stand-in-hamlet"), "rb").read()).hexdigest()
cache = os.path.join(root, ".gencache/rust")
os.makedirs(cache, exist_ok=True)
open(os.path.join(cache, "reads.tsv"), "w").write("# l7r pool read table 1\n")
hamlets = os.path.join(root, "pool/hamlets")
for name in sorted(os.listdir(hamlets)) if os.path.isdir(hamlets) else []:
    spec = os.path.join(hamlets, name, name + ".spec.json")
    if not os.path.isfile(spec):
        continue
    st = os.stat(spec)
    meta = {"engine": "hamlet", "engine_id": eng, "skip_render": os.environ.get("DIAGRAM_SKIP_RENDER") == "1",
            "spec": {"path": f"pool/hamlets/{name}/{name}.spec.json", "hashed": str(4102444800 * 10**9),
                     "stat": [str(st.st_size), str(st.st_mtime_ns), str(st.st_ctime_ns), str(st.st_ino)],
                     "digest": hashlib.sha256(open(spec, "rb").read()).hexdigest()},
            "artifacts": [], "key": "k", "reads": 0}
    entry = os.path.join(cache, "entries/hamlets", name)
    os.makedirs(entry, exist_ok=True)
    open(os.path.join(entry, "meta.json"), "w").write(json.dumps(meta))
PY
}
# GUARD_EDIT_OK: feature 449 T220 - each map folder carries its spec, which makes it a hamlet to the one pool walk (a manifest alone is
# no map in the live pool)
moved()   { mkdir -p "$MAPDIR_F"; printf '{"meta":{"name":"testmap"}}' > "$MAPDIR_F/testmap.json"; printf '# testmap\n' > "$MAPDIR_F/testmap.notes.md"; for ext in svg png html spec.json; do : > "$MAPDIR_F/testmap.$ext"; done; cached; }
unmoved() { rm -rf "$SKILL/pool"; }
moved

stdin_for() { printf '{"tool_name":"%s","tool_input":%s,"transcript_path":"%s","session_id":"sid-1","cwd":"%s"}' "$1" "$2" "$TMP/proj/sid-1.jsonl" "$CLONE"; }
run_pretool() { ( cd "$CLONE" && printf '%s' "$1" | "$HOOK" pretool 2>&1 ); }
rc_pretool() { ( cd "$CLONE" && printf '%s' "$1" | "$HOOK" pretool >/dev/null 2>&1 ); echo $?; }

GATE=$(stdin_for Bash '{"command":"make done"}')
REVIEW=$(stdin_for Agent '{"subagent_type":"settlement-review","prompt":"review the map"}')

# GUARD_EDIT_OK: feature 375 amendment 7, FR-031 - helpers some cases share, defined once before the cases
# ...and the constants several cases read, set once here (each was set by the first case that used it)
VERDICTS="$G/review-verdicts"
GATE_FULL=$(stdin_for Bash '{"command":"make done FULL=1"}')
STOP=$(printf '{"transcript_path":"%s","session_id":"sid-1","cwd":"%s"}' "$TMP/proj/sid-1.jsonl" "$CLONE")
MAPDIR_G="$SKILL/pool/hamlets/othermap"
ONE=$(stdin_for Agent '{"subagent_type":"settlement-review","prompt":"UNIT: settlement-review--testmap\nreview /x/.git/review-snapshot/settlement-review--testmap/clone against main - unlike othermap, which its own agent has"}')
permitted_with() { # label, payload, text the context must carry
  local out; out=$(run_pretool "$2"); local rc=$?
  if [ "$rc" -eq 0 ] && seen out -q "REVIEW CHECKS OWED" && seen out -q -- "$3" \
     && ! seen out -q "updatedInput"; then ok; else bad "$1 (rc=$rc: $out)"; fi
}
verdict() { mkdir -p "$VERDICTS"; printf '{"map":"testmap","engine_key":"%s","verdict":"%s","findings":%s}' "${3:-$KEY}" "$1" "$2" > "$VERDICTS/settlement-review--testmap.json"; }
reset_prereq() { rm -rf "$VERDICTS" "$G/review-dispositions" "$CLONE/specs" "$G/stub-gate-green" "$G/pairing-state.json"; }
refused_for() { # label, payload, text the refusal must carry
  local out; out=$(run_pretool "$2"); local rc=$?
  if [ "$rc" -eq 2 ] && seen out -q -- "$3"; then ok; else bad "$1 (rc=$rc: $out)"; fi
}
green() { touch "$G/stub-gate-green"; }
moved_two() { moved; mkdir -p "$MAPDIR_G"; printf '{"meta":{"name":"othermap"}}' > "$MAPDIR_G/othermap.json"; printf '# othermap\n' > "$MAPDIR_G/othermap.notes.md"; for ext in svg png html spec.json; do : > "$MAPDIR_G/othermap.$ext"; done; cached; }
snap_of() { mkdir -p "$G/review-snapshot/settlement-review--$1/clone"; cp "$SKILL/pool/hamlets/$1/$1".* "$G/review-snapshot/settlement-review--$1/clone/"; }
note_says() { ( cd "$MIRROR" && printf '%s' "$1" | "$HOOK" "${2:-pretool}" 2>&1 ); }

case_01() {  # 9 s measured alone 2026-10-12
# --- 1. neither half runs alone: the gate is CORRECTED into the pair, the review is refused --------
# Asserts REVIEW_ON_GREEN_GATE.gate_as_typed.
# Asserts REVIEW_ON_GREEN_GATE.green_first.
# GUARD_EDIT_OK: feature 375 amendment 9 - the case starts from a fresh fixture: dealt after the 06-08 chain (which leaves a green
# gate stub behind) it found the gate green and "a settlement-review alone is refused" failed - an ordering the split's scan missed
reset_prereq
# GUARD_EDIT_OK: feature 383 FR-003, SC-004 (the GM 2026-10-12: "why are we comparing our stuff to main when we're not ready
# to land there?") - THE GATE RUNS AS TYPED, with a review owed (this fixture's moved map) or not: no rewrite into `make
# verify`, no permit naming owed units, and NO review lookup at all - the trace of the hook's run never reaches `karo-gate reviews owed` (449 T89; was review_owed.py).
# A review comes due at the checkpoint (`make tick`'s hold) or at the landing (review-gate.sh).
check "the gate runs as typed with a review owed" '[ "$(rc_pretool "$GATE")" -eq 0 ]'
check "...is not rewritten into make verify" '! grep -q "updatedInput" <<< "$(run_pretool "$GATE")"'
check "...says nothing" '[ -z "$(run_pretool "$GATE")" ]'
check "...and records the gate key for the pairing" 'grep -q "gate_key" "$G/pairing-state.json"'
check "...and asks no review lookup (SC-004)" '! grep -q "reviews owed" <<< "$(cd "$CLONE" && printf "%s" "$GATE" | bash -x "$HOOK" pretool 2>&1)"'
for shape in "$GATE_FULL" "$(stdin_for Bash '{"command":"make done FULL=1 2>&1 | tail -60"}')" "$(stdin_for Bash '{"command":"setsid nohup make done > /tmp/done.log 2>&1 &"}')" "$(stdin_for Bash '{"command":"make done","run_in_background":true}')"; do
  check "every gate shape runs as typed: $(printf '%s' "$shape" | cut -c1-60)" '[ "$(rc_pretool "$shape")" -eq 0 ] && ! grep -q "updatedInput" <<< "$(run_pretool "$shape")"'
done
rm -f "$G/pairing-state.json"
check "a settlement-review alone is refused" '[ "$(rc_pretool "$REVIEW")" -eq 2 ]'
# decide first judges a review on its own task, the mark's only where it names none (S1311)
# Asserts CHECKS_DECIDE_THEN_FREEZE.decided_first.
# through the real gate, as the guard asks it: T1, the first open, has a section with no verdict, T2 has none and owes none
cp "$CLONE/.tooling/feature.json" "$TMP/feature.json" 2>/dev/null
mkdir -p "$CLONE/.tooling" "$CLONE/specs/open/features/449-x"
printf '{"feature_directory": "specs/open/features/449-x"}\n' > "$CLONE/.tooling/feature.json"
printf -- '- [ ] T2 two\n- [ ] T1 one\n' > "$CLONE/specs/open/features/449-x/tasks.md"; task_files "$CLONE/specs/open/features/449-x"
printf '# plan\n' > "$CLONE/specs/open/features/449-x/plan.md"
printf '\n### T1 one\n\n- a decision\n' >> "$CLONE/specs/open/features/449-x/tasks/F449.T1.md"  # a task's section stands in its own file
UNNAMED=$(run_pretool "$REVIEW")
check "a review that names no task is held by the mark and told to name its task" 'grep -q "names no task it serves" <<< "$UNNAMED" && grep -q "449-x T1" <<< "$UNNAMED"'
NAMED=$(run_pretool "$(stdin_for Agent '{"subagent_type":"settlement-review","description":"449 T2: review the map","prompt":"review the map"}')")
check "...and one that names a decided task is not held by the mark's" '! grep -q "449-x T1" <<< "$NAMED"'
rm -rf "$CLONE/specs" "$CLONE/.tooling/feature.json"; [ ! -f "$TMP/feature.json" ] || cp "$TMP/feature.json" "$CLONE/.tooling/feature.json"
}

case_02() {  # 3 s measured alone 2026-10-12
# --- 2. a MENTION is not an invocation ------------------------------------------------------------
# Asserts REVIEW_ON_GREEN_GATE.gate_as_typed.
# THE SHAPE THAT BLOCKED THIS FEATURE'S OWN TIME AUDIT, four times in one day: a guard that greps the
# whole command string fires on a script that merely TALKS about the target - an analysis heredoc, a
# grep over the docs, this very test file. A guard nobody can work beside gets worked around.
MENTION=$(stdin_for Bash '{"command":"python3 - <<PY\nprint(\"count the make done runs in the log\")\nPY"}')
QUOTED=$(stdin_for Bash '{"command":"grep -n \"make done\" docs/process/iteration-loop.md"}')
OTHER=$(stdin_for Bash '{"command":"make quick"}')
check "a heredoc that TALKS about the gate passes" '[ "$(rc_pretool "$MENTION")" -eq 0 ]'
check "a quoted mention passes" '[ "$(rc_pretool "$QUOTED")" -eq 0 ]'
check "another target passes" '[ "$(rc_pretool "$OTHER")" -eq 0 ]'

# ...AND THE SAME RULE ON THE AGENT SIDE, which the guard's own author got wrong (2026-08-29). The
# branch greped the whole tool_input for "settlement-review", so a `spec-fidelity` dispatch that merely
# QUOTED the referent was blocked - a spec review, which owes no gate at all and cannot have one,
# because there is no map. The subagent TYPE is the invocation; the prompt is prose.
SPECREV=$(stdin_for Agent '{"subagent_type":"spec-fidelity","prompt":"the referent is the settlement-review pass of 2026-08-29; judge the spec"}')
READER=$(stdin_for Agent '{"subagent_type":"source-reader","prompt":"read what a settlement-review cited"}')
check "a spec-fidelity dispatch that MENTIONS a settlement-review passes" '[ "$(rc_pretool "$SPECREV")" -eq 0 ]'
check "a source-reader that mentions one passes" '[ "$(rc_pretool "$READER")" -eq 0 ]'
# GUARD_EDIT_OK: feature 383 amendment 4 - its own precondition, no green gate: case_04 leaves one, and once the parts were dealt
# by measured weights case_04 ran before this in the same part and the check failed (found at 2 and 3 parts)
rm -f "$G/stub-gate-green" "$O/verification-state.json"
check "...while a real settlement-review is still refused" '[ "$(rc_pretool "$REVIEW")" -eq 2 ]'
}

case_03() {  # 1 s measured alone 2026-10-12
# --- 3. the pair: a pending review lets the gate through ------------------------------------------
# Asserts REVIEW_ON_GREEN_GATE.gate_as_typed.
TU='{"type":"assistant","message":{"role":"assistant","stop_reason":"tool_use","content":[{"type":"tool_use","name":"Read","input":{}}]}}'
TR='{"type":"user","message":{"role":"user","content":[{"type":"tool_result","content":"..."}]}}'
# the launch record names the agent; the tool_result must stay LAST, because that is exactly what
# `agent-stall-hooks.sh pending` reads to mean "this agent is still awaiting its next turn"
printf '{"prompt":"settlement-review of the map"}\n%s\n%s\n' "$TU" "$TR" > "$DIR/agent-rev.jsonl"
check "with a review PENDING the gate runs" '[ "$(rc_pretool "$GATE")" -eq 0 ]'
check "...and the gate records its key" 'grep -q "gate_key" "$G/pairing-state.json"'
}

case_04() {  # 1 s measured alone 2026-10-12
# --- 4. with a gate recorded, the review dispatch is allowed --------------------------------------
# Asserts REVIEW_ON_GREEN_GATE.green_first.
rm -f "$DIR/agent-rev.jsonl"
printf '{"engine_key":"%s"}' "$KEY" > "$O/verification-state.json"; touch "$G/stub-gate-green"
check "with a green record the review runs" '[ "$(rc_pretool "$REVIEW")" -eq 0 ]'
}

case_05() {  # 1 s measured alone 2026-10-12
# --- 5. a gate's PAIR_OK escapes nothing since feature 383 (the gate runs as typed): no bypass is logged for it -------
# Asserts REVIEW_ON_GREEN_GATE.gate_as_typed.
rm -f "$G/pairing-state.json" "$O/verification-state.json" "$G/stub-gate-green"
OVER=$(stdin_for Bash '{"command":"PAIR_OK=\"docs only, no map ink\" make done"}')
check "the gate with PAIR_OK runs" '[ "$(rc_pretool "$OVER")" -eq 0 ]'
check "...and logs no bypass: there was nothing to escape" '! grep -rql "docs only, no map ink" "$G/karo-records/bypass-log" 2>/dev/null'
}

case_06() {  # 3 s of its chain, measured as one 2026-10-12
# --- 6. stop: RETIRED (feature 383 FR-003) - a turn ends on a green gate with a review owed --------------------------
# Asserts REVIEW_ON_GREEN_GATE.gate_as_typed.
# GUARD_EDIT_OK: feature 383 SC-004 - the stop verb is a no-op kept for a session whose settings predate the landing: quiet on a
# green gate with the fixture's review owed and none dispatched, and it asks no review lookup
printf '{"engine_key":"%s"}' "$KEY" > "$O/verification-state.json"; touch "$G/stub-gate-green"
rm -f "$G/pairing-state.json"
( cd "$CLONE" && printf '%s' "$STOP" | "$HOOK" stop >/dev/null 2>&1 ); FIRST=$?
check "stop is quiet on a green gate with a review owed" '[ "$FIRST" -eq 0 ]'
check "...and asks no review lookup (SC-004)" '! grep -q "reviews owed" <<< "$(cd "$CLONE" && printf "%s" "$STOP" | bash -x "$HOOK" stop 2>&1)"'
}

case_07() {  # 2 s of its chain, measured as one 2026-10-12
# --- 7. a gate with PAIR_OK still runs (feature 383: the waiver is retired with the stop branch, its only reader) -----
# Asserts REVIEW_ON_GREEN_GATE.gate_as_typed.
rm -f "$G/pairing-state.json"
WAIVE=$(stdin_for Bash '{"command":"PAIR_OK=\"the review read these exact maps and nothing moved\" make done"}')
check "a gate carrying PAIR_OK runs as typed" '[ "$(rc_pretool "$WAIVE")" -eq 0 ] && ! grep -q "updatedInput" <<< "$(run_pretool "$WAIVE")"'
}


case_08() {  # 5 s of its chain, measured as one 2026-10-12
# --- 6. NO LAYOUT CHANGE, NO REVIEW - and since feature 383 none at a gate's start either way ---------------------------
# Asserts REVIEW_ON_GREEN_GATE.gate_as_typed.
unmoved
rm -f "$G/pairing-state.json" "$O/verification-state.json"
check "with no manifest moved the gate runs as typed, silently" '[ "$(rc_pretool "$GATE")" -eq 0 ] && [ -z "$(run_pretool "$GATE")" ]'
moved
rm -f "$G/pairing-state.json"
check "...and with a moved one, the same" '[ "$(rc_pretool "$GATE")" -eq 0 ] && [ -z "$(run_pretool "$GATE")" ]'
}

case_09() {  # 1 s measured alone 2026-10-12
# --- 7. the guard reads THIS SESSION'S CLONE, not the shell's tree (feature 231) -------------------
# GUARD_EDIT_OK: feature 231 - the defect that cost feature 228 a refusal and a half-open stop: the
# session's shell stood in the MIRROR, so the guard keyed and recorded the mirror's tree. The resolver is
# feature 204's - the claim map then, the registry's coordinator's tree in the develop branch layout (463 D3, 476 T65), read for the
# payload's session_id. The pairing state is the repository's, one file in the common directory either way, so what tells the trees
# apart is the key: the coordinator's tree's (its launcher's KEY), never the main checkout's, which
# has no engine key to give.
rm -f "$G/pairing-state.json"
# `make done FULL=1`, because it is a shape the guard PERMITS and records - the plain gate is rewritten
# into `make verify` and records nothing, which is not what this case is about.
FROM_MIRROR=$(printf '{"tool_name":"Bash","tool_input":{"command":"make done FULL=1"},"transcript_path":"%s","session_id":"sid-1","cwd":"%s"}' "$TMP/proj/sid-1.jsonl" "$MIRROR")
bash -c 'cd "$1" && printf "%s" "$2" | "$3" pretool >/dev/null 2>&1' _ "$MIRROR" "$FROM_MIRROR" "$HOOK"
check "standing in the main checkout, the gate records the pairing state of the coordinator's tree" '[ "$(jq -r .gate_key "$G/pairing-state.json" 2>/dev/null)" = "$KEY" ]'
check "...and keeps no engine key in either tree (S1176)" '[ ! -f "$G/pairing-key" ] && [ ! -f "$O/pairing-key" ]'
}

case_10() {  # 1 s measured alone 2026-10-12
# --- 8. an ESCAPED review is still a review (feature 231) ------------------------------------------
# Asserts REVIEW_ON_GREEN_GATE.one_sided_escape.
# Asserts REVIEW_ON_GREEN_GATE.red_refused.
# GUARD_EDIT_OK: feature 231 - the second half of feature 228's pairing incident: the escaped dispatch
# logged a bypass and recorded nothing, so the stop branch fired half-open on a review that had run.
rm -f "$G/pairing-state.json"
ESCREV=$(stdin_for Agent '{"subagent_type":"settlement-review","prompt":"PAIR_OK=\"the gate is running beside this\" - review the map"}')
# GUARD_EDIT_OK: 449 arbiter fix (round:building-review|building-review--county-magistracy-example@3) - a RED paired gate refuses the
# dispatch whatever PAIR_OK and REVIEW_PREREQ_OK say: on 2026-11-22 two building-reviews dispatched with both ran 687 s and 558 s on a red
# gate and the verdict tool recorded each NOT-REVIEWABLE. No gate is live and none is green here, so the real `reviews prereq
# gate-state` reads red; a make `verify` held in the clone makes it read running, which PAIR_OK still lets a review run beside.
rm -f "$G/stub-gate-green"   # its own precondition: a case dealt before this one may leave the gate green
RED_ESC=$(stdin_for Agent '{"subagent_type":"settlement-review","prompt":"PAIR_OK=\"the gate runs beside this\" REVIEW_PREREQ_OK=\"the earlier rounds were not reviewable\" review the map"}')
refused_for "a review escaped with PAIR_OK and REVIEW_PREREQ_OK on a red paired gate is refused, naming the gate to fix first" "$RED_ESC" "make review-paired-gate"
check "...under its own rule" 'grep -rq "review-gate-red" "$GUARD_LOG_ROOT"'
NO_WHY=$(stdin_for Agent '{"subagent_type":"settlement-review","prompt":"PAIR_OK review the map"}')
RED_OK=$(stdin_for Agent '{"subagent_type":"settlement-review","prompt":"PAIR_OK=\"the gate runs beside this\" GATE_RED_OK=\"a fixture read with no verdict wanted\" review the map"}')
check "...and GATE_RED_OK with a reason lets it run" '[ "$(rc_pretool "$RED_OK")" -eq 0 ] && grep -rql "a fixture read with no verdict wanted" "$G/karo-records/bypass-log"'
rm -f "$G/pairing-state.json"
# GUARD_EDIT_OK: 451 T170's landing - the wait lasts while the held run lives and ends when it reads running, and the case first
# checks that it did, so a probe that cannot see the run fails here by name, not as a refused review. Before the suite exported
# KARO_GUARD_TARGET (above) this poll never read running: its 50 tries were a dead wait that grew with load (10 s alone, 16 s under hooks-test's
# read recorder, 23 s under it beside a full hooks-test, measured 2026-11-23) against a 30 s hold, and where it outlasted the hold the hook's
# own probe read red (102/103 in the gate's full runs since 2026-11-22; 103/103 alone).
printf 'verify:\n\tsleep 120\n' > "$TMP/hold.mk"
( cd "$CLONE" && exec make -s -f"$TMP/hold.mk" verify ) >/dev/null 2>&1 & HOLD=$!
while kill -0 "$HOLD" 2>/dev/null && [ "$(cd "$CLONE" && "$REAL_GATE" reviews prereq gate-state --clone "$CLONE")" != running ]; do sleep 0.1; done
check "...the held verify reads running before the escaped review is judged" '[ "$(cd "$CLONE" && "$REAL_GATE" reviews prereq gate-state --clone "$CLONE")" = running ]'
check "a review escaped with a reason runs, the reason in its bypass record, and a bare PAIR_OK is refused" 'grep -q "PAIR_OK needs a REASON" <<< "$(run_pretool "$NO_WHY")" && [ "$(rc_pretool "$ESCREV")" -eq 0 ] && grep -rql "PAIR_OK: the gate is running beside this" "$G/karo-records/bypass-log"'
# GUARD_EDIT_OK: feature 240 FR-002 - the dispatch records WHICH content it reviews, and the review counts
# at its VERDICT. What 231 fixed stays fixed: once that review writes its verdict, the stop branch is quiet.
check "...and records the content it reviews" 'grep -q "review_dispatch_key" "$G/pairing-state.json"'
check "...and no longer counts itself done at dispatch" '! grep -q "\"review_key\"" "$G/pairing-state.json"'
pkill -P "$HOLD" 2>/dev/null; kill "$HOLD" 2>/dev/null; wait "$HOLD" 2>/dev/null
}


case_11() {  # 16 s measured alone 2026-10-12
# --- 8b. A REVIEW COUNTS AT ITS VERDICT, AND AN UNVERIFIED FIX BUYS NO ROUND (feature 240, GM 2026-09-13) --
# GUARD_EDIT_OK: feature 240 FR-002 to FR-006 - "procedures which rely on someone ... remembering to do something
# are flawed". The fixture carries the decision module, spec-lint (whose figure pattern it imports), a stub
# gate stamp and a stub generation cache, so each world below is decided by a file the case writes.
moved; reset_prereq
printf '{"engine_key":"%s"}' "$KEY" > "$O/verification-state.json"; green
check "a first review of a current, complete map runs" '[ "$(rc_pretool "$REVIEW")" -eq 0 ]'

# Asserts REVIEW_ON_GREEN_GATE.findings_answered.
# FR-003: the motivating failure - the pass-13 dispatch, its figures removed, still owes pass 12's finding
verdict NEEDS-WORK '[{"id":"F1","severity":"major","what":"canopy over the caption"}]'
touch "$G/stub-gate-green"
refused_for "a review after findings that nothing verifies is refused, naming the finding" "$REVIEW" "F1"
# GUARD_EDIT_OK: feature 240 - every acting branch records under its own rule (feature 168)
check "...and the refusal is recorded under its own rule" 'grep -rq "review-prerequisites-unmet" "$GUARD_LOG_ROOT"'
mkdir -p "$CLONE/specs/open/features/240-x"
printf '{"m:canopy-clear":{"value":0,"unit":"px","command":"make x","taken":"2026-09-13","verifies":"F1","subject":"settlement-review--testmap","quantity":"board to crown edge","source":"tree_crowns"}}' > "$CLONE/specs/open/features/240-x/measurements.json"
check "...and runs once a record verifies that finding" '[ "$(rc_pretool "$REVIEW")" -eq 0 ]'
rm -rf "$CLONE/specs"
( cd "$CLONE" && under_make "$REAL_GATE" reviews prereq accept --clone "$CLONE" --map settlement-review--testmap --finding F1 --reason "left on purpose for the fixture" >/dev/null )
check "...or once the finding is ACCEPTED with a reason" '[ "$(rc_pretool "$REVIEW")" -eq 0 ]'

# FR-004: a review of fixes needs the gate green, not merely running
rm -f "$G/stub-gate-green"
refused_for "a review of fixes with the gate not green is refused" "$REVIEW" "FR-004"

reset_prereq  # the close case_11 had before its split (feature 383 amendment 4)
}

case_11b() {  # split from case_11 at its own reset (feature 383 amendment 4, plan D28): it was the suite's long pole
moved; reset_prereq
printf '{"engine_key":"%s"}' "$KEY" > "$O/verification-state.json"; green
# Asserts REVIEW_ON_GREEN_GATE.map_current.
# FR-005: the map on disk must be what the engine draws now, and whole
reset_prereq; green; printf '{"moved": 1}' > "$MAPDIR_F/testmap.spec.json"
refused_for "a review of a map whose generation key moved is refused" "$REVIEW" "FR-005"
: > "$MAPDIR_F/testmap.spec.json"; rm -f "$MAPDIR_F/testmap.png"
# GUARD_EDIT_OK: feature 240 FR-005 - the earlier gate cases took a whole snapshot, and a whole snapshot is a
# whole map for the reviewer; so the refusal is proven with the render gone from BOTH places, then permitted
# again from the snapshot alone.
# GUARD_EDIT_OK: feature 240 FR-005 amendment round 1 - the check reads where the reviewer will: a whole STALE
# snapshot beside a render-less pool refuses a dispatch that names no snapshot, and a named whole one permits.
mkdir -p "$G/review-snapshot/settlement-review--testmap/clone"
for ext in json svg png html; do : > "$G/review-snapshot/settlement-review--testmap/clone/testmap.$ext"; done
cp "$MAPDIR_F/testmap.json" "$MAPDIR_F/testmap.svg" "$G/review-snapshot/settlement-review--testmap/clone/"   # a snapshot OF the current map
refused_for "a render-less pool is refused though a whole snapshot sits on disk, when the dispatch names none" "$REVIEW" "pool folder lacks .png"
SNAPREV=$(stdin_for Agent '{"subagent_type":"settlement-review","prompt":"UNIT: settlement-review--testmap\nreview testmap from .git/review-snapshot/settlement-review--testmap/clone/"}')
check "...and permitted when the dispatch names that whole snapshot" '[ "$(rc_pretool "$SNAPREV")" -eq 0 ]'
# GUARD_EDIT_OK: feature 240 amendment round 2 - a named snapshot of an OLDER map (taken before a fix) is refused
printf 'before the fix' > "$G/review-snapshot/settlement-review--testmap/clone/testmap.svg"
refused_for "...and refused when the snapshot it names is of an older map than the pool's" "$SNAPREV" "older map"
: > "$G/review-snapshot/settlement-review--testmap/clone/testmap.svg"
rm -f "$G/review-snapshot/settlement-review--testmap/clone/testmap.html"
refused_for "...and refused when the snapshot it names is not whole" "$SNAPREV" "make verify"
: > "$MAPDIR_F/testmap.png"

reset_prereq  # the close case_11 had before its split
}

case_11c() {  # split from case_11 (plan D28); FR-005 above left the map current and whole, as this prelude does
moved; reset_prereq
printf '{"engine_key":"%s"}' "$KEY" > "$O/verification-state.json"; green
# Asserts REVIEW_ON_GREEN_GATE.figures_recorded.
# FR-006: a quoted figure needs a record
FIGREV=$(stdin_for Agent '{"subagent_type":"settlement-review","prompt":"the caption now clears the canopy by 14 ft"}')
refused_for "a dispatch quoting a figure with no record is refused" "$FIGREV" "FR-006"
FIGOK=$(stdin_for Agent '{"subagent_type":"settlement-review","prompt":"the caption now clears the canopy by 14 ft, observed 2026-09-13, method: the crown ring measured by hand"}')
check "...and runs with 239's dated one-shot label" '[ "$(rc_pretool "$FIGOK")" -eq 0 ]'

# Asserts REVIEW_ON_GREEN_GATE.prereq_escape.
# the escape: logged, and needing a reason
BARE=$(stdin_for Agent '{"subagent_type":"settlement-review","prompt":"REVIEW_PREREQ_OK=\"x\" the caption clears by 14 ft"}')
refused_for "REVIEW_PREREQ_OK with no real reason is refused" "$BARE" "needs a REASON"
ESC=$(stdin_for Agent '{"subagent_type":"settlement-review","prompt":"REVIEW_PREREQ_OK=\"a negative fixture left bad on purpose\" the caption clears by 14 ft"}')
check "REVIEW_PREREQ_OK with a reason runs the review" '[ "$(rc_pretool "$ESC")" -eq 0 ]'
check "...and logs its reason for the audit" 'grep -rql "a negative fixture left bad on purpose" "$G/karo-records/bypass-log"'
check "...and the escape is recorded under its own rule" 'grep -rq "review-prereq-ok" "$GUARD_LOG_ROOT"'

# FR-002: a dispatch is permitted on a green gate (whether a verdict closes the unit is asked at the push, by review-gate.sh,
# since feature 383 retired the stop branch that asked it at each turn's end)
reset_prereq; green
check "the review dispatch runs" '[ "$(rc_pretool "$REVIEW")" -eq 0 ]'
reset_prereq
}


case_12() {  # 4 s of its chain, measured as one 2026-10-12
# --- 10. ONE MAP PER REVIEW AGENT, refused before it starts (feature 248 FR-001, GM 2026-09-14) -----------
# Asserts REVIEW_ONE_UNIT_PER_DISPATCH.one_unit_each.
# Asserts REVIEW_ONE_UNIT_PER_DISPATCH.units_counted.
# GUARD_EDIT_OK: feature 248 - "could we refuse a map review before it happens if the review asks for a review of
# more than 1 map?" - yes: counted against every pool map (owed or not), no escape token. The fixture gains a second
# map; both are untracked, so both are owed.
moved_two; reset_prereq
printf '{"engine_key":"%s"}' "$KEY" > "$O/verification-state.json"
mkdir -p "$G/review-snapshot/testmap" "$G/review-snapshot/othermap"
printf 'review testmap only\n' > "$G/review-snapshot/testmap/dispatch.md"
printf 'review othermap only\n' > "$G/review-snapshot/othermap/dispatch.md"
TWO=$(stdin_for Agent '{"subagent_type":"settlement-review","prompt":"review the maps testmap and othermap, the delta only"}')
refused_for "a dispatch naming two maps is refused before the agent starts" "$TWO" "one unit per agent"
check "...and hands back each map's prompt file" 'grep -q "review-snapshot/testmap/dispatch.md" <<< "$(run_pretool "$TWO")" && grep -q "review-snapshot/othermap/dispatch.md" <<< "$(run_pretool "$TWO")"'
check "...recorded under its own rule" 'grep -rl "review-multi-map" "$GUARD_LOG_ROOT" >/dev/null'
TWO_SNAP=$(stdin_for Agent '{"subagent_type":"settlement-review","prompt":"read /x/.git/review-snapshot/settlement-review--testmap/clone and /x/.git/review-snapshot/settlement-review--othermap/clone"}')
refused_for "...two snapshot directories count as two maps" "$TWO_SNAP" "one unit per agent"
TWO_ESC=$(stdin_for Agent '{"subagent_type":"settlement-review","prompt":"review testmap and othermap PAIR_OK=\"the gate is beside this\""}')
refused_for "...and there is no escape for the shape" "$TWO_ESC" "no escape"
# GUARD_EDIT_OK: feature 449 T220 - each folder carries its spec, which makes it a hamlet to the one pool walk (a manifest alone is no
# map in the live pool), so the two are still maps the dispatch names
unmoved; mkdir -p "$SKILL/pool/hamlets/legacya" "$SKILL/pool/hamlets/legacyb"; printf '{}' > "$SKILL/pool/hamlets/legacya/legacya.json"; printf '{}' > "$SKILL/pool/hamlets/legacyb/legacyb.json"
printf '{}' > "$SKILL/pool/hamlets/legacya/legacya.spec.json"; printf '{}' > "$SKILL/pool/hamlets/legacyb/legacyb.spec.json"
( cd "$CLONE" && git add -A >/dev/null 2>&1 && git -c user.email=t@t -c user.name=t commit -qm maps >/dev/null 2>&1 && git update-ref refs/remotes/origin/main HEAD )
TWO_UNOWED=$(stdin_for Agent '{"subagent_type":"settlement-review","prompt":"spot-check legacya and legacyb"}')
refused_for "...and two maps NOBODY owes are refused the same way (a spot check serializes too)" "$TWO_UNOWED" "one unit per agent"
rm -rf "$SKILL/pool/hamlets/legacya" "$SKILL/pool/hamlets/legacyb"; ( cd "$CLONE" && git rm -rq --cached .claude >/dev/null 2>&1; git -c user.email=t@t -c user.name=t commit -qm unmaps >/dev/null 2>&1; git update-ref refs/remotes/origin/main HEAD )
moved_two; reset_prereq
# a NAMED snapshot must be whole and current (feature 240), so the fixture's snapshots carry the map's files
snap_of testmap; snap_of othermap
printf '{"engine_key":"%s"}' "$KEY" > "$O/verification-state.json"; green
check "a ONE-map dispatch that mentions the other map for context is permitted (the snapshot form wins)" '[ "$(rc_pretool "$ONE")" -eq 0 ]'
check "...and records the dispatch: the map, at this key" 'jq -e --arg k "$KEY" ".dispatched[\"settlement-review--testmap\"].key == \$k" "$G/pairing-state.json" >/dev/null'
}

case_13() {  # 10 s of its chain, measured as one 2026-10-12
# --- 11. the span between two owed maps' dispatches is recorded (feature 248 FR-004) ----------------------------------
# Asserts REVIEW_ONE_UNIT_PER_DISPATCH.span_recorded.
# testmap is dispatched (section 10), othermap after it: the span between the two dispatch clocks is recorded as parallel
# or serialized. (The stop branch's demand that every owed map be dispatched before the turn ends is retired, feature 383.)
OTHER=$(stdin_for Agent '{"subagent_type":"settlement-review","prompt":"UNIT: settlement-review--othermap\nreview /x/.git/review-snapshot/settlement-review--othermap/clone against main"}')
FIRST_AT=$(jq -r '.["dispatched"]["settlement-review--testmap"]["at"]' "$G/pairing-state.json")
check "the second map's dispatch, a fixture-clock half-minute later, is permitted" '[ "$(cd "$CLONE" && printf "%s" "$OTHER" | PAIR_NOW=$((FIRST_AT + 30)) "$HOOK" pretool >/dev/null 2>&1; echo $?)" -eq 0 ]'
check "...and every owed map now dispatched within the span records reviews-parallel" 'grep -rl "reviews-parallel" "$GUARD_LOG_ROOT" >/dev/null'
# the serialized shape: the same two maps dispatched two minutes apart
rm -f "$G/pairing-state.json"; ( cd "$CLONE" && printf '%s' "$ONE" | PAIR_NOW=1000 "$HOOK" pretool >/dev/null 2>&1; printf '%s' "$OTHER" | PAIR_NOW=1120 "$HOOK" pretool >/dev/null 2>&1 )
check "two dispatches a fixture-clock two minutes apart record reviews-serialized" 'grep -rl "reviews-serialized" "$GUARD_LOG_ROOT" >/dev/null'
rm -f "$G/pairing-state.json"; rm -rf "$MAPDIR_G"; moved; reset_prereq
}

case_14() {  # 9 s measured alone 2026-10-12
# --- 12. EVERY CHECK, A GREEN GATE, TWO ROUNDS (feature 294) ------------------------------------------------
# Asserts REVIEW_ON_GREEN_GATE.green_first.
# GUARD_EDIT_OK: feature 294 - the five checks are one family (GM 2026-10-01: the glyph check is "a category of thing");
# a review waits for a GREEN gate, never a running one (US6); and a unit gets two rounds per feature (FR-009).
moved; reset_prereq; rm -f "$G/review-rounds.json"
printf '{"engine_key":"%s"}' "$KEY" > "$O/verification-state.json"
GLYPH=$(stdin_for Agent '{"subagent_type":"glyph-check","prompt":"UNIT: settlement-review--testmap\njudge it"}')
check "a glyph-check with no green gate is refused like any review" '[ "$(rc_pretool "$GLYPH")" -eq 2 ]'
printf '{"gate_key":"%s"}' "$KEY" > "$G/pairing-state.json"
refused_for "...and so is one beside a gate that is RUNNING but not yet green" "$GLYPH" "no green gate"
green
check "...and runs on a green gate" '[ "$(rc_pretool "$GLYPH")" -eq 0 ]'
check "...counting its round for the active feature" 'grep -q "settlement-review--testmap" "$G/review-rounds.json"'
printf '{"none":{"settlement-review--testmap":["k1","k2"]}}' > "$G/review-rounds.json"
refused_for "a THIRD round of the same unit is refused" "$GLYPH" "the cap is two"
check "...recorded under its own rule" 'grep -rl "review-round-cap" "$GUARD_LOG_ROOT" >/dev/null'
# GUARD_EDIT_OK: feature 375 FR-011 - past the cap the round arbiter rules: the refusal names it, and its `continue` runs the round
refused_for "...and the refusal hands it to the round arbiter" "$GLYPH" "make arbiter-bundle"
rm -f "$G/review-rounds.json" "$G/pairing-state.json"; reset_prereq  # the close case_14 had before its split
}

case_14b() {  # split from case_14 (feature 383 amendment 4, plan D28): with case_11 the suite's long pole
moved; reset_prereq; rm -f "$G/review-rounds.json"
printf '{"engine_key":"%s"}' "$KEY" > "$O/verification-state.json"
GLYPH=$(stdin_for Agent '{"subagent_type":"glyph-check","prompt":"UNIT: settlement-review--testmap\njudge it"}')
printf '{"gate_key":"%s"}' "$KEY" > "$G/pairing-state.json"
green
mkdir -p "$CLONE/.tooling" "$CLONE/specs/open/features/900-x"; printf '{"feature_directory": "specs/open/features/900-x"}' > "$CLONE/.tooling/feature.json"
printf '{"specs/open/features/900-x":{"settlement-review--testmap":["k1","k2"]}}' > "$G/review-rounds.json"
printf '{"trigger": "round:glyph-check|settlement-review--testmap@3", "ruling": "continue", "why": "a new finding"}\n' > "$CLONE/specs/open/features/900-x/arbiter.jsonl"
check "a continue ruling runs the third round" '[ "$(rc_pretool "$GLYPH")" -eq 0 ]'
printf '{"trigger": "round:glyph-check|settlement-review--testmap@3", "ruling": "accept", "why": "fine as it stands"}\n' > "$CLONE/specs/open/features/900-x/arbiter.jsonl"
refused_for "...an accept closes the unit" "$GLYPH" "the round arbiter closed"
# the round arbiter's tooling fix on ask:444-T16-kuwabata-stale-keys - an accept bound to the sheet as it read then closes the
# unit only while the sheet still reads so; once a later fix moves it, the accept has lapsed and lets one round through
CK=$(cd "$CLONE" && "$REAL_GATE" reviews prereq content-key --clone "$CLONE" --map settlement-review--testmap 2>/dev/null)
check "the fixture's sheet has a content key" '[ -n "$CK" ]'
printf '{"trigger": "round:glyph-check|settlement-review--testmap@3", "ruling": "accept", "why": "fine as it stands", "content_key": "%s"}\n' "$CK" > "$CLONE/specs/open/features/900-x/arbiter.jsonl"
refused_for "...an accept on the sheet as it reads now still closes it" "$GLYPH" "the round arbiter closed"
printf '{"trigger": "round:glyph-check|settlement-review--testmap@3", "ruling": "accept", "why": "fine as it stands", "content_key": "0123456789abcdef"}\n' > "$CLONE/specs/open/features/900-x/arbiter.jsonl"
check "...an accept on an older sheet has lapsed and runs the next round" '[ "$(rc_pretool "$GLYPH")" -eq 0 ]'
printf '{"trigger": "round:glyph-check|settlement-review--testmap@3", "ruling": "accept", "why": "fine as it stands"}\n' > "$CLONE/specs/open/features/900-x/arbiter.jsonl"
# GUARD_EDIT_OK: feature 374 batch 4, the round arbiter's tooling fix - a landed batch's rounds are spent: two rounds kept before
# the feature's tasks.md landed on origin/main leave the next batch's review its first round
printf '# Tasks\n' > "$CLONE/specs/open/features/900-x/tasks.md"
( cd "$CLONE" && git add specs/open/features/900-x/tasks.md >/dev/null 2>&1 && git -c user.email=t@t -c user.name=t commit -qm landed >/dev/null 2>&1 && git update-ref refs/remotes/origin/main HEAD )
printf '{"specs/open/features/900-x":{"settlement-review--testmap":["k1@1000","k2@1000"]}}' > "$G/review-rounds.json"
check "a batch landed since its two rounds runs the next batch's review" '[ "$(rc_pretool "$GLYPH")" -eq 0 ]'
check "...kept with its time" 'grep -q "@" "$G/review-rounds.json"'
# GUARD_EDIT_OK: feature 374 batch 5, the round arbiter's tooling fix - bare keys kept before the epoch fix are a landed batch's too
printf '{"specs/open/features/900-x":{"settlement-review--testmap":["k1","k2"]}}' > "$G/review-rounds.json"
check "two bare-key rounds before the batch landed leave the next batch its first round" '[ "$(rc_pretool "$GLYPH")" -eq 0 ]'
( cd "$CLONE" && git rm -rq --cached specs/open/features/900-x/tasks.md >/dev/null 2>&1; git -c user.email=t@t -c user.name=t commit -qm unland >/dev/null 2>&1; git update-ref refs/remotes/origin/main HEAD )
rm -rf "$CLONE/.tooling" "$CLONE/specs/open/features/900-x" "$G/arbiter-owed.json"
rm -f "$G/review-rounds.json" "$G/pairing-state.json"; reset_prereq  # the close case_14 had before its split
}

case_14c() {  # split from case_14 (plan D28)
moved; reset_prereq; rm -f "$G/review-rounds.json"
printf '{"engine_key":"%s"}' "$KEY" > "$O/verification-state.json"
GLYPH=$(stdin_for Agent '{"subagent_type":"glyph-check","prompt":"UNIT: settlement-review--testmap\njudge it"}')
printf '{"gate_key":"%s"}' "$KEY" > "$G/pairing-state.json"
green
printf '{"none":{"settlement-review--testmap":["k1","k2"]}}' > "$G/review-rounds.json"
# GUARD_EDIT_OK: feature 379 FR-010 (the GM 2026-10-10) - the GM's-words waiver is retired: past the cap only the arbiter rules
GLYPH_WAIVED=$(stdin_for Agent '{"subagent_type":"glyph-check","prompt":"UNIT: settlement-review--testmap\nREVIEW_ROUNDS_OK=\"the GM said: one more round is fine\""}')
refused_for "...and the retired GM's-words waiver no longer runs it: the arbiter does" "$GLYPH_WAIVED" "make arbiter-bundle"
printf '{"none":{"settlement-review--testmap":["k1","%s"]}}' "$KEY" > "$G/review-rounds.json"
check "a re-dispatch at a key already counted is the same round" '[ "$(rc_pretool "$GLYPH")" -eq 0 ]'
rm -f "$G/review-rounds.json" "$G/pairing-state.json"; reset_prereq
}

case_15() {  # 5 s measured alone 2026-10-12
# --- 9. A FALLBACK ONTO MAIN'S TREE IS DISCLOSED, NEVER SILENT (feature 231's amendment, GM 2026-09-12) --
# Asserts REVIEW_ON_GREEN_GATE.fallback_told.
# GUARD_EDIT_OK: feature 231's amendment - the residual the resolver leaves. An unnamed session, or a clone
# claimed but never created, resolves to nothing; the cwd's git root is still used (a guard that cannot
# resolve a clone must not refuse everything), and when that lands on MAIN's tree every branch that speaks
# says so in ONE shared string. A resolved clone adds nothing, and no silent branch starts speaking.
# In the develop branch layout every named session resolves to the registry's coordinator's tree, and the claim map's ghost (a clone
# claimed but never created) is gone with the map (476 T65): the residual is the UNNAMED session, a payload with no session_id,
# standing in the main checkout.
GHOST=$(printf '{"tool_name":"Bash","tool_input":{"command":"make done FULL=1"},"transcript_path":"%s","session_id":"","cwd":"%s"}' "$TMP/proj/sid-1.jsonl" "$MIRROR")
moved
# GUARD_EDIT_OK: feature 383 FR-003 - the gate branch says nothing at all now (it runs as typed), and the stop branch is
# retired, so the review refusal is the one branch left that speaks on a fallback
check "an unnamed session's gate runs as typed, saying nothing" '[ -z "$(note_says "$GHOST")" ]'
GHOSTREV=$(printf '{"tool_name":"Agent","tool_input":{"subagent_type":"settlement-review","prompt":"review it"},"transcript_path":"%s","session_id":"","cwd":"%s"}' "$TMP/proj/sid-1.jsonl" "$MIRROR")
rm -f "$G/pairing-state.json" "$G/verification-state.json"
check "the review refusal discloses the fallback" 'grep -q "could not be resolved" <<< "$(note_says "$GHOSTREV")"'
check "...says the verdict was judged against main" 'grep -q "tree was judged, not your work" <<< "$(note_says "$GHOSTREV")"'
check "...and names the remedy" 'grep -q "rename" <<< "$(note_says "$GHOSTREV")"'
check "a RESOLVED clone adds nothing" '! grep -q "could not be resolved" <<< "$(run_pretool "$GATE_FULL")"'
QUIET_ONE=$(printf '{"tool_name":"Bash","tool_input":{"command":"make quick"},"transcript_path":"%s","session_id":"","cwd":"%s"}' "$TMP/proj/sid-1.jsonl" "$MIRROR")
check "...and a branch that says nothing today still says nothing" '[ -z "$(note_says "$QUIET_ONE")" ]'
check "the disclosure is ONE string, not five copies" '[ "$(cat "$(dirname "$HOOK")"/../../rust/maps/guards/src/guards/pair_hooks.rs "$(dirname "$HOOK")"/../../rust/maps/guards/src/guards/pair_hooks/review.rs "$(dirname "$HOOK")"/../../rust/maps/guards/src/guards/pair_hooks/state.rs | grep -c "could not be resolved")" -eq 1 ]'
}


case_16() {  # 10 s (new)
# --- 10. A GLYPH CHECK IS DISPATCHED ON THE FEATURE'S HOUR (feature 375 amendment 9, the GM 2026-10-12) --
# Asserts GLYPH_CHECK_HOURLY.early_refused.
# Asserts GLYPH_CHECK_HOURLY.due_on_hour.
# Asserts GLYPH_CHECK_HOURLY.landing_due.
# GUARD_EDIT_OK: feature 375 amendment 9, FR-040 - an owed glyph unit waits for the feature's hour; before it the dispatch is
# refused, naming when it comes due; GLYPH_DUE_OK passes it with a reason; on the hour, or once a push was refused for it, it passes.
reset_prereq
local gm="$SKILL/pool/hamlets/glyphmap" early esc out
mkdir -p "$gm"
printf '{"meta":{"name":"glyphmap"},"ink_classes":{"farmhouse":2}}' > "$gm/glyphmap.json"; printf '# glyphmap\n' > "$gm/glyphmap.notes.md"
printf '{}' > "$gm/glyphmap.spec.json"   # GUARD_EDIT_OK: feature 449 T220 - a hamlet to the one pool walk by its spec
( cd "$CLONE" && git add -A pool/hamlets/glyphmap >/dev/null 2>&1 && git -c user.email=t@t -c user.name=t commit -qm glyphmap >/dev/null 2>&1 && git update-ref refs/remotes/origin/main HEAD )
printf '{"meta":{"name":"glyphmap"},"ink_classes":{"farmhouse":2,"kiln":1}}' > "$gm/glyphmap.json"
# GUARD_EDIT_OK: feature 449 T230 - a live hamlet's elements are its Rust drawing's ink census (`.driver.json`), read where the cache
# serves that drawing as current: the kiln is drawn by the driver and the entry written; the base's census is the tracked manifest
printf '{"ink_classes":{"farmhouse":2,"kiln":1}}' > "$gm/glyphmap.driver.json"; cached
mkdir -p "$CLONE/specs/open/features/999-g" "$CLONE/.tooling" "$G/karo-events"
printf '# 999\n\n**Status**: In progress\n' > "$CLONE/specs/open/features/999-g/spec.md"
printf '# Tasks\n\n## Occasions\n\n- none: fixture\n\n## Work\n\n- [ ] T01 x\n' > "$CLONE/specs/open/features/999-g/tasks.md" && task_files "$CLONE/specs/open/features/999-g"
printf '{"feature_directory": "specs/open/features/999-g"}' > "$CLONE/.tooling/feature.json"
started() { jq -nc '{"t": (now - ($ARGS.positional[0]|tonumber) | todate), "ev": ""}' --args -- "$1" > "$G/karo-events/999-g.jsonl"; }
started 600; green
early=$(stdin_for Agent '{"subagent_type":"glyph-check","prompt":"UNIT: glyph-check--kiln--glyphmap\nDECIDE_OK=\"a fixture feature with no plan\"\njudge it"}')
out="$(run_pretool "$early")"
check "a glyph check before the feature's hour is refused, naming when it comes due" 'seen out -q "not yet due" && [ "$(rc_pretool "$early")" -eq 2 ]'
esc=$(stdin_for Agent '{"subagent_type":"glyph-check","prompt":"UNIT: glyph-check--kiln--glyphmap\nDECIDE_OK=\"a fixture feature with no plan\"\nGLYPH_DUE_OK=\"the GM asked for this one now\"\njudge it"}')
out="$(run_pretool "$esc")"
check "...GLYPH_DUE_OK with a reason passes the hour" '! seen out -q "not yet due"'
rm -f "$G/glyph-clock.json" "$G/pairing-state.json"; started 7200; green
out="$(run_pretool "$early")"
check "...on the feature's hour it passes" '! seen out -q "not yet due"'
rm -f "$G/glyph-clock.json" "$G/pairing-state.json"; started 600; green
"$REAL_GATE" reviews owed --root "$CLONE" --landing-mark on >/dev/null 2>&1
out="$(run_pretool "$early")"
check "...and once a push was refused for it (the landing mark) it passes without the escape" '! seen out -q "not yet due"'
rm -rf "$gm" "$CLONE/specs/open/features/999-g" "$CLONE/.tooling/feature.json" "$G/karo-events/999-g.jsonl" "$G/glyph-clock.json" "$G/glyph-landing-999-g"
( cd "$CLONE" && git rm -rq --cached pool/hamlets/glyphmap >/dev/null 2>&1; git -c user.email=t@t -c user.name=t commit -qm unglyph >/dev/null 2>&1; git update-ref refs/remotes/origin/main HEAD )
reset_prereq
}

# GUARD_EDIT_OK: feature 375 amendment 7 (FR-031) - THE CASES RUN IN PARALLEL PARTS, EACH ITS OWN PROCESS. After a script
# change hooks-test waited on this suite (F375/research.md R3). Each part re-runs the setup above in
# its own process - its own fixture, temporary files and guard log - and then only its cases (CASES), dealt longest first by
# the measured seconds beside each case (10 s for a new one). Every check still runs and is counted; a part that ends before
# a case reports fails the suite and names it. SUITE_PARTS=1 runs the cases one after another in one process of its own.
ALL_CASES=(case_01 case_02 case_03 case_04 case_05 case_06 case_07 case_08 case_09 case_10 case_11 case_11b case_11c case_12 case_13 case_14 case_14b case_14c case_15 case_16)
declare -A WEIGHT=([case_01]=9 [case_02]=3 [case_03]=1 [case_04]=1 [case_05]=1 [case_06]=1 [case_07]=1 [case_08]=3 [case_09]=1 [case_10]=1 [case_11]=5 [case_11b]=5 [case_11c]=5 [case_12]=6 [case_13]=3 [case_14]=6 [case_14b]=6 [case_14c]=4 [case_15]=3 [case_16]=6)  # seconds, each alone, measured 2026-10-17 (383 amendment 4)
if [ -n "${CASES:-}" ]; then
  for c in $CASES; do "$c"; echo "@@reported $c"; done
  echo "@@counts $pass $fail"; exit 0
fi
# CHAINS: cases that read the fixture state an earlier case leaves, found by running each case alone and then the shortest run
# of its predecessors that passes (2026-10-12): 07 needs 06, 08 needs 06 and 07, 13 needs 12. A chain is dealt as one unit,
# its cases in order, its weight their sum; every other case is a unit alone.
CHAINS=("case_06 case_07 case_08" "case_12 case_13")
units() {  # "<weight> <case>[,<case>...]" per unit
  local c chained=" ${CHAINS[*]} " w
  for c in "${CHAINS[@]}"; do w=0; for x in $c; do w=$((w + ${WEIGHT[$x]:-10})); done; echo "$w ${c// /,}"; done
  for c in "${ALL_CASES[@]}"; do [[ "$chained" == *" $c "* ]] || echo "${WEIGHT[$c]:-10} $c"; done
}
SUITE_PARTS=${SUITE_PARTS:-8}  # 8, not 4 (feature 383 amendment 4): with case_11 and case_14 split, see the measurement in 383 research R11
# GUARD_EDIT_OK: feature 383 amendment 4 - PARTS_MAX (set by hooks-test's runner) caps the parts, as tests/hooks/parts.sh does: suites x parts hit the shared memory cap
[ -n "${PARTS_MAX:-}" ] && [ "$SUITE_PARTS" -gt "$PARTS_MAX" ] && SUITE_PARTS=$PARTS_MAX
if [ "$SUITE_PARTS" -le 1 ]; then
  # GUARD_EDIT_OK: feature 451 T21 - one part is still a process of its own, as each part is: run in this shell, the cases left the
  # fixture state that the blocks after the parts read, and "past the hour, a dispatch is refused" failed at every PARTS_MAX=1 run
  # (HOOKS_JOBS 12 or more on 22 cores, or 8 on an 8-core host), measured 2026-11-20 (PARTS_MAX=1 bash tests/hooks/test-pair-hooks.sh)
  out=$(CASES="${ALL_CASES[*]}" bash "${BASH_SOURCE[0]}" 2>&1); grep -v '^@@' <<< "$out"
  counts=$(grep "^@@counts " <<< "$out" | tail -1)
  if [ -n "$counts" ]; then set -- $counts; pass=$((pass + $2)); fail=$((fail + $3))
  else echo "FAIL  the cases' process ended before it reported its counts"; fail=$((fail + 1)); fi
else
  W=$(mktemp -d); declare -a LOAD PART
  for ((k = 0; k < SUITE_PARTS; k++)); do LOAD[k]=0; PART[k]=""; done
  while read -r w c; do
    best=0; for ((k = 1; k < SUITE_PARTS; k++)); do [ "${LOAD[k]}" -lt "${LOAD[best]}" ] && best=$k; done
    LOAD[best]=$((LOAD[best] + w)); PART[best]="${PART[best]} ${c//,/ }"
  done < <(units | sort -rn)
  for ((k = 0; k < SUITE_PARTS; k++)); do
    [ -n "${PART[k]}" ] && { CASES="${PART[k]}" bash "${BASH_SOURCE[0]}" > "$W/$k.log" 2>&1 & }
  done
  wait
  for ((k = 0; k < SUITE_PARTS; k++)); do
    [ -n "${PART[k]}" ] || continue
    grep -v '^@@' "$W/$k.log"
    counts=$(grep "^@@counts " "$W/$k.log" | tail -1)
    if [ -n "$counts" ]; then set -- $counts; pass=$((pass + $2)); fail=$((fail + $3))
    else
      for c in ${PART[k]}; do grep -qx "@@reported $c" "$W/$k.log" || { echo "FAIL  $c never reported - its part ended before it finished"; fail=$((fail + 1)); }; done
    fi
  done
  rm -rf "$W"
fi

# GUARD_EDIT_OK: the round arbiter's tooling fix on hour:374@2 - past the feature's hour a dispatch or a gate is refused until
# `make step-back` opens the hour; the round arbiter's own dispatch passes
# Asserts SESSION_STEPS_BACK_HOURLY.opened_past_hour.
reset_prereq
mkdir -p "$CLONE/specs/open/features/998-hour" "$CLONE/.tooling" "$G/karo-events"
printf '# F\n\n**Status**: In progress\n' > "$CLONE/specs/open/features/998-hour/spec.md"
printf '# Tasks\n\n- [ ] T01 a task\n' > "$CLONE/specs/open/features/998-hour/tasks.md" && task_files "$CLONE/specs/open/features/998-hour"
printf '{"feature_directory": "specs/open/features/998-hour"}' > "$CLONE/.tooling/feature.json"
printf '{"t": "2020-01-01T00:00:00Z", "ev": "", "sid": "s1"}\n' > "$G/karo-events/998-hour.jsonl"
out=$(run_pretool "$(stdin_for Agent '{"subagent_type":"glyph-check","description":"g","prompt":"x"}')")
check "past the hour, a dispatch is refused until the step-back opens" '[[ "$out" == *"make step-back"* ]]'
out=$(run_pretool "$(stdin_for Bash '{"command":"make done"}')")
check "past the hour, a gate is refused until the step-back opens" '[[ "$out" == *"make step-back"* ]]'
out=$(run_pretool "$(stdin_for Agent '{"subagent_type":"round-arbiter","description":"r","prompt":"x"}')")
check "the round arbiter's own dispatch passes" '[[ "$out" != *"make step-back"* ]]'
rm -rf "$CLONE/specs/open/features/998-hour" "$CLONE/.tooling" "$G/karo-events"

# --- T22. a refused dispatch is sent again or recorded dropped before the turn ends (feature 385 T22, plan D44) ------------
# GUARD_EDIT_OK: feature 385 T22 - the incident's shape: a decide-first refusal of an impl-drift, never re-sent
# Asserts REVIEW_OWED_ON_OCCASION.dispatch_answered.
TR="$TMP/proj/sid-t22.jsonl"; BUN=/tmp/karo-check/claims-owed/MANIFEST.md
human() { printf '{"type":"user","timestamp":"%s","origin":{"kind":"human"},"message":{"role":"user","content":"go"}}\n' "$1"; }
call() { printf '{"type":"assistant","timestamp":"%s","message":{"role":"assistant","content":[{"type":"tool_use","id":"%s","name":"Agent","input":{"subagent_type":"impl-drift","description":"d","prompt":"Judge %s"}}]}}\n' "$1" "$2" "$BUN"; }
refused() { printf '{"type":"user","timestamp":"%s","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"%s","is_error":true,"content":"PreToolUse:Agent hook error: [check-bundle-hooks.sh]: \\nBLOCKED: impl-drift on %s: decide first"}]}}\n' "$1" "$2" "$BUN"; }
launched() { printf '{"type":"user","timestamp":"%s","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"%s","content":"Async agent launched successfully."}]}}\n' "$1" "$2"; }
STOP22=$(printf '{"transcript_path":"%s","session_id":"sid-t22","cwd":"%s"}' "$TR" "$CLONE")
ended() { printf '{"type":"system","subtype":"turn_duration","timestamp":"%s","durationMs":1}\n' "$1"; }
rm -f "$G/dropped-dispatches.jsonl"
# the incident's order: a turn ended at 03:50:51, the GM's prompt queued at 03:57:47 into the next turn, then the refusal
{ ended 2026-10-18T03:50:51Z; human 2026-10-18T03:57:47Z; call 2026-10-18T03:57:57Z a1; refused 2026-10-18T03:57:58Z a1; } > "$TR"
out=$( cd "$CLONE" && printf '%s' "$STOP22" | "$HOOK" stop 2>&1 ); rc=$?
check "IT FIRES: a turn ends with a refused impl-drift never re-sent (the refusal after a prompt taken mid-turn)" '[ "$rc" -eq 2 ]'
check "...naming the check, its bundle and both commands" '[[ "$out" == *"impl-drift on $BUN"* && "$out" == *"make dispatch-dropped TYPE=impl-drift"* ]]'
( cd "$CLONE" && printf '%s' "$STOP22" | "$HOOK" stop >/dev/null 2>&1 ); rc=$?
check "...and again at the next turn end, the blocked one having moved nothing" '[ "$rc" -eq 2 ]'
{ call 2026-10-18T09:40:00Z a2; launched 2026-10-18T09:40:01Z a2; ended 2026-10-18T09:41:00Z; } >> "$TR"
( cd "$CLONE" && printf '%s' "$STOP22" | "$HOOK" stop >/dev/null 2>&1 ); rc=$?
check "STAYS QUIET: the same check on the same bundle sent again and launched" '[ "$rc" -eq 0 ]'
{ call 2026-10-18T10:00:00Z a3; refused 2026-10-18T10:00:01Z a3; } >> "$TR"
( cd "$CLONE" && printf '%s' "$STOP22" | "$HOOK" stop >/dev/null 2>&1 ); rc=$?
check "a refusal after the last turn end is held" '[ "$rc" -eq 2 ]'
( cd "$CLONE" && make -s -f "$(dirname "$HOOK")/../../Makefile" dispatch-dropped TYPE=impl-drift BUNDLE="$BUN" WHY="x" >/dev/null 2>&1 ); rc=$?
check "dispatch-dropped refuses a reason of one word" '[ "$rc" -ne 0 ]'
( cd "$CLONE" && under_make "$HOOK" dropped drop --root "$CLONE" --type impl-drift --bundle "$BUN" --why "the round was folded into the next" >/dev/null 2>&1 )
( cd "$CLONE" && printf '%s' "$STOP22" | "$HOOK" stop >/dev/null 2>&1 ); rc=$?
check "STAYS QUIET: the refusal recorded dropped with a reason" '[ "$rc" -eq 0 ]'
{ ended 2026-10-18T10:05:00Z; call 2026-10-18T10:06:00Z a4; refused 2026-10-18T10:06:01Z a4; } > "$TR"
rm -f "$G/dropped-dispatches.jsonl"
( cd "$CLONE" && printf '%s' "$STOP22" | "$HOOK" stop >/dev/null 2>&1 ); rc=$?
check "with no turn end before it in a fresh transcript's window, a refusal still holds (no stamp file to be missing)" '[ "$rc" -eq 2 ]'
printf '{"type":"assistant","timestamp":"2026-10-18T10:07:00Z","message":{"role":"assistant","content":[{"type":"tool_use","id":"a5","name":"Agent","input":{"subagent_type":"impl-drift","description":"d","prompt":"Judge %s"}}]}}\n' "$BUN" > "$TR"; refused 2026-10-18T10:07:01Z a5 >> "$TR"
( cd "$CLONE" && printf '%s' "$STOP22" | "$HOOK" stop >/dev/null 2>&1 ); rc=$?
check "a session with no turn ended yet reads from its start" '[ "$rc" -eq 2 ]'
rm -f "$G/dropped-dispatches.jsonl"
{ call 2026-10-18T10:08:00Z a6; refused 2026-10-18T10:08:01Z a6 | sed "s/BLOCKED: .*: decide first/BLOCKED: this builder's context is 340045 tokens, past the cap of 300000./"; } > "$TR"
( cd "$CLONE" && printf '%s' "$STOP22" | "$HOOK" stop >/dev/null 2>&1 ); rc=$?
check "STAYS QUIET: a dispatch the context cap refused, its answer refused too (S2234)" '[ "$rc" -eq 0 ] && grep -q "past the cap of" "$TR"'
rm -f "$TR"

printf '\ntest-pair-hooks: %d passed, %d failed\n' "$pass" "$fail"
[ "$fail" -eq 0 ]

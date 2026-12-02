#!/usr/bin/env bash
# Tests for scripts/gates/review-tree.sh (`make verify T=<task(s)>`, feature 451 T164): the paired gate and the review snapshot built in
# a worktree at a temporary commit of the bundle's own files on HEAD - another builder's uncommitted file stays out, the clone's HEAD and
# index are untouched - the gate's record running, then green or red at the review tree's key, and the tree left alone while its gate
# runs or its units wait for their verdicts (REVIEW_TREE_OK="<why>" resets it), and a unit still hidden behind a map not current
# refused rather than dropped.
# Run: tests/hooks/test-review-tree.sh   (exit 0 = all green)
#
# The gate tools and make are stubs (REVIEW_TREE_GATE, REVIEW_TREE_MAKE): `reviews owed` answers from the fixture's files, `make done`
# waits for a release file where the fixture holds one and exits as it says; the attribution is the real one, the stub passing
# `own-split` to this tree's own gate (461 T36: it was land-alone's Python, read from the script, until T30 retired it).
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$HERE/../.."
PASS=0; FAIL=0
T=$(mktemp -d); trap 'rm -rf "$T"; git -C "$T/clone" worktree prune 2>/dev/null; git -C "$T/co" worktree prune 2>/dev/null' EXIT
ok() { echo "  ok      $1"; PASS=$((PASS+1)); }
no() { echo "  FAIL    $1 ${2:-}"; FAIL=$((FAIL+1)); }
unset REVIEW_TREE_OK

S=$T/stub; mkdir -p "$S"
cat > "$S/gate" <<'EOF'
#!/usr/bin/env bash
# the stub l7r-gate.sh: owed from $STUB/owed, $STUB/why, $STUB/undrawn; the key from $STUB/key; the snapshot a line a unit
d=$STUB
# the bundle's own files: the real attribution (461 T36)
[ "$1" = own-split ] && exec "$REAL_GATE" "$@"
# where things are: the real layout resolver, asked in the working directory (463 T070)
[ "$1" = layout ] && exec "$REAL_GATE" "$@"
case "$1 $2" in
  "reviews owed")
    case "${5:-}${4:-}" in
      --check-declared*) printf '%s\n' "${L7R_VERIFY_STARTED-unset}" > "$d/started"; exit 0 ;;
      --undrawn*) cat "$d/undrawn" 2>/dev/null; exit 0 ;;
      --why*) cat "$d/why" 2>/dev/null || echo "why"; exit 0 ;;
    esac
    cat "$d/owed" 2>/dev/null; exit 0 ;;
  "reviews snapshot")
    case " $* " in *" --stale-renders "*) exit 0 ;; esac
    echo "$*" > "$d/snapshot-args"; echo "snapshot taken"; exit 0 ;;
  "delta key") cat "$d/key"; exit 0 ;;
  "reviews prereq")
    # answered: a unit listed in $STUB/carried is answered by its verdict at an older key (451 T176)
    [ "$3" = answered ] && echo "$*" >> "$d/answered-args" && grep -qx -- "$7" "$d/carried" 2>/dev/null && exit 0
    # standing: the units listed in $STUB/standing whose verdict stands (451 T199)
    [ "$3" = standing ] && { cat "$d/standing" 2>/dev/null; exit 0; }
    exit 1 ;;
  "log bypass") echo "$*" >> "$d/bypasses"; exit 0 ;;
esac
echo "stub gate: unexpected $*" >&2; exit 9
EOF
cat > "$S/make" <<'EOF'
#!/usr/bin/env bash
# the stub make: `make --no-print-directory <target> [MAP=...]`
d=$STUB
case $2 in
  map) echo "${3#MAP=}" >> "$d/drawn"; exit 0 ;;
  done)
    pwd > "$d/done-in"
    if [ -e "$d/done.hold" ]; then for _ in $(seq 1 400); do [ -e "$d/release" ] && break; sleep 0.05; done; fi
    exit "$(cat "$d/done.rc" 2>/dev/null || echo 0)" ;;
esac
exit 9
EOF
chmod +x "$S/gate" "$S/make"

C=$T/clone; WT=$T/clone-review; EV=$T/events
mkdir -p "$C/scripts/gates" "$EV"
git -C "$C" init -q && git -C "$C" config user.email t@t && git -C "$C" config user.name T
cp "$REPO/scripts/gates/review-tree.sh" "$C/scripts/gates/review-tree.sh"
printf 'a0\n' > "$C/a.txt"; printf 'b0\n' > "$C/b.txt"; printf 'gone\n' > "$C/c.txt"
git -C "$C" add -A && git -C "$C" commit -qm base
HEAD0=$(git -C "$C" rev-parse HEAD)
sleep 1  # an edit line older than its file's last commit claims nothing: the lines below are after it
now=$(date -u +%Y-%m-%dT%H:%M:%SZ)
# the bundle T1 edited a.txt and removed c.txt; another builder's T2 edited b.txt, still half done
printf 'a1 the bundle\n' > "$C/a.txt"; printf 'b1 half done\n' > "$C/b.txt"; rm "$C/c.txt"
# a file no task's line names (a make target's write), and the bundle's line in a sectioned file (other tasks' sections beside it)
printf 'generated\n' > "$C/d.txt"; mkdir -p "$C/specs/900-x"; printf 'plan\n' > "$C/specs/900-x/plan.md"
{
  printf '{"t":"%s","ev":"PostToolUse","cat":"edit","task":"T1","path":"%s/a.txt"}\n' "$now" "$C"
  printf '{"t":"%s","ev":"PostToolUse","task":"T1","writes":["%s/c.txt"]}\n' "$now" "$C"
  printf '{"t":"%s","ev":"PostToolUse","cat":"edit","task":"T2","path":"%s/b.txt"}\n' "$now" "$C"
  printf '{"t":"%s","ev":"PostToolUse","cat":"edit","task":"T1","path":"%s/specs/900-x/plan.md"}\n' "$now" "$C"
} > "$EV/900-x.jsonl"
STUB=$S; REAL_GATE=$REPO/scripts/gates/l7r-gate.sh; export STUB REAL_GATE
echo K1 > "$S/key"
run() { ( cd "$C" && L7R_EVENTS_DIR=$EV REVIEW_TREE=$WT REVIEW_TREE_GATE=$S/gate REVIEW_TREE_MAKE=$S/make \
  bash scripts/gates/review-tree.sh 900-x "T1" "$@" ) > "$T/out" 2>&1; echo $?; }
gate_rec() { python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1])); print(d.get(sys.argv[2]))' "$C/.git/review-trees/$1.json" "$2"; }
wait_state() { for _ in $(seq 1 200); do [ "$(gate_rec "$1" state)" != running ] && return; sleep 0.05; done; }

echo "1. the review commit holds the bundle's files alone, the clone untouched"
printf 'building-review--c\n' > "$S/owed"
# the clone's kept results: its crates' are seeded, its hooks-test directory is not (451 T281 - the review tree's own
# hooks-test/messages is its store of rendered guard messages, which the copy filled with the clone's renderings)
mkdir -p "$C/.git/rust-checks" "$C/.git/hooks-test/messages"; : > "$C/.git/rust-checks/kept"; : > "$C/.git/hooks-test/messages/theirs.sh.jsonl"
rc=$(run)
wgd=$(git -C "$WT" rev-parse --absolute-git-dir 2>/dev/null)
[ -e "$wgd/rust-checks/kept" ] && [ ! -e "$wgd/hooks-test" ] && ok "the clone's crate results are seeded, its rendered guard messages are not" || no "the seed" "$(ls "$wgd" 2>&1)"
commit=$(cat "$C/.git/review-trees/current" 2>/dev/null)
[ "$rc" = 0 ] && [ -n "$commit" ] && ok "started (commit ${commit:0:10})" || { no "did not start" "$(cat "$T/out")"; }
[ "$(git -C "$C" show "$commit:a.txt" 2>/dev/null)" = "a1 the bundle" ] && ok "the bundle's edit is in it" || no "the bundle's edit is missing"
[ "$(git -C "$C" show "$commit:b.txt" 2>/dev/null)" = "b0" ] && ok "another builder's half-done file is not" || no "another builder's file leaked in"
git -C "$C" cat-file -e "$commit:c.txt" 2>/dev/null && no "the bundle's removal was not taken" || ok "the bundle's removal is taken"
[ "$(git -C "$C" rev-parse "$commit^")" = "$HEAD0" ] && ok "its parent is HEAD" || no "its parent is not HEAD"
[ "$(git -C "$C" rev-parse HEAD)" = "$HEAD0" ] && [ -z "$(git -C "$C" diff --cached --name-only)" ] \
  && [ "$(cat "$C/b.txt")" = "b1 half done" ] && ok "the clone's HEAD, index and files untouched" || no "the clone was moved"
[ "$(git -C "$WT" rev-parse HEAD)" = "$commit" ] && [ "$(cat "$WT/a.txt")" = "a1 the bundle" ] && ok "the review tree is at it" || no "the review tree is elsewhere"
grep -q -- "--state $C --commit $commit --key K1" "$S/snapshot-args" 2>/dev/null && grep -q "building-review--c" "$S/snapshot-args" \
  && ok "the snapshot is read in the review tree and kept in the clone" || no "the snapshot's arguments" "$(cat "$S/snapshot-args" 2>/dev/null)"
grep -q "the clone's 2 other uncommitted files left out" "$T/out" && ok "what it left out is said" || no "no word of what it left out" "$(cat "$T/out")"
git -C "$C" cat-file -e "$commit:d.txt" 2>/dev/null && no "a file no task's line names was taken" || ok "a file no task's line names stays out"
git -C "$C" cat-file -e "$commit:specs/900-x/plan.md" 2>/dev/null && no "a sectioned file was taken whole" || ok "a sectioned file stays out"
grep -q "T1's own files: 2 " "$T/out" && ok "the bundle's own files counted" || no "the own count" "$(grep 'own files' "$T/out")"
# 451 T166: the occasions check is told the bundle's own feature and tasks, never left to the clone's one mark (another builder's last
# task-start or set-down, which named 451 T90, or nothing, under 449 T328's two verify runs, measured 2026-11-23)
[ "$(cat "$S/started" 2>/dev/null)" = "900-x T1" ] && ok "the occasions check is carried the bundle (451 T166)" \
  || no "the occasions check was not carried the bundle" "$(cat "$S/started" 2>/dev/null)"

echo "2. the gate's record: running, then green at the review tree's key; the log is verify-wait's"
wait_state "$commit"
[ "$(gate_rec "$commit" state)" = green ] && [ "$(gate_rec "$commit" key)" = K1 ] && ok "green at K1" || no "the record" "$(cat "$C/.git/review-trees/$commit.json")"
[ "$(cat "$S/done-in")" = "$(cd "$WT" && pwd -P)" ] || [ "$(cat "$S/done-in")" = "$WT" ] && ok "the gate ran in the review tree" || no "the gate ran in $(cat "$S/done-in")"
[ "$(readlink "$C/.git/verify-gate.log")" = "$C/.git/review-trees/$commit.log" ] && grep -q "exited 0: green" "$C/.git/review-trees/$commit.log" \
  && ok "verify-gate.log links to its log" || no "the log link"
[ "$(gate_rec "$commit" units)" = "['building-review--c']" ] && ok "its units are recorded" || no "its units" "$(gate_rec "$commit" units)"

echo "3. the tree is left alone while its units wait for their verdicts, and while its gate runs"
rc=$(run)
[ "$rc" = 2 ] && grep -q "units have no verdict at its key yet: building-review--c" "$T/out" && ok "a reset under waiting units is refused" || no "not refused" "$(cat "$T/out")"
# 451 T176: a verdict at an older key answers while its sheet hashes as the review read it (the gate's `reviews prereq answered`)
mkdir -p "$C/.git/review-verdicts"; printf '{"engine_key": "K0", "verdict": "PASS"}' > "$C/.git/review-verdicts/building-review--c.json"
rc=$(run)
[ "$rc" = 2 ] && grep -q "units have no verdict at its key yet: building-review--c" "$T/out" \
  && grep -q -- "answered --clone $C --unit building-review--c --key K1" "$S/answered-args" 2>/dev/null \
  && ok "a verdict at an older key whose sheet moved still waits" || no "an older key's verdict" "$(cat "$T/out")"
printf 'building-review--c\n' > "$S/carried"
rc=$(run)
[ "$rc" = 0 ] && ! grep -q "no verdict at its key" "$T/out" && ok "a verdict carried to its sheet as reviewed frees it (451 T176)" \
  || no "a carried verdict did not free it" "$(cat "$T/out")"
wait_state "$(cat "$C/.git/review-trees/current")"; rm -f "$S/carried"
printf '{"engine_key": "K1"}' > "$C/.git/review-verdicts/building-review--c.json"
: > "$S/done.hold"; echo K2 > "$S/key"
rc=$(run)
second=$(cat "$C/.git/review-trees/current")
[ "$rc" = 0 ] && [ "$second" != "$commit" ] || [ "$rc" = 0 ] && ok "a verdict at its key frees it" || no "not freed" "$(cat "$T/out")"
for _ in $(seq 1 100); do [ "$(gate_rec "$second" pid)" != None ] && break; sleep 0.05; done
rc=$(run)
[ "$rc" = 2 ] && grep -q "is still running (pid" "$T/out" && ok "a reset under a running gate is refused" || no "not refused while running" "$(cat "$T/out")"
rc=$(REVIEW_TREE_OK="one" run)
[ "$rc" = 2 ] && grep -q "two words or more" "$T/out" && ok "a one-word REVIEW_TREE_OK is refused" || no "a bare reason passed" "$(cat "$T/out")"
touch "$S/release"; wait_state "$second"; rm -f "$S/done.hold" "$S/release"

echo "4. a red gate is recorded red; REVIEW_TREE_OK resets a tree in use"
echo 1 > "$S/done.rc"
rc=$(REVIEW_TREE_OK="the GM asked for this map first" run)
third=$(cat "$C/.git/review-trees/current")
wait_state "$third"
[ "$rc" = 0 ] && grep -q "REVIEW_TREE_OK" "$T/out" && grep -q "the GM asked" "$S/bypasses" && ok "the escape resets it, recorded" || no "the escape" "$(cat "$T/out")"
[ "$(gate_rec "$third" state)" = red ] && ok "a red gate reads red" || no "a red gate read $(gate_rec "$third" state)"
rm -f "$S/done.rc"

echo "4b. a unit whose verdict stands is named answered and left out of the dispatch count (451 T199)"
printf 'building-review--c\nbuilding-review--d\n' > "$S/owed"; printf 'building-review--d\n' > "$S/standing"
rc=$(run)
grep -q "answered: building-review--d - its last verdict stands" "$T/out" && grep -q "dispatch 1 review agent" "$T/out" \
  && ok "the standing unit is answered, one dispatched" || no "standing unit" "$(grep -E 'answered|dispatch' "$T/out")"
grep -q 'make review-fixed UNIT=<unit> FINDING="<ids>"' "$T/out" \
  && ok "the change-scoped route for a nitpick fixed on the sheet is named" || no "review-fixed hint" "$(grep -E 'nitpick' "$T/out")"
rm -f "$S/standing"
wait_state "$(cat "$C/.git/review-trees/current")"

echo "5. every map the cache does not serve is drawn first; a unit still hidden is refused, nothing snapshotted"
printf 'map\tpool/compounds/c\n' > "$S/undrawn"; : > "$S/owed"; rm -f "$S/drawn" "$S/snapshot-args"
rc=$(REVIEW_TREE_OK="the red gate's units are moot" run)
grep -qx "pool/compounds/c" "$S/drawn" && ok "the undrawn map is drawn in the review tree" || no "not drawn"
grep -q "NO REVIEW CHECK OWED" "$T/out" && [ ! -e "$S/snapshot-args" ] && ok "none owed: the gate runs alone" || no "none owed" "$(cat "$T/out")"
wait_state "$(cat "$C/.git/review-trees/current")"
printf 'building-review--c\n' > "$S/owed"; echo "x | PROBLEMS: pool/compounds/c: not current; the units its new elements owe are HIDDEN until it is drawn" > "$S/why"
rc=$(REVIEW_TREE_OK="a test of the hidden refusal" run)
[ "$rc" = 2 ] && grep -q "UNITS HIDDEN" "$T/out" && [ ! -e "$S/snapshot-args" ] && ok "hidden units refused, nothing snapshotted" || no "hidden units" "$(cat "$T/out")"

echo "6. the develop branch layout (463 T070): the review tree, the records and the verify log are the layout resolver's answers"
# a checkout holding the common directory, the coordinator's tree under .worktrees/, named so by the registry (step 8's entry)
N=$T/co; NC=$N/.worktrees/coordinator
mkdir -p "$N/scripts/gates" "$T/ev2"
git -C "$N" init -q && git -C "$N" config user.email t@t && git -C "$N" config user.name T
cp "$REPO/scripts/gates/review-tree.sh" "$N/scripts/gates/review-tree.sh"; printf 'a0\n' > "$N/a.txt"
git -C "$N" add -A && git -C "$N" commit -qm base && git -C "$N" worktree add -q --detach "$NC"
printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": ""}]}\n' "$NC" > "$N/.git/builder-pool.json"
rm -f "$S/snapshot-args" "$S/why" "$S/undrawn" "$S/done.rc"; printf 'building-review--c\n' > "$S/owed"
rc=$( ( cd "$NC" && L7R_EVENTS_DIR=$T/ev2 REVIEW_TREE_GATE=$S/gate REVIEW_TREE_MAKE=$S/make bash scripts/gates/review-tree.sh 900-x "T1" ) > "$T/out" 2>&1; echo $?)
ncommit=$(cat "$N/.git/review-trees/current" 2>/dev/null)
[ "$rc" = 0 ] && [ -n "$ncommit" ] && ok "started, its record in the checkout's common directory" || no "the new layout did not start" "$(cat "$T/out")"
[ "$(git -C "$N/.worktrees/review" rev-parse HEAD 2>/dev/null)" = "$ncommit" ] && [ ! -e "$N/.worktrees/coordinator-review" ] \
  && ok "the review tree is .worktrees/review, not <tree>-review" || no "the review tree" "$(ls "$N/.worktrees" 2>&1)"
grep -q -- "--mirror $N " "$S/snapshot-args" 2>/dev/null && ok "the main checkout is the snapshot's mirror" || no "the mirror" "$(cat "$S/snapshot-args" 2>/dev/null)"
[ "$(readlink "$N/.git/verify-gate.log")" = "$N/.git/review-trees/$ncommit.log" ] && ok "verify-gate.log is the common directory's" || no "the verify log's link" "$(ls -la "$N/.git" 2>&1 | grep verify)"
# 475 T03: the start message names the link where it is written, not a worktree's `.git`, which is a file there
grep -qF "($N/.git/verify-gate.log links to it)" "$T/out" && ok "the start message names the common directory's link" || no "the start message's link" "$(grep -F verify-gate "$T/out")"
for _ in $(seq 1 200); do [ "$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1])).get("state"))' "$N/.git/review-trees/$ncommit.json" 2>/dev/null)" != running ] && break; sleep 0.05; done
# the verdicts read from the common directory: a waiting unit refuses the next reset, its verdict at the key frees it
rc=$( ( cd "$NC" && L7R_EVENTS_DIR=$T/ev2 REVIEW_TREE_GATE=$S/gate REVIEW_TREE_MAKE=$S/make bash scripts/gates/review-tree.sh 900-x "T1" ) > "$T/out" 2>&1; echo $?)
[ "$rc" = 2 ] && grep -q "no verdict at its key yet" "$T/out" && ok "a waiting unit holds the tree" || no "a waiting unit" "$(cat "$T/out")"
mkdir -p "$N/.git/review-verdicts"; printf '{"engine_key": "K2"}' > "$N/.git/review-verdicts/building-review--c.json"
rc=$( ( cd "$NC" && L7R_EVENTS_DIR=$T/ev2 REVIEW_TREE_GATE=$S/gate REVIEW_TREE_MAKE=$S/make bash scripts/gates/review-tree.sh 900-x "T1" ) > "$T/out" 2>&1; echo $?)
[ "$rc" = 0 ] && ok "its verdict in the common directory frees it" || no "the common directory's verdict" "$(cat "$T/out")"
for _ in $(seq 1 200); do [ "$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1])).get("state"))' "$N/.git/review-trees/$(cat "$N/.git/review-trees/current").json" 2>/dev/null)" != running ] && break; sleep 0.05; done
# today's clone, not under .clones/: its own review tree beside it and no mirror, as before
grep -q -- "--mirror" <(cd "$C" && rm -f "$S/snapshot-args" && REVIEW_TREE_OK="the new layout's case" L7R_EVENTS_DIR=$EV REVIEW_TREE_GATE=$S/gate REVIEW_TREE_MAKE=$S/make \
  bash scripts/gates/review-tree.sh 900-x "T1" >/dev/null 2>&1; cat "$S/snapshot-args" 2>/dev/null) && no "a clone outside .clones/ was given a mirror" || ok "a clone outside .clones/ has no mirror"
[ "$(git -C "$T/clone-review" rev-parse HEAD)" = "$(cat "$C/.git/review-trees/current")" ] && ok "the clone's review tree is <clone>-review" || no "the clone's review tree"
wait_state "$(cat "$C/.git/review-trees/current")"

echo
echo "review-tree: $PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]

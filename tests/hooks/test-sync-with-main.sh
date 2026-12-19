#!/usr/bin/env bash
# Tests for sync-with-main.sh - the route decision, the mirror refresh, and the gated/direct pushes
# (feature 130; constitution XVIII: the route decision is a guard, so it ships with its test).
# Run: tests/hooks/test-sync-with-main.sh   (exit 0 = all green). Runs under `make hooks-test`, which
# derives this companion's name from the script's (test-<script>).
#
# The fixture stands in for the whole topology: a bare "github" repository, a MAIN checkout that is
# its mirror, and the coordinator's TREE c, a worktree of the checkout at main/.worktrees/c that the pool's registry names
# (476 T56: the develop branch layout, the old shape's clone under main/.clones/ gone). CLONE_MAIN, CLONE_GITHUB, CI_ROUTE and
# CI_MERGE are the script's test seams - the real route decision calls `make ci-status ROUTE=1`,
# which needs the whole skill and is tested in tests/ci/; here the seam supplies the answer.
set -uo pipefail
# the suite's own runs start clean: the lane's make land (once 451 T88's land-alone's) exports SYNC_BACKUP=off and
# L7R_LAND_ALONE=1, which every scratch run here would otherwise inherit (cases 10-11 then saw no backup)
unset SYNC_BACKUP L7R_LAND_ALONE
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SYNC="$HERE/../../scripts/sync-with-main.sh"
source "$HERE/seen.sh"  # seen VAR <grep args>: a run's text grepped from a here-string, never a pipe (451 T253)
source "$HERE/cited-idents.sh"  # cited_idents <dest>: the docs/process/<IDENT>/ directories scripts/ cites, copied into a fixture (481 T07)
PASS=0; FAIL=0
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
# GUARD_EDIT_OK: feature 170 - sync-with-main.sh RECORDS now (its GATE_STAMP_OK escape was the third
# silent permit), so this suite writes into a throwaway log rather than the live census. Caught by the
# derived isolation check the moment the guard started recording, which is the point of deriving it.
export GUARD_LOG_DIR="$T/guard-log"
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t HOME=$T
# NO FIXTURE'S GIT RUNS A REAL SSH (feature 469 T11): case_38's new-layout sync-in fetched the main checkout's origin by name, an
# ssh://git@example.invalid remote, and /usr/bin/ssh sat in state R 18+ minutes in the correctness tier's check-557 (2026-12-01; 996 s
# in check-555), holding the tier to the suite's 1200 s bound. BatchMode and a ConnectTimeout (469 T10, hookrun.sh) bound neither a
# DNS lookup nor a run of this suite outside hookrun, and in that tier an unreachable host still took past 10 s; a fixture needs no
# ssh at all, so the suite's git gets one that fails at once and names the fix (pinned by case_39)
export GIT_SSH_COMMAND='t11_no_ssh() { echo "test-sync-with-main: a fixture fetched an ssh remote ($1) - no fixture may reach the network; name a missing local one, file://\$D/<name>.git (469 T11)" >&2; return 255; }; t11_no_ssh'

check() { # label expected-rc actual-rc
  if [ "$2" = "$3" ]; then printf 'ok    %s (rc=%s)\n' "$1" "$3"; else printf 'FAIL  %s (expected rc=%s, got rc=%s)\n      out: %s\n' "$1" "$2" "$3" "${OUT:-}"; FAIL=$((FAIL+1)); return; fi
  PASS=$((PASS+1))
}
expect_out() { case "$OUT" in *"$1"*) : ;; *) echo "FAIL  output lacks '$1': $OUT"; FAIL=$((FAIL+1)) ;; esac; }

# ---- fixture ------------------------------------------------------------------------------------
# THE TOPOLOGY IS BUILT ONCE AND COPIED PER CASE (feature 449 T106, measured 2026-11-11): building it - the scripts tree copied
# into a seed, committed, pushed and cloned twice - cost 0.25 s a case against 0.03 s for a `cp -a` of the same four repositories,
# and the first `stamp --write` in a fresh clone computed the id of every scripts/ file (by codeid.py until 449 T247; by its blob id since). So template_build makes it once,
# before the parts, with the clone's id cache warmed (the semantic-id-cache a real clone holds after its first stamp, keyed by
# blob, so a copied entry is exactly what a cold run computes) and the stamps that warming wrote removed; topology copies it
# and re-points the two origins at the copy's own github.git (the template's path would make every sync-in re-point and say so).
# Each case still gets its own copy - nothing is shared between cases but the read-only template.
template_build() { # $1 = dir; builds $1/{github.git,seed,main,main/.worktrees/c}
  local d=$1; rm -rf "$d"; mkdir -p "$d"
  git init -q --bare -b main "$d/github.git"
  # THE CITATION BASELINE'S SCRIPTS ROWS GO WITH THE SCRIPTS (repair r315): the push's process-idents row (479 T05/T06) reads every setting in
  # scripts/ against docs/settings/process-citation-baseline.jsonl, and a world holding the scripts without it refused every push for 22 uncited
  # settings (check-1591, 44 failures); its other rows name files this world lacks, which the check refuses as stale
  # A SWITCHES FILE FROM THE SEED (485 T165): BUILDER_PRE_REVIEW's files name docs/settings/switches.json, so the refs.json cited_idents
  # wrote without it went stale once a case added one, and the push refused 4 cases (the plan gate's, the landing cohort's two, the port's)
  git init -q -b main "$d/seed"; ( cd "$d/seed" && mkdir -p scripts pool/x docs/settings && echo base > f && echo '.worktrees/' > .gitignore && echo 'def a(): return 1' > pool/x/a.py && echo '{}' > docs/settings/switches.json && cp -r "$HERE/../../scripts/." scripts/ && { grep -E '"file": ?"scripts/' "$HERE/../../docs/settings/process-citation-baseline.jsonl" > docs/settings/process-citation-baseline.jsonl || true; } && cited_idents . && printf '#!/usr/bin/env bash\nexec "%s" "$@"\n' "$(cd "$HERE/../.." && pwd)/scripts/gates/l7r-gate.sh" > scripts/gates/l7r-gate.sh && git add -A && git commit -qm base && git push -q "$d/github.git" HEAD:main )
  git clone -q "$d/github.git" "$d/main"
  git -C "$d/main" config receive.denyCurrentBranch updateInstead
  git -C "$d/main" worktree add -q --detach "$d/main/.worktrees/c" origin/main
  registry "$d"
  stamp_hooks "$d"
  # T109: the push's self-tests passed once here, as a real tree's are after its first push, so each copy keeps them (they are kept
  # against this tree's scripts/ and gate binary, which every case shares); each self-test is pinned by its own crate's tests
  ( cd "$d/main/.worktrees/c" && scripts/gates/l7r-gate.sh push-checks "$PWD" >/dev/null 2>&1 ) || true
  rm -f "$(gitdir "$d/main/.worktrees/c")/gate-green-"* "$d/main/.git/gate-green-"* "$d/main/.git/tool-usage.jsonl"
}
# the pool's registry in the common directory, naming the tree c under the reserved holder `coordinator` - the new shape's mark (463 D3)
registry() { printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": "t"}]}\n' "$1/main/.worktrees/c" > "$1/main/.git/builder-pool.json"; }
gitdir() { git -C "$1" rev-parse --absolute-git-dir; }   # a tree's own git directory (its `.git` is a file)
common() { git -C "$1" rev-parse --path-format=absolute --git-common-dir; }   # the one store every tree shares
topology() { # $1 = name; copies the template to $T/$1/{github.git,seed,main,main/.worktrees/c}
  local d=$T/$1 r; rm -rf "$d"
  # THE OBJECTS HARDLINKED, THE REST COPIED (473 T08): the 51 copies are kept to the suite's end, and on the suites' tmpfs whole copies
  # held 172 MB at its peak (2026-12-01); a git object file is never written again once made (a repack unlinks, never rewrites), so
  # the copies share the template's, while each keeps its own refs, index, config and working files
  mkdir -p "$d" && tar -C "$TEMPLATE" --exclude=./github.git/objects --exclude=./seed/.git/objects --exclude=./main/.git/objects \
    -cf - . | tar -C "$d" -xf -
  for r in github.git seed/.git main/.git; do cp -al "$TEMPLATE/$r/objects" "$d/$r/objects"; done
  d=$(cd "$d" && pwd -P)
  # the copied tree's `.git` file and the checkout's entry for it name the template's paths: repaired to the copy's, the registry too
  git -C "$d/main" worktree repair "$d/main/.worktrees/c" 2>/dev/null
  registry "$d"
  git -C "$d/main" remote set-url origin "$d/github.git"
  echo "$d"
}
syncmain() { # $1 = topology dir, then args
  local d=$1; shift
  ( cd "$d/main/.worktrees/c" && CLONE_MAIN="$d/main" CLONE_GITHUB="$d/github.git" GITHUB_TOKEN=unused "$SYNC" "$@" 2>&1 )
}
stamp_hooks() { ( cd "$1/main/.worktrees/c" && scripts/gates/l7r-gate.sh stamp --write hooks >/dev/null && scripts/gates/l7r-gate.sh stamp --write diagram >/dev/null ); }

# GUARD_EDIT_OK: feature 321 - new cases for the backup step at the stop; nothing existing loosened. (Feature 375 amendment 4: the
# helpers they share are defined here, before the cases, so a case finds them whichever part runs it.)
yes_() { PASS=$((PASS+1)); }
no_() { echo "FAIL  $1"; FAIL=$((FAIL+1)); }
rref() { git -C "$1/github.git" rev-parse -q --verify "refs/heads/$2"; }
# T106: a case that holds the mirror lock in the background waits until it IS held, not a fixed 0.3 s (10 s at most)
lock_held() { local i; for i in $(seq 1 1000); do flock -n "$1" true 2>/dev/null || return 0; sleep 0.01; done; }
# feature 405 T32 (D4): only the task being worked holds a landing - the clone's active task (`make task-start`)
# feature 451 T254: a started task holds a push only by its files the delta carries - so a start here also files the task's Edit of
# each file of HEAD's commit on the feature's event log, half a second after it, as the writer would have
start() {
  local c="$1/main/.worktrees/c" task="${2:-T01}" t top g
  t=$(date -u -d "@$(git -C "$c" log -1 --format=%ct)" +%Y-%m-%dT%H:%M:%S).500Z; top=$(cd "$c" && pwd -P); g=$(common "$c")
  # the tree's own mark, as `make task-start` writes it (`speckit/marks.rs`: <common>/task-marks/<feature>/<task>/<tree key>.json); the
  # one-mark file of before (`active-task`) is the main worktree's alone, and c is a linked worktree
  rm -rf "$g/task-marks"; mkdir -p "$g/task-marks/140-x/$task"
  printf '{"feature": "140-x", "task": "%s", "tree": "%s", "utc": "%s"}\n' "$task" "$top" "$t" \
    > "$g/task-marks/140-x/$task/$(printf '%s' "$top" | sed 's/[^A-Za-z0-9._-]/_/g').json"
  mkdir -p "$g/l7r-events"
  git -C "$c" diff-tree --no-commit-id --name-only -r HEAD | while read -r f; do
    printf '{"ev":"PostToolUse","cat":"edit","task":"%s","t":"%s","path":"%s/%s"}\n' "$task" "$t" "$top" "$f"
  done >> "$g/l7r-events/140-x.jsonl"
}
in_progress() { # $1 = topology dir: a feature with an open task being worked plus an unrelated file, so a stop is refused
  ( cd "$1/main/.worktrees/c" && mkdir -p specs/140-x && printf -- '- [ ] T01 open\n' > specs/140-x/tasks.md \
    && printf -- '**Status**: APPROVED by `spec-fidelity` - round 1 verdict FAITHFUL\n' > specs/140-x/spec.md \
    && echo "${2:-docs}" > note.md && git add -A && git commit -qm "feature plus docs ${2:-}" )
  start "$1"
}

case_01() {  # 1 s measured 2026-10-11
echo "1. sync-in refreshes the mirror from GitHub main, then the clone"
D=$(topology a)
( cd "$D/seed" && echo more > g && git add -A && git commit -qm upstream && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in from a clean clone" 0 $?
[ "$(git -C "$D/main" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && PASS=$((PASS+1)) || { echo "FAIL  mirror did not fast-forward to GitHub main"; FAIL=$((FAIL+1)); }
[ "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && PASS=$((PASS+1)) || { echo "FAIL  clone did not merge GitHub main"; FAIL=$((FAIL+1)); }
expect_out "synced with GitHub main"
}

case_02() {  # 1 s measured 2026-10-11
echo "2. sync-in --mirror-only advances the mirror and leaves the clone alone (a dirty clone's turn)"
D=$(topology b)
( cd "$D/seed" && echo more > g && git add -A && git commit -qm upstream && git push -q "$D/github.git" HEAD:main )
before=$(git -C "$D/main/.worktrees/c" rev-parse HEAD)
OUT=$(syncmain "$D" sync-in --mirror-only); check "sync-in --mirror-only" 0 $?
[ "$(git -C "$D/main" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && PASS=$((PASS+1)) || { echo "FAIL  mirror not advanced"; FAIL=$((FAIL+1)); }
[ "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" = "$before" ] && PASS=$((PASS+1)) || { echo "FAIL  clone was touched"; FAIL=$((FAIL+1)); }
}

case_03() {  # 1 s measured 2026-10-11
echo "2b. sync-in refreshes the CLONE's pool index on both branches, only when it is stale"
D=$(topology b2)
mkdir -p "$D/main/.worktrees/c/pool/hamlets/x"
printf 'pool-index:\n\t@echo built >> pool/index.html\npool-index-if-stale:\n\t@if [ ! -f pool/index.html ] || [ -n "$$(find pool legacy-hand-authored-pool -newer pool/index.html \\( -name "*.json" -o -name "*.png" -o -name "*.notes.md" \\) -print -quit 2>/dev/null)" ]; then $(MAKE) --no-print-directory pool-index; fi\n' > "$D/main/.worktrees/c/Makefile"
IDX="$D/main/.worktrees/c/pool/index.html"
OUT=$(syncmain "$D" sync-in --mirror-only); check "mirror-only sync-in with no index" 0 $?
[ "$(cat "$IDX" 2>/dev/null)" = "built" ] && PASS=$((PASS+1)) || { echo "FAIL  missing index was not built on the dirty-clone branch"; FAIL=$((FAIL+1)); }
OUT=$(syncmain "$D" sync-in); check "sync-in with a fresh index" 0 $?
[ "$(cat "$IDX")" = "built" ] && PASS=$((PASS+1)) || { echo "FAIL  fresh index was rebuilt (efficiency check did not hold)"; FAIL=$((FAIL+1)); }
touch -d '-10 seconds' "$IDX"; echo '{}' > "$D/main/.worktrees/c/pool/hamlets/x/x.json"
OUT=$(syncmain "$D" sync-in); check "sync-in after a manifest changed" 0 $?
[ "$(cat "$IDX")" = "$(printf 'built\nbuilt')" ] && PASS=$((PASS+1)) || { echo "FAIL  stale index was not rebuilt: $(cat "$IDX")"; FAIL=$((FAIL+1)); }
}

case_04() {  # 1 s measured 2026-10-11
echo "3. IT FIRES: a hand commit in the mirror stops sync-in with the fast-forward message"
D=$(topology c)
( cd "$D/main" && echo rogue > rogue && git add -A && git commit -qm "committed in main by hand" )
( cd "$D/seed" && echo more > g && git add -A && git commit -qm upstream && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "mirror cannot fast-forward -> refused" 1 $?
expect_out "cannot fast-forward"
}

case_05() {  # 4 s measured 2026-10-11
echo "4. DIRECT route: a docs-only delta pushes straight to GitHub main, no build, mirror follows"
D=$(topology d)
( cd "$D/main/.worktrees/c" && echo docs > note.md && git add -A && git commit -qm docs )
# GUARD_EDIT_OK: feature 375 amendment 9, D55 - a clean push ends the landing: review-gate.sh's glyph-landing mark is removed
echo '{"feature": "", "at": 1}' > "$(common "$D/main/.worktrees/c")/glyph-landing"
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "direct push" 0 $?
[ ! -f "$(common "$D/main/.worktrees/c")/glyph-landing" ] && PASS=$((PASS+1)) || { echo "FAIL  a clean push left the glyph-landing mark"; FAIL=$((FAIL+1)); }
[ "$(git -C "$D/github.git" rev-parse main)" = "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && PASS=$((PASS+1)) || { echo "FAIL  GitHub main did not receive the direct push"; FAIL=$((FAIL+1)); }
[ "$(git -C "$D/main" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && PASS=$((PASS+1)) || { echo "FAIL  mirror did not follow"; FAIL=$((FAIL+1)); }
expect_out "route DIRECT"
}

case_06() {  # 7 s measured 2026-10-11
echo "5. GATED route, refused: nothing lands, the work stays in the clone"
D=$(topology e)
( cd "$D/main/.worktrees/c" && echo 'def a(): return 2' > pool/x/a.py && git add -A && git commit -qm engine ); stamp_hooks "$D"
gh_before=$(git -C "$D/github.git" rev-parse main)
OUT=$(CI_ROUTE=GATED CI_MERGE="false" syncmain "$D" push); check "gated route refused by ci-merge -> push fails" 1 $?
[ "$(git -C "$D/github.git" rev-parse main)" = "$gh_before" ] && PASS=$((PASS+1)) || { echo "FAIL  something landed on GitHub main"; FAIL=$((FAIL+1)); }
expect_out "nothing landed"
}

case_07() {  # 7 s measured 2026-10-11
echo "6. GATED route, the conditions hold: the clone pushes; mirror follows"
D=$(topology f)
( cd "$D/main/.worktrees/c" && echo 'def a(): return 3' > pool/x/a.py && git add -A && git commit -qm engine ); stamp_hooks "$D"
OUT=$(CI_ROUTE=GATED CI_MERGE="true" syncmain "$D" push); check "gated route lands when its conditions hold" 0 $?
[ "$(git -C "$D/github.git" rev-parse main)" = "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && PASS=$((PASS+1)) || { echo "FAIL  clone and GitHub main differ after the gated landing"; FAIL=$((FAIL+1)); }
[ "$(git -C "$D/main" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && PASS=$((PASS+1)) || { echo "FAIL  mirror did not follow the gated landing"; FAIL=$((FAIL+1)); }
}

case_08() {
echo "7. The route is named on the way out, and a refused gated push keeps the work in the clone"
D=$(topology g)
( cd "$D/main/.worktrees/c" && echo 'def a(): return 4' > pool/x/a.py && git add -A && git commit -qm engine ); stamp_hooks "$D"; start "$D" T02
OUT=$(CI_ROUTE=GATED CI_MERGE="false" syncmain "$D" push); check "a refused gated push fails" 1 $?
expect_out "route GATED"
[ "$(git -C "$D/github.git" rev-parse main)" != "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && PASS=$((PASS+1)) || { echo "FAIL  a refused gated push landed"; FAIL=$((FAIL+1)); }
}

case_09() {
echo "7b. An unknown route word is not a free push"
D=$(topology gl)
( cd "$D/main/.worktrees/c" && printf 'ci-status:\n\t@echo GATED-LOCAL\nwork-budget-review:\n\t@true\n' > Makefile && echo 'def a(): return 5' > pool/x/a.py && git add -A && git commit -qm engine ); stamp_hooks "$D"; start "$D" T02
OUT=$(syncmain "$D" push); check "an unknown route refuses the push" 1 $?
expect_out "could not decide the route"
}

case_10() {  # 8 s measured 2026-10-11
echo "7c. THE SEAMS ARE IGNORED IN A REAL-SHAPED TREE (feature 132): CI_ROUTE=DIRECT cannot skip the gated route"
D=$(topology gs)
( cd "$D/main/.worktrees/c" && printf 'ci-status:\n\t@false\nwork-budget-review:\n\t@true\n' > Makefile && echo 'def a(): return 6' > pool/x/a.py && git add -A && git commit -qm engine ); stamp_hooks "$D"
OUT=$(CI_ROUTE=DIRECT CI_MERGE="true" syncmain "$D" push); check "a real-shaped tree with CI_ROUTE=DIRECT does not push" 1 $?
expect_out "could not decide the route"
[ "$(git -C "$D/github.git" rev-parse main)" != "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && PASS=$((PASS+1)) || { echo "FAIL  the seam bypassed the gated route"; FAIL=$((FAIL+1)); }
}

case_11() {  # 6 s measured 2026-11-07 (66 s on 2026-10-11 before the first split; case_11d split off on 2026-11-07)
echo "7d. A FEATURE IN PROGRESS LANDS NOTHING (feature 133): open tasks refuse both routes; the spec directory alone is the one exception"
D=$(topology fp)
( cd "$D/main/.worktrees/c" && mkdir -p specs/140-x && printf -- '- [ ] T01 open\n' > specs/140-x/tasks.md && printf -- '**Status**: APPROVED by `spec-fidelity` - round 1 verdict FAITHFUL\n' > specs/140-x/spec.md && echo docs > note.md && git add -A && git commit -qm "feature plus docs" )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "STAYS QUIET: open tasks nobody has started hold nothing (405 T32) -> lands" 0 $?
( cd "$D/main/.worktrees/c" && echo docs-b > note.md && printf -- '- [ ] T01 open\n- [ ] T02 filed\n' > specs/140-x/tasks.md && git add -A && git commit -qm "the task's work" ); start "$D"
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: the task being worked + an unrelated file -> refused on the DIRECT route" 1 $?
expect_out "IN PROGRESS"
expect_out "note.md"
[ "$(git -C "$D/github.git" rev-parse main)" != "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && PASS=$((PASS+1)) || { echo "FAIL  a feature in progress landed"; FAIL=$((FAIL+1)); }
}

case_11d() {  # split from case_11 (feature 444 T36, measured 2026-11-07: its nine pushes in a row, 19.2 s, were the suite's long pole)
echo "7d (cont). the spec directory alone, then the pointer, the plan gate and the GATED route"
D=$(topology fq)
( cd "$D/main/.worktrees/c" && mkdir -p specs/140-x && printf -- '- [ ] T01 open\n' > specs/140-x/tasks.md && printf -- '**Status**: APPROVED by `spec-fidelity` - round 1 verdict FAITHFUL\n' > specs/140-x/spec.md && git add -A && git commit -qm "the claim" ); start "$D"
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "the spec directory ALONE (the number claim) is allowed" 0 $?
expect_out "the claim), allowed"
( cd "$D/main/.worktrees/c" && echo docs > note.md && git add -A && git commit -qm docs )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "a later docs push from the same clone: the delta no longer touches the spec dir -> the pointer decides" 0 $?
( cd "$D/main/.worktrees/c" && mkdir -p .specify && echo '{"feature_directory": "specs/140-x"}' > .specify/feature.json && echo more > note.md && git add -A && git commit -qm docs2 )
# feature 451 T254's plan review, round 2: this clone's own started task holds its push whatever the push carries (405 T32 D4 kept)
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: the pointer names a feature with open tasks -> refused even for docs" 1 $?
# the builder's review tier, the process this case was written for (461 T173; pinned as 462 T595 pinned test-plan-gate.sh):
# past it the plan gate owes nothing of a tick
( cd "$D/main/.worktrees/c" && printf -- '- [x] T01 done\n' > specs/140-x/tasks.md && printf '# report\n' > specs/140-x/report.md \
  && mkdir -p docs/settings && printf '{"review-tier": {"state": "builder"}}\n' > docs/settings/switches.json && git add -A && git commit -qm done )
# GUARD_EDIT_OK: feature 243 - a ticked feature now also owes its plan review at the push, so this finished
# feature proves the plan gate is WIRED into the push (refused without the record) before it lands with one.
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: ticked tasks with no plan review -> refused (feature 243)" 1 $?
expect_out "PLAN GATE"
( cd "$D/main/.worktrees/c" && printf '# plan\n' > specs/140-x/plan.md \
  && printf '{"plan_sha256": "%s", "decisions": [], "verdict": "CLEAR"}\n' "$(sha256sum specs/140-x/plan.md | cut -d' ' -f1)" > specs/140-x/plan-review.json \
  && git add -A && git commit -qm "the plan, reviewed" )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "STAYS QUIET: every task ticked and the plan reviewed -> the docs land" 0 $?
( cd "$D/main/.worktrees/c" && echo 'def a(): return 9' > pool/x/a.py && printf -- '- [x] T01 done\n- [ ] T02 the GM accepts\n' > specs/140-x/tasks.md && printf '# report\n' > specs/140-x/report.md && git add -A && git commit -qm engine ); stamp_hooks "$D"; start "$D" T02
OUT=$(CI_ROUTE=GATED CI_MERGE="echo SKIP-VERIFIED > $(gitdir "$D/main/.worktrees/c")/ci-verdict" syncmain "$D" push); check "IT FIRES on the GATED route too, before ci-merge is even consulted" 1 $?
expect_out "IN PROGRESS"
}

case_11b() {  # split from case_11 (feature 383 amendment 3, plan D27): its 17 pushes in a row were the suite's long pole
# feature 330 (FR-002): ONE state rule with `make speckit-todo` - a feature its status line closes is not in progress,
# though a box is unticked; the same open box under a status that does not close it is still refused
D=$(topology fr)
( cd "$D/main/.worktrees/c" && mkdir -p specs/140-x && printf -- '- [x] T01 done\n- [ ] T02 the report\n' > specs/140-x/tasks.md && printf '# report\n' > specs/140-x/report.md \
  && printf -- '# Feature Specification: x\n\n**Status**: Done (2026-10-08): landed in abc1234; only the report was left unticked\n\n## Review history\n- spec-fidelity round 1: FAITHFUL\n' > specs/140-x/spec.md \
  && printf '# plan\n' > specs/140-x/plan.md \
  && printf '{"plan_sha256": "%s", "decisions": [], "verdict": "CLEAR"}\n' "$(sha256sum specs/140-x/plan.md | cut -d' ' -f1)" > specs/140-x/plan-review.json \
  && echo docs > note.md && git add -A && git commit -qm "closed by its status line" ); start "$D" T02
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "STAYS QUIET: an open box under a closing status line (Done) -> lands" 0 $?
( cd "$D/main/.worktrees/c" && printf -- '# Feature Specification: x\n\n**Status**: Implemented, mostly\n' > specs/140-x/spec.md && echo more > note.md && git add -A && git commit -qm "not closed" )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: the same open box under a status that closes nothing -> refused" 1 $?
expect_out "IN PROGRESS"
# plan review round 4: the closing-status exemption must not change how boxes are READ - an indented open task, or a
# ticked task whose indented research box is open, is still in progress under a status that closes nothing
( cd "$D/main/.worktrees/c" && printf -- '## Phase 1\n  - [ ] T01 indented and open\n  - [ ] T02 indented and open\n' > specs/140-x/tasks.md && echo m3 > note.md && git add -A && git commit -qm indented ); start "$D" T01
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: indented open tasks -> refused" 1 $?
( cd "$D/main/.worktrees/c" && printf -- '- [x] T01 done\n      - [ ] research pass\n' > specs/140-x/tasks.md && printf '# report\n' > specs/140-x/report.md && echo m4 > note.md && git add -A && git commit -qm research-box )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: a ticked task with an open indented research box -> refused" 1 $?
}

case_11c() {  # split from case_11 (plan D27); its first commit writes every file the checks read, so a fresh topology serves
D=$(topology ft)
# feature 405 T32 (D4; the GM 2026-10-20, no Lands open line): only the task being worked holds a landing - a box nobody has
# started holds nothing, marked or not; the active task holds, a [lands-open] mark on it changing nothing; the GM-review box never
( cd "$D/main/.worktrees/c" && mkdir -p specs/140-x && printf -- '- [x] T01 done\n- [ ] T99 later batches [lands-open]\n- [ ] T98 not started\n' > specs/140-x/tasks.md && printf '# report\n' > specs/140-x/report.md \
  && printf -- '# Feature Specification: x\n\n**Status**: In progress - batch 2 next\n\n**Owed at**: now\n\n## Review history\n- spec-fidelity round 1: FAITHFUL\n' > specs/140-x/spec.md \
  && printf '# plan\n' > specs/140-x/plan.md \
  && printf '{"plan_sha256": "%s", "decisions": [], "verdict": "CLEAR"}\n' "$(sha256sum specs/140-x/plan.md | cut -d' ' -f1)" > specs/140-x/plan-review.json \
  && echo m5 > note.md && git add -A && git commit -qm unstarted )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "STAYS QUIET: only boxes nobody has started open -> lands" 0 $?
( cd "$D/main/.worktrees/c" && printf -- '- [ ] T01 open\n- [ ] T99 later batches [lands-open]\n' > specs/140-x/tasks.md && echo m6 > note.md && git add -A && git commit -qm "the task being worked" ); start "$D" T01
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: the active task open -> refused" 1 $?
expect_out "holds: T01 open"
expect_out "make builder-done F=140 T=T01"
case "$OUT" in *"conflict-markers:"*) no_ "the holding rule ran after l7r-gate push-checks (405 T34: cheap questions first)" ;; *) yes_ ;; esac
# 451 T479: the ticks are the landed feature's alone, the one make land names in SPECIFY_FEATURE beside them: another feature's
# landing of a task of the same id, or ticks naming no feature, leave this one's started T01 holding
OUT=$(L7R_LAND_TICKS="T01" SPECIFY_FEATURE="141-z" CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: another feature's landing of a task of the same id exempts none of this one's hold (451 T479) -> refused" 1 $?
expect_out "holds: T01 open"
OUT=$(unset SPECIFY_FEATURE; L7R_LAND_TICKS="T01" CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: ticks naming no feature exempt nothing (451 T479) -> refused" 1 $?
OUT=$(L7R_LAND_TICKS="T01" SPECIFY_FEATURE="140-x" CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "STAYS QUIET: make land names the task it ticks -> lands" 0 $?
# feature 451 T101: a landing of another task than the active one is held, unless make land ruled it ready beside it (started, its
# plan section CLEAR, its files its own) and said so in L7R_LAND_READY - the push asks the hold again, so it reads that ruling
( cd "$D/main/.worktrees/c" && echo m6b > note.md && echo "another task's report line" >> specs/140-x/report.md && git add -A && git commit -qm "another task's landing" )
OUT=$(L7R_LAND_TICKS="T99" CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: a landing of another task than the active one -> refused" 1 $?
expect_out "holds: T01 open"
# 451 T432: the ruling exempts the landed feature's hold alone, the one make land names to the push in SPECIFY_FEATURE
OUT=$(L7R_LAND_TICKS="T99" L7R_LAND_READY="T99" SPECIFY_FEATURE="141-z" CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: a landing ruled ready for another feature exempts none of this one's hold (451 T432) -> refused" 1 $?
OUT=$(L7R_LAND_TICKS="T99" L7R_LAND_READY="T99" SPECIFY_FEATURE="140-x" CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "STAYS QUIET: make land ruled its task ready beside the active one (451 T101) -> lands" 0 $?
( cd "$D/main/.worktrees/c" && printf -- '- [x] T01 done\n- [ ] T02 being worked [lands-open]\n' > specs/140-x/tasks.md && echo m7 > note.md && git add -A && git commit -qm "a mark on the active task" ); start "$D" T02
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: a [lands-open] mark is text - the active task still holds" 1 $?
( cd "$D/main/.worktrees/c" && printf -- '- [x] T01 done\n- [x] T02 done\n- [ ] GM review (make gm-reviewed F=140) [lands-open]\n' > specs/140-x/tasks.md && echo m8 > note.md && git add -A && git commit -qm "the GM's box" )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "STAYS QUIET: the GM-review box never holds -> lands" 0 $?
}

case_12() {  # 1 s measured 2026-10-11
echo "8. the main checkout's origin is the GM's: a tree never re-points it, says so, and the mirror still refreshes by URL (2026-10-03, 463 T071)"
# one config every tree shares, so a tree's `remote set-url` would re-point the main checkout's origin (476 T56: the old shape's clone,
# whose own origin was re-pointed, and its mirror's separate one, cases 8 and 8b, are gone). The GM's origin here is GitHub by another
# spelling - a local path, never a network URL (469 T10): sync-in fetches origin by name through the shared config
D=$(topology h)
git -C "$D/main" remote set-url origin "file://$D/github.git"
( cd "$D/seed" && echo more > g && git add -A && git commit -qm upstream && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in with the GM's own origin on the main checkout" 0 $?
expect_out "in the new layout it is the main checkout's own (the GM's), so it is left as it is"
[ "$(git -C "$D/main" config --get-all remote.origin.url)" = "file://$D/github.git" ] && yes_ || no_ "the main checkout's origin was re-pointed: $(git -C "$D/main" config --get-all remote.origin.url)"
gh=$(git -C "$D/github.git" rev-parse main)
[ "$(git -C "$D/main" rev-parse HEAD)" = "$gh" ] && yes_ || no_ "mirror did not fast-forward by URL"
[ "$(git -C "$D/main" rev-parse refs/remotes/origin/main)" = "$gh" ] && yes_ || no_ "the one origin/main every tree shares was not refreshed"
git -C "$D/main/.worktrees/c" merge-base --is-ancestor "$gh" HEAD && yes_ || no_ "the tree did not take GitHub main"
}

case_14() {  # 1 s measured 2026-10-11
echo "9. the build's push line is a compare-and-swap: main moved between fetch and push -> rejected, nothing lands (R3, T036)"
D=$(topology i)
git clone -q "$D/github.git" "$D/build"; git clone -q "$D/github.git" "$D/other"
( cd "$D/other" && echo 2 > g && git add g && git commit -qm "landed in between" && git push -q origin HEAD:main )
( cd "$D/build" && echo 3 > h && git add h && git commit -qm "the merge result" )
OUT=$(cd "$D/build" && { git push origin HEAD:main 2>&1 || echo "main moved; re-run (the push was not a fast-forward - nothing landed)"; }); check "non-fast-forward push refused" 0 $?
expect_out "main moved; re-run"
[ "$(git -C "$D/github.git" log -1 --format=%s main)" = "landed in between" ] && PASS=$((PASS+1)) || { echo "FAIL  something landed over the in-between commit"; FAIL=$((FAIL+1)); }
}

case_15() {  # 9 s measured 2026-10-11
echo "10. the work budget's review at the push: its refusal (an accepted stage grown) or a failure to run stops it; a held budget pushes"
# (the Python call counts' review, `make perf-review`, left the push with feature 449 T223: no rule bore it, so it passed reading nothing;
# W2 and W3 below run the real push path on a Makefile without it, so a call to it would refuse there)
D=$(topology j)
( cd "$D/main/.worktrees/c" && echo docs > note.md && git add -A && git commit -qm docs )
gh_before=$(git -C "$D/github.git" rev-parse main)
# feature 443 T04 (FR-006): the work budget's ratchet - an accepted stage grown past its figure stops the push
OUT=$(CI_ROUTE=DIRECT CI_WORK_BUDGET_REVIEW="echo 'work-budget-review: REFUSED - web: 2,000 counted operations at 40 households, over its accepted 1,500'; false" syncmain "$D" push); check "IT FIRES: a work-budget-review refusal stops the push" 1 $?
expect_out "make work-budget-review refused (or failed to run)"
expect_out "over its accepted 1,500"
[ "$(git -C "$D/github.git" rev-parse main)" = "$gh_before" ] && PASS=$((PASS+1)) || { echo "FAIL  the push landed though the work budget refused"; FAIL=$((FAIL+1)); }
OUT=$(CI_ROUTE=DIRECT CI_WORK_BUDGET_REVIEW="echo 'work-budget-review: every accepted stage within its figures'" syncmain "$D" push); check "STAYS QUIET: a budget held push" 0 $?
expect_out "every accepted stage within its figures"

# GUARD_EDIT_OK: feature 449 T218 - THE ROLL CACHE IS NO LONGER SEEDED FROM A SIBLING. Feature 167 (GM 2026-08-30) copied a
# sibling's whole `.gencache` into a clone with none, to spare it re-rolling the Python hamlets; their roll store
# (`.gencache/rolls`, 6.0 GB in one clone) has not been written since the Python engine was deleted on 2026-11-07, so the copy
# only duplicated a dead store into every new clone. The vectors pin that sync-in copies nothing and touches a clone's own cache.
echo "== a sibling's roll cache is NOT copied into a clone (449 T218) =="
D=$(topology seed218)
SIB="$D/main/.worktrees/sib"; git -C "$D/main" worktree add -q --detach "$SIB" origin/main
mkdir -p "$SIB/.gencache/rolls/abc"
echo '{"key":"k","subject":"s","deps":{"functions":[],"files":[]}}' > "$SIB/.gencache/rolls/abc/meta.json"

OUT=$(syncmain "$D" sync-in); check "sync-in succeeds" 0 $?
[ -e "$D/main/.worktrees/c/.gencache" ] \
  && { echo "FAIL  a sibling's cache was copied into the clone - the dead roll store is seeded again"; FAIL=$((FAIL+1)); } \
  || { echo "  ok    a clone with no cache is left without one"; PASS=$((PASS+1)); }
case "$OUT" in *"seeded the roll cache"*) echo "FAIL  sync-in still says it seeded the roll cache"; FAIL=$((FAIL+1)) ;; *) PASS=$((PASS+1)) ;; esac

# ...and a clone's own cache is left as it is
mkdir -p "$D/main/.worktrees/c/.gencache"; echo 'MINE' > "$D/main/.worktrees/c/.gencache/mine.txt"
OUT=$(syncmain "$D" sync-in)
[ "$(cat "$D/main/.worktrees/c/.gencache/mine.txt" 2>/dev/null)" = MINE ] && [ ! -e "$D/main/.worktrees/c/.gencache/rolls" ] \
  && { echo "  ok    a clone's own cache is left alone, nothing added"; PASS=$((PASS+1)); } \
  || { echo "FAIL  sync-in changed a clone's own cache"; FAIL=$((FAIL+1)); }
}

case_16() {  # 2 s measured 2026-10-11
echo "11. a clone whose history shares no commit with main's is refused, never merged (feature 301 FR-019)"
D=$(topology unrelated301)
git init -q -b main "$D/rewritten"
( cd "$D/rewritten" && mkdir -p scripts && echo base > f && echo '.worktrees/' > .gitignore && cp -r "$HERE/../../scripts/." scripts/ && printf '#!/usr/bin/env bash\nexec "%s" "$@"\n' "$(cd "$HERE/../.." && pwd)/scripts/gates/l7r-gate.sh" > scripts/gates/l7r-gate.sh && git add -A \
  && git -c user.email=t@t -c user.name=t commit -qm "the rewritten history" && git push -q -f "$D/github.git" HEAD:main )
before=$(git -C "$D/main/.worktrees/c" rev-parse HEAD)
OUT=$(syncmain "$D" sync-in); check "sync-in on an unrelated history" 1 $?
expect_out "this tree's history shares no commit with main's"
# THE REMEDY IS A FRESH WORKTREE FROM origin/main, NEVER A CLONE (476 T98: the old shape's 'git clone $MAIN $ROOT.new' named a
# re-clone the develop branch layout has no place for); its commands pinned, the tree's path git's own answer
C=$(git -C "$D/main/.worktrees/c" rev-parse --show-toplevel)
expect_out "Remake it as a fresh worktree from origin/main, never a clone (docs/process/worktrees.md):
  git -C $D/main worktree add --detach $C.new origin/main  # BUILDER_TREE_OK: unrelated history remade
then cherry-pick into it any unpushed commits (git -C $C log --oneline HEAD --not --remotes) and retire $C - a pool tree by make builder-tree-drop TREE=$C REASON=\"unrelated history\", then make builder-tree-adopt TREE=$C.new"
case "$OUT" in *"git clone"*) echo "FAIL  the refusal still names a clone: $OUT"; FAIL=$((FAIL+1)) ;; *) PASS=$((PASS+1)) ;; esac
[ "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" = "$before" ] && PASS=$((PASS+1)) || { echo "FAIL  the clone merged the unrelated history"; FAIL=$((FAIL+1)); }
}

case_17() {  # 12 s measured 2026-10-11
echo "12. the prompt hook's path: render-sync detached, one runner at a time, a bounded lock wait (2026-10-02)"
# GUARD_EDIT_OK: new test cases for the hook's --background-render path; nothing existing loosened
D=$(topology bg)
mkdir -p "$D/main"
MARK="$D/rendered"
# THE FAKE RENDER WAITS FOR A RELEASE, NOT A CLOCK (feature 444 T36, measured 2026-11-07: its 6 s sleep and the 15 s polls behind
# it were most of the suite's 89 s): it blocks until $D/release exists, 20 s at most, so a sync-in that waited for it would take 20 s
# and find the mark written; one that did not finds no mark, and the release then lets the render finish at once
REL="$D/release"
printf 'render-sync:\n\t@for i in $$(seq 1 400); do [ -f %s ] && break; sleep 0.05; done; git -C %s rev-parse --short HEAD >> %s\n' "$REL" "$D/main" "$MARK" > "$D/main/Makefile"
( cd "$D/seed" && echo more > g && git add -A && git commit -qm upstream && git push -q "$D/github.git" HEAD:main ) && git -C "$D/main" fetch -q origin  # 494 T45: the prompt asks GitHub nothing; the ref stands as a push here leaves it
start=$(date +%s)
OUT=$(syncmain "$D" sync-in --background-render); check "sync-in --background-render" 0 $?
# the render is held until the release: no mark means sync-in returned without it, however loaded the box (a clock's bound - 2 s,
# then 5 s against a 6 s render - failed under memory pressure on 2026-10-17 though sync-in did not wait)
[ ! -f "$MARK" ] && PASS=$((PASS+1)) || { echo "FAIL  sync-in waited for the render"; FAIL=$((FAIL+1)); }
expect_out "render-sync started in the background"
[ "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && PASS=$((PASS+1)) || { echo "FAIL  clone did not merge"; FAIL=$((FAIL+1)); }
# a second start while the first runs exits at once and does not render twice
( cd "$D/main/.worktrees/c" && CLONE_MAIN="$D/main" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" render-sync-runner >/dev/null 2>&1 ); check "a second runner exits at once" 0 $?
: > "$REL"
for _ in $(seq 1 300); do grep -q '^ok' "$D/main/.worktrees/.render-sync.status" 2>/dev/null && break; sleep 0.05; done
[ "$(wc -l < "$MARK" 2>/dev/null)" = 1 ] && PASS=$((PASS+1)) || { echo "FAIL  expected one background render, got: $(cat "$MARK" 2>/dev/null)"; FAIL=$((FAIL+1)); }
grep -q '^ok .* at '"$(git -C "$D/main" rev-parse --short HEAD)" "$D/main/.worktrees/.render-sync.status" && PASS=$((PASS+1)) || { echo "FAIL  status: $(cat "$D/main/.worktrees/.render-sync.status" 2>/dev/null)"; FAIL=$((FAIL+1)); }
# an earlier failure is reported on the next sync
echo "FAILED 2026-10-02 exit 2 at abc1234" > "$D/main/.worktrees/.render-sync.status"
OUT=$(syncmain "$D" sync-in --background-render); check "sync-in after a failed render" 0 $?
expect_out "last background render-sync FAILED"
for _ in $(seq 1 300); do grep -q '^ok' "$D/main/.worktrees/.render-sync.status" 2>/dev/null && break; sleep 0.05; done
# a busy lock: the mirror is skipped this turn, the clone still merges, and the call returns inside the wait
( cd "$D/seed" && echo again > h && git add -A && git commit -qm upstream2 && git push -q "$D/github.git" HEAD:main ) && git -C "$D/main" fetch -q origin  # 494 T45: the prompt asks GitHub nothing; the ref stands as a push here leaves it
# the holder keeps the lock until $LREL exists (60 s at most), so "gave up" is read from the holder still holding when sync-in
# returns, never from a clock: a 5 s bound on the whole sync-in failed under host load four times (2026-11-30, three on 2026-12-02,
# before 468 T58 and with it) while sync-in had given up after its 1 s wait (468 T58 repair r130)
LREL="$D/lock-release"
flock "$D/main/.worktrees/.sync.lock" sh -c 'i=0; while [ ! -f "$1" ] && [ $i -lt 1200 ]; do sleep 0.05; i=$((i+1)); done' _ "$LREL" & HOLDER=$!
lock_held "$D/main/.worktrees/.sync.lock"
mirror_before=$(git -C "$D/main" rev-parse HEAD)
OUT=$(cd "$D/main/.worktrees/c" && SYNC_LOCK_WAIT=1 CLONE_MAIN="$D/main" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" sync-in --background-render 2>&1); check "sync-in with the lock held" 0 $?
kill -0 "$HOLDER" 2>/dev/null && PASS=$((PASS+1)) || { echo "FAIL  sync-in did not give up on the lock (it returned only once the holder let go)"; FAIL=$((FAIL+1)); }
expect_out "mirror lock stayed busy"
[ "$(git -C "$D/main" rev-parse HEAD)" = "$mirror_before" ] && PASS=$((PASS+1)) || { echo "FAIL  the mirror moved without the lock"; FAIL=$((FAIL+1)); }
[ "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && PASS=$((PASS+1)) || { echo "FAIL  the clone did not merge while the mirror was busy"; FAIL=$((FAIL+1)); }
# GUARD_EDIT_OK: feature 449 T205 - the holder's `sleep` goes with it - killed alone, `flock` left its child holding the lock, and the case below
# waited out the rest of the 6 s for it (4.9 s of this case's 7.4 s, measured 2026-11-19)
: > "$LREL"; pkill -P "$HOLDER" 2>/dev/null; kill "$HOLDER" 2>/dev/null; wait "$HOLDER" 2>/dev/null
# a hand commit in the mirror still stops the hook's path, as it stops the synchronous one
( cd "$D/main" && echo rogue > rogue && git add -A && git commit -qm "committed in main by hand" )
OUT=$(syncmain "$D" sync-in --background-render); check "a mirror commit -> refused on the hook's path" 1 $?
expect_out "cannot fast-forward"

}

case_18() {  # 4 s measured 2026-10-11
echo "11b. SYNC_BACKUP=off (land-tooling's worktree) backs nothing up, even on a refused stop"
D=$(topology bkoff)
in_progress "$D"
OUT=$(CI_ROUTE=DIRECT SYNC_BACKUP=off syncmain "$D" done); check "a refused done keeps its exit code with the backup off" 1 $?
[ -z "$(git -C "$D/github.git" for-each-ref --format='%(refname)' refs/heads/backup/)" ] && yes_ || no_ "a backup branch was pushed with SYNC_BACKUP=off"
}

case_19() {  # 10 s measured 2026-10-11
echo "11. a REFUSED stop backs the clone's HEAD up to backup/<clone-name>, and nothing else (feature 321, SC-001, SC-002)"
D=$(topology bk)
git -C "$D/github.git" config core.logAllRefUpdates always
in_progress "$D"
OUT=$(CI_ROUTE=DIRECT syncmain "$D" done); check "a refused done keeps its exit code" 1 $?
expect_out "IN PROGRESS"; expect_out "backed up HEAD"
[ "$(rref "$D" backup/c)" = "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && yes_ || no_ "backup/c is not the clone's HEAD"
[ "$(git -C "$D/main/.worktrees/c" for-each-ref --format='%(refname)' refs/heads)" = "refs/heads/main" ] && yes_ || no_ "the clone has a local branch beside main"
[ "$(git -C "$D/github.git" for-each-ref --format='%(refname)' | tr '\n' ' ')" = "refs/heads/backup/c refs/heads/main " ] && yes_ || no_ "the remote carries refs beyond main and backup/c: $(git -C "$D/github.git" for-each-ref --format='%(refname)')"
OUT=$(CI_ROUTE=DIRECT syncmain "$D" done); check "a second refused done, nothing new" 1 $?
case "$OUT" in *"backed up HEAD"*) no_ "a second stop with nothing new pushed again" ;; *) yes_ ;; esac
[ "$(git -C "$D/github.git" reflog show refs/heads/backup/c | wc -l)" = 1 ] && yes_ || no_ "the backup ref moved more than once"
bk_before=$(rref "$D" backup/c)
( cd "$D/seed" && echo more > g && git add -A && git commit -qm upstream && git push -q "$D/github.git" HEAD:main )
( cd "$D/main/.worktrees/c" && echo again > note2.md && git add -A && git commit -qm "more work" )
OUT=$(syncmain "$D" sync-in); check "sync-in after more work" 0 $?
[ "$(rref "$D" backup/c)" = "$bk_before" ] && yes_ || no_ "sync-in moved the backup"
OUT=$(syncmain "$D" push); check "push (the stop without the render) is refused too" 1 $?
[ "$(rref "$D" backup/c)" = "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && yes_ || no_ "push did not back up the new HEAD"
}

case_20() {  # 4 s measured 2026-10-11
echo "12. a DIVERGED backup is never forced; the message says HEAD is NOT backed up and prints the GM's merge (SC-003)"
D=$(topology bd)
( cd "$D/seed" && echo old > lost && git add -A && git commit -qm "a dead clone's work" && git push -q "$D/github.git" HEAD:refs/heads/backup/c )
old=$(rref "$D" backup/c)
in_progress "$D"
OUT=$(CI_ROUTE=DIRECT syncmain "$D" done); check "a refused done with a diverged backup" 1 $?
expect_out "IN PROGRESS"; expect_out "HEAD is NOT backed up"; expect_out "merges that backup's commits into this clone's HEAD, so they land on main"
[ "$(rref "$D" backup/c)" = "$old" ] && yes_ || no_ "the diverged backup was overwritten"
FIX=$(printf '%s\n' "$OUT" | grep '^  git -C .* fetch origin refs/heads/backup/c && ' || true)
[ -n "$FIX" ] && yes_ || no_ "no resolving command printed"
case "$FIX" in *--force*|*" +"*|*--delete*|*" :refs"*) no_ "the command forces or deletes: $FIX" ;; *merge*push\ origin\ HEAD:refs/heads/backup/c) yes_ ;; *) no_ "the command is not fetch, merge, push: $FIX" ;; esac
head=$(git -C "$D/main/.worktrees/c" rev-parse HEAD)
( export CLONE_GITHUB=; eval "$FIX" ) >/dev/null 2>&1 && yes_ || no_ "the printed command failed"
new=$(rref "$D" backup/c)
git -C "$D/github.git" merge-base --is-ancestor "$old" "$new" && git -C "$D/github.git" merge-base --is-ancestor "$head" "$new" && yes_ || no_ "the resolved backup does not hold both the old tip and HEAD"
}

case_21() {  # 10 s measured 2026-10-11
echo "13. a remote that refuses or cannot be reached changes nothing about the stop (SC-004)"
D=$(topology bu)
printf '#!/bin/sh\nwhile read o n r; do case "$r" in refs/heads/backup/*) echo "backups refused here"; exit 1 ;; esac; done\n' > "$D/github.git/hooks/pre-receive"; chmod +x "$D/github.git/hooks/pre-receive"
in_progress "$D"
OUT=$(CI_ROUTE=DIRECT syncmain "$D" done); check "a refused done whose backup push is rejected" 1 $?
expect_out "IN PROGRESS"; expect_out "backup NOT pushed to backup/c: "; expect_out "backups refused here"
[ "$(printf '%s\n' "$OUT" | grep -c 'backup NOT')" = 1 ] && yes_ || no_ "the failure is not one line"
mv "$D/github.git" "$D/github.gone"
OUT=$(CI_ROUTE=DIRECT syncmain "$D" done); check "an unreachable remote: the stop fails as it would anyway" 1 $?
mv "$D/github.gone" "$D/github.git"
expect_out "backup NOT checked - cannot reach origin"
[ "$(printf '%s\n' "$OUT" | grep -c 'backup NOT')" = 1 ] && yes_ || no_ "the failure is not one line"
D=$(topology bv)
( cd "$D/main/.worktrees/c" && echo docs > note.md && git add -A && git commit -qm docs && git push -q origin HEAD:refs/heads/backup/c )
printf '#!/bin/sh\nwhile read o n r; do case "$r" in refs/heads/backup/*) echo "backups refused here"; exit 1 ;; esac; done\n' > "$D/github.git/hooks/pre-receive"; chmod +x "$D/github.git/hooks/pre-receive"
OUT=$(CI_ROUTE=DIRECT syncmain "$D" done); check "a landing whose backup delete is rejected still lands" 0 $?
expect_out "backup/c NOT deleted"
[ "$(rref "$D" main)" = "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && yes_ || no_ "the work did not land"
# feature 405 T35 (D7): a landing returns once its work is on main; main's renders refresh behind it (T12's push waited 2.5 min)
D=$(topology bw)
# the fake render held until a release, as in case 17 (a 30 s sleep before, its 15 s poll outwaited every run)
printf 'render-sync:\n\t@for i in $$(seq 1 400); do [ -f %s ] && break; sleep 0.05; done; git -C %s rev-parse --short HEAD >> %s\n' "$D/release" "$D/main" "$D/rendered" > "$D/main/Makefile"
( cd "$D/main/.worktrees/c" && echo docs > note.md && git add -A && git commit -qm docs )
start_s=$(date +%s)
OUT=$(CI_ROUTE=DIRECT syncmain "$D" done); check "done with main's render in the background" 0 $?
# the property is that done RETURNS BEFORE THE RENDER: the render held until the release, so no mark is the proof, however long
# the push took (a 6 s render and a 5 s bound failed under load three times on 2026-10-24; a 30 s render then cost every run)
[ ! -f "$D/rendered" ] && yes_ || no_ "done waited for the render"
expect_out "render-sync started in the background"
[ "$(rref "$D" main)" = "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && yes_ || no_ "the work did not land"
: > "$D/release"
for _ in $(seq 1 300); do grep -q '^ok' "$D/main/.worktrees/.render-sync.status" 2>/dev/null && break; sleep 0.05; done
}

case_22() {  # 11 s measured 2026-10-11
echo "14. landing deletes the clone's backup; the sweep deletes exactly the backups main contains (SC-006)"
D=$(topology bl)
( cd "$D/main/.worktrees/c" && echo docs > note.md && git add -A && git commit -qm docs )
OUT=$(CI_ROUTE=DIRECT CI_WORK_BUDGET_REVIEW=false syncmain "$D" done); check "a refused stop (work budget review) backs up" 1 $?
[ -n "$(rref "$D" backup/c)" ] && yes_ || no_ "no backup after the refused stop"
( cd "$D/seed" && git push -q "$D/github.git" HEAD:refs/heads/backup/old HEAD:refs/heads/staging HEAD:refs/heads/develop && echo ahead > ahead && git add -A && git commit -qm ahead && git push -q "$D/github.git" HEAD:refs/heads/backup/ahead )
OUT=$(CI_ROUTE=DIRECT syncmain "$D" done); check "the stop that lands" 0 $?
expect_out "deleted backup/c on GitHub"
[ -z "$(rref "$D" backup/c)" ] && yes_ || no_ "the landed clone's backup is still there"
[ -z "$(rref "$D" backup/old)" ] && yes_ || no_ "the sweep kept a backup main contains"
[ -n "$(rref "$D" backup/ahead)" ] && yes_ || no_ "the sweep deleted a backup ahead of main"
# the sweep reaches backup/ names only: the tools' staging and develop backups (461 T145), main holding both, are left standing
[ -n "$(rref "$D" staging)" ] && [ -n "$(rref "$D" develop)" ] && yes_ || no_ "the sweep deleted origin's staging or develop"
( cd "$D/main/.worktrees/c" && echo more > note.md && git add -A && git commit -qm more && git push -q origin HEAD:refs/heads/backup/c )
OUT=$(CI_ROUTE=DIRECT CI_WORK_BUDGET_REVIEW=false syncmain "$D" done); check "a stop with the backup already at HEAD" 1 $?
case "$OUT" in *"backed up HEAD"*) no_ "pushed a backup that was already at HEAD" ;; *) yes_ ;; esac
}

case_23() {  # 2 s measured 2026-10-11
echo "15. a clone with work in flight syncs in a move of the project to the root (feature 329, FR-008, FR-009)"
# GUARD_EDIT_OK: feature 329 - a NEW case. The old path is built by concatenation so the old-layout check (retired by feature 383; it read
# this file) did not count it; the global git config is switched off so the case proves the SCRIPT passes
# merge.directoryRenames, not the container's ~/.gitconfig.
# the root has no dev/ since 484 T13 (the citation baseline is docs/settings/), so the move's `git mv "$OLDP/dev" dev` makes it afresh (repair r315 took it out first)
OLDP=".claude/skills/""diagram"
D=$(topology mv)
( cd "$D/seed" && mkdir -p "$OLDP/dev" "$OLDP/l7r" && printf 'a\nb\nc\n' > "$OLDP/dev/x.md" && echo 'X = 1' > "$OLDP/l7r/a.py" \
  && echo '.gencache/' >> .gitignore && git add -A && git commit -qm old-layout && git push -q "$D/github.git" HEAD:main )
OUT=$(GIT_CONFIG_GLOBAL=/dev/null syncmain "$D" sync-in); check "the clone takes the old layout" 0 $?
( cd "$D/main/.worktrees/c" && printf 'a\nB\nc\n' > "$OLDP/dev/x.md" && echo new > "$OLDP/dev/new.md" && mkdir -p "$OLDP/.gencache" \
  && echo warm > "$OLDP/.gencache/k" && git add -A && git commit -qm in-flight )
( cd "$D/seed" && git mv "$OLDP/dev" dev && git mv "$OLDP/l7r" l7r && git commit -qm move && git push -q "$D/github.git" HEAD:main )
OUT=$(GIT_CONFIG_GLOBAL=/dev/null syncmain "$D" sync-in); check "sync-in merges the move into the clone with work in flight" 0 $?
C="$D/main/.worktrees/c"
grep -qx B "$C/dev/x.md" 2>/dev/null && yes_ || no_ "the clone's edit did not land on the moved file"
[ "$(cat "$C/dev/new.md" 2>/dev/null)" = new ] && yes_ || no_ "a file the clone added under the old directory did not follow the rename"
[ "$(cat "$C/.gencache/k" 2>/dev/null)" = warm ] && yes_ || no_ "the clone's ignored cache was not carried to the root"
[ ! -e "$C/$OLDP" ] && yes_ || no_ "the old directory was left behind"
[ -z "$(git -C "$C" status --porcelain)" ] && yes_ || no_ "the merge left the clone dirty: $(git -C "$C" status --porcelain | head -3)"
}

case_24() {  # 9 s measured 2026-10-11
echo "16. an open feature with no **Affects** tag, or an unknown one, is refused at the push, a specs/-only DIRECT one included (the GM, 2026-10-10)"
D=$(topology ow)
( cd "$D/main/.worktrees/c" && mkdir -p specs/400-x .specify && cp "$HERE/../../.specify/affects.json" .specify/ \
  && printf -- '# Feature Specification: x\n\n**Status**: Filed - deferred work\n\n**Approved**: the GM, 2026-10-10, "file the x feature"\n' > specs/400-x/spec.md && git add -A && git commit -qm "filed, no tag" )
# (the approval line, feature 377: spec-lint's check 6 asks it of every feature from 377 on; this case is about tags)
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: a filed spec with no tag -> refused" 1 $?
expect_out "**Affects**: hamlet, magistracy"
( cd "$D/main/.worktrees/c" && printf -- '\n**Affects**: towns\n' >> specs/400-x/spec.md && git add -A && git commit -qm "a typo" )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: an unknown tag -> refused" 1 $?
expect_out "unknown: towns"
# GUARD_EDIT_OK: fixing a fixture the tier placeholders (380-382) made wrong - a town-only open feature is now refused
# outside the town placeholder, so the known-tags case is owed now; nothing loosened.
( cd "$D/main/.worktrees/c" && sed -i 's/^\*\*Affects\*\*: towns$/**Affects**: hamlet, town/' specs/400-x/spec.md && git add -A && git commit -qm "tagged" )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "STAYS QUIET: the same spec with known tags -> lands" 0 $?
}

case_25() {  # 8 s measured 2026-10-11
echo "17. a check's pass with no row in the review ledger is refused at the push, with the row to add (feature 371)"
D=$(topology lo)
( cd "$D/main/.worktrees/c" && mkdir -p docs/settings docs/records/review-ledger && printf '# ledger\n\n## Review checks, measured (feature 294 on)\n\n| date | check | subject | verdict | finding | class | author missed? | acted on | wall | tokens |\n|---|---|---|---|---|---|---|---|---|---|\n' > docs/records/review-ledger/2026-10.md \
  && echo docs > note.md && git add -A && git commit -qm "a ledger" )
printf '%s\n' '{"date": "2026-10-10", "check": "glyph-check", "subject": "copse", "agent": "a1", "wall": "80 s", "tokens": "244k in (199k cached) / 7.8k out"}' > "$(common "$D/main/.worktrees/c")/check-passes.jsonl"
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: a logged pass with no row -> refused" 1 $?
expect_out "| 2026-10-10 | glyph-check | copse | ? |"
OUT=$(LEDGER_ROWS_OK="a fixture's escape with its reason" CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "the escape with a reason lands" 0 $?
( cd "$D/main/.worktrees/c" && printf '| 2026-10-10 | glyph-check | copse | PASS | caught nothing | nothing | - | nothing | 80 s | 244k in (199k cached) / 7.8k out |\n' >> docs/records/review-ledger/2026-10.md && echo more > note.md && git add -A && git commit -qm "the row" )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "STAYS QUIET: the pass with its row lands" 0 $?
}

case_26() {  # 4 s measured 2026-10-11
echo "W. a push from a WORKTREE (land-tooling's route): its .git is a file, and the stamp once failed the step after the push"
D=$(topology wt)
git -C "$D/main/.worktrees/c" worktree add -q --detach "$D/main/.worktrees/tooling" 2>/dev/null
( cd "$D/main/.worktrees/tooling" && echo tooling > tool.md && git add -A && git commit -qm "tooling alone" )
OUT=$( cd "$D/main/.worktrees/tooling" && CI_ROUTE=DIRECT CI_MERGE="false" CLONE_MAIN="$D/main" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" push 2>&1 ); check "a worktree's push exits 0 once landed" 0 $?
[ -f "$(git -C "$D/main/.worktrees/tooling" rev-parse --absolute-git-dir)/sync-with-main.stamp" ] && PASS=$((PASS+1)) || { echo "FAIL  no stamp in the worktree's git dir: $OUT"; FAIL=$((FAIL+1)); }
}

case_27() {  # 6 s
echo "W2. THE LANDING COHORT (feature 386): an engine tree with no cohort record is refused on the GATED route, before gated-check; COHORT_OK lands it"
D=$(topology lc)
# a real-shaped tree (a Makefile: the seams are off), whose route is GATED and whose gated-check would pass
( cd "$D/main/.worktrees/c" && printf 'ci-status:\n\t@echo GATED\nwork-budget-review:\n\t@true\ngated-check:\n\t@true\ncohort-landing:\n\t@true\n' > Makefile \
  && echo 'def a(): return 7' > pool/x/a.py && mkdir -p docs/settings && printf '{"port": {"state": "integrated"}}\n' > docs/settings/switches.json \
  && git add -A && git commit -qm engine ); stamp_hooks "$D"
# (the port switch at integrated: feature 444 FR-023's rust-only, the shipped state while any stage is Python, lands an engine
# delta on the Rust stage gate alone - its case is W3 below)
OUT=$(syncmain "$D" push); check "IT FIRES: no landing cohort -> the gated push is refused" 1 $?
expect_out "make cohort-landing"
[ "$(git -C "$D/github.git" rev-parse main)" != "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && PASS=$((PASS+1)) || { echo "FAIL  a gated push with no landing cohort landed"; FAIL=$((FAIL+1)); }
OUT=$(COHORT_OK="a fixture with nothing rolled" syncmain "$D" push); check "COHORT_OK with a reason lands it" 0 $?
}

case_27b() {  # 6 s
echo "W3. THE PORT SWITCH (feature 444 FR-023): at rust-only an engine tree with no landing cohort lands on the Rust stage gate alone"
D=$(topology lr)
( cd "$D/main/.worktrees/c" && printf 'ci-status:\n\t@echo GATED\nwork-budget-review:\n\t@true\ngated-check:\n\t@true\ncohort-landing:\n\t@true\n' > Makefile \
  && echo 'def a(): return 7' > pool/x/a.py && mkdir -p docs/settings && printf '{"port": {"state": "rust-only"}}\n' > docs/settings/switches.json \
  && git add -A && git commit -qm engine ); stamp_hooks "$D"
OUT=$(syncmain "$D" push); check "STAYS QUIET: rust-only, no landing cohort -> the gated push lands" 0 $?
}

case_28() {  # 3 s
echo "X. sync-in with the mirror lock held: no lock taken when the mirror is at the tip; the bounded wait when main moved (feature 442)"
D=$(topology bh)
# NO CLOCK IN THIS CASE (469 T14): the holder keeps the lock until $LREL exists (120 s at most), so "gave up" is read from the holder
# still holding when sync-in returns, as case_17's lock check (468 T58 r130). Its wall-clock bounds (12 s, then 10 s, on the whole
# sync-in) went red under load - lane-96's gate, 2026-12-02, "waited 10s" - while flock -w 1 had given up: the time was sync-in's own
# git work, and the `sleep 20` holder could let go before the third sync-in on a slow enough host (34 s runs pinned to one busy cpu)
LREL="$D/lock-release"
flock "$D/main/.worktrees/.sync.lock" sh -c 'i=0; while [ ! -f "$1" ] && [ $i -lt 2400 ]; do sleep 0.05; i=$((i+1)); done' _ "$LREL" & holder=$!
lock_held "$D/main/.worktrees/.sync.lock"
OUT=$(SYNC_LOCK_WAIT=15 syncmain "$D" sync-in); rc=$?
check "sync-in, the mirror at the tip, the lock held" 0 $rc
# the "mirror lock stayed busy" line carries "no lock asked": the lock is held throughout, so an ask would give up and say so
case "$OUT" in *"mirror lock stayed busy"*) echo "FAIL  sync-in asked for the lock with the mirror at the tip"; FAIL=$((FAIL+1)) ;; *) PASS=$((PASS+1)) ;; esac
( cd "$D/seed" && echo more > g && git add -A && git commit -qm upstream && git push -q "$D/github.git" HEAD:main )
# the prompt hook's mid-task refresh says a skipped refresh by its exit (464 T106: the mirror stood at 3488704400 ~8 h, the hook
# reporting "mirror refreshed"): --mirror-only exits 75 with the NOTE its last line, the clone untouched
OUT=$(SYNC_LOCK_WAIT=1 syncmain "$D" sync-in --mirror-only); rc=$?
check "sync-in --mirror-only, the lock held: exit 75" 75 $rc
case "$OUT" in *"mirror refreshed"*) echo "FAIL  a skipped mirror refresh said it refreshed: $OUT"; FAIL=$((FAIL+1)) ;; *) PASS=$((PASS+1)) ;; esac
[ "$(printf '%s\n' "$OUT" | tail -1 | cut -c1-21)" = "sync-with-main: NOTE " ] && PASS=$((PASS+1)) || { echo "FAIL  the NOTE is not the last line: $OUT"; FAIL=$((FAIL+1)); }
OUT=$(SYNC_LOCK_WAIT=1 syncmain "$D" sync-in); rc=$?
kill -0 "$holder" 2>/dev/null && PASS=$((PASS+1)) || { echo "FAIL  sync-in waited behind a held lock (bounded at 1 s; it returned only once the holder let go)"; FAIL=$((FAIL+1)); }
: > "$LREL"; pkill -P "$holder" 2>/dev/null; kill "$holder" 2>/dev/null; wait "$holder" 2>/dev/null  # T205: and its child, which outlived the case
check "sync-in, main moved, the lock held" 0 $rc
expect_out "mirror lock stayed busy"
[ "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && PASS=$((PASS+1)) || { echo "FAIL  the clone did not merge GitHub main past a busy mirror"; FAIL=$((FAIL+1)); }
}

case_29() {  # 1 s
echo "Y. render-sync runs the Rust only: every map, then the pool index and the record site, a failing map stopping neither (449 T222)"
# the REAL Makefile's render-sync, in a throwaway repository whose gate is a stub: it writes each command it was handed, one a line,
# and fails `pool map --all` when MAP_FAILS is set (as the driver does when one map's engine refuses it, having drawn the others).
# Red on the recipe before T222: render-maps (since removed) was a prerequisite, so a failed map stopped make before the record site was looked at.
local R=$T/render-sync; mkdir -p "$R/scripts/gates" "$R/docs/settings"; cp "$HERE/../../Makefile" "$R/Makefile"; echo '{}' > "$R/docs/settings/switches.json"
cat > "$R/scripts/gates/l7r-gate.sh" <<'STUB'
#!/usr/bin/env bash
# `switches map-skip` (477 T697): 1, silent, where the map work runs; its line and 0 where MAP_OFF stands for the switch read `off`
case "${1:-} ${2:-}" in "switches map-skip") [ -n "${MAP_OFF:-}" ] || exit 1; echo "map-work off: $3 skipped"; exit 0 ;; esac
case "${1:-} ${2:-}" in "log "*|"switches "*) exit 0 ;; esac
# the layout resolver (463 T076), answered from LAYOUT_<NAME> and unlogged; unset, exit 2, as a binary built before T076 answers;
# `layout shape` is never answered (exit 2, as once R0 drops it): no recipe asks it since 476 T96
if [ "${1:-}" = layout ]; then
  case "${2:-}" in main-checkout) v=${LAYOUT_MAIN:-} ;; switch-home) v=${LAYOUT_HOME:-} ;; coordinator) v=${LAYOUT_COORD:-} ;; *) v= ;; esac
  [ -n "$v" ] || exit 2; echo "$v"; exit 0
fi
echo "$*" >> "$(git rev-parse --show-toplevel)/.calls"
case "$*" in
  "pool map --all") echo "CACHED       pool/x/a"; [ -z "${MAP_FAILS:-}" ] || { echo "make map: pool/x/b: its engine refused it (exit 1)" >&2; exit 1; } ;;
  "pool index") echo "pool index: pool/index.html written (2 maps)" ;;
  "record site-stale"*) echo fresh ;;
esac
STUB
chmod +x "$R/scripts/gates/l7r-gate.sh"; git -C "$R" init -q
local want; want=$(printf 'pool map --all\npool index\nrecord site-stale --root %s' "$R")
OUT=$(cd "$R" && MAP_FAILS=1 make --no-print-directory render-sync 2>&1); local rc=$?
[ "$rc" -ne 0 ] && yes_ || no_ "a failed map: render-sync exited 0, so the runner's status would say ok"
[ "$(cat "$R/.calls" 2>/dev/null)" = "$want" ] && yes_ || no_ "a failed map: the index and the site were not brought up to date after it - the stub was handed: $(cat "$R/.calls" 2>/dev/null | paste -sd '|')"
expect_out "pool/x/b: its engine refused it"
expect_out "render-sync: FAILED"
rm -f "$R/.calls"
OUT=$(cd "$R" && make --no-print-directory render-sync 2>&1); check "every map drawn: render-sync exits 0" 0 $?
[ "$(cat "$R/.calls" 2>/dev/null)" = "$want" ] && yes_ || no_ "render-sync did not run the driver, the index and the site, in that order: $(cat "$R/.calls" 2>/dev/null | paste -sd '|')"
expect_out "render-sync: the record's site fresh (research/site/index.html)"
# the map work off (477 T697): no map drawn, the skip said, the index and the site still brought up to date
rm -f "$R/.calls"
OUT=$(cd "$R" && MAP_OFF=1 MAP_FAILS=1 make --no-print-directory render-sync 2>&1); check "map work off: render-sync exits 0" 0 $?
[ "$(cat "$R/.calls" 2>/dev/null)" = "$(printf 'pool index\nrecord site-stale --root %s' "$R")" ] && yes_ || no_ "map work off: render-sync drew a map or skipped the index or the site: $(cat "$R/.calls" 2>/dev/null | paste -sd '|')"
expect_out "map-work off: render-sync's maps (pool map --all) skipped"
# the main-tree guard: the resolver's main-checkout is main, refused without the GM's override, which sync-with-main.sh sets
# (476 T54: the old shape's arm, a tree holding .clones/ is main, removed with step 11)
local RP; RP=$(cd "$R" && pwd -P); rm -f "$R/.calls"; mkdir -p "$R/.clones"
OUT=$(cd "$R" && make --no-print-directory render-sync 2>&1); check "a tree holding .clones/ is no longer main by it alone: render-sync runs" 0 $?
rm -rf "$R/.clones" "$R/.calls"; export LAYOUT_MAIN="$RP"
OUT=$(cd "$R" && make --no-print-directory render-sync 2>&1); local rc2=$?
[ "$rc2" -ne 0 ] && [ ! -e "$R/.calls" ] && yes_ || no_ "render-sync ran in a main tree without DIAGRAM_ALLOW_MAIN=1 (rc=$rc2)"
OUT=$(cd "$R" && DIAGRAM_ALLOW_MAIN=1 make --no-print-directory render-sync 2>&1); check "main with DIAGRAM_ALLOW_MAIN=1: render-sync runs" 0 $?
# the tree rendered is the one it runs in: render_cache's ARGS are taken where they name it (a clone's sync script not yet merged past
# T222 still passes them), and refused naming that where they name another tree or anything else
OUT=$(cd "$R" && DIAGRAM_ALLOW_MAIN=1 make --no-print-directory render-sync ARGS="--skill-dir $R --main-repo $R/." 2>&1); check "render-sync ARGS naming its own tree runs" 0 $?
OUT=$(cd "$R" && DIAGRAM_ALLOW_MAIN=1 make --no-print-directory render-sync ARGS="--skill-dir $R --main-repo /elsewhere" 2>&1); check "render-sync ARGS naming another tree refused" 2 $?
expect_out "renders the tree it runs in"
OUT=$(cd "$R" && DIAGRAM_ALLOW_MAIN=1 make --no-print-directory render-sync ARGS="wip/x.svg" 2>&1); check "render-sync ARGS of anything else refused" 2 $?
expect_out "which it does not take"
unset LAYOUT_MAIN
echo "Y2. the main-tree guard and builder-done's coordinator read from the layout resolver (463 T069; the shape no longer asked, 476 T96)"
# the develop branch layout: the main checkout holds no .clones/ once the clones are parked, and is main where the resolver says so;
# red before T069: the guard read only the .clones/ directory, so the layout's main checkout ran render-sync unrefused; red before
# 476 T96: the guard took main-checkout only where `layout shape` answered `layout`, and the stub answers no shape (as once R0 drops it)
rm -f "$R/.calls"
OUT=$(cd "$R" && LAYOUT_MAIN="$RP" make --no-print-directory render-sync 2>&1); rc2=$?
[ "$rc2" -ne 0 ] && [ ! -e "$R/.calls" ] && yes_ || no_ "the layout's main checkout (the resolver's main-checkout) ran render-sync without DIAGRAM_ALLOW_MAIN=1 (rc=$rc2)"
OUT=$(cd "$R" && LAYOUT_MAIN=/elsewhere make --no-print-directory render-sync 2>&1); check "a layout worktree (not the main checkout): render-sync runs" 0 $?
OUT=$(cd "$R" && make --no-print-directory render-sync 2>&1); check "no main-checkout answer (no binary): render-sync runs" 0 $?
# builder-done reads the switch record from the resolver's switch-home and, staged, runs the coordinator's gate: here the coordinator
# is not the common directory's parent (the layout's /diagram/.worktrees/coordinator); red before T069, which read dirname(common)
local X=$T/coordinator; mkdir -p "$X/scripts/gates" "$X/docs/settings"; echo '{"hand-in-base":{"state":"staged"}}' > "$X/docs/settings/switches.json"
printf '#!/usr/bin/env bash\necho "coordinator $*" >> "%s/.calls"\n' "$R" > "$X/scripts/gates/l7r-gate.sh"; chmod +x "$X/scripts/gates/l7r-gate.sh"
rm -f "$R/.calls"
OUT=$(cd "$R" && LAYOUT_HOME="$X" LAYOUT_COORD="$X" MSG=m make --no-print-directory builder-done T=T01 F=140 2>&1); check "builder-done, the coordinator elsewhere: exits 0" 0 $?
[ "$(cat "$R/.calls" 2>/dev/null)" = "coordinator land --hand-in T01 140" ] && yes_ || no_ "builder-done at staged did not run the resolver's coordinator's gate: $(cat "$R/.calls" 2>/dev/null | paste -sd '|')"
# no layout answer (a binary built before T076, or none): refused naming the build, nothing handed in (476 T54: the old shape's
# fallback, the common directory's parent, is the main checkout in the new shape, whose switch record is main's)
rm -f "$R/.calls"
OUT=$(cd "$R" && MSG=m make --no-print-directory builder-done T=T01 F=140 2>&1); check "builder-done, no layout answer: refused" 2 $?
expect_out "layout switch-home, then run this again; nothing was handed in"
[ ! -e "$R/.calls" ] && yes_ || no_ "builder-done with no layout answer handed in: $(cat "$R/.calls" 2>/dev/null | paste -sd '|')"
}

case_30() {  # 1 s
echo "Z. a render-sync that fails is FAILED in the runner's status, never ok (449 T222)"
# found by T222: the runner calls `render_sync || rc=$?`, and bash ignores `set -e` inside a `||` context, so the function went on past a
# failed `make render-sync` to the dirty check and returned its 0 - the status read ok over a failed render, and the next sync-in
# warned of nothing
D=$(topology rf)
printf 'render-sync:\n\t@echo "make map: pool/x/b: its engine refused it (exit 1)" >&2; exit 1\n' > "$D/main/Makefile"
OUT=$(cd "$D/main/.worktrees/c" && CLONE_MAIN="$D/main" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" render-sync 2>&1); local rc=$?
[ "$rc" -ne 0 ] && yes_ || no_ "render-sync exited 0 over a failed make render-sync"
( cd "$D/main/.worktrees/c" && CLONE_MAIN="$D/main" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" render-sync-runner >/dev/null 2>&1 )
grep -q '^FAILED .* exit [1-9]' "$D/main/.worktrees/.render-sync.status" 2>/dev/null && yes_ || no_ "the runner's status after a failed render: $(cat "$D/main/.worktrees/.render-sync.status" 2>/dev/null)"
}

case_31() {  # 2 s
echo "Z2. sync-in defines the plan-review.json merge driver, and a pick of another task's verdict merges clean (451 T256)"
# red first (2026-11-25): with no driver, git's text merge left the record unmerged with 3 conflict hunks on the same pick
D=$(topology mr)
OUT=$(syncmain "$D" sync-in); check "sync-in" 0 $?
expect_out "set the plan-review.json merge driver"
OUT=$(syncmain "$D" sync-in)
case "$OUT" in *"merge driver"*) no_ "the driver set again on a second sync-in" ;; *) yes_ ;; esac
local c=$D/main/.worktrees/c
add() { # $1 = task: its verdict, its block and its row, as record_task's CLEAR path writes them
  jq --indent 1 --arg t "$1" '.tasks[$t]={"section_sha256":"s","reviewed":"2026-11-26","verdict":"CLEAR"} | .blocks["### "+$t]={"sha256":"b","verdict":"CLEAR","reviewed":"2026-11-26"} | .block_reviews += [{"reviewed":"2026-11-26","blocks":["### "+$t],"verdict":"CLEAR"}]' \
    "$c/specs/451-x/plan-review.json" > "$c/j" && mv "$c/j" "$c/specs/451-x/plan-review.json"
}
mkdir -p "$c/specs/451-x" && printf '{\n "feature": "451-x",\n "blocks": {},\n "block_reviews": [],\n "tasks": {}\n}\n' > "$c/specs/451-x/plan-review.json"
echo 'specs/*/plan-review.json merge=plan-review' > "$c/.gitattributes"
# on a branch of the tree's own: `main` is the main checkout's, which no other worktree may check out
git -C "$c" checkout -qb work && git -C "$c" add -A && git -C "$c" commit -qm record
git -C "$c" checkout -qb other && add T02 && git -C "$c" commit -qam T02 && git -C "$c" checkout -q work
add T01 && git -C "$c" commit -qam T01
OUT=$(cd "$c" && git cherry-pick other 2>&1); check "the pick merges clean" 0 $?
[ "$(jq -r '.tasks|keys|join(",")' "$c/specs/451-x/plan-review.json")" = "T01,T02" ] && yes_ || no_ "both tasks' verdicts kept: $(cat "$c/specs/451-x/plan-review.json")"
[ "$(jq '.block_reviews|length' "$c/specs/451-x/plan-review.json")" = 2 ] && yes_ || no_ "both rows kept"
}

case_32() {  # 2 s
echo "Z3. the push refuses an unfinished carry-over with the command that finishes it (451 T292)"
# red first (2026-11-26): without the check a merge standing with nothing left to stage (MERGE_HEAD, a clean status) was pushed,
# its merge never concluded; a stopped cherry-pick met only "uncommitted changes - commit first", which names no command
D=$(topology uf)
local c=$D/main/.worktrees/c
# on a branch of the tree's own: `main` is the main checkout's, which no other worktree may check out
git -C "$c" checkout -qb work && git -C "$c" checkout -qb side && echo side > "$c/s" && git -C "$c" add -A && git -C "$c" commit -qm side && git -C "$c" checkout -q work
echo ours > "$c/o" && git -C "$c" add -A && git -C "$c" commit -qm ours
git -C "$c" merge -q -s ours --no-commit side
[ -f "$(gitdir "$c")/MERGE_HEAD" ] && [ -z "$(git -C "$c" status --porcelain)" ] && yes_ || no_ "the fixture: a merge standing, the status clean"
OUT=$(syncmain "$D" push); check "a merge in progress is refused" 1 $?
expect_out "unfinished: a merge is in progress in"
expect_out "-c core.editor=true merge --continue"
git -C "$c" -c core.editor=true merge --continue >/dev/null 2>&1
# T270's state: a cherry-pick stopped on a conflict, the code staged
git -C "$c" checkout -qb builder HEAD~1 2>/dev/null && echo theirs > "$c/f" && echo code > "$c/code" && git -C "$c" add -A && git -C "$c" commit -qm builder && git -C "$c" checkout -q work
echo mine > "$c/f" && git -C "$c" commit -qam mine
git -C "$c" cherry-pick builder >/dev/null 2>&1
OUT=$(syncmain "$D" push); check "a stopped cherry-pick is refused" 1 $?
expect_out "unfinished: a cherry-pick is in progress in"
expect_out "resolve 1 unmerged path(s) (f)"
expect_out "-c core.editor=true cherry-pick --continue"
case "$OUT" in *"uncommitted changes - commit first"*) no_ "the refusal with the command comes first" ;; *) yes_ ;; esac
}

case_33() {  # 461 T30: not yet measured
echo "33. sync-in over an uncommitted sectioned file main changed: take-tip takes main, the edit kept; a piece both changed moves nothing"
D=$(topology take)
c="$D/main/.worktrees/c"
( cd "$D/seed" && mkdir -p specs/461-x && printf -- '- [ ] T1 one\n- [ ] T2 two\n' > specs/461-x/tasks.md && git add -A && git commit -qm tasks && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in takes the tasks file" 0 $?
printf -- '- [ ] T1 one\n- [ ] T2 two, the clone'"'"'s\n' > "$c/specs/461-x/tasks.md"
( cd "$D/seed" && printf -- '- [x] T1 one\n- [ ] T2 two\n' > specs/461-x/tasks.md && git commit -qam tick && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in over the dirty tasks file" 0 $?
expect_out "a pull would stop on the clone's uncommitted specs/461-x/tasks.md"
[ "$(git -C "$c" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && yes_ || no_ "the clone did not take GitHub main"
[ "$(cat "$c/specs/461-x/tasks.md")" = "$(printf -- '- [x] T1 one\n- [ ] T2 two, the clone'"'"'s')" ] && yes_ || no_ "the tick and the clone's edit not both kept: $(cat "$c/specs/461-x/tasks.md")"
# the same line changed otherwise on both sides: refused, the clone where it was
before=$(git -C "$c" rev-parse HEAD)
( cd "$D/seed" && printf -- '- [x] T1 one\n- [ ] T2 two, main'"'"'s\n' > specs/461-x/tasks.md && git commit -qam reword && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "a piece both changed is refused" 1 $?
expect_out "T2's section, changed otherwise on both sides"
expect_out "the clone did not take GitHub main"
[ "$(git -C "$c" rev-parse HEAD)" = "$before" ] && yes_ || no_ "the clone moved on a refused take"
}

case_34() {  # 461 T187: not yet measured
echo "34. both pulls of main merge the review ledger by row: a row both sides appended in one hunk is kept once (461 T187)"
# red first (2026-11-29): git's union of the same three files wrote the shared row twice, on both pulls (65ebf1d46b's shape)
D=$(topology ledger)
c="$D/main/.worktrees/c"
( cd "$D/seed" && mkdir -p docs/settings docs/records/review-ledger && printf '# ledger\n\n| date | check |\n|---|---|\n| r0 | base |\n' > docs/records/review-ledger/2026-10.md \
  && echo 'docs/records/review-ledger/*.md merge=union' > .gitattributes && git add -A && git commit -qm ledger && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in takes the ledger" 0 $?
# sync-in's pull: the clone and main each append the same pass beside a row of their own
printf '| a | clone |\n| s | both |\n' >> "$c/docs/records/review-ledger/2026-10.md" && git -C "$c" commit -qam "clone rows"
( cd "$D/seed" && printf '| s | both |\n| b | main |\n' >> docs/records/review-ledger/2026-10.md && git commit -qam "main rows" && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in over both sides' rows" 0 $?
[ "$(grep -c '^| s | both |$' "$c/docs/records/review-ledger/2026-10.md")" = 1 ] && yes_ || no_ "sync-in's pull wrote the shared row twice: $(cat "$c/docs/records/review-ledger/2026-10.md")"
grep -q '^| a | clone |$' "$c/docs/records/review-ledger/2026-10.md" && grep -q '^| b | main |$' "$c/docs/records/review-ledger/2026-10.md" && yes_ || no_ "sync-in's pull lost a side's row"
# the push's locked pull: the same again, main moved between the clone's last sync and its push
( cd "$D/seed" && git pull -q "$D/github.git" main && printf '| t | both |\n| d | main |\n' >> docs/records/review-ledger/2026-10.md && git commit -qam "main rows 2" && git push -q "$D/github.git" HEAD:main )
printf '| e | clone |\n| t | both |\n' >> "$c/docs/records/review-ledger/2026-10.md" && git -C "$c" commit -qam "clone rows 2"
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "the push over both sides' rows (3: it merged into a file it touched)" 3 $?
[ "$(grep -c '^| t | both |$' "$c/docs/records/review-ledger/2026-10.md")" = 1 ] && yes_ || no_ "the push's pull wrote the shared row twice: $(cat "$c/docs/records/review-ledger/2026-10.md")"
[ "$(git -C "$D/github.git" show main:docs/records/review-ledger/2026-10.md | grep -c '^| t | both |$')" = 1 ] && yes_ || no_ "GitHub main holds the shared row twice"
# take-tip's merge in sync-in's pull's place (461 T30): the clone's committed rows and an uncommitted one, main's beside them
( cd "$D/seed" && git pull -q "$D/github.git" main && printf '| u | both |\n| g | main |\n' >> docs/records/review-ledger/2026-10.md && git commit -qam "main rows 3" && git push -q "$D/github.git" HEAD:main )
printf '| h | clone |\n| u | both |\n' >> "$c/docs/records/review-ledger/2026-10.md" && git -C "$c" commit -qam "clone rows 3"
printf '| i | uncommitted |\n' >> "$c/docs/records/review-ledger/2026-10.md"
OUT=$(syncmain "$D" sync-in); check "sync-in over the dirty ledger" 0 $?
expect_out "a pull would stop on the clone's uncommitted docs/records/review-ledger/2026-10.md"
[ "$(git -C "$c" show HEAD:docs/records/review-ledger/2026-10.md | grep -c '^| u | both |$')" = 1 ] && yes_ || no_ "take-tip's merge wrote the shared row twice: $(git -C "$c" show HEAD:docs/records/review-ledger/2026-10.md)"
grep -q '^| i | uncommitted |$' "$c/docs/records/review-ledger/2026-10.md" && yes_ || no_ "take-tip lost the uncommitted row"
}

case_36() {  # 464 T135: not yet measured (about 3 s alone)
echo "36. sync-in's take-tip over the clone's own tick and an uncommitted tasks.md: the archive's rule and the tasks driver (464 T135)"
# red first (2026-11-30): take-tip refused "the clone's commits conflict" on archive/index.json and INDEX.md - two ticks' parts
# numbered alike (merge 2901fef6cb, renumbered by hand) - and refused the clone's uncommitted note under a task main ticked, which
# the pulls' tasks driver (461 T240) settles for the tick
D=$(topology archive)
c="$D/main/.worktrees/c"
split() { ( cd "$1" && scripts/gates/l7r-gate.sh plan split 461 >/dev/null ); }
( cd "$D/seed" && git pull -q "$D/github.git" main && mkdir -p specs/461-x && printf '# plan\n' > specs/461-x/plan.md \
  && printf -- '- [ ] T92 ninety-two\n- [ ] T300 three hundred\n- [ ] T193 one-nine-three\n- [ ] T240 two-four-oh\n' > specs/461-x/tasks.md \
  && printf '# 461-x - ticked\n\n- [x] T1 one\n' > specs/461-x/tasks-done.md && split . && git add -A && git commit -qm archive \
  && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in takes the archive" 0 $?
# the clone ticks T92 (part 002), committed and not pushed; main ticks T240 and T193 (parts 002, 003)
( cd "$c" && printf -- '- [ ] T300 three hundred\n- [ ] T193 one-nine-three\n- [ ] T240 two-four-oh\n' > specs/461-x/tasks.md \
  && printf '# 461-x - ticked\n\n- [x] T92 ninety-two\n' > specs/461-x/tasks-done.md && split . && git add -A && git commit -qm "tick T92" )
( cd "$D/seed" && printf -- '- [ ] T92 ninety-two\n- [ ] T300 three hundred\n' > specs/461-x/tasks.md \
  && printf '# 461-x - ticked\n\n- [x] T240 two-four-oh\n' > specs/461-x/tasks-done.md && split . \
  && printf '# 461-x - ticked\n\n- [x] T193 one-nine-three\n' > specs/461-x/tasks-done.md && split . \
  && git add -A && git commit -qm "tick T240 T193" && git push -q "$D/github.git" HEAD:main )
# the clone's uncommitted work: a note under T240, which main ticked, and a task filed at the end
printf -- '- [ ] T300 three hundred\n- [ ] T193 one-nine-three\n- [ ] T240 two-four-oh\n      note: the clone'"'"'s\n- [ ] T301 filed\n' > "$c/specs/461-x/tasks.md"
OUT=$(syncmain "$D" sync-in); check "sync-in over the clone's tick and its uncommitted tasks.md" 0 $?
expect_out "a pull would stop on the clone's uncommitted specs/461-x/tasks.md"
git -C "$c" merge-base --is-ancestor "$(git -C "$D/github.git" rev-parse main)" HEAD && yes_ || no_ "the clone did not take GitHub main: $OUT"
a="$c/specs/461-x/archive"
[ -f "$a/tasks-done/002-T240-T240.md" ] && [ -f "$a/tasks-done/003-T193-T193.md" ] && [ -f "$a/tasks-done/004-T92-T92.md" ] \
  && [ ! -e "$a/tasks-done/002-T92-T92.md" ] && yes_ || no_ "main's parts not kept, or T92's not renumbered after them: $(ls "$a/tasks-done" 2>&1)"
grep -q '"tasks-done/004-T92-T92.md"' "$a/index.json" && grep -q '"tasks-done/002-T240-T240.md"' "$a/index.json" && yes_ || no_ "the index does not hold both sides' parts: $(cat "$a/index.json" 2>&1)"
[ -z "$(git -C "$c" diff --name-only --diff-filter=U)" ] && [ -z "$(git -C "$c" status --porcelain -- specs/461-x/archive)" ] && yes_ || no_ "the archive left unmerged or uncommitted: $(git -C "$c" status --porcelain)"
[ "$(cat "$c/specs/461-x/tasks.md")" = "$(printf -- '- [ ] T300 three hundred\n- [ ] T301 filed')" ] && yes_ || no_ "the ticks and the clone's filing not both kept: $(cat "$c/specs/461-x/tasks.md")"
wt=$(git -C "$c" worktree list); grep -q take-tip <<< "$wt" && no_ "take-tip left its merge's worktree: $wt" || yes_
}

case_37() {  # 465 T13: not yet measured
echo "37. sync-in's take-tip over the clone's own tick into a feature's flat done files: the done files' merge (465 T13)"
# red first (2026-12-01): take-tip refused "the clone's commits conflict" on tasks-done.md - two ticks at its end, a feature with no
# archive yet (465's sync of ~06:30Z, merge e24b28c711 united by hand) - its filter let only the archive's index and note reach the rule
D=$(topology donefiles)
c="$D/main/.worktrees/c"
( cd "$D/seed" && git pull -q "$D/github.git" main && mkdir -p specs/465-x && printf '# plan\n' > specs/465-x/plan.md \
  && printf -- '- [ ] T92 ninety-two\n- [ ] T300 three hundred\n- [ ] T240 two-four-oh\n' > specs/465-x/tasks.md \
  && printf '# 465-x - ticked\n\n- [x] T1 one\n' > specs/465-x/tasks-done.md && git add -A && git commit -qm base \
  && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in takes the base" 0 $?
( cd "$c" && printf -- '- [ ] T300 three hundred\n- [ ] T240 two-four-oh\n' > specs/465-x/tasks.md \
  && printf -- '- [x] T92 ninety-two\n' >> specs/465-x/tasks-done.md && git add -A && git commit -qm "tick T92" )
( cd "$D/seed" && printf -- '- [ ] T92 ninety-two\n- [ ] T300 three hundred\n' > specs/465-x/tasks.md \
  && printf -- '- [x] T240 two-four-oh\n' >> specs/465-x/tasks-done.md && git add -A && git commit -qm "tick T240" \
  && git push -q "$D/github.git" HEAD:main )
printf -- '- [ ] T300 three hundred\n- [ ] T240 two-four-oh\n- [ ] T301 filed\n' > "$c/specs/465-x/tasks.md"
OUT=$(syncmain "$D" sync-in); check "sync-in over the clone's tick in the flat done file" 0 $?
git -C "$c" merge-base --is-ancestor "$(git -C "$D/github.git" rev-parse main)" HEAD && yes_ || no_ "the clone did not take GitHub main: $OUT"
[ "$(cat "$c/specs/465-x/tasks-done.md")" = "$(printf -- '# 465-x - ticked\n\n- [x] T1 one\n- [x] T240 two-four-oh\n- [x] T92 ninety-two')" ] \
  && yes_ || no_ "main's tick and the clone's not both kept, main's first: $(cat "$c/specs/465-x/tasks-done.md")"
[ -z "$(git -C "$c" diff --name-only --diff-filter=U)" ] && [ ! -e "$c/specs/465-x/archive" ] && yes_ || no_ "left unmerged, or an archive made: $(git -C "$c" status --porcelain)"
[ "$(cat "$c/specs/465-x/tasks.md")" = "$(printf -- '- [ ] T300 three hundred\n- [ ] T301 filed')" ] && yes_ || no_ "the ticks and the clone's filing not both kept: $(cat "$c/specs/465-x/tasks.md")"
}

case_35() {  # 461 T232: not yet measured
echo "35. mirror refreshes the mirror alone from GitHub main (the correctness tier's direct push), the clone left alone"
D=$(topology mirror)
( cd "$D/seed" && echo more > g && git add -A && git commit -qm upstream && git push -q "$D/github.git" HEAD:main )
before=$(git -C "$D/main/.worktrees/c" rev-parse HEAD)
OUT=$(syncmain "$D" mirror); check "mirror" 0 $?
[ "$(git -C "$D/main" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && yes_ || no_ "mirror not advanced by mirror"
[ "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" = "$before" ] && yes_ || no_ "clone was touched by mirror"
# the push that moved main starts the render too (494 T45): the tier's direct push runs no `done`, and only the next prompt rendered it
printf 'render-sync:\n\t@echo drawn >> %s\n' "$D/drawn" > "$D/main/Makefile"
OUT=$(syncmain "$D" mirror); check "mirror, the checkout holding a Makefile" 0 $?
expect_out "render-sync started in the background"
for _ in $(seq 1 300); do grep -q '^ok' "$D/main/.worktrees/.render-sync.status" 2>/dev/null && break; sleep 0.05; done
[ -s "$D/drawn" ] && yes_ || no_ "mirror started no render: $(cat "$D/main/.worktrees/.render-sync.status" 2>/dev/null)"
rm -f "$D/main/Makefile"
# a mirror that cannot fast-forward (a commit made in it by hand) fails, naming why
( cd "$D/main" && echo stray > s && git add -A && git commit -qm stray )
( cd "$D/seed" && echo again > h && git add -A && git commit -qm upstream2 && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" mirror); check "mirror refused on a diverged mirror" 1 $?
expect_out "cannot fast-forward to GitHub main"
}

case_38() {  # 463 T071: not yet measured
echo "38. the main checkout is the layout resolver's (463 T071): no CLONE_MAIN seam; the lock beside the trees (476 T56)"
# the checkout holds the common directory, every tree under .worktrees/, the registry naming the coordinator's (476 T56: the old
# shape's half, a clone whose grandparent was main, removed); the sync lock and the render runner's files under .worktrees/, no .clones/
D=$(topology layout-new)
local M; M="$D/main"
git -C "$M" worktree add -q --detach "$M/.worktrees/b1" origin/main
( cd "$D/seed" && echo more > g && git add -A && git commit -qm upstream && git push -q "$D/github.git" HEAD:main )
OUT=$(cd "$M/.worktrees/c" && CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" sync-in 2>&1); check "sync-in from the coordinator's tree" 0 $?
gh=$(git -C "$D/github.git" rev-parse main)
[ "$(git -C "$M" rev-parse HEAD)" = "$gh" ] && yes_ || no_ "the main checkout (the mirror) did not fast-forward"
[ "$(git -C "$M" rev-parse refs/remotes/origin/main)" = "$gh" ] && yes_ || no_ "the one origin/main every tree shares was not refreshed"
git -C "$M/.worktrees/c" merge-base --is-ancestor "$gh" HEAD && yes_ || no_ "the coordinator's tree did not take GitHub main"
[ -f "$M/.worktrees/.sync.lock" ] && yes_ || no_ "the sync lock is not under .worktrees/"
[ ! -e "$M/.clones" ] && yes_ || no_ "sync-in made the old shape's .clones/"
( cd "$D/seed" && echo again > h && git add -A && git commit -qm upstream2 && git push -q "$D/github.git" HEAD:main )
OUT=$(cd "$M/.worktrees/b1" && CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" mirror 2>&1); check "mirror from a builder's tree" 0 $?
[ "$(git -C "$M" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && yes_ || no_ "mirror did not advance the main checkout"
OUT=$(cd "$M" && CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" sync-in 2>&1); check "the main checkout refused" 1 $?
expect_out "this is MAIN"
# a tree outside .worktrees/ (a worktree of the checkout made elsewhere) is refused, the old shape's .clones/ with it
git -C "$M" worktree add -q --detach "$D/elsewhere" origin/main
OUT=$(cd "$D/elsewhere" && CLONE_MAIN="$M" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" sync-in 2>&1); check "a tree outside .worktrees/ refused" 1 $?
expect_out "is not a tree under $M/.worktrees/"
git -C "$M" worktree add -q --detach "$M/.clones/old" origin/main
OUT=$(cd "$M/.clones/old" && CLONE_MAIN="$M" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" sync-in 2>&1); check "a tree under the old shape's .clones/ refused" 1 $?
expect_out "is not a tree under $M/.worktrees/"
}

case_39() {  # 469 T11: 0 s with the stub; the unfixed suite's real ssh ran to the 15 s timeout here
echo "39. no fixture's git reaches the network over ssh (469 T11): an ssh remote fails at once, so the suite ends within its bound"
# 192.0.2.1 is TEST-NET-1 (RFC 5737), never routed: a real ssh hangs there (past 12 s plain, 5 s under T10's ConnectTimeout, and
# past 10 s under the correctness tier's load), so only a git that never runs ssh answers within 2 s; `timeout 15` keeps the unfixed
# suite's red case from hanging its part
local s rc secs
s=$(date +%s); OUT=$(timeout 15 git ls-remote ssh://git@192.0.2.1/t11.git 2>&1); rc=$?; secs=$(( $(date +%s) - s ))
[ "$rc" != 124 ] && [ "$secs" -le 2 ] && yes_ || no_ "an ssh remote did not fail within 2 s (rc=$rc, ${secs} s): the suite's git runs a real ssh"
expect_out "no fixture may reach the network"
}

case_40() {  # 463 T069 repair r111: not yet measured (about 4 s alone)
echo "40. a backup push the remote never answers is cut at its bound and changes nothing about the stop (463 T069, r111)"
# check-554 (2026-12-01): this suite hung 77 minutes in a backup push into a local bare repository, blocked in git-receive-pack while the
# container ran out of processes (its pids cgroup at its limit); a push GitHub never answers held a stop the same way. red before the fix:
# the push had no bound, so the stop waited on the hook below until the outer timeout cut it (rc=124)
D=$(topology bx)
# the hook says a line before it hangs: what git printed before the bound cut it is not the reason (check-601: a killed push's own
# 'send-pack: unexpected disconnect' leaked into the line in 2 of 6 runs alone, a race this line makes certain; red before the fix)
printf '#!/bin/sh\nwhile read o n r; do case "$r" in refs/heads/backup/*) echo "hook: holding the push" >&2; sleep 600 ;; esac; done\n' > "$D/github.git/hooks/pre-receive"; chmod +x "$D/github.git/hooks/pre-receive"
in_progress "$D"
s0=$(date +%s)
OUT=$(cd "$D/main/.worktrees/c" && SYNC_BACKUP_SECS=2 CI_ROUTE=DIRECT CLONE_MAIN="$D/main" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused timeout 60 "$SYNC" done 2>&1); check "a refused done whose backup push never returns ends as it would anyway" 1 $?
[ $(( $(date +%s) - s0 )) -lt 30 ] && yes_ || no_ "the stop waited $(( $(date +%s) - s0 )) s on a backup push bounded at 2 s"
expect_out "backup NOT pushed to backup/c: no answer in 2 s"
[ "$(printf '%s\n' "$OUT" | grep -c 'backup NOT')" = 1 ] && yes_ || no_ "the failure is not one line"
}

case_41() {  # 468 T74: not yet measured
echo "41. both pulls of main drop a closed task's stale stub: the clone filed the task with its stub, main withdrew it (468 T74)"
# red first (2026-12-02): plan.md merged as text, so both pulls kept the clone's unfilled stub of T67 beside main's withdrawal of it
D=$(topology stubs)
c="$D/main/.worktrees/c"
# the stub as `make task-add` writes it: the plan crate's TEMPLATE, its literals joined
stub() { python3 -c 'import re,sys; s=open(sys.argv[1]).read(); b=s[s.index("pub const TEMPLATE: &str = concat!("):]; b=b[:b.index("\"#);")+3]; print("".join(a or q for a,q in re.findall(r"r#\"(.*?)\"#|\"([^\"]*)\"", b[b.index("(")+1:], re.S)).replace("{T}", sys.argv[2]), end="")' "$HERE/../../rust/gate/crates/plan/src/plan/template.rs" "$1"; }
( cd "$D/seed" && git pull -q "$D/github.git" main && mkdir -p specs/468-x && printf '# plan\n\n### T66 six\n\nFilled.\n\n' > specs/468-x/plan.md \
  && printf -- '- [ ] T66 six\n' > specs/468-x/tasks.md && git add -A && git commit -qm feature && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in takes the feature" 0 $?
# sync-in's pull: the clone files T67 with its stub; main files it, withdraws it and archives it (its tasks.md as it was)
( cd "$c" && printf -- '- [ ] T67 seven\n' >> specs/468-x/tasks.md && stub T67 >> specs/468-x/plan.md && git commit -qam "file T67" )
grep -q '^### T67 (' "$c/specs/468-x/plan.md" && yes_ || no_ "the fixture: the clone's stub of T67"
( cd "$D/seed" && printf -- '- [x] T67 seven Withdrawn 2026-12-02: a duplicate\n' > specs/468-x/tasks-done.md && git add -A \
  && git commit -qm "withdraw T67" && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in over the clone's stub and main's withdrawal" 0 $?
expect_out "the pull's stale stubs of closed tasks dropped - specs/468-x/plan.md (T67)"
grep -q 'T67' "$c/specs/468-x/plan.md" && no_ "sync-in's pull kept T67's stale stub" || yes_
[ -z "$(git -C "$c" status --porcelain -- specs)" ] && yes_ || no_ "the stub's drop left uncommitted: $(git -C "$c" status --porcelain)"
# the push's locked pull: the same with T68, main moved between the clone's last sync and its push
( cd "$c" && printf -- '- [ ] T68 eight\n' >> specs/468-x/tasks.md && stub T68 >> specs/468-x/plan.md && git commit -qam "file T68" )
( cd "$D/seed" && git pull -q "$D/github.git" main && printf -- '- [x] T68 eight Withdrawn 2026-12-02: a duplicate\n' >> specs/468-x/tasks-done.md \
  && git commit -qam "withdraw T68" && git push -q "$D/github.git" HEAD:main )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "the push over the clone's stub (3: it merged into a file it touched)" 3 $?
p=$(git -C "$D/github.git" show main:specs/468-x/plan.md) && seen p -q 'T68' && no_ "the push's pull kept T68's stale stub on GitHub main" || yes_
}

case_42() {  # 463 T100: not yet measured
echo "42. sync-in in the coordinator's tree takes develop's tip after GitHub main; another tree takes main alone (463 T100)"
# the coordinator's tree tracks develop (the tools build from it, its builders start at it, 464 T62), and clone-sync judges it stale
# against develop's tip - so its sync must take develop, or the guard refuses what the sync cannot mend. red before T100: the sync took
# GitHub main alone, and develop's promoted commit stayed outside the tree. (476 T56: the old shape's clone, which took main alone, gone;
# a tree the registry does not name coordinator stands in for it)
D=$(topology layout-develop)
local M dv; M="$D/main"
# develop one commit past main: the correctness tier promoted work the coordinator's tree lacks
( cd "$M/.worktrees/c" && echo promoted > dv && git add dv && git commit -qm promoted && git update-ref refs/heads/develop HEAD && git checkout -q --detach HEAD~1 )
dv=$(git -C "$M" rev-parse refs/heads/develop)
OUT=$(syncmain "$D" sync-in); check "sync-in with develop ahead" 0 $?
git -C "$M/.worktrees/c" merge-base --is-ancestor "$dv" HEAD && yes_ || no_ "the coordinator's tree did not take develop's tip"
expect_out "took develop"
# a tree the registry names nothing: develop ahead of it is left alone (its sync-in takes main, never develop)
git -C "$M" worktree add -q --detach "$M/.worktrees/b1" origin/main
OUT=$(cd "$M/.worktrees/b1" && CLONE_MAIN="$M" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" sync-in 2>&1); check "another tree: sync-in with develop ahead" 0 $?
git -C "$M/.worktrees/b1" merge-base --is-ancestor "$dv" HEAD && no_ "a tree not the coordinator's took develop" || yes_
}

case_43() {  # 477 T184: not yet measured
echo "43. the prompt hook's sync-in asks every gate query of the binary there is and builds none, and times its steps (477 T184)"
# red before T184: take_develop's `layout coordinator`, the pool index's fallback and state-sync's layout queries ran with neither
# L7R_GATE_STALE_OK nor L7R_GATE_NO_BUILD, so a stale gate was rebuilt behind a build slot inside the 60 s UserPromptSubmit hook
# (2026-12-08 12:43:58Z and 12:44:58Z, 477 T180's report). The tree runs its own copy of the script, so its own gate is this logging
# wrapper; its pool walk fails under STALE_OK alone, as a stale binary's can, so the Makefile's fallback runs too
D=$(topology hook-gates)
local c real glog; c="$D/main/.worktrees/c"; glog="$D/gate-calls"
real=$(cd "$HERE/../.." && pwd)/scripts/gates/l7r-gate.sh
cat > "$c/scripts/gates/l7r-gate.sh" <<EOF
#!/usr/bin/env bash
printf '%s %s %s\n' "\${L7R_GATE_STALE_OK:--}" "\${L7R_GATE_NO_BUILD:--}" "\$*" >> "$glog"
[ "\$*" = "pool index" ] && [ -n "\${L7R_GATE_STALE_OK:-}" ] && [ -z "\${L7R_GATE_NO_BUILD:-}" ] && exit 1
exec "$real" "\$@"
EOF
awk '/^pool-index-if-stale:/{p=1;print;next} p&&/^\t/{print;next} p{exit}' "$HERE/../../Makefile" > "$c/Makefile"
( cd "$D/seed" && echo more > g && git add -A && git commit -qm upstream && git push -q "$D/github.git" HEAD:main ) && git -C "$D/main" fetch -q origin  # 494 T45: the prompt asks GitHub nothing; the ref stands as a push here leaves it
OUT=$(cd "$c" && CLONE_MAIN="$D/main" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$c/scripts/sync-with-main.sh" sync-in --background-render 2>&1)
check "the hook's sync-in" 0 $?
calls=$(grep -c . "$glog" 2>/dev/null)
[ "${calls:-0}" -ge 3 ] && yes_ || no_ "the hook's sync-in asked the gate fewer than 3 times: $(cat "$glog" 2>/dev/null)"
grep -v '^1 1 ' "$glog" >/dev/null && no_ "a gate query on the hook's path could build: $(grep -v '^1 1 ' "$glog")" || yes_
grep -q '^1 1 layout coordinator$' "$glog" && yes_ || no_ "take_develop's layout query was not asked: $(cat "$glog")"
grep -q '^1 1 pool index$' "$glog" && yes_ || no_ "the pool index was not asked: $(cat "$glog")"
# each step's seconds, beside the trees: a start line, then its end with its seconds
local steps="$D/main/.worktrees/.sync-in.steps.log"
for s in setup mirror take-main take-develop pool-index; do
  grep -Eq " step=$s [0-9]+\.[0-9]{3}s\$" "$steps" 2>/dev/null && yes_ || no_ "no seconds for step $s: $(cat "$steps" 2>/dev/null)"
done
grep -Eq ' hook end exit=0 [0-9]+\.[0-9]{3}s$' "$steps" && yes_ || no_ "no end line: $(cat "$steps" 2>/dev/null)"
# by hand the queries are as before: a fresh gate is built where it is stale
: > "$glog"
OUT=$(cd "$c" && CLONE_MAIN="$D/main" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$c/scripts/sync-with-main.sh" sync-in 2>&1)
check "a sync-in by hand" 0 $?
grep -q '^- - layout coordinator$' "$glog" && yes_ || no_ "a hand sync-in asked its layout query under the hook's no-build: $(cat "$glog")"
grep -Eq ' hand end exit=0 [0-9]+\.[0-9]{3}s$' "$steps" && yes_ || no_ "the hand run's end is not labeled hand: $(cat "$steps" 2>/dev/null)"
# the edit-time stale-base sync-in (clone_sync_hooks.rs, `--hook`, 477 T189): a hook's run too, logged as one and building nothing;
# red before T189, when that call passed no flag and its run was logged as `hand` with every query in the build-capable form
: > "$glog"; : > "$steps"
OUT=$(cd "$c" && CLONE_MAIN="$D/main" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$c/scripts/sync-with-main.sh" sync-in --hook 2>&1)
check "the edit hook's sync-in" 0 $?
grep -Eq ' step=fetch [0-9]+\.[0-9]{3}s$' "$steps" && yes_ || no_ "no seconds for the edit hook's fetch: $(cat "$steps" 2>/dev/null)"
grep -Eq ' hook end exit=0 [0-9]+\.[0-9]{3}s$' "$steps" && yes_ || no_ "the edit hook's run is not labeled hook: $(cat "$steps" 2>/dev/null)"
grep -q '^1 1 layout coordinator$' "$glog" && ! grep -v '^1 1 ' "$glog" >/dev/null && yes_ \
  || no_ "a gate query on the edit hook's path could build: $(cat "$glog")"
}

case_44() {  # 477 T188: not yet measured
echo "44. the prompt hook's sync-in takes main through take-tip with its archive's gate calls building none (477 T188)"
# red before T188: sync_in ran take-tip.sh outside built_only, so where the clone's uncommitted work sent the take there and only the
# archive conflicted, archive_merge asked `layout common` with neither L7R_GATE_STALE_OK nor L7R_GATE_NO_BUILD and `land
# --merge-archive` with STALE_OK alone - either could build the gate inside the hook's 60 s (477 T184's tier review, finding f390).
# case_36's fixture (both sides tick into one archive, the clone holding an uncommitted tasks.md), its gate case_43's logging wrapper
D=$(topology hook-take)
local c real glog; c="$D/main/.worktrees/c"; glog="$D/gate-calls"
real=$(cd "$HERE/../.." && pwd)/scripts/gates/l7r-gate.sh
split() { ( cd "$1" && scripts/gates/l7r-gate.sh plan split 461 >/dev/null ); }
( cd "$D/seed" && git pull -q "$D/github.git" main && mkdir -p specs/461-x && printf '# plan\n' > specs/461-x/plan.md \
  && printf -- '- [ ] T92 ninety-two\n- [ ] T300 three hundred\n- [ ] T240 two-four-oh\n' > specs/461-x/tasks.md \
  && printf '# 461-x - ticked\n\n- [x] T1 one\n' > specs/461-x/tasks-done.md && split . && git add -A && git commit -qm archive \
  && git push -q "$D/github.git" HEAD:main )
OUT=$(syncmain "$D" sync-in); check "sync-in takes the archive" 0 $?
( cd "$c" && printf -- '- [ ] T300 three hundred\n- [ ] T240 two-four-oh\n' > specs/461-x/tasks.md \
  && printf '# 461-x - ticked\n\n- [x] T92 ninety-two\n' > specs/461-x/tasks-done.md && split . && git add -A && git commit -qm "tick T92" )
( cd "$D/seed" && printf -- '- [ ] T92 ninety-two\n- [ ] T300 three hundred\n' > specs/461-x/tasks.md \
  && printf '# 461-x - ticked\n\n- [x] T240 two-four-oh\n' > specs/461-x/tasks-done.md && split . \
  && git add -A && git commit -qm "tick T240" && git push -q "$D/github.git" HEAD:main ) && git -C "$D/main" fetch -q origin  # 494 T45: the prompt asks GitHub nothing; the ref stands as a push here leaves it
printf -- '- [ ] T300 three hundred\n- [ ] T240 two-four-oh\n- [ ] T301 filed\n' > "$c/specs/461-x/tasks.md"
cat > "$c/scripts/gates/l7r-gate.sh" <<EOF
#!/usr/bin/env bash
printf '%s %s %s\n' "\${L7R_GATE_STALE_OK:--}" "\${L7R_GATE_NO_BUILD:--}" "\$*" >> "$glog"
exec "$real" "\$@"
EOF
OUT=$(cd "$c" && CLONE_MAIN="$D/main" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$c/scripts/sync-with-main.sh" sync-in --background-render 2>&1)
check "the hook's sync-in over the clone's tick and its uncommitted tasks.md" 0 $?
expect_out "a pull would stop on the clone's uncommitted specs/461-x/tasks.md"
git -C "$c" merge-base --is-ancestor "$(git -C "$D/github.git" rev-parse main)" HEAD && yes_ || no_ "the clone did not take GitHub main: $OUT"
[ -f "$c/specs/461-x/archive/tasks-done/003-T92-T92.md" ] && yes_ || no_ "the archive's rule did not renumber the clone's part: $(ls "$c/specs/461-x/archive/tasks-done" 2>&1)"
grep -q '^[^ ]* [^ ]* layout common$' "$glog" && grep -q '^[^ ]* [^ ]* land --merge-archive$' "$glog" && yes_ \
  || no_ "the take's archive merge did not ask the gate: $(cat "$glog" 2>/dev/null)"
grep -v '^1 1 ' "$glog" >/dev/null && no_ "a gate query on the hook's take could build: $(grep -v '^1 1 ' "$glog")" || yes_
}

case_45() {  # 477 T452: not yet measured
echo "45. under the staged tiers the coordinator's tree takes develop, never GitHub main; another tree still takes main (477 T452)"
# red before T452: the prompt hook's sync-in merged GitHub main into the coordinator's tree (7e997e81f6, 2026-12-13), an archive
# staging did not hold, and every later make file-staged stopped on it; promotion's integrate brings main, never this sync
D=$(topology staged-main)
local M c gh dv; M="$D/main"; c="$M/.worktrees/c"
( cd "$c" && printf '{\n  "hand-in-base": {\n    "state": "staged"\n  }\n}\n' > docs/settings/switches.json \
  && git add docs/settings/switches.json && git commit -qm staged && git update-ref refs/heads/develop HEAD )
( cd "$D/seed" && echo upstream > g && git add -A && git commit -qm upstream && git push -q "$D/github.git" HEAD:main )
gh=$(git -C "$D/github.git" rev-parse main)
OUT=$(syncmain "$D" sync-in); check "staged: sync-in with GitHub main ahead" 0 $?
git -C "$c" merge-base --is-ancestor "$gh" HEAD && no_ "the staged coordinator's tree took GitHub main: $OUT" || yes_
expect_out "takes develop, never GitHub main"
[ "$(git -C "$M" rev-parse HEAD)" = "$gh" ] && yes_ || no_ "the mirror was not refreshed to GitHub main"
# develop still moves it
( cd "$c" && echo promoted > dv && git add dv && git commit -qm promoted && git update-ref refs/heads/develop HEAD && git checkout -q --detach HEAD~1 )
dv=$(git -C "$M" rev-parse refs/heads/develop)
OUT=$(syncmain "$D" sync-in); check "staged: sync-in with develop ahead" 0 $?
git -C "$c" merge-base --is-ancestor "$dv" HEAD && yes_ || no_ "the staged coordinator's tree did not take develop's tip: $OUT"
# a tree the registry does not name the coordinator's still takes main
git -C "$M" worktree add -q --detach "$M/.worktrees/b1" "$gh~1"
OUT=$(cd "$M/.worktrees/b1" && CLONE_MAIN="$M" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" sync-in 2>&1); check "staged: another tree's sync-in" 0 $?
git -C "$M/.worktrees/b1" merge-base --is-ancestor "$gh" HEAD && yes_ || no_ "a tree not the coordinator's did not take GitHub main: $OUT"
}

# a remote that HANGS (494 T45): an ssh origin whose ssh marks that it was asked, then answers nothing for <seconds> and marks its end
hangs() { # <topology dir> <seconds>: exports the stub for the case's own runs; $1/asked and $1/ended are its marks
  git -C "$1/main" remote set-url origin ssh://git@example.invalid/hangs.git
  HANG="t45_hang() { echo asked >> '$1/asked'; sleep $2; echo ended >> '$1/ended'; return 255; }; t45_hang"
}
hung() { # <topology dir> <tree> args: the script in that tree over the hanging remote, by name and by URL
  local d=$1 t=$2; shift 2
  ( cd "$t" && GIT_SSH_COMMAND="$HANG" CLONE_MAIN="$d/main" CLONE_GITHUB=ssh://git@example.invalid/hangs.git GITHUB_TOKEN=unused "$SYNC" "$@" 2>&1 )
}
staged_c() { # <topology dir>: the coordinator's tree at the staged tiers, develop at its HEAD
  ( cd "$1/main/.worktrees/c" && printf '{\n  "hand-in-base": {\n    "state": "staged"\n  }\n}\n' > docs/settings/switches.json \
    && git add docs/settings/switches.json && git commit -qm staged && git update-ref refs/heads/develop HEAD )
}

case_46() {  # 494 T45: not yet measured
echo "46. a hook's sync-in in the staged coordinator's tree asks GitHub nothing, so a remote that hangs holds no prompt (494 T45)"
# red before T45: step fetch asked origin with no bound (2026-12-18T23:41:46Z, 59.2 s; 2026-12-19T00:52:34Z, never ended), past the
# prompt hook's 60 s. No clock here: the stub marks that it was asked
D=$(topology hang-staged)
local M c dv pushed f; M="$D/main"; c="$M/.worktrees/c"
staged_c "$D"; hangs "$D" 5
# develop is ahead, and a push from this machine moved origin/main past the mirror: both are taken from the refs at hand
( cd "$c" && echo promoted > dv && git add dv && git commit -qm promoted && git update-ref refs/heads/develop HEAD && git checkout -q --detach HEAD~1 )
dv=$(git -C "$M" rev-parse refs/heads/develop)
pushed=$(git -C "$M" commit-tree -p refs/remotes/origin/main -m pushed "refs/remotes/origin/main^{tree}")
git -C "$M" update-ref refs/remotes/origin/main "$pushed"
OUT=$(hung "$D" "$c" sync-in --background-render); check "staged: the prompt's sync-in, the remote hanging" 0 $?
git -C "$c" merge-base --is-ancestor "$dv" HEAD && yes_ || no_ "the tree did not take develop's tip: $OUT"
[ "$(git -C "$M" rev-parse HEAD)" = "$pushed" ] && yes_ || no_ "the mirror did not follow the origin/main a push here moved: $OUT"
expect_out "clone synced with develop"
OUT=$(hung "$D" "$c" sync-in --mirror-only --background-render); check "staged: a mid-task prompt, the remote hanging" 0 $?
OUT=$(hung "$D" "$c" sync-in --hook); check "staged: the edit hook's sync-in, the remote hanging" 0 $?
[ ! -e "$D/asked" ] && yes_ || no_ "a hook's sync-in in the staged coordinator's tree asked GitHub: $(wc -l < "$D/asked") time(s)"
# a commit made in the mirror by hand is still refused, from the refs at hand
( cd "$M" && echo stray > s && git add -A && git commit -qm stray )
OUT=$(hung "$D" "$c" sync-in --background-render); check "staged: a hand commit in the mirror is refused" 1 $?
expect_out "AHEAD of GitHub main"
}

case_47() {  # 494 T45: not yet measured
echo "47. a tree that takes main: its prompt asks GitHub nothing, its edit hook cuts a fetch that hangs and goes on, a hand run waits (494 T45)"
D=$(topology hang-main)
local M c have; M="$D/main"; c="$M/.worktrees/c"
hangs "$D" 20
have=$(git -C "$M" commit-tree -p refs/remotes/origin/main -m have "refs/remotes/origin/main^{tree}")
git -C "$M" update-ref refs/remotes/origin/main "$have"
OUT=$(hung "$D" "$c" sync-in --mirror-only --background-render); check "a mid-task prompt, the remote hanging" 0 $?
OUT=$(hung "$D" "$c" sync-in --background-render); check "a prompt's sync-in, the remote hanging" 0 $?
[ ! -e "$D/asked" ] && yes_ || no_ "a prompt asked GitHub $(wc -l < "$D/asked") time(s)"
git -C "$c" merge-base --is-ancestor "$have" HEAD && yes_ || no_ "the prompt did not take the origin/main at hand: $OUT"
have=$(git -C "$M" commit-tree -p "$have" -m have2 "$have^{tree}"); git -C "$M" update-ref refs/remotes/origin/main "$have"
OUT=$(SYNC_FETCH_SECS=3 hung "$D" "$c" sync-in --hook); check "the edit hook's sync-in, the remote hanging" 0 $?
[ "$(wc -l < "$D/asked" 2>/dev/null)" = 1 ] && yes_ || no_ "GitHub was asked $(wc -l < "$D/asked" 2>/dev/null) time(s), not once"
[ ! -e "$D/ended" ] && yes_ || no_ "the fetch was waited for to its end, not cut at SYNC_FETCH_SECS"
[ "$(grep -c '^sync-with-main: NOTE - GitHub main was not fetched (no answer in 3 s' <<<"$OUT")" = 1 ] && yes_ || no_ "the cut fetch was not said in one line: $OUT"
git -C "$c" merge-base --is-ancestor "$have" HEAD && yes_ || no_ "the tree did not take the origin/main it had: $OUT"
[ "$(git -C "$M" rev-parse HEAD)" = "$have" ] && yes_ || no_ "the mirror did not take the origin/main it had: $OUT"
# by hand the fetch has its full wait, and its failure stops the run
rm -f "$D/asked" "$D/ended"; hangs "$D" 4
OUT=$(SYNC_FETCH_SECS=1 hung "$D" "$c" sync-in); check "a hand sync-in, the remote failing after 4 s" 1 $?
[ -e "$D/ended" ] && yes_ || no_ "a hand run's fetch was cut"
expect_out "cannot fetch GitHub main"
}

case_48() {  # 494 T45: not yet measured
echo "48. a push to GitHub from elsewhere, which the staged prompt no longer sees, is met by the landing's own fetch (494 T45)"
D=$(topology elsewhere)
local M c l gh; M="$D/main"; c="$M/.worktrees/c"; l="$M/.worktrees/lane"
staged_c "$D"
( cd "$D/seed" && echo elsewhere > g && git add -A && git commit -qm elsewhere && git push -q "$D/github.git" HEAD:main )
gh=$(git -C "$D/github.git" rev-parse main)
OUT=$(syncmain "$D" sync-in --background-render); check "the staged prompt, main moved elsewhere" 0 $?
[ "$(git -C "$M" rev-parse refs/remotes/origin/main)" != "$gh" ] && yes_ || no_ "the staged prompt fetched GitHub main"
git -C "$M" worktree add -q --detach "$l" origin/main
( cd "$l" && echo landed > note.md && git add -A && git commit -qm "landed" )
OUT=$(cd "$l" && CI_ROUTE=DIRECT CI_MERGE=false CLONE_MAIN="$M" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused "$SYNC" push 2>&1); check "the landing's push over it" 0 $?
git -C "$D/github.git" merge-base --is-ancestor "$gh" main && git -C "$D/github.git" cat-file -e main:note.md && yes_ || no_ "GitHub main does not hold both pushes: $OUT"
[ "$(git -C "$M" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && yes_ || no_ "the mirror did not follow the landing"
}

# GUARD_EDIT_OK: feature 375 amendment 4 (FR-022) - THE CASES RUN IN PARALLEL PARTS. This suite is held to the whole scripts
# tree (feature 172: its push path reaches scripts at run time), so every script change re-runs it, and at 202-230 s it was
# the long pole of a parallel hooks-test (specs/375-enforced-wave-process/research.md R3). Each case builds its own fixture
# (checked when the cases became functions: no case reads a variable another sets), so they are dealt into SYNC_PARTS parts,
# longest first onto the lightest part (the times are the measured ones beside each case; a new case without one counts
# 10 s), each part a subshell with its own $T, HOME and guard log. Every check still runs and is counted; a part that ends
# before a case reports fails the suite and names the case. SYNC_PARTS=1 runs them one after another, as before.
CASES=(case_01 case_02 case_03 case_04 case_05 case_06 case_07 case_08 case_09 case_10 case_11 case_11b case_11c case_11d case_12 case_14 case_15 case_16 case_17 case_18 case_19 case_20 case_21 case_22 case_23 case_24 case_25 case_26 case_27 case_27b case_28 case_29 case_30 case_31 case_32 case_33 case_34 case_35 case_36 case_37 case_38 case_39 case_40 case_41 case_42 case_43 case_44 case_45 case_46 case_47 case_48)
declare -A WEIGHT=([case_01]=1 [case_02]=1 [case_03]=1 [case_04]=1 [case_05]=1 [case_06]=1 [case_07]=1 [case_08]=1 [case_09]=1 [case_10]=1 [case_11]=1 [case_11b]=1 [case_11c]=2 [case_11d]=3 [case_12]=1 [case_13]=1 [case_14]=1 [case_15]=2 [case_16]=1 [case_17]=2 [case_18]=1 [case_19]=1 [case_20]=1 [case_21]=2 [case_22]=1 [case_23]=1 [case_24]=1 [case_25]=1 [case_26]=1 [case_27]=1 [case_27b]=1 [case_28]=1 [case_29]=1 [case_30]=1 [case_31]=2 [case_32]=2 [case_33]=1 [case_34]=1 [case_38]=2 [case_39]=1 [case_40]=4)  # seconds, each case alone less the suite's start and template (about 0.85 s), measured 2026-11-19 (feature 449 T205; case_17 6.6 s before its lock holder was killed whole)
# SYNC_CASES="case_11 case_17" runs only those cases - to time one case where it lives (feature 383 amendment 3, plan D27); the
# runner itself is tests/hooks/parts.sh since amendment 4 (plan D28), shared by every split suite
[ -n "${SYNC_CASES:-}" ] && PARTS_CASES=$SYNC_CASES
SYNC_PARTS=${SYNC_PARTS:-8}  # 8, not 4: with the measured weights and case_11 split, 36.2 -> 17.9 s (6 parts: 24.3 s), 2026-10-17 at load 8
# THE TREE'S OWN GATE (464 T135, repair r76): take-tip runs `l7r-gate land --merge-archive` (464 T133) under L7R_GATE_STALE_OK=1, which
# runs whatever binary the target holds - run by itself, the suite met a build older than T133 (`land` printed its usage; case_36's five
# checks red). `make hooks-test` names the run's fresh build (L7R_GATE_FRESH); a suite run alone names this tree's the same way, built
# here where stale, and fails closed where it does not build
if [ -z "${L7R_GATE_FRESH:-}" ]; then
  L7R_GATE_FRESH=$(L7R_GATE_PRINT_FRESH=1 "$HERE/../../scripts/gates/l7r-gate.sh" </dev/null) \
    || { echo "FAIL  this tree's l7r-gate does not build, so take-tip's land --merge-archive cannot be tested"; exit 1; }
  export L7R_GATE_FRESH
fi
# the template every topology copies (T106), in the suite's own $T: each part reassigns T, so the path is fixed here, before them
TEMPLATE=$T/.template; template_build "$TEMPLATE"
# shellcheck source=/dev/null
source "$HERE/parts.sh"
run_parts "$SYNC_PARTS"

echo "-----"
if [ "$FAIL" -eq 0 ]; then echo "all sync-with-main tests passed ($PASS checks)"; exit 0; else echo "SOME TESTS FAILED ($FAIL)"; exit 1; fi

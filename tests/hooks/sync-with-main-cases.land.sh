# sync-with-main-cases.land.sh - the push's cases of test-sync-with-main.sh (its fixture, helpers and runner are there): the routes, a
# feature in progress, the gates at the push, the landing cohort, the backup branch. Sourced, never run. One case: SYNC_CASES="case_05".

case_05() {  # 4 s measured 2026-10-11
echo "4. DIRECT route: a docs-only delta pushes straight to GitHub main, no build, mirror follows"
# Asserts GLYPH_CHECK_HOURLY.landing_due.
D=$(topology d)
( cd "$D/main/.worktrees/c" && echo docs > note.md && git add -A && git commit -qm docs )
# GUARD_EDIT_OK: feature 375 amendment 9, D55 - a clean push ends the landing: review-gate.sh's glyph-landing mark is removed
# GUARD_EDIT_OK: S1336 - its own mark alone: another feature's, in the git common directory every tree shares, stays
echo '{"feature": "", "at": 1}' > "$(common "$D/main/.worktrees/c")/glyph-landing"
echo '{"feature": "900-x", "at": 1}' > "$(common "$D/main/.worktrees/c")/glyph-landing-900-x"
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "direct push" 0 $?
[ ! -f "$(common "$D/main/.worktrees/c")/glyph-landing" ] && PASS=$((PASS+1)) || { echo "FAIL  a clean push left the glyph-landing mark"; FAIL=$((FAIL+1)); }
[ -f "$(common "$D/main/.worktrees/c")/glyph-landing-900-x" ] && PASS=$((PASS+1)) || { echo "FAIL  a clean push ended another feature's landing"; FAIL=$((FAIL+1)); }
[ "$(git -C "$D/github.git" rev-parse main)" = "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && PASS=$((PASS+1)) || { echo "FAIL  GitHub main did not receive the direct push"; FAIL=$((FAIL+1)); }
[ "$(git -C "$D/main" rev-parse HEAD)" = "$(git -C "$D/github.git" rev-parse main)" ] && PASS=$((PASS+1)) || { echo "FAIL  mirror did not follow"; FAIL=$((FAIL+1)); }
expect_out "route DIRECT"
}

case_06() {  # 7 s measured 2026-10-11
echo "5. GATED route, refused: nothing lands, the work stays in the clone"
# Asserts PAID_CI_RUN_CONDITIONS.route_by_delta.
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
# Asserts PAID_CI_RUN_CONDITIONS.undecided_refused.
D=$(topology gl)
( cd "$D/main/.worktrees/c" && printf 'ci-status:\n\t@echo GATED-LOCAL\nwork-budget-review:\n\t@true\n' > Makefile && echo 'def a(): return 5' > pool/x/a.py && git add -A && git commit -qm engine ); stamp_hooks "$D"; start "$D" T02
OUT=$(syncmain "$D" push); check "an unknown route refuses the push" 1 $?
expect_out "could not decide the route"
}

case_10() {  # 8 s measured 2026-10-11
echo "7c. THE SEAMS ARE IGNORED IN A REAL-SHAPED TREE (feature 132): CI_ROUTE=DIRECT cannot skip the gated route"
# Asserts PAID_CI_RUN_CONDITIONS.route_by_delta.
D=$(topology gs)
( cd "$D/main/.worktrees/c" && printf 'ci-status:\n\t@false\nwork-budget-review:\n\t@true\n' > Makefile && echo 'def a(): return 6' > pool/x/a.py && git add -A && git commit -qm engine ); stamp_hooks "$D"
OUT=$(CI_ROUTE=DIRECT CI_MERGE="true" syncmain "$D" push); check "a real-shaped tree with CI_ROUTE=DIRECT does not push" 1 $?
expect_out "could not decide the route"
[ "$(git -C "$D/github.git" rev-parse main)" != "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && PASS=$((PASS+1)) || { echo "FAIL  the seam bypassed the gated route"; FAIL=$((FAIL+1)); }
}

case_11() {  # 6 s measured 2026-11-07 (66 s on 2026-10-11 before the first split; case_11d split off on 2026-11-07)
echo "7d. A FEATURE IN PROGRESS LANDS NOTHING (feature 133): open tasks refuse both routes; the spec directory alone is the one exception"
D=$(topology fp)
( cd "$D/main/.worktrees/c" && mkdir -p specs/open/features/140-x && printf -- '- [ ] T01 open\n' > specs/open/features/140-x/tasks.md && task_files specs/open/features/140-x && printf -- '**Status**: APPROVED by `spec-fidelity` - round 1 verdict FAITHFUL\n' > specs/open/features/140-x/spec.md && echo docs > note.md && git add -A && git commit -qm "feature plus docs" )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "STAYS QUIET: open tasks nobody has started hold nothing (405 T32) -> lands" 0 $?
( cd "$D/main/.worktrees/c" && echo docs-b > note.md && printf -- '- [ ] T01 open\n- [ ] T02 filed\n' > specs/open/features/140-x/tasks.md && task_files specs/open/features/140-x && git add -A && git commit -qm "the task's work" ); start "$D"
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: the task being worked + an unrelated file -> refused on the DIRECT route" 1 $?
expect_out "IN PROGRESS"
expect_out "note.md"
[ "$(git -C "$D/github.git" rev-parse main)" != "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && PASS=$((PASS+1)) || { echo "FAIL  a feature in progress landed"; FAIL=$((FAIL+1)); }
}

case_11s() {
echo "7d. A STARTED STANDALONE TASK HOLDS A PUSH AS A FEATURE'S DOES (498 T35): their home has no tasks.md"
# Asserts LANDING_TAKES_FINISHED_WORK.active_task_holds.
D=$(topology fs)
( cd "$D/main/.worktrees/c" && mkdir -p specs/open/standalone-tasks && printf -- '---\nid: S2\ntitle: open\n---\n' > specs/open/standalone-tasks/S2.md && echo docs > note.md && git add -A && git commit -qm "the task's work" ); start "$D" S2 standalone-tasks
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: a started standalone task + an unrelated file -> refused" 1 $?
expect_out "IN PROGRESS"
expect_out "S2"
}

case_11d() {  # split from case_11 (feature 444 T36, measured 2026-11-07: its nine pushes in a row, 19.2 s, were the suite's long pole)
echo "7d (cont). the spec directory alone, then the pointer, the plan gate and the GATED route"
D=$(topology fq)
( cd "$D/main/.worktrees/c" && mkdir -p specs/open/features/140-x && printf -- '- [ ] T01 open\n' > specs/open/features/140-x/tasks.md && task_files specs/open/features/140-x && printf -- '**Status**: APPROVED by `spec-fidelity` - round 1 verdict FAITHFUL\n' > specs/open/features/140-x/spec.md && git add -A && git commit -qm "the claim" ); start "$D"
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "the spec directory ALONE (the number claim) is allowed" 0 $?
expect_out "the claim), allowed"
( cd "$D/main/.worktrees/c" && echo docs > note.md && git add -A && git commit -qm docs )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "a later docs push from the same clone: the delta no longer touches the spec dir -> the pointer decides" 0 $?
( cd "$D/main/.worktrees/c" && mkdir -p .tooling && echo '{"feature_directory": "specs/open/features/140-x"}' > .tooling/feature.json && echo more > note.md && git add -A && git commit -qm docs2 )
# feature 451 T254's plan review, round 2: this clone's own started task holds its push whatever the push carries (405 T32 D4 kept)
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: the pointer names a feature with open tasks -> refused even for docs" 1 $?
# the builder's review tier, the process this case was written for (461 T173; pinned as 462 T595 pinned test-plan-gate.sh):
# past it the plan gate owes nothing of a tick
( cd "$D/main/.worktrees/c" && printf -- '- [x] T01 done\n' > specs/open/features/140-x/tasks.md && task_files specs/open/features/140-x && printf '# report\n' > specs/open/features/140-x/report.md \
  && mkdir -p docs/settings && printf '{"review-tier": {"state": "builder"}}\n' > docs/settings/switches.json && git add -A && git commit -qm done )
# GUARD_EDIT_OK: feature 243 - a ticked feature now also owes its plan review at the push, so this finished
# feature proves the plan gate is WIRED into the push (refused without the record) before it lands with one.
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: ticked tasks with no plan review -> refused (feature 243)" 1 $?
expect_out "PLAN GATE"
( cd "$D/main/.worktrees/c" && printf '# plan\n' > specs/open/features/140-x/plan.md \
  && reviewed specs/open/features/140-x \
  && settled && git add -A && git commit -qm "the plan, reviewed" )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "STAYS QUIET: every task ticked and the plan reviewed -> the docs land" 0 $?
( cd "$D/main/.worktrees/c" && reopened && echo 'def a(): return 9' > pool/x/a.py && printf -- '- [x] T01 done\n- [ ] T02 the GM accepts\n' > specs/open/features/140-x/tasks.md && task_files specs/open/features/140-x && printf '# report\n' > specs/open/features/140-x/report.md && git add -A && git commit -qm engine ); stamp_hooks "$D"; start "$D" T02
OUT=$(CI_ROUTE=GATED CI_MERGE="echo SKIP-VERIFIED > $(gitdir "$D/main/.worktrees/c")/ci-verdict" syncmain "$D" push); check "IT FIRES on the GATED route too, before ci-merge is even consulted" 1 $?
expect_out "IN PROGRESS"
}

case_11m() {  # case_11d's first part with the feature in the new layout (498 T05)
echo "7d (cont). a feature in specs/open/features/: its directory alone lands, its open tasks hold the push"
D=$(topology fm)
( cd "$D/main/.worktrees/c" && mkdir -p specs/open/features/140-x && printf -- '- [ ] T01 open\n' > specs/open/features/140-x/tasks.md && task_files specs/open/features/140-x && printf -- '**Status**: APPROVED by `spec-fidelity` - round 1 verdict FAITHFUL\n' > specs/open/features/140-x/spec.md && git add -A && git commit -qm "the claim" ); start "$D"
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "the moved feature's directory ALONE is allowed" 0 $?
expect_out "the claim), allowed"
( cd "$D/main/.worktrees/c" && mkdir -p .tooling && echo '{"feature_directory": "specs/open/features/140-x"}' > .tooling/feature.json && echo docs > note.md && git add -A && git commit -qm docs )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: a pointer from before the move still names the feature -> refused" 1 $?
expect_out "specs/open/features/140-x"
( cd "$D/main/.worktrees/c" && rm .tooling/feature.json && printf -- '- [ ] T01 open\n- [ ] T02 filed\n' > specs/open/features/140-x/tasks.md && task_files specs/open/features/140-x && git add -A && git commit -qm "the task's work" )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: the task being worked + an unrelated file -> refused" 1 $?
expect_out "note.md"
}

case_11b() {  # split from case_11 (feature 383 amendment 3, plan D27): its 17 pushes in a row were the suite's long pole
# feature 330 (FR-002): ONE state rule with `make open-features` - a feature its status line closes is not in progress,
# though a box is unticked; the same open box under a status that does not close it is still refused
D=$(topology fr)
( cd "$D/main/.worktrees/c" && mkdir -p specs/open/features/140-x && printf -- '- [x] T01 done\n- [ ] T02 the report\n' > specs/open/features/140-x/tasks.md && task_files specs/open/features/140-x && printf '# report\n' > specs/open/features/140-x/report.md \
  && printf -- '# Feature Specification: x\n\n**Status**: Done (2026-10-08): landed in abc1234; only the report was left unticked\n\n## Review history\n- spec-fidelity round 1: FAITHFUL\n' > specs/open/features/140-x/spec.md \
  && printf '# plan\n' > specs/open/features/140-x/plan.md \
  && reviewed specs/open/features/140-x \
  && settled && echo docs > note.md && git add -A && git commit -qm "closed by its status line" ); start "$D" T02
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "STAYS QUIET: an open box under a closing status line (Done) -> lands" 0 $?
( cd "$D/main/.worktrees/c" && reopened && printf -- '# Feature Specification: x\n\n**Status**: Implemented, mostly\n' > specs/open/features/140-x/spec.md && echo more > note.md && git add -A && git commit -qm "not closed" )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: the same open box under a status that closes nothing -> refused" 1 $?
expect_out "IN PROGRESS"
# plan review round 4: the closing-status exemption must not change how boxes are READ - an indented open task, or a
# ticked task whose indented research box is open, is still in progress under a status that closes nothing
( cd "$D/main/.worktrees/c" && printf -- '## Phase 1\n  - [ ] T01 indented and open\n  - [ ] T02 indented and open\n' > specs/open/features/140-x/tasks.md && task_files specs/open/features/140-x && echo m3 > note.md && git add -A && git commit -qm indented ); start "$D" T01
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: indented open tasks -> refused" 1 $?
( cd "$D/main/.worktrees/c" && printf -- '- [x] T01 done\n      - [ ] research pass\n' > specs/open/features/140-x/tasks.md && task_files specs/open/features/140-x && printf '# report\n' > specs/open/features/140-x/report.md && echo m4 > note.md && git add -A && git commit -qm research-box )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: a ticked task with an open indented research box -> refused" 1 $?
}

case_11c() {  # split from case_11 (plan D27); its first commit writes every file the checks read, so a fresh topology serves
D=$(topology ft)
# feature 405 T32 (D4; the GM 2026-10-20, no Lands open line): only the task being worked holds a landing - a box nobody has
# started holds nothing, marked or not; the active task holds, a [lands-open] mark on it changing nothing; the GM-review box never
( cd "$D/main/.worktrees/c" && mkdir -p specs/open/features/140-x && printf -- '- [x] T01 done\n- [ ] T99 later batches [lands-open]\n- [ ] T98 not started\n' > specs/open/features/140-x/tasks.md && task_files specs/open/features/140-x && printf '# report\n' > specs/open/features/140-x/report.md \
  && printf -- '# Feature Specification: x\n\n**Status**: In progress - batch 2 next\n\n**Owed at**: now\n\n## Review history\n- spec-fidelity round 1: FAITHFUL\n' > specs/open/features/140-x/spec.md \
  && printf '# plan\n' > specs/open/features/140-x/plan.md \
  && reviewed specs/open/features/140-x \
  && echo m5 > note.md && git add -A && git commit -qm unstarted )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "STAYS QUIET: only boxes nobody has started open -> lands" 0 $?
( cd "$D/main/.worktrees/c" && printf -- '- [ ] T01 open\n- [ ] T99 later batches [lands-open]\n' > specs/open/features/140-x/tasks.md && task_files specs/open/features/140-x && echo m6 > note.md && git add -A && git commit -qm "the task being worked" ); start "$D" T01
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: the active task open -> refused" 1 $?
expect_out "holds: T01 [touches: none] open"
expect_out "make builder-done F=140 T=T01"
case "$OUT" in *"conflict-markers:"*) no_ "the holding rule ran after l7r-gate push-checks (405 T34: cheap questions first)" ;; *) yes_ ;; esac
# 451 T479: the ticks are the landed feature's alone, the one make land names in SPECIFY_FEATURE beside them: another feature's
# landing of a task of the same id, or ticks naming no feature, leave this one's started T01 holding
OUT=$(L7R_LAND_TICKS="T01" SPECIFY_FEATURE="141-z" CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: another feature's landing of a task of the same id exempts none of this one's hold (451 T479) -> refused" 1 $?
expect_out "holds: T01 [touches: none] open"
OUT=$(unset SPECIFY_FEATURE; L7R_LAND_TICKS="T01" CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: ticks naming no feature exempt nothing (451 T479) -> refused" 1 $?
OUT=$(L7R_LAND_TICKS="T01" SPECIFY_FEATURE="140-x" CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "STAYS QUIET: make land names the task it ticks -> lands" 0 $?
# feature 451 T101: a landing of another task than the active one is held, unless make land ruled it ready beside it (started, its
# plan section CLEAR, its files its own) and said so in L7R_LAND_READY - the push asks the hold again, so it reads that ruling
( cd "$D/main/.worktrees/c" && echo m6b > note.md && echo "another task's report line" >> specs/open/features/140-x/report.md && git add -A && git commit -qm "another task's landing" )
OUT=$(L7R_LAND_TICKS="T99" CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: a landing of another task than the active one -> refused" 1 $?
expect_out "holds: T01 [touches: none] open"
# 451 T432: the ruling exempts the landed feature's hold alone, the one make land names to the push in SPECIFY_FEATURE
OUT=$(L7R_LAND_TICKS="T99" L7R_LAND_READY="T99" SPECIFY_FEATURE="141-z" CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: a landing ruled ready for another feature exempts none of this one's hold (451 T432) -> refused" 1 $?
OUT=$(L7R_LAND_TICKS="T99" L7R_LAND_READY="T99" SPECIFY_FEATURE="140-x" CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "STAYS QUIET: make land ruled its task ready beside the active one (451 T101) -> lands" 0 $?
( cd "$D/main/.worktrees/c" && printf -- '- [x] T01 done\n- [ ] T02 being worked [lands-open]\n' > specs/open/features/140-x/tasks.md && task_files specs/open/features/140-x && echo m7 > note.md && git add -A && git commit -qm "a mark on the active task" ); start "$D" T02
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: a [lands-open] mark is text - the active task still holds" 1 $?
( cd "$D/main/.worktrees/c" && printf -- '- [x] T01 done\n- [x] T02 done\n- [ ] GM review (make gm-reviewed F=140) [lands-open]\n' > specs/open/features/140-x/tasks.md && task_files specs/open/features/140-x \
  && echo '{"finding": "a map to look at"}' > specs/open/features/140-x/gm-review.jsonl && echo m8 > note.md && git add -A && git commit -qm "the GM's box" )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "STAYS QUIET: the GM-review box never holds -> lands" 0 $?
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

case_18() {  # 4 s measured 2026-10-11
echo "11b. SYNC_BACKUP=off (land-tooling's worktree) backs nothing up, even on a refused stop"
# Asserts UNLANDED_WORK_BACKED_UP.off_in_tool_trees.
D=$(topology bkoff)
in_progress "$D"
OUT=$(CI_ROUTE=DIRECT SYNC_BACKUP=off syncmain "$D" done); check "a refused done keeps its exit code with the backup off" 1 $?
[ -z "$(git -C "$D/github.git" for-each-ref --format='%(refname)' refs/heads/backup/)" ] && yes_ || no_ "a backup branch was pushed with SYNC_BACKUP=off"
}

case_19() {  # 10 s measured 2026-10-11
echo "11. a REFUSED stop backs the clone's HEAD up to backup/<clone-name>, and nothing else (feature 321, SC-001, SC-002)"
# Asserts UNLANDED_WORK_BACKED_UP.backed_up_at_stop.
# Asserts UNLANDED_WORK_BACKED_UP.remote_branch_only.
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
# Asserts UNLANDED_WORK_BACKED_UP.fast_forward_only.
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
# Asserts UNLANDED_WORK_BACKED_UP.failure_is_one_line.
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
# Asserts SYNC_IN_LOCK_BOUNDED.render_detached.
# Asserts SYNC_IN_LOCK_BOUNDED.push_refreshes_checkout.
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
# Asserts UNLANDED_WORK_BACKED_UP.deleted_once_on_main.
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

case_24() {  # 9 s measured 2026-10-11
echo "16. an open feature with no **Affects** tag, or an unknown one, is refused at the push, a specs/-only DIRECT one included (the GM, 2026-10-10)"
D=$(topology ow)
( cd "$D/main/.worktrees/c" && mkdir -p specs/open/features/400-x .tooling && cp "$HERE/../../.tooling/affects.json" .tooling/ \
  && printf -- '# Feature Specification: x\n\n**Status**: Filed - deferred work\n\n**Approved**: the GM, 2026-10-10, "file the x feature"\n' > specs/open/features/400-x/spec.md && git add -A && git commit -qm "filed, no tag" )
# (the approval line, feature 377: spec-lint's check 6 asks it of every feature from 377 on; this case is about tags)
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: a filed spec with no tag -> refused" 1 $?
expect_out "**Affects**: hamlet, magistracy"
( cd "$D/main/.worktrees/c" && printf -- '\n**Affects**: towns\n' >> specs/open/features/400-x/spec.md && git add -A && git commit -qm "a typo" )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: an unknown tag -> refused" 1 $?
expect_out "unknown: towns"
# GUARD_EDIT_OK: fixing a fixture the tier placeholders (380-382) made wrong - a town-only open feature is now refused
# outside the town placeholder, so the known-tags case is owed now; nothing loosened.
( cd "$D/main/.worktrees/c" && sed -i 's/^\*\*Affects\*\*: towns$/**Affects**: hamlet, town/' specs/open/features/400-x/spec.md && git add -A && git commit -qm "tagged" )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "STAYS QUIET: the same spec with known tags -> lands" 0 $?
}

case_25() {  # 8 s measured 2026-10-11
echo "17. a check's pass with no row in the review ledger is refused at the push, with the row to add (feature 371)"
# Asserts CHECK_PASS_OWES_LEDGER_ROW.push_refuses.
D=$(topology lo)
( cd "$D/main/.worktrees/c" && mkdir -p docs/settings .tooling/logs/review-ledger && printf '# ledger\n\n## Review checks, measured (feature 294 on)\n\n| date | check | subject | verdict | finding | class | author missed? | acted on | wall | tokens |\n|---|---|---|---|---|---|---|---|---|---|\n' > .tooling/logs/review-ledger/2026-10.md \
  && echo docs > note.md && git add -A && git commit -qm "a ledger" )
printf '%s\n' '{"date": "2026-10-10", "check": "glyph-check", "subject": "copse", "agent": "a1", "wall": "80 s", "tokens": "244k in (199k cached) / 7.8k out"}' > "$(common "$D/main/.worktrees/c")/check-passes.jsonl"
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: a logged pass with no row -> refused" 1 $?
expect_out "| 2026-10-10 | glyph-check | copse | ? |"
# Asserts FEATURE_CLOSES_WITH_REPORT.push_escape.
OUT=$(LEDGER_ROWS_OK="a fixture's escape with its reason" CLOSE_OK="exempt" CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: a CLOSE_OK under the reason floor -> refused, not ignored" 1 $?
expect_out "CLOSE_OK needs a REASON"
OUT=$(LEDGER_ROWS_OK="a fixture's escape with its reason" CLOSE_OK="its report is carried" CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "both escapes with a reason land" 0 $?
( cd "$D/main/.worktrees/c" && printf '| 2026-10-10 | glyph-check | copse | PASS | caught nothing | nothing | - | nothing | 80 s | 244k in (199k cached) / 7.8k out |\n' >> .tooling/logs/review-ledger/2026-10.md && echo more > note.md && git add -A && git commit -qm "the row" )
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

case_32() {  # 2 s
echo "Z3. the push refuses an unfinished carry-over with the command that finishes it (451 T292)"
# Asserts UNFINISHED_CARRY_LANDS_NOTHING.asked_first.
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

case_40() {  # 463 T069 repair r111: not yet measured (about 4 s alone)
echo "40. a backup push the remote never answers is cut at its bound and changes nothing about the stop (463 T069, r111)"
# Asserts UNLANDED_WORK_BACKED_UP.failure_is_one_line.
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

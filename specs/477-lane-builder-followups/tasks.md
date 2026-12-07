# Tasks - feature 477, the lane and builder follow-ups: what features 468 and 470 leave open, and the findings on their changes

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-06); features 468's and 470's `tasks.md` and `plan.md`, which the moved tasks come from. This feature's spec is `spec.md`.

**Moved from 470 on 2026-12-06**: 1 box, 470 T86, under the id `make task-add` gave it here. It names its 470 id, `(470 T86)`, first after its own id; its plan section moved whole into this feature's `plan.md` under the new id; its 470 box ticked with the pointer `moved to 477 T<n>`. **A bare `T<n>` in a moved line or section means the task of that number in the feature it moved from**; this feature's own tasks are its boxes' ids, `477 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` - to the task it meant (`after 470 T59`).

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their
tests, `scripts/hooks/*.sh`, the root `Makefile`; `guard_file_hooks.rs`'s `named`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T01 (470 T86) T59's measurement: the coordinator's cost per closed task before and after the handover-at rule (200k GUESS knob), cut at the handovers logged in <git common dir>/l7r-handover/log.jsonl; needs live sessions after 470 T59 lands - the task line's 'measured by', not done in its build
      research: rendering
- [ ] T31 a snapshot batch whose red is the base's (477 T30's base_red, rust/gate/crates/lane/src/runner/run/snapshot/red.rs) still lands nothing: its changes wait on the main-<tip> repair (snapshot.rs quiet) rather than land past a red origin/main already carries; landing them needs the gate to excuse a red the base shows in the same units, as 464 T150 excuses base lint debt (lane-253: 3 changes held 24.4 min, red in rust/guard/shared/src/speckit/tasks.rs cover-run from dd2ebaec16)
      research: rendering
- [ ] T106 dev/guard-messages.tsv still holds 237 recorded wordings no suite renders (251 of 734 rows dead against the check tree's full store of 2026-12-07 08:09, 166 PASS 60 BASELINE 25 FAIL; coordinator-hooks 37, clone-sync-hooks 35, pool-idle-hooks 26, gate-write-hooks 18...; workflow-hooks' 14 pruned by 477 T101): drop them after a full make hooks-test with the prune T101 added (l7r-guard messages prune <tree store> dev/guard-messages.tsv, or make guard-messages SUITE=<guard> PRUNE=1 a guard at a time); 10 rows of checks-hooks and set-down-hooks have no rendering in that store, so their state is unknown
      research: rendering
- [ ] T121 narrow rust/gate/crates/task's declared read specs/ - one test (research_boxes.rs's live-tree test, every specs/*/tasks.md) makes every tick or task-add rerun all of task's tests: 773 compiled-nothing reruns, 8,414 s since 2026-11-27, 616 runs and 7,217 s of them at check-tier (move that test to checks, which reads ., or give it its own key; dev/measurements/2026-12-07/477-t120-binary-key/record.md)
      research: rendering
- [ ] T122 a declared read reruns its whole crate: give the tests that read the tree a key of their own so a moved read reruns only them - 3,488 test runs over compiled-nothing builds, 32,844 s since 2026-11-27 (checks 9,072 s, task 8,414, lane 4,217, guard/shared 4,147, guard 2,646); price per-test reads before building (dev/measurements/2026-12-07/477-t120-binary-key/record.md)
      research: rendering
- [ ] T128 make guard-messages SUITE=<guard> (check and PRUNE=1) judges only <guard>.sh.jsonl, but a guard's wordings are also rendered by other guards' suites (test-checks-hooks.sh renders check-bundle-hooks' and record-edit-hooks' refusals): 7 such wordings (check-bundle-hooks 4, record-edit-hooks 2, agent-prefix-hooks 1, keys 01c234dd87c66d29 418d3eaacdbe06c9 7019fd8b9a7cfc6a 7fbbc208981224b1 8f52fca7ecc207d5 ce80c5112e13be26 e77d44e0d21b8458) owe a review only the whole-store make guard-messages names, and a PRUNE=1 of a guard can drop a row only another suite renders (none did in 477 T106's sweep); judge and prune a guard against every suite file's renderings of it (rust/guard/src/suite_tools/messages.rs prune/stale, tests/hooks/hookrun.sh --stored)
      research: rendering
- [ ] T129 test-set-down-hooks.sh runs green but records no rendering in the tree's store (its block is said by l7r-guard --idle-check, rust/guard/src/lib.rs:142-145, since 451 T183, outside the recorded hook path), so set-down-hooks' 8 rows of dev/guard-messages.tsv (5 BASELINE, 3 PASS) can be neither judged nor pruned: record the idle check's renderings under set-down-hooks, then prune its dead rows
      research: rendering
- [ ] T126 check process-idents' refusal of an uncited setting (rust/gate/crates/checks/src/checks/process_idents/settings.rs) says nothing when the setting's doc comment holds PROCESS: mid-line, which the reader counts only at the start of a line: name the mid-line marker and say to move it to its own line, the tip pinned by a test - 3 settings of promotion.rs (54ccbeb8db) wrote it so and turned make quick red (477 T125); rust/gate/crates/task/src/builder_tree/settled.rs:272 has the same form
      research: rendering
- [ ] T127 the lane's record gate refuses a frozen batch for a unit answered only at newer content: lane-280 attempts 3-5 refused on source-reader:0359#oishi-1966-tenpo13-bukka-kakiage-2, answered at the coordinator's originals.html 86d8ba3371 while the batch held 8911e1e6df (before the Oishi #5 comma fix); make record-owed showed 0 unanswered and the refusal never named the content mismatch - the refusal should say the answer stands at other content and name the route, and the runner should take or offer it without a hand ask (ask:lane-280-stale-originals)
      research: rendering
      folded in: make lane-end left the ended batch's fix-up repair r331 open (its help says the entry is closed) while it filed integrate repair r333 for the same fix-up; a builder's hand-in (477 T121) then flagged r331, closed by hand with make repair-moot
- [ ] T130 the 7 guard wordings other suites render, never reviewed nor recorded in dev/guard-messages.tsv (check-bundle-hooks 01c234dd87c66d29 7fbbc208981224b1 8f52fca7ecc207d5 e77d44e0d21b8458, record-edit-hooks 2, agent-prefix-hooks 1 of T128's list), owe their message-check: make guard-messages SUITE=<guard> BUNDLE=1 now names them (T128), then record each verdict
      research: rendering
- [ ] T131 the tier review of batch lane-281: finding f356 (edge, on d84f3072f0, 477 T107; carried, not fixed in place, 468 T165) - T107 judges words after a refusal only when a clause opener follows it (a comma, colon or spaced dash, then so, then, therefore, hence or thus). So "The gate refuses anything under 100%: prove 100% coverage." still passes, and so do the same sentence with a spaced dash and no connective word, and "... and the builder must prove 100% coverage". The guard refused these before T94, and T107's brief requires that every genuine ask it refused then is still refused. Since T116 narrowed THIRD to relative clauses, a colon or a spaced dash alone can open the later clause without holding the told refusals T94, T97 and T116 pin (a bare comma still cannot). Fix: make those openers, red-first with these sentences.
      research: rendering
- [ ] T132 make tier-review DO=record commits the whole spec files it touches, sweeping another writer's uncommitted edits into its commit: lane-281's tier review (d2eb2b8d64) carried a running spec-cycle's 481 plan D12 edit, a history line and T19's hand deletion, and the cycle lost T20's section and its own commit boundary - commit only the lines the record writes (git add -p or a scratch index), or refuse while the tree holds others' uncommitted edits to those files
      research: rendering
- [ ] T133 the pool-idle Stop names a fresh pick each stop while builder-tree refuses EVERY handout for one cause (the coordinator's commit staging lacks, 17:36-18:05Z on 2026-12-07): r336, T131, T132 each named in turn, each answered by a SCHED_OK until make pool-pause; pool-idle should read the standing refusal (pool-base-refused.json or a dry take) and say the cause and its route once, not a pick
      research: rendering
- [ ] T134 make builder-next and the lane's offer (rust/gate/crates/task/src/builder_queue.rs, rust/gate/crates/lane/src/wake/offer.rs) still name a pick while builder-tree refuses every take for the clone's own commits: 477 T133 recorded that refusal (l7r_shared::clone_refused, pool-clone-refused.json) and taught only the pool-idle Stop to read it; shared::handout::refusal_in, which both ask, does not
      research: rendering
- [ ] T135 A develop-red lane repair that a later green snapshot answers has no close route: repair r335 (batch check-1670, checks research_pointers red on specs/477-lane-builder-followups/arbiter.jsonl:2's shortened 0359 path, fixed by 477 T126 69c02345a1) is green at tree tip efa8ec9c88 (rust/gate/crates/checks 364 passed, 0 failed), but make builder-done ALREADY_BUILT= and make repair-moot both refuse it ('it names no change to find on origin/main'); repair-moot wants a route for an integrate repair whose red is gone at staging's tip (e.g. the red step rerun green there as evidence)
      research: rendering

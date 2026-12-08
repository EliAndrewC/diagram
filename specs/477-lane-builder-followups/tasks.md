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
- [ ] T122 a declared read reruns its whole crate: give the tests that read the tree a key of their own so a moved read reruns only them - 3,488 test runs over compiled-nothing builds, 32,844 s since 2026-11-27 (checks 9,072 s, task 8,414, lane 4,217, guard/shared 4,147, guard 2,646); price per-test reads before building (dev/measurements/2026-12-07/477-t120-binary-key/record.md)
      research: rendering
- [ ] T151 lane: T146's other half, left on the round arbiter's ruling ask:lane-292-record-gate (no tooling fix for one occurrence) - a first-pass row naming no change and no file (lane-292's record gate, runner/run/unowned.rs's stop) leaves the batch open and every later hand-in restarts the runner into the same refusal (lane-292 attempts 1-3, 22:49-23:02, /diagram/.git/l7r-lane/attempts/lane-292-{1,2,3}.log; then 13 min of lane-hold, lane-end, lane-release); keep such a batch waiting until record-owed answers the units its row named - ask the arbiter again with this measured cost first
      research: rendering
- [ ] T166 the lane files a repair for a round-arbiter ruling whose route the coordinator already carried out: ask:lane-484-T09's continue was filed as repair r359 (484 T09) after 477 T165 (1d5aef458b) had re-applied 633f54c48c under 477 as ruled, and make repair-moot refuses to close it (a ruling asking work of the change) - let repair-moot close a ruling's repair whose route a named hand-in carried out, or have the lane look for that hand-in before filing
      research: rendering
- [ ] T167 a builder handed out at develop for a task that waits on another task's hand-in still only on staging starts without it: 484 T11 (after T10, 6b5c607486 on staging alone) was handed out at develop, and its builder laid staging into the tree by hand, resolving 36 hand-in conflicts - start such a handout at staging, or refuse it until the predecessor is promoted, naming BLOCKS=
      research: rendering
- [ ] T168 eject_revert leaves a moved record file at neither path: the correctness tier's revert 71f5bbbad5 of 484 T11 (which moved dev/review-ledger.md to docs/records/review-ledger.md) reverted the add and kept the record unreverted at its old path, so staging held no review ledger (11,584 lines) until the coordinator restored dev/review-ledger.md from c91e6500e9 (ask:ledger-lost-on-eject) - treat a record file a change moved as the record at both paths, and refuse an eject that would leave a record file at neither
      research: rendering
- [ ] T169 an unlisted task briefed on SCHED_OK has no place to say what it waits on, so 477 T167's waits= staging start never sees it: 484 T11 (line: after (a)) had no queue entry - the session's make queue-add F=484 T=T11 KIND=fix WAITS=T10 failed (make Error 2, its refusal unread), and it was briefed unlisted at develop; give make builder-brief a WAITS= read by staging_start (rust/guard/shared/src/builder_queue/staging_start.rs waited()), or refuse an unlisted brief whose line says after/builds on without a task id
      research: rendering
- [ ] T170 check process-idents refuses the tree: rust/gate/crates/lane/src/moot/carried.rs:31's setting PREFIX (7), added by 477 T166 (b90155fb62), cites no process decision and stands in no row of the citation baseline - tag it PROCESS: GUESS or NONE
      research: rendering
- [ ] T171 a build half's handoff file is keyed by task id alone, /diagram/.git/l7r-handoffs/T<n>-build.md, so two features' same-numbered tasks overwrite each other's handoff (483 T02's build half found the file already standing); key it by feature as well
      research: rendering
- [ ] T172 make arbiter-fix-done LANDING= run in the coordinator's tree records the coordinator's own commit (c8f87f3c15, made beside staging), which no tier holds, so the lane's first pass (landing::carries via builder_done::holds) never counts it and refuses the task's tick: 484 T11 and T12 were held out of lane-313 and lane-314, the batches then compiled 483 T02 without T11 and landed nothing - record a commit develop holds (the fix's own) or read the entry by its files; the hand route (a tree detached at develop, ask:t11-held-by-open-fix) worked
      research: rendering
- [ ] T173 the tier review of batch lane-316: the fix-up 86b9e163de's own finding f382 (edge, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - The case its Decisions leave ("LANDING= run before make file-staged has filed the fix") can be reached: a filing that stops on a merge conflict, a second task line's id or coverage leaves the clone at its own commit, unfiled, and a fix the coordinator commits by hand is in the same state. In either case the entry names the clone's own commit. `held_copy` then returns it unchanged, no tier ever holds it, and the tick is refused again, as in the original incident (ask:t11-held-by-open-fix). Nothing the tool prints names the escape (run LANDING= again after filing). Fix: when `make file-staged` makes its held-back copy, it should re-point any pending `LANDING=` entry whose `commit` is that filing's clone HEAD or an ancestor of it, and not on staging, to the copy. `file_staged.rs` knows both commits at that moment. Otherwise, apply `held_copy`'s mapping when the entry is read, inside the `Held` closure the landing's callers pass in. Add a test where LANDING= runs first and file-staged runs after.
      research: rendering

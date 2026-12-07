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
- [ ] T91 make rust-test's 'test unchanged on <crate> - its last green result stands' names no time or run the green was kept by (rust/gate/crates/rustc/src/rustc.rs, kept.rs Verdict::keep): 477 T86's builder read a stand on its own builder-checks run 1 green (12:48:29-34Z, its test lines hidden by tail -8 under a file-scale red, the log then overwritten by run 2) as stale and filed T87, which found no stale key - say when the standing key was kept (e.g. the kept file's mtime) on the line
      research: rendering
- [ ] T95 [bugfix] ledger-owed leaves no page session's pass to its open task when the brief is named by session step: rust/gate/crates/reviews/src/reviews/ledger_passes/left/whose.rs page_session reads a task only from the brief's first line or a t<n>- file name, and 480's briefs (specs/480-teapot-prices/briefs/s1-write.md, c1-check.md) open with a page-load comment and are named s1-/c1-, so 480 T01's 19 passes of 2026-12-07 (sessions 75b532c2, 0a685447; 5 already written in the pages tree's uncommitted ledger) refuse lane-266's land first pass instead of being left to 480 T01; read the task from the feature's tasks.md line naming the session (T01 S1+C1) or the brief's heading
      research: rendering
- [ ] T96 audit past message-check ledger rows for a PASS the reply's VERDICT: FAIL contradicts: before 477 T93 verdict_of (rust/guard/shared/src/guards/event_log_hooks.rs) read a message-check reply's first verdict word (FIDELITY: PASS) over its VERDICT: FAIL, and a several-unit reply's first unit; 477 T81's 21 backfilled message-check rows (all PASS) and every write-from-reply message-check row in dev/review-ledger.md may carry it; 3 of T93's 6 message-check rows read FAIL once fixed
      research: rendering

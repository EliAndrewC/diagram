# Implementation Plan: one writer, one home, one flow test - first phase, the crucial fixes

**Branch**: none (main, in the coordinator's tree) | **Date**: 2026-12-13 | **Spec**: `spec.md` (FAITHFUL, 2026-12-13 round 1, 5a0de14383)

**Input**: `spec.md`; `request.md`, whose section "The GM's words, 2026-12-13" the spec cites. This plan quotes none of his words;
it names the spec's ids. The first phase alone: the four crucial fixes (spec Scope). The later phases - conversion with per-rule
citations, cluster by cluster; the shared-fact library; retiring the `rust/*/guide/` file tables - are the next plans, not this one.

## Summary

The flow test lands first: a scratch repository with `staging`, `develop` and main, the real hand-in, promotion, landing, merge
back and ejection run on it, each of US3's five cases red today held out by name until the task that turns it green (D1). Then the
fixes, each with its case: `waits=` reads `develop` before anything else moves (D6); the hand-in writes its task's tick, archive
move, plan-review ledger rows and feature report into its one commit, after the tick's checks (D2); promotion, the lane's three
routes onto main and `make land` tick nothing (D3); the ejection reverts the tick inside the ejected commit (D4); `make tick`
files onto `staging` (D5); the landing's own records go onto `staging` or into the hand-in, never onto main (D7); a round-arbiter
fix's state lives in tracked rows (D8); the coordinator watchdog restarts a dead runner (D9). Every writer the spec's searches
found is in `plan/decisions-01-writers.md` with its outcome and test (D12, SC-008).

## Technical Context

Rust: the gate's `land` crate (`hand_in`, `eject_revert`, `ticks`, `cheap`, `file_staged`), `lane` crate (`snapshot/promoted.rs`,
`snapshot/direct.rs`, `runner/run/other_route.rs`, `owed_tick.rs`, `watchdog`), `task` crate (`tick`, `builder_done`), `arbiter`
crate (`fixes.rs`), `reviews` crate (`closing/landing.rs`, `ledger_passes`), and `rust/guard/shared` (`builder_queue/facts.rs`,
`policy/on_main.rs`). Docs: `docs/process/TASK_TICK_BRANCH/`, `scripts/container/builder/common.md`. Tested by `make rust-test
CRATE=<crate>`, `make builder-checks`, `make done`. HELD files, each opened by `make guard-edit FILE=<file> WHY="<reason>"`
before its first edit: `rust/guard/shared/src/**` but its tests, the root `Makefile`, `scripts/*.sh`. Performance goals,
single-artifact target and bookends: N/A - no generator or engine change.

## Constitution Check

- **I, II, III, VII, VIII, IX, XII, XIX**: N/A - no UI, pool content, in-world text, generator, map or placement change.
- **IV. One canonical home**: PASS - a task's state has one writer, the commit carrying its work (D2), or the filing (D5); the
  landing's records one route each (D7); a fix's state one tracked row (D8).
- **V. Protecting the GM's writing**: PASS - no task edits request.md.
- **VI. Verify before reporting done**: PASS - each fix turns its flow case green (D1), SC-005 to SC-009 each a named test.
- **X. Code discipline**: PASS - red-first, `make static`, functions under 100 lines, files under 1,000 lines.
- **XIII. No known regressions**: PASS - the order keeps every intermediate state working (D11).
- **XIV. Fix defects where you find them**: PASS - each section's "Found and left?".
- **XVI. Do the literal thing**: PASS - each choice the spec left to the plan is named a choice below; the knobs are GUESSes.

## Decisions

**D1 - the flow test: its home, and how a red case lands first (US3, FR-009).** The test is the `lane` crate's, under
`rust/gate/crates/lane/src/flow/tests/` (the crate that already depends on `land` and `task`, so it calls the real hand-in, the
tier's promotion, the lane's landing and `eject_revert` in process), run by `make rust-test CRATE=rust/gate/crates/lane` and so by
`make done`'s Rust tier (US3 scenario 6, the plan's choice of target). Every git step is real, on a scratch repository with a bare
origin, as `land/src/land/branches/tests.rs` makes one; the gate's long runs (`make done`, the cohort, the claims round) are the
only stubs, each by the seam the crates' own tests use. A case red on today's code lands marked `#[ignore = "red until 486 T<n>:
<the defect>"]`, its red run recorded in its task's plan section (`cargo test -- --ignored`, dated); the task that fixes it deletes
that line, so its own hand-in runs the case green. The case that cannot be red today (the eject, if 477 T354's untick already
reverts a later tick in the revert commit) lands green and pinned, said so. T14 refuses to close with an `#[ignore` left in the
flow test. A later change to the lane, hand-in, filing, promotion, landing, ejection or tick extends it: one line in
`scripts/container/builder/common.md` asks it and the lane crate's CLAUDE.md names the test (US3 scenario 7, the plan's choice:
a rule line, not a check on the diff - the simpler route).

**D2 - the tick inside the hand-in (US1 scenarios 1, 2; FR-001, FR-002).** In `land --hand-in`, after step 4's apply verifies and
before the one commit, the tree (base plus work) is ticked by `l7r_gate_task::tick::tick` for the hand-in's own task and each task
its message builds inside it (`Built here:`, `ALSO=`), every check that tick runs at promotion today run here; the landed check
alone is left out, as `--landing` leaves it today. Its writes - box, verify note, archive move - are staged into the hand-in's
commit. A refusal puts the tree back as step 4's refusal does (the work uncommitted, the scratch ref gone, nothing on `staging`)
and prints the tick's words. The feature report a closing tick asks is written then, by `make feature-report WRITE=1`'s writer,
into the same commit (the plan's choice: `land/src/land/closing_report.rs`'s lane-side writer then goes). Two hand-ins ticking
one `tasks.md` meet at the carry's rules as two edits of one file do today (edge case 1); T05 adds that case to its tests.

**D3 - who stops ticking (US1 scenario 3, FR-003).** All three routes that tick on main are REMOVED, none filed onto `staging`:
with D2, a hand-in's commit holds its tick, so main holds the tick wherever it holds the work. The direct route (`direct.rs`'s
`tick_held`, 461 T233) pushes `develop`'s tip or a pick of the blocking change, each carrying its tick; the other route
(`other_route.rs`, 461 T235) and the owed tick (`owed_tick.rs`, 477 T24) meet only hand-ins made before D2 lands, which T13 ticks
by `make tick` (edge case 3). The promotion's ticks (`promoted.rs`, its `promoted` line's `ticked` and its `owed` tick line) go;
`make land`'s ticks (`ticks.rs`), the first pass's tick checks under `L7R_LANE_BATCH` (the hold that kept 26 of 477's hand-ins on
2026-12-13, spec Input) and `snapshot_box.rs`'s owed note go with them. `already_built.rs` already files its withdrawal tick onto
`staging` and is kept.

**D4 - the ejection reverts the tick inside the ejected commit (US1 scenario 4, FR-004).** `eject_revert/untick.rs` (477 T354)
unticks a task whose tick is a commit AFTER the ejected change; it is widened to a tick INSIDE the ejected commit, by the same
reopening (`reopen`, `archive::take_out`, the plan section back), so box, archive move and the hand-in's own `arbiter.jsonl` row
(D8) are reverted in the one revert commit. `kept` still keeps every other record path as the tip has it.

**D5 - `make tick` files onto `staging` (US1 scenario 5, FR-005).** In the clone, `make tick` commits its tick and archive move
and files that commit by the filing's own code (`file_staged`'s by-ref filing), never pushing main or moving `develop`; in a pool
tree it is refused, naming the hand-in. 

**D6 - `waits=` reads `develop` (US1 scenario 6, FR-006).** `builder_queue/facts.rs` reads a task's box from `develop`'s tasks and
archive, not `staging`'s. It lands BEFORE D2 (D11): once a box ticks at hand-in on `staging`, a read at `staging` would meet a wait
before the correctness tier passed the work.

**D7 - the landing's records (US2 scenarios 1-4, FR-008).** A task's plan-review ledger rows and the passes traced to it
(`cheap.rs`'s `write_ledger`, two `ledger-owed` writes) are written by its hand-in into its commit (US2 scenario 1); the landing's
first pass checks them and writes none. A row owed at landing for a hand-in made before this phase is filed onto `staging`.
The landing's other records follow one rule, the plan's choice: a generated file a check of the push compares is regenerated by
the hand-in that moves its input - the make-targets page, which the push's `make-docs` check compares (405 T46); one no check
compares is regenerated where the landing regenerates it today and that commit is filed onto `staging`, reaching main with the
next batch - each moved ident's `refs.json`, whose `named_by`, `citations` and `rules` are unchecked (483 T12), so the GM's
2026-12-12 answer to 483 T09 (regenerated at landing, only the idents the batch moved) stands as he gave it. The claims index and
deferred list and what the gate regenerates under `pool/` are classed by T10 under that rule, by what reads them. `land-tooling.sh`
is work by another route (US2 scenario 4): its ledger rows ride in its one tooling commit, as a hand-in's do. Session and tool
writes outside a hand-in (`make gm-review`'s family, the spec cycle's `ledger-owed --commit`, the carry's filings, arbiter
rulings) already reach `staging` by `make file-staged` (`hand-in-base` `staged` since 2026-11-29, `docs/settings/switches.json`);
none commits onto main or `develop` (observed 2026-12-13, method: D12's search), so US2 scenario 2 asks no change, and T14 re-runs it.

**D8 - a fix's state in its tracked row (US2 scenario 5, FR-011).** Rows keep `arbiter.jsonl`'s form: done is today's `{"fix_of",
"status": "done", "note", "test", "utc"}` plus `"task": "<feature> <task>"`, written by the fix's own hand-in into its commit;
pending is `{"fix_of", "status": "pending", "task", "utc"}`, written by the commit that pends it (`make builder-done ...
ARBITER_FIX=`'s hand-in; `make arbiter-fix-done ... LANDING=` in the clone, filed onto `staging`). The pending entry in the clone's
git directory (`pend_fix`) is retired, the plan's choice: its readers read the rows at the branch they judge, so a fix is done
where its hand-in is and open where it is not. `closing/landing.rs` settles nothing at landing. D4's untick takes out the ejected
hand-in's own row, done or pending, as it takes out a later tick's done rows today.

**D9 - a dead runner restarts itself (US4, FR-010).** The coordinator watchdog (`make watchdog`, 477 T398, checking every
`EVERY_S` = 60 s) is what watches, the plan's choice: it already reads whether a lane runner lives (`lane_wake::runner_lives`) and
the tier's lock (`lane_wake::CHECK_LOCK`). Each check it judges each runner by US4 scenario 1 (lock unheld, work waiting, last log
line no stop and no `idle` exit), starts a dead one as the hand-in does (`runner::on_hand_in`'s start) and logs one `restart` line
to the runner's log. `RESTART_S` (300 s), `RESTART_MAX` (3) and `RESTART_WINDOW_S` (3,600 s) are GUESS knobs in
`l7r_shared::tiers::KNOBS`; past the cap the watchdog exits with the runner and its restarts named, its exit's notice waking the
session once. A runner restarted mid-batch resumes by its Recovery (edge case 4). The watchdog runs only while the session started
it; that is today's rule for it and is not changed here.

**D10 - `TASK_TICK_BRANCH` is kept and rewritten (US1 scenario 7, FR-007).** The ident is kept, the plan's choice (26 files name
it, 2026-12-13, `git grep -l`; a rename touches each for no reader's gain): its decision says a box ticks inside the hand-in that
carries the work, so it reaches `develop` with that hand-in, the landing and promotion tick nothing, and `waits=` is met on
`develop`; its history records the 477 T198 mechanism replaced by 486 and why; `ident.json` notes the change.

**D11 - the order, and what holds between.** T01 then T02 (the flow test) first; T03 (D5), T04 (D6) and T12 (D9) beside them.
T05 (D2) waits on T01 and T04. From T05 until T06 and T07 land, the promotion's and the landing's ticks meet boxes already
ticked: the tick drops a ticked box as "already ticked", as the landing dropped 485 T20 (spec Input) - T05's tests pin that, and
make it so if it is not. T06 and T07 wait on T05 and T03 (the session's `make tick` files before the owed ticks go). T08 (D4)
waits on T02 and T05; T09 (D7's rows) on T05; T10 (D7's other records, flow cases 3 and 4) on T06, T07 and T09; T11 (D8) on
T05 and T08; T13 (the owed ticks of earlier hand-ins) on T06 and T07; T14 on every other task.

**D12 - every writer the spec's searches found.** The three searches (US1 scenario 3, US2 scenarios 3 and 5) and each file's
outcome and test are in `plan/decisions-01-writers.md`.

**Later phases** (spec Scope "Out"): conversion with per-rule citations cluster by cluster, deduplication, the shared-fact library,
retiring the `rust/*/guide/` file tables, and builders' plans naming their readers - each its own plan, after this one lands.

## Review history

## Task sections

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01.md`
- `plan/02-t02.md`
- `plan/03-t03.md`
- `plan/04-t04.md`
- `plan/05-t05.md`
- `plan/06-t06.md`
- `plan/07-t07.md`
- `plan/08-t08.md`
- `plan/09-t09.md`
- `plan/10-t10.md`
- `plan/11-t11.md`
- `plan/12-t12.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T13 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T13 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T14 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T14 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>


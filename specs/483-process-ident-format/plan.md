# Implementation Plan: the process ident directory's format - one pilot ident for the GM's review, and the summary on each citation

**Branch**: none (main, in the coordinator's tree) | **Date**: 2026-12-08 | **Spec**: `spec.md` (FAITHFUL, 2026-12-08 round 2, ef9472743a; SC-001's last clause and SC-008 added with this plan, for the spec lint, judged FAITHFUL with it in the plan's round 1, 25a4d67abd)

**Input**: `spec.md`; `request.md`, whose sections the spec points to ("The overnight pilot (2026-12-08)" and "The overnight plan, as the session answered the GM's request (2026-12-08)" set this plan's reach). This plan quotes none of the GM's words; it names the spec's ids.

## Summary

Only what is done before the GM's morning review (spec FR-011): the tooling that does not depend on the new layout's final shape, then the pilot built on it, then 482's proposal written. T01 makes check-process-idents, the process-claims fingerprint, both bundles and the two agent contracts read both layouts (US3, FR-009). T02 adds the `summary` field, its citation check and the rewrite target (US2, FR-006 to FR-008). T03 restyles `COORDINATOR_ONLY_ORCHESTRATES` (US1, FR-001 to FR-005) and runs T02's target on its citation, so it lands passing both. T04 writes 482's proposal (US4, FR-010). The other 103 idents (observed 2026-12-07, method: the request's count at 22c14a227c, less the pilot), their summaries and the rewrite of `docs/process/process-idents.md` wait for the GM's review (spec Scope) and are no task here.

Amended 2026-12-09 (spec US5, FR-012 to FR-019, after the GM's review of the pilot): T06 holds the check to the revised new layout, adds
the generated references file and its target, and writes the pilot's measured self-assessment (D2 and D5 as amended, D10, D9's
ident.json part); T07, after it, revises the rest of the pilot and pilot.md (D9), and the pilot goes back to the GM for another
review, revised again on each until he says to move forward. The other 104 idents still wait (FR-001; observed 2026-12-09, method: the session's count of 105 in request.md, less the pilot).

Amended 2026-12-10 (spec US6): T11 revises the pilot again (D11).

Amended 2026-12-11 (spec US7): T15 revises the pilot (D12); after it T14, the format review (D13), and T16, the history quiz
(D14), each run on the pilot and added to pilot.md; the pilot then goes back to the GM (FR-029).

Amended 2026-12-12 (spec US8): T29 writes the capture rules and closes the pilot's Q7 and Q10 gaps (D16); T30 makes the history
quiz the decision quiz and reruns the pilot's until none is confidently wrong (D15), its last rerun after T29's edits; T31
measures process-format's new ground and writes its stopping rule (D17), at any time before T33. T33, after all three, converts one
more ident to their rules without a quiz and quizzes it blind (spec US8 scenario 9, FR-035; D18). The pilot then goes back to the
GM with the trial's verdict (FR-034).

## Technical Context

Rust: the gate's `checks` crate (`process_idents/`) and `claims` crate (`claims/process/`: `cite.rs`, `found.rs`, `bundles.rs`), tested by `make rust-test CRATE=<crate>`, `make static` and `make done`; Markdown for the agent contracts, the pilot's files and the two notes. Constraints: FR-001 (no other ident's directory changes), the 20,000-byte bar on each new file (spec Assumptions), no file read whole past its need. Single-artifact target, performance goals and bookends: N/A - no generator or engine change.

## Constitution Check

- **I, II**: N/A - no UI in this repository.
- **III, VII, VIII, IX, XII, XIX**: N/A - no pool content, in-world text, generator, map or placement changes.
- **IV. One canonical home**: PASS - the summary has one home, ident.json, which the card and every citation copy and the check holds them to (FR-007); the GM's words stay in request.md or docs/gm-rulings.md, named by feature and task (FR-015; FR-004 until 2026-12-09).
- **V. Protecting the GM's writing**: PASS - no task edits a request.md or text inside SOURCE markers; FR-005 moves nothing out of a request.md.
- **VI. Verify before reporting done**: PASS - each task section's item 9 names its measurement; `make done` for every task.
- **X. Code discipline**: PASS - T01 and T02 ship Rust: `make static` (lint, format, 100% coverage of both crates), red-green tests first; `process_idents/tests.rs` (631 lines) and `settings.rs` (708), measured 2026-12-09 (`wc -l`, the T06 tree), are not grown - new tests go in new files under `process_idents/tests/` and `claims/process/`'s tests beside them.
- **XIII. No known regressions**: PASS - before T01's first edit, `make claims-owed KIND=process` and `l7r-gate.sh check process-idents .` are run on unmodified code; with every ident old, both answer the same after T01 and T02 (D3, D5).
- **XIV. Fix defects where you find them**: PASS - each section's "Found and left?".

## Decisions

Each decision the spec leaves to the plan, with its why. Where the simpler route was taken, the decision says so.

<!-- plan's decisions split into plan/ (477 T384): the oldest decisions that stood here are in the parts listed below, in order - read one by `make plan-section T=D<n>`, amend it in its part -->
- `plan/decisions-01-d1-to-d10.md`
- `plan/decisions-02-d11.md`
- `plan/decisions-03-d12-to-d16.md`
- `plan/decisions-04-d17.md`
<!-- the decisions' parts end here: a decision below it was added since the last split -->

**D18 - the validation trial (US8 scenario 9, FR-035; T33).** T33 starts only once T29, T30 and T31 have landed. Its builder first
names the trial ident in T33's plan section with why, by scenario 9's criteria (the session's), before any of its files change;
the plan names no ident now. The ident is converted to the new layout the pilot holds, by `docs/process/process-format.md` with
T29's four capture rules, its bundle and its check, no quiz run while it is written; process-format reviews it until D17's stopping rule ends the rounds. Then
`make decision-quiz` runs on it once as a first run (D15: the reader and the control without history.md, the full-source control being the
pilot's alone, FR-028),
stored in its `measurements/quiz/`, and the grades are judged by scenario 9's two bars. The verdict and its figures go to
pilot.md (FR-034), a fail with the lesson it shows missing; no second trial ident is converted under this plan (scenario 9).

## Review history

- 2026-12-08, round 1: FAITHFUL.

## Task sections

<!-- plan-archive: T01 to T07 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->
<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t09.md`
- `plan/02-t10.md`
- `plan/03-t13.md`
- `plan/06-t19.md`
- `plan/08-t21-to-t29.md`
- `plan/09-t30-to-t32.md`
- `plan/10-t34-to-t36.md`
- `plan/15-t53.md`
- `plan/17-t56.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T57 to T58 moved to plan-done.md, 2026-12-13 (feature 375 FR-044) -->
### T59 repair r488 (check-2512 red in hooks-changed; process-format run 1's verdict)

- **Approach**: r488 hands the conversion of `GATE_PREFLIGHT_FIRST` in again, 7237f27e26's text with the 22 BROKEN findings of
  process-format run 1 (2026-12-13) fixed, by class: `decisions_weighed` (2: an undecided Taken bullet and a later event cut
  from history.md), `behavior_named` (1: `PREFLIGHT_OK` folded into `cheap_first`), `no_duplication` (5: the run's figures and a
  rejected option's reason cut from why.md, a Taken bullet pointed to why.md), `task_share_thresholds` (3: the coverage
  Reopens and the conversion's Reopens and trigger as shares of the last 50 landed tasks, a bound from above, GUESS),
  `history_on_change` (4: one entry for each change to the tree check and the probe refusal - 449 T222, 449 T247, 451 T229,
  451 T446, 461 T28, 462 T595, 484 T04, 477 T330 and feature 385's fix), `reasons_sourced` (2: 449 T070's plan item named,
  `noted.jsonl`'s commit named with its reason said unsourced), `rules_testable` (4: no escape and what to do on
  `tree_still`, `derived_in_quick` and `quick_engine_last`; `PREFLIGHT_OK`'s case said unstated, none supplied),
  `scope_and_reason` (1: another feature's records said unexplained) and `tested_behaviors_stated` (2: the lane tree's own
  writes alone; `--skip-quick` a test seam); `refs.json` regenerated without the stray log. Check-2512's red in
  make-only-hooks (two builder-done cases, "the layout resolver gave no answer ... (asked unbuilt)") did not reproduce:
  `make hooks-test SUITE=make-only-hooks` green in b4 with the same Makefile comment line (2026-12-13), so nothing changed for it.
- **Review**: the procedure `process-decision-conversion` stands in for the plan review; its close-out reviews this change -
  process-format run 2, the decision quiz and `make procedure-close`.

<!-- plan-archive: T60 to T60 moved to plan-done.md, 2026-12-13 (feature 375 FR-044) -->

### T60 repair r504 (the correctness tier could not take origin/main 17054e3ccb into staging 9c196bbadb: nine paths in conflict)

- **Approach**: the merge of origin/main 17054e3ccb into staging 9c196bbadb, resolved path by path. Main carried earlier copies
  of work staging already holds: 483 T59's conversion of `GATE_PREFLIGHT_FIRST` at fix round 1 (c98d5f963a, the same text as
  staging's b64ca68545 but for `refs.json`), 483 T58 and T60, 477 T457, and lane fix-up r499 (0670009b30), the twin of
  staging's r491 (a24f1689e9). Staging went further: fix rounds 2 and 3 of `GATE_PREFLIGHT_FIRST`, and T57, T58, T60 and T457
  ticked and archived. Resolved: (1) `docs/process/GATE_PREFLIGHT_FIRST/` (CLAUDE.md, why.md, history.md, ident.json):
  staging's, which holds main's round 1 and the two rounds after it (observed 2026-12-13, method: `git log` of each side over the directory); (2) `specs/483-process-ident-format/plan.md` and
  `specs/477-lane-builder-followups/plan/53-t456-to-t459.md`: staging's, since T58, T60 and T457 are archived in plan-done
  (`archive/plan-done/050-T58-T58.md`, `051-T60-T60.md`); (3) `decision_quiz/tests/blind.rs`: staging's r491 copy, its three
  cases the same as r499's in another order; (4) `plan/procedure/tests.rs`: main's r499 `&str::is_empty` in place of
  `&|_| false`, the closure-coverage fix r499 names. Git merged five spec files by itself, and every change was a copy of
  something staging already holds, so they were put back to staging's text: 477's `tasks.md` and `plan.md` with second open lines and stubs
  for T479, T480 and T482 (staging's stand in `plan/59`, `62` and `63`); 483's `tasks.md` with T60 open again (ticked in
  `archive/tasks-done/047-T60-T60.md`); and `archive/plan-done/239-T451-T452.md` and `archive/INDEX.md`, which git's rename
  detection gave main's filling of T435 in part 47 (a part staging archived, T435 filled in `plan-done/235-T435-T435.md`).
  Every new-layout ident's `refs.json` was regenerated by `make process-refs`: `COORDINATOR_KEPT_AWAKE` and `NO_POLLING` were
  stale on staging (new citers `pool_idle_hooks/autostart.rs`, `task_add/tests/procedure.rs`, `plan/65-t487-to-t491.md`).
  Main's review-ledger rows (`docs/records/review-ledger/2026-12-24.md`, 41 lines, observed 2026-12-13, method: `git diff --stat`) are kept.
  - Red-first: not run - no behavior moves; the red is the merge itself, which stopped in nine paths. Old code's failing
    counts: none - the merge could not be taken at all.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the merge | nine conflicts and five wrongly auto-merged spec files resolved; the plan crate's 333 tests green (measured 2026-12-13 (make builder-checks)) | n/a, no engine output | none | n/a |

### T60 Approach (checklist part A)

1. **The goal, in the world.** staging and develop take origin/main 17054e3ccb, and no ticked task is reopened, no section
   duplicated and no later fix round lost.
2. **The constraints.** 468 T192 (main taken into staging); 477 T342 (a repair's own section in the open plan); 483 T59's
   conversion as fix round 3 left it.
3. **Where each comes from.** O: `git log <merge-base>..HEAD` and `..MERGE_HEAD` over each conflicted path (2026-12-13);
   `git diff b64ca68545 MERGE_HEAD -- docs/process/GATE_PREFLIGHT_FIRST` (only `refs.json` differs); `git grep` of T435,
   T479, T480, T482 and T60 on both sides.
4. **Do they describe the world here?** Yes: read from this tree's merge state (2026-12-13).
5. **The order.** Before the correctness tier's next snapshot of staging.
6. **The exits.** Green: no path left unmerged, `make builder-checks CRATE=rust/gate/crates/plan` clean and check-process-idents
   clean on the delta. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE=rust/gate/crates/plan`: 333 passed, the 10 crates built on it checked
   clean, check-process-idents no problem in the delta's 46 files (measured 2026-12-13).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The defect: staging and develop stood without main's landing rows and r499; a bad resolution would
    reopen T60 or duplicate T479, T480 and T482.

**Found and left?** none.

**Performance work?** no.

**Decided by a measurement?** no.

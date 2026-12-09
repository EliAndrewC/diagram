# 483-process-ident-format - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-08 -->
### T04 (spec US4, FR-010, SC-007: 482's proposal, written not built)

- **Approach**: D8: `specs/483-process-ident-format/coverage-sources-proposal.md`, its three headings US4 scenario 1's three questions, each answered with the evidence it rests on (the file's sections and the code that writes or reads each, by `git grep`, dated). No file outside 483's folder changes.

### T04 Approach (checklist part A)

1. **The goal, in the world.** The GM reads, beside the pilot, a short answer to 482's three questions and decides.
2. **The constraints.** US4 scenarios 1-2; FR-010; SC-007; D8.
3. **Where each comes from.** G: `specs/482-coverage-sources-format/request.md`, "His concerns (2026-12-07)", and 483's "482 folded in"; O: the file and its readers at this task's base.
4. **Do they describe the world here?** The file's size and sections measured at this task's base (`wc -c`, `grep -n '^#'`), set beside US4's figures of 0a223fff90.
5. **The order.** Any time; handed over with T03.
6. **The exits.** Green: item 9. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** Each of the three questions answered by name under its heading; `git diff --stat` naming only 483's folder; `make done` green.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** nothing: a proposal, not a defect.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
<!-- plan-archive: archived 2026-12-08 -->
### T01 (spec US3, FR-009, SC-006: the tooling reads both layouts)

- **Approach**: D2 in `rust/gate/crates/checks/src/checks/process_idents/ident.rs`; D3 in `rust/gate/crates/claims/src/claims/process/found.rs` and `bundles.rs`; D4 in the two agent contracts. Tests first, in new files: an old directory read as today, a new one read as new, a mix and a directory of neither refused naming both layouts; a new-layout fixture's fingerprint taken on its CLAUDE.md and why.md blocks in that order; both bundles copying them.

### T01 Approach (checklist part A)

1. **The goal, in the world.** The tree passes with any ident in either layout, so the pilot can land while 103 stay old.
2. **The constraints.** US3 scenarios 1-4 and its named exception; FR-009; SC-006; D2-D4.
3. **Where each comes from.** G: request.md, "The overnight plan, as the session answered the GM's request"; O: the spec's US3 search (`git grep -n 'decision\.md'`, 315d1803df).
4. **Do they describe the world here?** The search rerun at this task's base; a new reader by name of decision.md is taken in too.
5. **The order.** First; before T02 and T03.
6. **The exits.** Green: the tests pass and, with every ident old, `make claims-owed KIND=process` and `check process-idents .` answer as the baseline did. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** `make done` green; the baseline's two outputs, before and after, the same.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** nothing: new behavior, not a defect.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-08 -->
### T02 (spec US2, FR-006 to FR-008, SC-004: the summary on every citation)

- **Approach**: D5 in `rust/gate/crates/claims/src/claims/process/cite.rs` and a new `process_idents/summary.rs`; D6's `--cite` mode and `make process-cite IDENT=<IDENT>`. The root `Makefile` is HELD: `make guard-edit FILE=Makefile WHY="483 T02: make process-cite"` first. Tests first, in new files, over a test summary: each SC-004 refusal and pass; the rewrite of a one-ident line, a several-ident line (two lines, the first with the summary) and an HTML and a `#` citation; a second run changing nothing.

### T02 Approach (checklist part A)

1. **The goal, in the world.** A builder reading a citation sees the rule's line beside it, and the check keeps that line true to ident.json.
2. **The constraints.** US2 scenarios 1-5 and its named exception; FR-006 to FR-008; SC-004; D5, D6.
3. **Where each comes from.** G: request.md, "483#0 / 483#2, answered" and "The citation summary"; O: the spec's count of several-ident citations (US2 scenario 4).
4. **Do they describe the world here?** No ident has a summary at this task's base, so the tree passes unchanged (US2 scenario 2).
5. **The order.** After T01; before T03.
6. **The exits.** Green: the tests pass and `check process-idents .` passes the tree as the baseline did. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** `make done` green; `make process-cite IDENT=<an ident with no summary>` exits 2 naming the field.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** nothing: new behavior, not a defect.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-08 -->
### T03 (spec US1, FR-001 to FR-005, SC-001 to SC-003, SC-005, SC-006's pilot runs: the pilot ident restyled)

- **Approach**: D7, in its order, in `docs/process/COORDINATOR_ONLY_ORCHESTRATES/` and `specs/483-process-ident-format/pilot.md`; `docs/gm-rulings.md` only for a quote held by neither it nor a request.md. `make process-cite IDENT=COORDINATOR_ONLY_ORCHESTRATES` edits `rust/guard/src/guards/coordinator_hooks.rs`, HELD: `make guard-edit FILE=rust/guard/src/guards/coordinator_hooks.rs WHY="483 T03: the pilot's citation carries its summary"` first. No other ident's directory changes (FR-001).

### T03 Approach (checklist part A)

1. **The goal, in the world.** The GM opens the pilot's directory and finds the proposed layout filled in, beside a note of what moved where.
2. **The constraints.** US1 scenarios 1-4; FR-001 to FR-005; SC-001 to SC-003, SC-005; D5's risk; D7.
3. **Where each comes from.** G: request.md, "The direction he gave", "The overnight pilot" and the talk-through's answers A, C and D; O: the pilot's decision.md at this task's base, and the search of US1 scenario 4.
4. **Do they describe the world here?** The search run at this task's base, its hits counted in the note.
5. **The order.** After T01 and T02, so it lands passing both.
6. **The exits.** Green: the item 9 measurements. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** `make done` green with the pilot new; `git diff --stat` touching no other ident's directory; history.md's earlier lines unchanged (`git diff` shows only an appended entry); CLAUDE.md's size by `wc -c`; each pointer of SC-002 opened; the target run a second time changing nothing; `make claims-owed KIND=process`, `make claims-triage KIND=process` and `make claims-bundle KIND=process` run, the bundles holding the pilot's CLAUDE.md and why.md.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** nothing: a restyle, not a defect.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T04 to T04 moved to plan-done.md, 2026-12-08 (feature 375 FR-044) -->

<!-- plan-archive: archived 2026-12-09 -->
### T06 (spec US5 scenarios 3, 7, 8 and 10, and 11's run form, FR-016 to FR-018, SC-010's measure, SC-011: the check held to the revised layout, and the references file)

- **Approach**: D2 and D5 as amended 2026-12-09, and D10, in `rust/gate/crates/checks/src/checks/process_idents/` (`ident.rs`, `summary.rs`, a new `refs.rs`), new tests under `process_idents/tests/`, and the root `Makefile`'s `process-refs` target, HELD: `make guard-edit FILE=Makefile WHY="483 T06: make process-refs"` first. So the check it tightens passes the tree, the pilot's CLAUDE.md first line is rewritten to the summary alone here, and its ident.json's `self_assessment` and first measurement run, under `measurements/results/`, written as D9 says, then its refs.json by `make process-refs`; nothing else of the pilot changes here, and no other ident's directory (FR-001).

### T06 Approach (checklist part A)

1. **The goal, in the world.** A new-layout ident is held to the GM's notes by the check, and an ident's references are a generated file the check holds fresh instead of a list kept by hand.
2. **The constraints.** US5 scenarios 3, 7, 8 and 10, and 11's run form; FR-016 to FR-018; SC-010's measure, SC-011; D2, D5, D9's ident.json part, D10.
3. **Where each comes from.** G: request.md, "The GM's review of the pilot, 2026-12-09"; O: `ident.rs`, `summary.rs`, `view.rs` at this task's base.
4. **Do they describe the world here?** `l7r-gate.sh check process-idents .` run on unmodified code first, its answer recorded. Its answer, measured 2026-12-09 (that run in the T06 tree): exit 1, two problems, both tooling settings 477 T288 left uncited (filed as 477 T315, which cited both on staging before this hand-in), the tree then passing, exit 0.
5. **The order.** Before the pilot's revision, so it lands passing the check.
6. **The exits.** Green: the item 9 measurements. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** `make done` and `make static` green; SC-011's three test directories refused and the tree passing with the pilot's run under `measurements/results/`; the pilot's refs.json listing SC-011's three, a second `make process-refs` leaving `git status --porcelain` unchanged and the check refusing it edited; the pilot's `self_assessment` a list and its run under `measurements/results/` with its commands (SC-010's measure); observed 2026-12-09, method: `make rust-test ONLY=checks::process_idents` and `make process-refs` in the T06 tree.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** nothing: a change of rule, not a defect.

**Found and left?** none: 477 T315 cited the two settings on this task's base, so the tree passes the check SC-011 asks.

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-09 -->
### T07 (spec US5 scenarios 1 to 6, 9, 11 and 12, FR-012 to FR-016, FR-019, SC-009, SC-010, SC-012: the pilot revised to the GM's review)

- **Approach**: D9, in `docs/process/COORDINATOR_ONLY_ORCHESTRATES/` and `specs/483-process-ident-format/pilot.md`, after the task holding the check (D10's), its refs.json regenerated by `make process-refs` last. The guard-firing counts are run with `make guard-log`, not a script over the logs. No other ident's directory changes (FR-001); then the session returns the pilot to the GM for another review (FR-019).

### T07 Approach (checklist part A)

1. **The goal, in the world.** The GM opens the pilot again and finds his notes of 2026-12-09 met: no always-true line, no path-restating title, no index of the standard set, a why.md that opens with why, a history.md of decisions indexing each measurement run, no quotation of him, the measured self-assessment T06 wrote kept, and a `measurements/` laid out as US5 scenarios 11 and 12 say.
2. **The constraints.** US5 scenarios 1 to 6, 9, 11 and 12; FR-012 to FR-016, FR-019; SC-009, SC-010, SC-012; D9 but its ident.json part (T06's).
3. **Where each comes from.** G: request.md, "The GM's review of the pilot, 2026-12-09"; O: the 2026-12-08 pilot's files and pilot.md at this task's base, and 461's, 464's and 477's tasks for the decisions' figures.
4. **Do they describe the world here?** Each figure history.md gives found in its feature's tasks or measurements before it is written.
5. **The order.** After the check's task, so the pilot lands passing it.
6. **The exits.** Green: the item 9 measurements. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** `make done` green; SC-009's and SC-010's greps empty; CLAUDE.md's, why.md's and history.md's `wc -c` before and after in pilot.md; `find measurements` showing no `measurements/2026-11-29/`, both runs under `results/`, each named in US5 scenario 11's UTC `Z` form, `git-writes.py` and `CLAUDE.md` at `measurements/`; history.md's index naming each run; `git diff --stat` touching no other ident's directory; `make claims-owed KIND=process` run.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** nothing: a revision on review, not a defect.

**Built** (2026-12-09): D10's file, which T06 printed on demand only - `check process-idents --refs <IDENT>` (`make process-refs`) writes `docs/process/<IDENT>/refs.json` (`citations` as `{file, citation}`, `named_by`, `names` as `{file, name}`, sorted, a second run "unchanged"), and the check's `refs::stale`, asked by `ident.rs` for a new-layout ident, refuses it missing or differing, naming the lists that differ and the make command; `refs.json` admitted among a new-layout ident's files, refused in an old one's; an old-layout ident exits 2 (FR-001). Red first (observed 2026-12-09, method: `make rust-test CRATE=rust/gate/crates/checks ONLY="checks::process_idents::"`): 4 of 64 `process_idents` tests failed on T06's code, 64 pass after. Then D9: CLAUDE.md, why.md and history.md rewritten, `measurements/2026-11-29/461-t92-t148/` moved to `results/2026-11-29T17-29-52Z/` (results.md split into `counts.tsv` and `commands.txt`, its conclusions to history.md), `git-writes.py` and a new `CLAUDE.md` at `measurements/`, pilot.md rewritten with each block kept, rewritten or cut; refs.json written last (observed 2026-12-09, method: `make process-refs`'s own line: 4 citations, 26 files naming it, 38 references; SC-011's three present).

**Choices not dictated** (for the review): every file read tracked or untracked-not-ignored, as `cite.rs` reads citations, so the stored file does not change when the hand-in commits what was untracked (T06 read tracked files alone); the 2026-11-29 run's figures kept as data in `counts.tsv`, 461 T92's among them, since the run measured both; history.md's run index names T92's open watch and leaves the 2026-12-09 run unweighed (T10).

**Found and left?**
- The checks crate is red on the base for 477 T296's `pre_review.rs` (regex_scans and measurement_doc, 2 of 420). Not fixed here: another feature's crate and doc, outside this task's files. Filed as T08; lands before T09.
- refs.json goes stale on a change outside its ident and conflicts between branches. Not fixed here: a design choice for the rollout, beyond D10 as written. Filed as T09; lands before the rollout (FR-001).
- The 2026-12-09 run's 476 escapes (observed 2026-12-09, method: its `counts.tsv`), past the audit's falsifier. Not a defect: a finding on the guard for its next audit, not a fault of this task. Filed as T10.


**Performance work?** no

**Decided by a measurement?** no


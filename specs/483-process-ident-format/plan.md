# Implementation Plan: the process ident directory's format - one pilot ident for the GM's review, and the summary on each citation

**Branch**: none (main, in the coordinator's tree) | **Date**: 2026-12-08 | **Spec**: `spec.md` (FAITHFUL, 2026-12-08 round 2, ef9472743a; SC-001's last clause and SC-008 added with this plan, for the spec lint, judged FAITHFUL with it in the plan's round 1, 25a4d67abd)

**Input**: `spec.md`; `request.md`, whose sections the spec points to ("The overnight pilot (2026-12-08)" and "The overnight plan, as the session answered the GM's request (2026-12-08)" set this plan's reach). This plan quotes none of the GM's words; it names the spec's ids.

## Summary

Only what is done before the GM's morning review (spec FR-011): the tooling that does not depend on the new layout's final shape, then the pilot built on it, then 482's proposal written. T01 makes check-process-idents, the process-claims fingerprint, both bundles and the two agent contracts read both layouts (US3, FR-009). T02 adds the `summary` field, its citation check and the rewrite target (US2, FR-006 to FR-008). T03 restyles `COORDINATOR_ONLY_ORCHESTRATES` (US1, FR-001 to FR-005) and runs T02's target on its citation, so it lands passing both. T04 writes 482's proposal (US4, FR-010). The other 103 idents, their summaries and the rewrite of `docs/process/process-idents.md` wait for the GM's review (spec Scope) and are no task here.

## Technical Context

Rust: the gate's `checks` crate (`process_idents/`) and `claims` crate (`claims/process/`: `cite.rs`, `found.rs`, `bundles.rs`), tested by `make rust-test CRATE=<crate>`, `make static` and `make done`; Markdown for the agent contracts, the pilot's files and the two notes. Constraints: FR-001 (no other ident's directory changes), the 20,000-byte bar on each new file (spec Assumptions), no file read whole past its need. Single-artifact target, performance goals and bookends: N/A - no generator or engine change.

## Constitution Check

- **I, II**: N/A - no UI in this repository.
- **III, VII, VIII, IX, XII, XIX**: N/A - no pool content, in-world text, generator, map or placement changes.
- **IV. One canonical home**: PASS - the summary has one home, ident.json, which the card and every citation copy and the check holds them to (FR-007); the GM's words stay in request.md or docs/gm-rulings.md, pointed to from why.md (FR-004).
- **V. Protecting the GM's writing**: PASS - no task edits a request.md or text inside SOURCE markers; FR-005 moves nothing out of a request.md.
- **VI. Verify before reporting done**: PASS - each task section's item 9 names its measurement; `make done` for every task.
- **X. Code discipline**: PASS - T01 and T02 ship Rust: `make static` (lint, format, 100% coverage of both crates), red-green tests first; `process_idents/tests.rs` (625 lines) and `settings.rs` (708) are not grown - new tests go in new files under `process_idents/tests/` and `claims/process/`'s tests beside them.
- **XIII. No known regressions**: PASS - before T01's first edit, `make claims-owed KIND=process` and `l7r-gate.sh check process-idents .` are run on unmodified code; with every ident old, both answer the same after T01 and T02 (D3, D5).
- **XIV. Fix defects where you find them**: PASS - each section's "Found and left?".

## Decisions

Each decision the spec leaves to the plan, with its why. Where the simpler route was taken, the decision says so.

**D1 - four tasks, tooling first.** T01 both layouts, T02 the summary after T01 (both edit `ident.rs`, and FR-007's card check asks T01's layout), T03 the pilot after both, T04 at any time. FR-011 and SC-008 put the tooling before the review; the tooling before the pilot is the coordinating session's instruction (2026-12-08), so the pilot lands passing the checks.

**D2 - the layout, read from the files (US3 scenarios 1-3).** In `ident.rs`, a directory holding `decision.md` and neither `CLAUDE.md` nor `why.md` is old (`decision.md`, `ident.json`, `history.md` required); one holding `CLAUDE.md` and `why.md` and no `decision.md` is new (`CLAUDE.md`, `ident.json`, `why.md`, `history.md` required); any other set is refused, the message naming both layouts' files. The optional files are unchanged; the refusal of an unknown file name admits `CLAUDE.md` and `why.md` only in the new layout. The plan's choice: the layout is read from the files present, no field in ident.json, so no old ident's files change.

**D3 - the fingerprint and both bundles (US3 scenario 4).** `found::decision` becomes the ident's decision files in order: `[decision.md]` for an old ident, `[CLAUDE.md, why.md]` for a new one. The blocks are each file's, folded as decision.md's are today (`found::blocks`), chained in that order. An old ident's blocks and digests are byte-for-byte today's, so the change alone owes no claim a re-check (D5's baseline shows it). The triage bundle's section heading names the ident's files, and its removed and new blocks come from them; the judging bundle copies each of them under `idents/<IDENT>/`, beside ident.json.

**D4 - the agent contracts (FR-009).** `.claude/agents/process-drift.md` and `.claude/agents/claims-triage.md` say, where they name `decision.md`, "`decision.md` (old layout) or `CLAUDE.md` and `why.md` (new layout)", and the verdict example keeps decision.md. Nothing else in them changes.

**D5 - the summary and its check (US2 scenarios 1, 2 and 5).** `cite.rs`'s `Citation` gains the words after its names (`summary`, none where the line ends at the names), the text after ` - `, trimmed, and for HTML the text before `-->`. In `checks`, a new file `process_idents/summary.rs`: ident.json's `summary`, where present, is a string of one line, not empty, at most 120 characters (the spec's GUESS) and holding no `-->` (FR-006); every citation naming an ident with a summary names that ident alone and carries the summary word for word, or is refused with the line to paste (the citation's own comment marker, the ident, ` - `, the summary) and `make process-cite IDENT=<IDENT>` (D6); a new-layout ident with a summary has it in CLAUDE.md's first line, which the pilot writes as `# <IDENT> - <summary>` (the plan's choice: the card's heading, in the citation's form). An ident with no summary passes as today (US2's named exception). A known risk, not a new rule: clippy's `doc_markdown` fix quotes a snake_case or CamelCase word in a Rust doc comment, so a summary holding one is broken by `make lint-fix`; the pilot's summary holds none (T03).

**D6 - the rewrite target (FR-008; the spec leaves its name to the plan).** `make process-cite IDENT=<IDENT>`, running `l7r-gate.sh check process-idents --cite <IDENT> <root>`, a mode beside `--view` and `--owed` (the plan's choice, the simpler route: the reader and the check are already there). For each citation of the ident, from `cite::read`: a line naming it alone has its words after `PROCESS:` replaced by the ident, kept bare or backticked as found, ` - ` and the summary (for HTML, then ` -->`); a line naming several has a new line inserted above it, same indent and marker, carrying the ident and its summary, and the ident taken out of the old line's list (US2 scenario 4: the first line carries the summary, the second the rest, bare). A line already right is left, so a second run changes nothing. An ident with no summary exits 2 naming the field. The root `Makefile` is HELD.

**D7 - the pilot (US1, FR-001 to FR-005).** In T03's order: the search of US1 scenario 4 (answer D's candidates and `git grep -n COORDINATOR_ONLY_ORCHESTRATES -- docs dev specs`) recorded first; the summary written in ident.json (about 80 characters, D5's risk avoided); CLAUDE.md (US1 scenario 1's sections, its size measured by `wc -c` against about 1-1.5 KB), why.md and the appended history.md entry (FR-003) written from decision.md's blocks; a quote held by no request.md or docs/gm-rulings.md entered in docs/gm-rulings.md first (FR-004); decision.md removed; `make process-cite IDENT=COORDINATOR_ONLY_ORCHESTRATES` run, which edits the HELD `rust/guard/src/guards/coordinator_hooks.rs`. The note is `specs/483-process-ident-format/pilot.md`: each block of the old decision.md and its new place (FR-002), each outside item with its size and why it was moved or pointed to (FR-005), and the new layout described, since `docs/process/process-idents.md` may not grow (spec Edge Cases). `docs/process/WHO_MAY_WRITE_WHERE/decision.md` carries a row with the same opening (`git grep`, 2026-12-08); it is listed in the note and not touched (FR-001).

**D8 - 482's proposal (US4, FR-010).** `specs/483-process-ident-format/coverage-sources-proposal.md`, a page or two, answering US4 scenario 1's three questions each under its own heading, from `docs/process/coverage-sources.md`'s headings and the code that reads or writes it (found by `git grep`), read in parts. Nothing it proposes is built; 482's files are not edited.

## Review history

- 2026-12-08, round 1: FAITHFUL.

## Task sections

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

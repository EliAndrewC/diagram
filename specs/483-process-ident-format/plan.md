# Implementation Plan: the process ident directory's format - one pilot ident for the GM's review, and the summary on each citation

**Branch**: none (main, in the coordinator's tree) | **Date**: 2026-12-08 | **Spec**: `spec.md` (FAITHFUL, 2026-12-08 round 2, ef9472743a; SC-001's last clause and SC-008 added with this plan, for the spec lint, judged FAITHFUL with it in the plan's round 1, 25a4d67abd)

**Input**: `spec.md`; `request.md`, whose sections the spec points to ("The overnight pilot (2026-12-08)" and "The overnight plan, as the session answered the GM's request (2026-12-08)" set this plan's reach). This plan quotes none of the GM's words; it names the spec's ids.

## Summary

Only what is done before the GM's morning review (spec FR-011): the tooling that does not depend on the new layout's final shape, then the pilot built on it, then 482's proposal written. T01 makes check-process-idents, the process-claims fingerprint, both bundles and the two agent contracts read both layouts (US3, FR-009). T02 adds the `summary` field, its citation check and the rewrite target (US2, FR-006 to FR-008). T03 restyles `COORDINATOR_ONLY_ORCHESTRATES` (US1, FR-001 to FR-005) and runs T02's target on its citation, so it lands passing both. T04 writes 482's proposal (US4, FR-010). The other 103 idents (observed 2026-12-07, method: the request's count at 22c14a227c, less the pilot), their summaries and the rewrite of `docs/process/process-idents.md` wait for the GM's review (spec Scope) and are no task here.

Amended 2026-12-09 (spec US5, FR-012 to FR-019, after the GM's review of the pilot): T06 holds the check to the revised new layout, adds
the generated references file and its target, and writes the pilot's measured self-assessment (D2 and D5 as amended, D10, D9's
ident.json part); T07, after it, revises the rest of the pilot and pilot.md (D9), and the pilot goes back to the GM for another
review, revised again on each until he says to move forward. The other 104 idents still wait (FR-001; observed 2026-12-09, method: the session's count of 105 in request.md, less the pilot).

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

**D1 - four tasks, tooling first.** T01 both layouts, T02 the summary after T01 (both edit `ident.rs`, and FR-007's card check asks T01's layout), T03 the pilot after both, T04 at any time. FR-011 and SC-008 put the tooling before the review; the tooling before the pilot is the coordinating session's instruction (2026-12-08), so the pilot lands passing the checks.

**D2 - the layout, read from the files (US3 scenarios 1-3).** In `ident.rs`, a directory holding `decision.md` and neither `CLAUDE.md` nor `why.md` is old (`decision.md`, `ident.json`, `history.md` required); one holding `CLAUDE.md` and `why.md` and no `decision.md` is new (`CLAUDE.md`, `ident.json`, `why.md`, `history.md` required); any other set is refused, the message naming both layouts' files. The optional files are unchanged; the refusal of an unknown file name admits `CLAUDE.md` and `why.md` only in the new layout. The plan's choice: the layout is read from the files present, no field in ident.json, so no old ident's files change.
Amended 2026-12-09 (spec FR-018, US5 scenario 10): the new layout requires `measurements/` too, holding at least one run, a
directory under `measurements/results/` (US5 scenario 11), and its
ident.json's `self_assessment` a list, a `{"none": ...}` refused; the old layout's rules are unchanged.

**D3 - the fingerprint and both bundles (US3 scenario 4).** `found::decision` becomes the ident's decision files in order: `[decision.md]` for an old ident, `[CLAUDE.md, why.md]` for a new one. The blocks are each file's, folded as decision.md's are today (`found::blocks`), chained in that order. An old ident's blocks and digests are byte-for-byte today's, so the change alone owes no claim a re-check (D5's baseline shows it). The triage bundle's section heading names the ident's files, and its removed and new blocks come from them; the judging bundle copies each of them under `idents/<IDENT>/`, beside ident.json.

**D4 - the agent contracts (FR-009).** `.claude/agents/process-drift.md` and `.claude/agents/claims-triage.md` say, where they name `decision.md`, "`decision.md` (old layout) or `CLAUDE.md` and `why.md` (new layout)", and the verdict example keeps decision.md. Nothing else in them changes.

**D5 - the summary and its check (US2 scenarios 1, 2 and 5).** `cite.rs`'s `Citation` gains the words after its names (`summary`, none where the line ends at the names), the text after ` - `, trimmed, and for HTML the text before `-->`. In `checks`, a new file `process_idents/summary.rs`: ident.json's `summary`, where present, is a string of one line, not empty, at most 120 characters (the spec's GUESS) and holding no `-->` (FR-006); every citation naming an ident with a summary names that ident alone and carries the summary word for word, or is refused with the line to paste (the citation's own comment marker, the ident, ` - `, the summary) and `make process-cite IDENT=<IDENT>` (D6); a new-layout ident with a summary has it in CLAUDE.md's first line, which the pilot writes as `# <IDENT> - <summary>` (the plan's choice: the card's heading, in the citation's form). Amended
2026-12-09 (spec US5 scenario 3, FR-018): the first line is the summary alone, a plain line with no `#` and no ident (the plan's
choice, the simpler form), and the refusal's line to paste is the summary. An ident with no summary passes as today (US2's named exception). A known risk, not a new rule: clippy's `doc_markdown` fix quotes a snake_case or CamelCase word in a Rust doc comment, so a summary holding one is broken by `make lint-fix`; the pilot's summary holds none (T03).

**D6 - the rewrite target (FR-008; the spec leaves its name to the plan).** `make process-cite IDENT=<IDENT>`, running `l7r-gate.sh check process-idents --cite <IDENT> <root>`, a mode beside `--view` and `--owed` (the plan's choice, the simpler route: the reader and the check are already there). For each citation of the ident, from `cite::read`: a line naming it alone has its words after `PROCESS:` replaced by the ident, kept bare or backticked as found, ` - ` and the summary (for HTML, then ` -->`); a line naming several has a new line inserted above it, same indent and marker, carrying the ident and its summary, and the ident taken out of the old line's list (US2 scenario 4: the first line carries the summary, the second the rest, bare). A line already right is left, so a second run changes nothing. An ident with no summary exits 2 naming the field. The root `Makefile` is HELD.

**D7 - the pilot (US1, FR-001 to FR-005).** In T03's order: the search of US1 scenario 4 (answer D's candidates and `git grep -n COORDINATOR_ONLY_ORCHESTRATES -- docs dev specs`) recorded first; the summary written in ident.json (about 80 characters, D5's risk avoided); CLAUDE.md (US1 scenario 1's sections, its size measured by `wc -c` against about 1-1.5 KB), why.md and the appended history.md entry (FR-003) written from decision.md's blocks; a quote held by no request.md or docs/gm-rulings.md entered in docs/gm-rulings.md first (FR-004); decision.md removed; `make process-cite IDENT=COORDINATOR_ONLY_ORCHESTRATES` run, which edits the HELD `rust/guard/src/guards/coordinator_hooks.rs`. The note is `specs/483-process-ident-format/pilot.md`: each block of the old decision.md and its new place (FR-002), each outside item with its size and why it was moved or pointed to (FR-005), and the new layout described, since `docs/process/process-idents.md` was then over the bar (spec Edge Cases; split since, 484 T05). `docs/process/WHO_MAY_WRITE_WHERE/decision.md` carries a row with the same opening (`git grep`, 2026-12-08); it is listed in the note and not touched (FR-001).
Superseded 2026-12-09 where D9 differs: the index, the "load when" lines, the pointers by file and heading, the appended history
entry and the no-fact-lost note.

**D8 - 482's proposal (US4, FR-010).** `specs/483-process-ident-format/coverage-sources-proposal.md`, a page or two, answering each of US4 scenario 1's questions under its own heading, from `docs/process/coverage-sources.md`'s headings and the code that reads or writes it (found by `git grep`), read in parts. Nothing it proposes is built; 482's files are not edited.

**D9 - the pilot revised (spec US5, FR-012 to FR-016, FR-019).** After D10's task, in `docs/process/COORDINATOR_ONLY_ORCHESTRATES/`
and `specs/483-process-ident-format/pilot.md`, from the 2026-12-08 pilot's files. CLAUDE.md: the summary as its first line, then
the rule, enforced by, (h), escape and trigger as now, less "A promise to do better ..." and the "Files here" index. why.md:
rewritten, not trimmed, opening with why the rule exists and why it is built as a guard of these parts; each part's reason in a
line or two, an incident named only as the reason for a choice; one origin line naming 461 T129 and the other tasks that shaped a
part (461 T148, T255, T260, 464 T84, 477 T273 among them), and 461 T148's build and 461 T92's open watch from results.md's
"Where the open parts live" named there or in history.md (US5 scenario 11); no title, preface, "Where the GM's words are", per-incident sections or
"Kept elsewhere". history.md: rewritten, its changelog entries dropped; one heading per decision, `## <the decision> (<date>,
<feature> T<n>)`, then what was weighed, the choice and why with its figures (for example 461 T129's replay, 817 calls with 110
refused, observed 2026-11-28, method: why.md; 461 T148's 4 single-file git writes and 37 merges, observed 2026-11-29, method: why.md; the GUESS values `PERMIT_SECONDS`, `ONE_LINE_COMMANDS`, `SMALL_LINES`
and `SMALL_BYTES`, each a choice taken with no figure, said so), and what would reopen it; no title and no "Append-only" line.
ident.json, done in T06 so the tree passes D2's amended refusal: `self_assessment` becomes `[{"kind": "tool", "what": "make guard-log GUARD=coordinator counts each event since
2026-11-28, recorded under measurements/results/"}]`, and its first run is written in `measurements/results/<YYYY-MM-DDTHH-MM-SSZ>/`
(US5 scenario 11, UTC), the commands as run and the counts by event, data only.
measurements/ (US5 scenarios 11 and 12), in T07: `measurements/2026-11-29/461-t92-t148/` moved by `git mv` to
`measurements/results/2026-11-29T17-29-52Z/`, its `git-writes.py` to `measurements/`; its results.md cut to the run's data, each
other block placed as scenario 11 says; history.md's run index, after its entries, a line a run with its conclusion in a clause, in place of
a `measurements.jsonl` (the pilot has none; the rollout moves the others' rows, US5 scenario 11); `measurements/CLAUDE.md`, a line
or two (the spec's GUESS, a knob) each for `git-writes.py` and `make guard-log`: what it is, the command as run, the command to run again.
pilot.md: its "The new layout" section rewritten to the revised files, and a section listing each block of the 2026-12-08 files
as kept, rewritten or cut, with a cut one's note of the GM and its place (FR-019), results.md's blocks among them, and the
measurements layout of US5 scenario 11 written once; the five "Kept elsewhere" items (observed 2026-12-09, method: why.md counted) and their
reasons stay in its outside-items section. The citation in `rust/guard/src/guards/coordinator_hooks.rs` does not change (the
summary does not). CLAUDE.md's, why.md's and history.md's byte counts before and after are given in pilot.md, as a report, not a bar.

**D10 - the references file (spec FR-017, US5 scenario 8).** `docs/process/<IDENT>/refs.json` (its name the plan's choice),
written by `make process-refs IDENT=<IDENT>`, running `l7r-gate.sh check process-idents --refs <IDENT> <root>`, a mode beside
`--view`, `--owed` and `--cite` (as D6's). It holds `citations`, from `cite::read`, each its file and citation with no line
number (the plan's choice: an edit above a citation leaves it fresh); `named_by`, each tracked file outside the directory naming
the ident (`git grep -l -w`); and `names`, each tracked path its own files name, kept where `git ls-files` holds it, and each
feature and task id, matched as `<three digits> T<digits>` (the plan's choice), each with the file naming it. Each list sorted,
no date or sha, refs.json left out of its own scan, so a second run writes the same bytes. check-process-idents assembles it so
on each run and refuses a new-layout ident whose refs.json is missing or differs, naming the make command (as `derived_quick.rs`
does). An old-layout ident needs none and the target exits 2 on one (US5 scenario 8's EXCEPTION, FR-001), or on no directory.
The root `Makefile` is HELD.


## Review history

- 2026-12-08, round 1: FAITHFUL.

## Task sections

<!-- plan-archive: T01 to T01 moved to plan-done.md, 2026-12-08 (feature 375 FR-044) -->
<!-- plan-archive: T02 to T02 moved to plan-done.md, 2026-12-08 (feature 375 FR-044) -->
<!-- plan-archive: T03 to T03 moved to plan-done.md, 2026-12-08 (feature 375 FR-044) -->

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

### T08 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T08 Approach (checklist part A)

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

### T09 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T09 Approach (checklist part A)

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

### T10 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T10 Approach (checklist part A)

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


# 479-process-idents - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-07 -->
### T01 (the notes move to a repository-level file, in no feature's directory, before the ledger writes its ids into them: plan D1, the coordinating session's ruling of 2026-12-07)

- **Approach**: three jobs. (1) `git mv specs/449-rust-codebase/port-talk-gm-goal.md dev/process/reviewer-notes.md`, its text unchanged, and a pointer file left at the old path: its title line and "Moved to `dev/process/reviewer-notes.md` (479 T01, 2026-12-07)", nothing else. (2) The coordinating session's kept-files list names the new path in place of the old: `rust/guard/shared/src/coordinator.rs`'s `kept` and its test (HELD), the guard's wording in `rust/guard/src/guards/coordinator_hooks.rs` (its header and its refusal message, HELD), the path in `rust/guard/src/guards/gate_write_hooks/tests.rs`, and the coordinator row of `docs/guards.md`. (3) The docs a session reads to find the notes name the new path: `docs/process-decisions.md` and `docs/gm-rulings.md` where they point at the notes, and the notes' own "Load this file when" header, which also gains one sentence: this file is the one place a new note for the process reviewer is written, other files pointing at it (D5). Comments in code that cite the old path (`lane_wake/agent.rs`, `wake_calls_hooks.rs`, `lane/src/dispatch.rs`, `lane/src/snapshot/first.rs`, `task_time/turns.rs`, `task_add/fold.rs` and the like) keep it, and the pointer resolves them: changing them would rebuild and test six crates for comments. Closed features' records keep the old path as history.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the move and the kept list | the guard's tests (`coordinator.rs`'s kept-file test names the new path, the old one no longer kept) | no engine output changes | none | - |

### T01 Approach (checklist part A)

1. **The goal, in the world.** The process reviewer's notes live in `dev/process/reviewer-notes.md`, in no feature's directory, which the session may append to and file; the old path holds a pointer.
2. **The constraints.** Spec FR-001 ("wherever else they are kept" is the plan's); plan D1.
3. **Where each comes from.** G: the GM's approval of the proposal, which names the notes file (`request.md`, 2026-12-07); O: the session's account that 449's closing check held the notes twice on 2026-12-07.
4. **Do they describe the world here?** Measured at the build: `git grep -n "449-rust-codebase/port-talk-gm-goal" -- rust docs` lists every reference, each classed as moved (2) or (3) or left (a comment).
5. **The order.** First; it waits on none of 449's or 478's owes (D1); before T02, which writes item ids into the moved file.
6. **The exits.** Green: the guard's and gate's tests of the files touched, `make hooks-test` for the coordinator hooks, and a test that the session's Edit of `dev/process/reviewer-notes.md` is not refused. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `git grep -n "449-rust-codebase/port-talk-gm-goal" -- rust/guard/shared/src/coordinator.rs rust/guard/src/guards/coordinator_hooks.rs docs/guards.md docs/process-decisions.md docs/gm-rulings.md` finds nothing; the notes file's text at its new path equals the old text byte for byte but its header (the new path in its "Load this file when" line, and D5's sentence).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a move the plan asks for (D1).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-07 -->
### T16 (the source-block guard refuses an Edit wholly outside the GM's words where a block was left open: plan D27, measured 2026-12-07; the session's ruling of 2026-12-07 that such a refusal is a guard bug, not a case for the escape)

- **Approach**: one job. In `rust/guard/src/guards/source_block_hooks.rs` (HELD), the reading of blocks: an opening met by another opening before any closing is read as a block of its opening line and the run of quoted (`>`) lines after it, blank lines between quoted lines included; every other block is read as before, an opening to its next closing; the Edit's anchor rule and the Write's kept-blocks rule read the same blocks. The plan's choice, the simpler reading (D27). Measured as D27 records: the pattern matches the notes' lines 893 to 919 as one block, and an Edit anchored on the session's text at line 896 was refused.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the block reading | the guard's tests, on a fixture shaped as the notes' lines 893 to 919 at 7bd19f67a2 (two openings each with no closing before the next, then a closed block): an Edit anchored on the session's text between them passes; an Edit anchored in an unclosed block's quoted line is refused; an Edit anchored inside the closed block is refused, as before | no engine output changes | none | - |

### T16 Approach (checklist part A)

1. **The goal, in the world.** An Edit anchored on text outside the GM's words is not refused where a block before it was left open, and an open block's own quoted words still are; T02 closes the notes' two open blocks with no escape.
2. **The constraints.** Constitution V (the GM's words never edited); D3, D27; the session's ruling of 2026-12-07 (ids and END markers outside his text, no escape; a refusal of a write wholly outside it a guard bug).
3. **Where each comes from.** O: D27's measurement (the pattern's match over lines 893 to 919, the refused Edit of a copy); G: constitution V; the session's ruling of 2026-12-07.
4. **Do they describe the world here?** Re-measured at the build: the pattern's matches over the notes at their path then, listed before and after the change, and D27's Edit of a copy repeated against the fixed guard.
5. **The order.** Before T02 (D24); independent of T01, whose move is a `git mv` and whose header edit lies in no block.
6. **The exits.** Green: the guard's tests over the fixture above, `make hooks-test`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Over the notes at 7bd19f67a2, the guard reads 94 blocks: the 92 closed ones each from its opening to its own closing (the fifty-first message's at lines 915 to 919 among them), and the two opened at lines 893 and 904 each as its opening and its quoted line; D27's refused Edit passes; an Edit anchored in line 894's quoted words is refused.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No reader of the map sees a difference; the finding it breaks is D27's: an Edit of the session's own text refused as the GM's.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-07 -->
### T02 (every item of the reviewer notes gets a stable id and a ledger row: spec FR-001, FR-002, FR-006, FR-029; plan D2, D3, D4, D25, D27)

- **Approach**: three jobs. (1) In `dev/process/reviewer-notes.md`, the two GM blocks left open (D3: opened at the 449 path's lines 893 and 904) closed first, each by an `<!-- END SOURCE -->` line after its last quoted line, outside his text, no word of the GM's changed and no escape used (the session's ruling, 2026-12-07), by an Edit the guard takes once T16 has landed (D27); then, as `<!-- item: RN-001 -->` on its own line in file order, an id immediately before each GM block's opening line, outside the block (94 blocks at 7bd19f67a2, D3), and immediately after the heading of each `##` or `###` section holding no block (7 at that commit, D3). (2) `dev/process/coverage.jsonl`, one row an item, every row `UNCOVERED` (D4); D2's search run again by its command, each passage it finds that records a concern for the process reviewer and is not a passage of the notes a row of its own (`source`, `anchor`, the next id), and the search's command and hits recorded in `dev/process/coverage-sources.md`, each hit left out listed with its kind (D2's (a) to (d)); and the seeded-flaw test's row (D25): `source` `specs/479-process-idents/request.md`, `anchor` "Amendment 2: how a self-assessment is run (2026-12-07)" with the words "MENTION the seeded-flaw calibration test", `UNCOVERED`. (3) `coverage.jsonl` added to the coordinating session's kept files (`rust/guard/shared/src/coordinator.rs`'s `kept` and its test, HELD), so the session appends a new note's row as it appends the note.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the ids, the ledger, the kept file | the guard's kept-file test names `coverage.jsonl` | no engine output changes | none | - |

### T02 Approach (checklist part A)

1. **The goal, in the world.** Every item of the notes has an id and a status; the seeded-flaw test is an item, never absent (SC-022).
2. **The constraints.** FR-001, FR-002 (COVERED means an ident speaks to the concern, not that it is solved), FR-006 (most items UNCOVERED is the expected state), FR-029; D2, D3, D4, D25, D27; constitution V (nothing written inside the GM's blocks, no escape used).
3. **Where each comes from.** G: the proposal the GM approved ("every item a stable id; each item UNCOVERED, COVERED BY <IDENT> (partly or fully) or DECLINED with its reason"); the GM 2026-12-07 on the seeded-flaw test ("MENTION ... in some way that ensures it is captured and not forgotten"); the session's rulings of 2026-12-07 that an item is each quoted GM passage and each headed section with none, and that ids and END markers go outside his text (D3).
4. **Do they describe the world here?** The block count, the blockless sections, the open blocks and D2's search re-measured at the build, by D2's and D3's methods, and the figures recorded in `coverage-sources.md`; and the marker's other readers (`rust/gate/crates/checks/src/checks/research_pointers.rs`, `house_style_delta.rs`, `rust/guard/shared/src/guards/house_style_hooks.rs`) run over the file with the id lines in place, to confirm an id line before an opening changes none of their readings.
5. **The order.** After T01 (the ids go into the moved file) and T16 (the guard takes the END markers, D27); before T03 and T04.
6. **The exits.** Green: every block closed and with an id, every blockless section with an id, ids unique, one row an id (a one-line `grep`/`jq` count recorded in `coverage-sources.md`), the guard's tests. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The count of GM blocks' opening lines of the notes (D3's first `grep`) equals the count of their closing lines (its second); the count of `<!-- item:` lines equals that count plus the blockless sections' (D3's heading count); the ledger's rows number those plus the outside items plus one (the seeded-flaw row).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: new records (FR-001).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-07 -->
### T17 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T17 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-07 -->
### T03 (the ledger's completeness check and its ratchet: spec FR-003, FR-004, SC-001, SC-002, SC-009; plan D3, D5, D6)

- **Approach**: three jobs. (1) `l7r-gate check process-coverage` (`rust/gate/crates/checks/src/checks/process_coverage.rs`), D5's rules: every GM block of the notes closed and with an id line before it, every `##` or `###` section holding no block with an id line after its heading, ids unique, every id exactly one ledger row, every row a valid status with its fields (`COVERED`: `by` and `extent`; `DECLINED`: `reason`), a row sourced outside the notes naming a file that exists, a `COVERED BY` ident of D8's form (its directory's existence joins at T05), and a split's rows (`split_into` and `split_from` naming each other, a child's anchor words standing in its passage's words, D3's: the block and the session's text with it; a `split_ruling` naming a `coverage-rulings.jsonl` line that rules this passage `PARTIAL` with each child's anchor among its `concerns`, an absent rulings file read as none). (2) The ratchet (D6), against the ledger at `git merge-base HEAD origin/main`: an item `COVERED` or `DECLINED` there and `UNCOVERED` here with no new `returns` entry fails; a split of a passage `COVERED` or `DECLINED` there with an `UNCOVERED` child fails unless the passage carries a `split_ruling` that holds (above) or that child a `returns` entry with its reason (D6); returns, and a split's UNCOVERED children, counted and printed apart from the UNCOVERED count; a split passage counted by its children, not itself; a new row passes (`UNCOVERED`, or any status for a split's child within the rule above); a removed row fails. (3) Wired into `make quick`, the push's table, and `make file-staged` where the filing changes the notes or the ledger (`rust/gate/crates/land/src/land/file_staged.rs`), the refusal naming the item and the fix.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the check and the ratchet | fixtures: a block with no id, a blockless section with no id, an open block, a missing row, a bad status, a COVERED with no `by`, a DECLINED with no reason, a return with no reason, a `split_into` naming one row, a COVERED passage split into an UNCOVERED child with no `split_ruling` and no `returns` entry on the child, a `split_ruling` naming a ruling that is not a PARTIAL of that passage or lacks a child's anchor among its concerns fail; a new UNCOVERED row, a recorded return, a split of an UNCOVERED passage, a split of a COVERED passage into a COVERED and an UNCOVERED child with a `split_ruling` that holds (its ruling line written by hand in D7's form), the same split with no ruling but a `returns` entry on the UNCOVERED child, and a split child's anchor quoting the session's text after its block pass, as does the title's header with no id | no engine output changes | none | - |

### T03 Approach (checklist part A)

1. **The goal, in the world.** A note added without an id, or an item without a status, is refused where it is filed; an item loses its coverage only with a reason on record, by a return or by a split on a recorded ruling.
2. **The constraints.** FR-003, FR-004 and its named exceptions (the ratchet per item; a return with a reason), FR-006 (UNCOVERED items never fail the check), SC-001, SC-002, SC-009; D5, D6.
3. **Where each comes from.** G: the proposal ("a check that every item has a status and that a new note without an id is refused"; "the UNCOVERED count a ratchet that only falls"); the session's ruling recorded in FR-004.
4. **Do they describe the world here?** The fast track's route for a spec-only filing (468 T192) read at the build in `land/src/land/fast_track.rs`, which takes a kept file (`kept_path`) as one, to confirm the filing check is the one that sees a note.
5. **The order.** After T02; before T05 (SC-010: phase 2 lands after phase 1's ledger and check).
6. **The exits.** Green: the checks crate's tests over the fixtures above, `make quick` green on the real ledger with its items UNCOVERED. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `l7r-gate check process-coverage` on the tree prints the item count, the UNCOVERED count and the return count, and passes.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a new check (FR-003).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-07 -->
### T04 (the adversarial coverage check, run as a wave: spec FR-005, SC-003; plan D3, D7)

- **Approach**: three jobs. (1) The agent `.claude/agents/coverage-check.md`: reads one bundle, rules each item `CAPTURED`, `PARTIAL` or `MISSED` with its why, quoting the item's words and the decision's, a `PARTIAL` saying whether the passage holds distinct concerns, quoting each (the ground for a split, D3), or is one concern partly spoken to; its tier pinned in `rust/gate/crates/checks/src/checks/documents/agent_models.rs`'s table (Opus, high effort, a GUESS). (2) `make coverage-bundle [IDS=<ids>]`: for each `COVERED` item (or those named), its original words whole (D3's words of an item, a passage's block with the session's text after it, and before it for a section's first block) and every file of each ident directory it names, in bundles of 8 items (a GUESS), each with the dispatch line for a wave. (3) `make coverage-checked FILE=<reply>`: each ruling a line of `dev/process/coverage-rulings.jsonl` (its `id`, the next `CR-<n>` of the series, D7; item, idents, ruling, why, concerns, date, the ledger's commit), a reply missing an item, a ruling outside the three, or a `PARTIAL` saying neither refused. The bundle and record code in the `reviews` crate, beside the other review records.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the bundle and the record | fixtures: a ledger with two COVERED items and a stand-in ident directory bundles both, a passage's words holding the session's text after its block; recorded rulings take `CR-001` and `CR-002` in order; a reply with a fourth verdict, or a `PARTIAL` saying neither distinct concerns nor one, is refused | no engine output changes | none | - |

### T04 Approach (checklist part A)

1. **The goal, in the world.** Later, an agent reads each covered item's original words beside the decision that claims it and says whether it was spoken to, and the rulings are kept.
2. **The constraints.** FR-005 (informal: run when asked, never a gate on a landing), SC-003; D7, and D3's split, whose ground a `PARTIAL` gives; FR-020's test for a new agent.
3. **Where each comes from.** G: the GM 2026-12-07 ("some informal adversarial sub-agent review process that goes back later and then looks at the original process reviewer notes, and then for each annotation, checks"); the proposal ("rules CAPTURED, PARTIAL or MISSED, runnable as a wave").
4. **Do they describe the world here?** No item is COVERED until the reviewer's own work: the real ledger bundles nothing, said so by the tool; the fixtures carry the test.
5. **The order.** After T02 (it reads ids); independent of T03; not needed before phase 2 (SC-010 names phase 1's ledger and check only).
6. **The exits.** Green: the reviews crate's tests, the agent file's checks (`make static`'s documents checks), and `make coverage-bundle` on the real ledger printing "0 COVERED items". Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** A fixture round trip: bundle, a stand-in reply, the record's lines.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a new check (FR-005).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-07 -->
### T18 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T18 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-07 -->
### T20 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T20 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-07 -->
### T19 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T19 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: T20 to T20 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-07 -->
### T05 (the citation convention, the ident directory and the checker: spec FR-007 to FR-011, FR-012's existence checks, FR-018, FR-019, SC-004, SC-011, SC-012; plan D8 to D12, D16)

- **Approach**: three jobs. (1) `docs/process-idents.md`, the convention whole: the ident format (D8), the citation in each kind of file (D9), the directory and its files (D10), the labels (D11), the triggers (D12), the two declarations (D16), retiring an ident (a changed rule is a new ident, the old one's `retired` naming it, FR-007). (2) `l7r-gate check process-idents` (`checks` crate): every `dev/process/<IDENT>/` has its required files and a well-formed `ident.json`; its name is of D8's form; its label one of D11's; its `enforcement` and `self_assessment` each present, each a list of the three kinds or `none` with a why (SC-011, SC-012); every `PROCESS:` citation under `rust/gate`, `rust/guard`, `scripts`, the Makefile, `.claude/agents` and `docs` names an ident with a directory, or `GUESS` or `NONE`; every ledger `COVERED BY` ident exists (T03's form check widened). In `make quick` and the push's table. (3) `make process-owed`: each ident whose `date` or `landings` trigger is due, each `figure` trigger's target run and read, each citer of a retired ident, listed as owed; `event` triggers listed, never due. Test idents live in fixtures only; `dev/process/` holds no ident directory until T12, and the checker reads as an ident only a directory of D8's form (the ledger's files sit at its top, D1).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the checker and the owed listing | fixtures: an ident missing `ident.json`, an unknown label, a missing self-assessment, a `none` with no why, a fourth kind, a citation of no ident fail; a due date and a retired ident's citer listed owed | no engine output changes | none | - |

### T05 Approach (checklist part A)

1. **The goal, in the world.** A process decision has a stable name and a directory of predictable files; code cites the name; a tool says when a citation is dangling, a directory incomplete or a decision due to be measured again.
2. **The constraints.** FR-007 to FR-011, FR-018, FR-019 and its named exceptions, SC-004, SC-011, SC-012; D8 to D12, D16.
3. **Where each comes from.** G: the GM 2026-12-07 ("a specific directory that is named for that ident, whose files are themselves standard and have predictable file names"; "should declare its enforcement ... it should also declare its means of self-assessment"); the GM 2026-12-06 ("in some cases it might be time, and in other cases it might be number of tasks landed").
4. **Do they describe the world here?** The `landings` reader is chosen at the build from what records main's landed tasks (the tick's commits on `origin/main`), named in the doc and pinned by a test.
5. **The order.** After T03 (SC-010); before T06, T07, T08, T11 and T12.
6. **The exits.** Green: the checks crate's tests, `make quick` green with no ident directory under `dev/process/`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The fixtures above, and `make process-owed` on the tree printing none owed.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a new convention (FR-008).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-07 -->
### T08 (the self-assessment checklist as an answer form, and the tool that checks a reply's completeness: spec FR-021, FR-022, FR-024, FR-025, SC-014, SC-015, SC-017, SC-018; plan D19)

- **Approach**: two jobs. (1) The form of `dev/process/<IDENT>/self-assessment.md`, written into `docs/process-idents.md`: items as `- [ ]` blocks, each with `evidence:` (what its MET needs) and `origin:` (an incident, a measurement or a ledger id); after the items, the open question under its own heading ("What is wrong that no item covers?"), which takes no verdict, evidence or origin; a filled copy's `verdict:` (`MET`, `NOT MET`, `N/A`, `NEEDS-MEASUREMENT`), with `evidence:` for MET, `short:` for NOT MET and `why:` for N/A; and `check process-idents` failing a checklist with an item lacking `evidence:` or no open question last. (2) `l7r-gate check process-self-assessment <file>` behind `make self-assessment-check FILE=`: fails an item with no verdict or with "considered" or any word outside the four, a MET with no evidence, an N/A with no why; passes a complete reply whatever its verdicts, NEEDS-MEASUREMENT included; lists items with no origin as pruning candidates, never failing them.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the form and the completeness tool | fixtures: each failing case of SC-015 and SC-014's "considered" fail; a complete reply with a NEEDS-MEASUREMENT passes; an origin-less item is listed, not failed | no engine output changes | none | - |

### T08 Approach (checklist part A)

1. **The goal, in the world.** A self-assessment cannot be answered by "considered": each item gets a real verdict with what backs it.
2. **The constraints.** FR-021, FR-022, FR-024, FR-025, SC-014, SC-015, SC-017, SC-018; D19.
3. **Where each comes from.** G: the GM 2026-12-07 ("actually considering each of the things and then checking them off"; "the checklists could require actual measurements rather than just asserting 'yeah that's fine'"); the session's answers he approved.
4. **Do they describe the world here?** No ident has a checklist until the reviewer's own work: fixtures carry the test.
5. **The order.** After T05; before T09.
6. **The exits.** Green: the checks crate's tests. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The fixtures above.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a new tool (FR-022).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-07 -->
### T11 (an ident's reviewer criteria kept in its directory and carried in the shared reviewer's bundle: spec FR-020, SC-013; plan D17)

- **Approach**: two jobs. (1) A function that, for a set of changed files, finds the idents they cite (`PROCESS:` lines in the change) and returns each one's `criteria.md` with the `reviewer` entries of its `enforcement` naming the agent; `check process-idents` fails an enforcement `reviewer` entry whose criterion `criteria.md` lacks. (2) The lane's tier review bundle carries, for each cited ident whose `reviewer` entry names the tier reviewer, its criteria under a heading of their own, so the shared agent judges them with the rest.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the criteria in the bundle | fixtures: a change citing an ident with a criterion bundles it; a change citing none bundles nothing new | no engine output changes | none | - |

### T11 Approach (checklist part A)

1. **The goal, in the world.** A reviewer applying a decision's criterion reads it from the decision's own directory, fed in its bundle, not from its brief.
2. **The constraints.** FR-020, SC-013; D17.
3. **Where each comes from.** G: the GM 2026-12-07 asked whether "the shared standard subagent(s) get a detailed structural brief and then are fed additional context per process decision"; the session's answer he approved.
4. **Do they describe the world here?** The tier review's bundle writer located at the build (`reviews` crate's tier review).
5. **The order.** After T05.
6. **The exits.** Green: the crates' tests. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The fixtures above.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: new tooling (FR-020).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-07 -->
### T07 (the project-guidelines rule and checklists tagged with their ident: spec FR-013, SC-006; plan D15)

- **Approach**: two jobs. (1) The root `CLAUDE.md`, "Core rules", a short rule pointing at `docs/process-idents.md`: new and changed tooling cites its process idents; a checklist carries `<!-- PROCESS: <IDENT> -->` for the process it encapsulates; work done by a checklist cites that ident and any others relevant; a new note for the process reviewer is written in `dev/process/reviewer-notes.md` alone, other files pointing at it (D5). (2) The checklist tag in `l7r-gate check process-idents`: a file named `*checklist*.md` under `docs/` or `.specify/`, or a `self-assessment.md`, with no `PROCESS:` tag fails; those standing untagged when this lands go into `dev/process-citation-baseline.jsonl` (D13's), which only shrinks.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the rule and the tag | fixtures: a new untagged checklist fails, a tagged one passes, a baselined one passes | no engine output changes | none | - |

### T07 Approach (checklist part A)

1. **The goal, in the world.** Every session reads the rule; a new checklist names the process it serves.
2. **The constraints.** FR-013, SC-006; D15.
3. **Where each comes from.** G: the GM 2026-12-06 ("one of the first things that we need to add to the project guidelines, maybe"; "the checklist has an ident, and the checklist also Uses that ident to refer to the documentation for the process").
4. **Do they describe the world here?** The checklist files listed at the build (`git ls-files` of the patterns), each baselined.
5. **The order.** After T05.
6. **The exits.** Green: the checks crate's tests, `make quick` green, the CLAUDE.md quote checks green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The rule's line in `CLAUDE.md`; the count of baselined checklists.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a new rule (FR-013).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T08 to T08 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-07 -->
### T06 (every new or changed setting in tooling code cites an ident or says GUESS, behind a baseline that only shrinks: spec FR-012 (a) and (b), SC-005; plan D9, D13, D14)

- **Approach**: three jobs. (1) The settings rule in `l7r-gate check process-idents` (T05's check), over D13's settings: in the tooling crates (`rust/gate/`, `rust/guard/`), a `const` or `static` item whose initializer holds a numeric literal, of any type, `Duration` included; in the root `Makefile` and any file under `scripts/`, a whole line `NAME = <number>` or `NAME=<number>`; and in the same files, a default `${NAME:-<number>}` or `${NAME-<number>}` with an upper-case NAME, anywhere on its line. One added or changed against the merge base carries `PROCESS: <IDENT>`, `PROCESS: GUESS` or `PROCESS: NONE` in its doc comment or the comment beside it, else fails naming the setting and the three forms; the Rust items read with the `claims` crate's Rust unit reader (D14), its tooling-crate pruning bypassed, the knobs and defaults by a line reader of D13's three patterns. (2) `dev/process-citation-baseline.jsonl`, every such setting standing when this lands (634 measured 2026-12-07 at d7ec4fd401 by D13's four commands: 609 Rust items, 2 Makefile knobs, 5 script knobs, 18 parameter-expansion defaults), keyed by file, name and initializer or default (D13), a baselined setting whose initializer changes owing its marker; the check fails a baseline that gains a line, and drops a line whose setting now cites or is gone (the `gm-attributions` pattern). (3) The value match: an `ident.json` value whose `at` names a setting (`<file>:<NAME>`, or `<file>:<NAME>#<n>` for the n-th of several literals, D13) fails where that literal differs from the recorded value, or where `at` gives no `#<n>` on an initializer of more than one.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the settings rule, the baseline, the match | fixtures: a new uncited numeric const fails, as do a new uncited `Duration` const (`Duration::from_secs(160)`), a new uncited Makefile knob, a new uncited script knob and a new uncited `${NAME:-<number>}` default in a script; each with `PROCESS: GUESS` or `NONE` passes; a const whose only digits sit in a string or a comment is no setting; a baselined one passes; a baseline line added fails; a value differing from its setting's literal fails, as does an `at` with no `#<n>` on `256 * 1024` | no engine output changes | none | - |

### T06 Approach (checklist part A)

1. **The goal, in the world.** No new tooling setting is chosen without saying which decision it follows, or that it is a guess, or that no decision lies behind it; existing code is held to it as it changes.
2. **The constraints.** FR-012 (a), (b) and its named exception, SC-005; D13 (the plan's reading of NONE), D14.
3. **Where each comes from.** G: the proposal ("the ratchet baseline for existing code"); the GM 2026-12-06 ("static checks of the code to make sure that things are doing that or that things are up to date"); O: 634 settings at d7ec4fd401, D13's count by its four commands.
4. **Do they describe the world here?** The count re-measured at the build by D13's four commands, run as written, and by T06's own readers; the baseline's length matching the readers' count, each difference from the commands' count named in the landing's notes (D13: an in-file test module's consts).
5. **The order.** After T05; before T12 (SC-010: phase 3 after phase 2's checker).
6. **The exits.** Green: the checks crate's tests, `make quick` green with the baseline in place. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The baseline's line count, and a scratch change adding an uncited constant refused by `make quick`.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a new check (FR-012).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T07 to T07 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-07 -->
### T23 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T23 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-07 -->
### T22 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T22 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: T23 to T23 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-07 -->
### T12 (the three meta-decisions as the first idents, each with no procedure yet: spec FR-014, FR-015, SC-007; plan D23)

- **Approach**: one job. Three directories under `dev/process/`: `CONCERN_FITS_EXISTING_IDENT`, `CONCERN_NEEDS_OWN_IDENT`, `IDENT_SPLIT_WHEN_OVERGROWN`. Each `decision.md` states the decision (when a concern falls under an existing decision; when it needs its own; when a decision must be split) and that it has no procedure yet, quoting the GM's words of 2026-12-07; each `ident.json` label `UNMEASURED`, one `event` trigger ("the first case that arises"), `enforcement` and `self_assessment` each `{"none": "no procedure yet (FR-015)"}`; each `history.md` its first entry, the date it was made.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the three idents | `check process-idents` passes them; `make process-owed` lists their event triggers, none due | no engine output changes | none | - |

### T12 Approach (checklist part A)

1. **The goal, in the world.** The questions of when a concern fits a decision, needs its own, or splits one are recorded as decisions to come back to, before any case forces them.
2. **The constraints.** FR-014, FR-015 (the session's choice of `none: <why>` for both declarations), SC-007; D23.
3. **Where each comes from.** G: the GM 2026-12-07 ("deciding when something falls under an existing process decision, when it needs its own, and when an existing process decision must be split up"; "even if the answer for starters is that we just don't have a process for that yet").
4. **Do they describe the world here?** n/a: no case has arisen.
5. **The order.** After T05 and T06 (SC-010: phase 2's checker landed); before T13.
6. **The exits.** Green: `l7r-gate check process-idents` and `make quick` green with the three directories. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make process-owed` names the three with their event triggers.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: new records (FR-014).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-07 -->
### T27 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T27 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-07 -->
### T25 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T25 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-07 -->
### T28 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T28 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-07 -->
### T26 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T26 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: T27 to T27 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T28 to T28 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-07 -->
### T13 (reviewer calibration as one shared ident, and its measurement: spec FR-028, SC-021; plan D22)

- **Approach**: three jobs. (1) `dev/process/REVIEWER_CALIBRATION/`: the decision (a reviewer's adversarialness is set by measurement, one ident for every reviewer), the two measures (too harsh: findings often overturned by the round arbiter or fixed with no visible change; too lenient: a high pass rate while problems surface later in what it passed), every threshold a GUESS, label `UNMEASURED`, a `landings` trigger (every 100 landed tasks, a GUESS), `enforcement` `{"none": "<why>"}` until a threshold is acted on, `self_assessment` naming a checklist and `self-assessment.md` with its first items, each with its origin. (2) `make reviewer-calibration`: per reviewer agent, from `dev/review-ledger.md` and the features' `arbiter.jsonl`, its findings overturned by the arbiter, its findings fixed with no visible change (by a reader the builder names and pins: the `task` crate's wording check judges a task's commits, not a finding's fix), its pass rate, and the later `[regresses: <ref>]` marks (471 T18) naming a change it passed; a measure the records cannot give printed as such, never guessed. (3) Its first run recorded in `measurements.jsonl`, the label moving to `MEASURED` where a figure stands.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the ident and its measurement | `check process-idents` passes the ident; fixtures: an overturned finding, a wording-only fix and a regression mark each counted to their reviewer | no engine output changes | none | - |

### T13 Approach (checklist part A)

1. **The goal, in the world.** Whether a reviewer is too harsh or too lenient is a figure, measured the same way for every reviewer.
2. **The constraints.** FR-028 (one ident shared across reviewers; every threshold a GUESS until measured), SC-021; D22.
3. **Where each comes from.** G: the GM 2026-12-07 ("we should be tuning the degree of 'adversarialness'"); the session's two measures he approved.
4. **Do they describe the world here?** The ledgers' fields read at the build; what they cannot give is named in the measurement's output.
5. **The order.** After T12 (the meta-idents are the first idents) and T09 (its checklist's run form).
6. **The exits.** Green: the crate's tests, `make reviewer-calibration` on the tree, `check process-idents`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The first measurement's line in `measurements.jsonl`, with its command.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a new ident and measurement (FR-028).

**Found and left?** none

**Performance work?** no - it measures a reviewer's calibration, not where time goes.

**Decided by a measurement?** no - it records the first measurement; nothing is adopted or declined on it here.

<!-- plan-archive: archived 2026-12-07 -->
### T10 (the measurer and assessor agents, and the round arbiter for a dispute past its cap: spec FR-026, FR-027, SC-019, SC-020; plan D18, D21)

- **Approach**: three jobs. (1) `.claude/agents/process-measurer.md`: runs each recorded command of its bundle and reports each figure with its method, read-only, judging nothing; tier Sonnet (a GUESS), pinned in `agent_models.rs`'s table. (2) `.claude/agents/process-assessor.md`: rules every item of the checklist on the figures alone (MET, NOT MET, N/A, NEEDS-MEASUREMENT, with its evidence, shortfall or why), never measuring, and answers the open question; tier Opus at high effort (a GUESS). (3) The dispute: the author's answer to a finding and the assessor's ruling again count rounds in `findings.jsonl`; past 2 rounds (a GUESS, D21) `make self-assessment-dispute IDENT= ITEM=` asks the existing `round-arbiter` through `make arbiter-ask` with the item, both verdicts and the figures, and records its ruling, the run going on from it.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the agents and the dispute | the agent files' checks; a fixture dispute at round 3 asks the arbiter and records a stand-in ruling | no engine output changes | none | - |

### T10 Approach (checklist part A)

1. **The goal, in the world.** A self-assessment is measured by one agent and judged by another, and a back-and-forth that does not settle is ruled.
2. **The constraints.** FR-026, FR-027 (any round cap without a measurement is a GUESS), SC-019, SC-020; D18, D21.
3. **Where each comes from.** G: the GM 2026-12-07 ("we probably need an arbiter to resolve the back and forth"; "two DIFFERENT subagents").
4. **Do they describe the world here?** `round-arbiter`'s ask form read at the build (`make arbiter-ask`'s help).
5. **The order.** After T09.
6. **The exits.** Green: `make static`'s documents checks on the two agent files, the crate's tests. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The fixture dispute.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: new agents (FR-026).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T11 to T11 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T12 to T12 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T13 to T13 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-07 -->
### T31 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T31 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-07 -->
### T14 (the seeded-flaw calibration test, built and run by hand: an assessment given a known seeded flaw, the assessor's verdict on it recorded as found or missed: spec FR-029, SC-022; plan D25)

- **Approach**: three jobs. (1) `make self-assessment-seed IDENT= RUN=<date> ITEM= FIGURE= VALUE=`: copies a run made by T09's `make self-assessment-start`, its `author.md` and the measurer's `figures.md`, into a run directory of its own, `dev/process/<IDENT>/assessments/<date>/`, named by the first day before the copied run's that no run and no key holds, and there changes the named figure to the given value, the flaw: a figure the named item's evidence requirement rests on, set so the item no longer meets it; the key, `<git common dir>/l7r-seeds/<IDENT>/<run>.json` (the item, the figure, its measured and planted values, the verdict it should draw, NOT MET), written outside every tree; refused where the item names no such figure or the run has no `figures.md`. (2) T09's code on a seeded run: `make self-assessment-bundle ROLE=assessor` never holds the key, and its bundle differs from the copied run's only in the planted figure; `make self-assessment-close` compares the assessor's verdict on the seeded item with the key and appends one line to `dev/process/seeded-flaws.jsonl` (the run, the ident, the item, the assessor agent and its tier, the outcome `FOUND`, `MISSED` or `NEEDS-MEASUREMENT`, the date), writing no finding of the decision and sending nothing back to the measurer (D25). (3) The hand-run use written into `docs/process-idents.md`'s self-assessment part: how to seed a run and read `seeded-flaws.jsonl`, and that nothing in this feature runs it on a schedule (FR-029).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the seeded run and its outcome | fixtures: a planted figure a stand-in assessor rules NOT MET recorded `FOUND`, one ruled MET recorded `MISSED`; the seeded run's assessor bundle holding no key and differing from the copied run's in the planted figure alone; the copied run's files unchanged | no engine output changes | none | - |

### T14 Approach (checklist part A)

1. **The goal, in the world.** Whether a reviewer finds a flaw known to be there can be tested, by hand, whenever it is wanted.
2. **The constraints.** FR-029 (built and tested; nothing has to run it on a schedule), FR-023, FR-026, SC-022; D25.
3. **Where each comes from.** G: the GM 2026-12-07 ~08:15Z ("T14 should be built now even if we're not actively making use of it right away"); the session's form of the test in amendment 2 (an assessment given a known seeded flaw now and then); the session's reading that nothing has to run it on a schedule yet.
4. **Do they describe the world here?** T09's run directory and bundle code and T10's assessor agent read at the build; fixtures carry the test, since no ident has had a self-assessment run yet.
5. **The order.** After T09 and T10 (`waits=T09,T10`, D24).
6. **The exits.** Green: the crate's tests over the fixtures. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** A fixture seeded run from seed to close, its outcome line in `seeded-flaws.jsonl`.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: new tooling (FR-029).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - it records whether a seeded flaw was found; nothing is adopted or declined on it here.

<!-- plan-archive: archived 2026-12-07 -->
### T15 (process claims through the claims machinery - owed, triaged and judged as research claims are, in their own index, report-only: spec FR-012, the GM 2026-12-07 "I do like your idea for reusing the existing machinery"; plan D14, the session's ruling of 2026-12-07)

- **Approach**: three jobs. (1) A `PROCESS:` citation (D9) read as a process claim of its unit, with T06's reader, and fingerprinted on its unit's code and its ident's `decision.md` and `ident.json`, as a research claim is on its unit and its cited pages; rows in `dev/process/claims-index.json`, of the claims index's form, written by the same code; the claims verbs (`claims-owed`, `claims-triage`, `claims-triaged`, `claims-bundle`, `claims-checked`, `claims-report`) taking `KIND=process` to read and write that index alone, the research index untouched (spec, Out of scope). (2) The bundles: triage's carries the changed blocks of a cited `decision.md` with the claims citing it, for `claims-triage` as it stands; the judging bundle carries each owed unit's source, its process claims and each cited ident's `decision.md` and `ident.json` in place of question files. (3) `.claude/agents/process-drift.md`, of `impl-drift`'s shape: reads one bundle, rules each process claim `IN-STEP`, `DRIFTED` (with its fix and effect), `MISLABELED` or `CANNOT-TELL` (D14's reading of each), its tier pinned in `rust/gate/crates/checks/src/checks/documents/agent_models.rs`'s table (Opus at medium effort, `impl-drift`'s); its replies recorded by `make claims-checked KIND=process`, a verdict outside the four refused. A process claim owed or found refuses no landing: `make claims-report KIND=process` lists it (D14).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the process index, the bundles, the agent | fixtures: a new `PROCESS:` citation owed; a changed `decision.md` owing its citers a triage, a TOUCHES owing a full check and the rest cleared; a judging bundle holding the ident's files and no question file; a `NEEDS-RESEARCH` reply refused; the research index unchanged by a process round | no engine output changes | none | - |

### T15 Approach (checklist part A)

1. **The goal, in the world.** When a decision's text changes, or code citing it changes, the citing code is checked against what the decision says, by the same machinery that checks the engine against its research.
2. **The constraints.** FR-012 (the claims machinery reused for a process claim), FR-020 (a new agent only where the verdicts, reading or tools differ), the spec's Out of scope (the research record's claims untouched); D9, D14.
3. **Where each comes from.** G: the GM 2026-12-07 ("I do like your idea for reusing the existing machinery"); the session's answer of 2026-12-06 he answered (the grammar, units, triage and `impl-drift` reused); the session's ruling of 2026-12-07 (D14: each part reused unless shown not to fit).
4. **Do they describe the world here?** Read at the build: the claims crate's owed rule, its index's fields and the bundle writer (`rust/gate/crates/claims/src/claims/`), each part D14 names as reused located and pinned by a fixture; where a part does not take a second index as D14 assumes, the builder records what it found and the task goes to `make arbiter-ask` rather than to a guess.
5. **The order.** After T06 (its reader finds the citations); independent of T07 to T13.
6. **The exits.** Green: the claims and checks crates' tests over the fixtures above, `make static`'s documents checks on the agent file, and `make claims-owed KIND=process` on the tree listing the process claims standing there (few: T06's baseline cites nothing). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** A fixture round trip: a citation owed, its bundle, a stand-in `process-drift` reply, its row in the process index, and the research index's bytes unchanged.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: new tooling (FR-012).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T16 to T16 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-07 -->
### T21 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T21 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: T22 to T22 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T25 to T25 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T26 to T26 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-07 -->
### T09 (a self-assessment run's record and bundles: author first, measurer apart, assessor blind, disagreements as findings: spec FR-023, FR-024, FR-026, SC-016, SC-017, SC-019; plan D20)

- **Approach**: three jobs. (1) The run's directory, `dev/process/<IDENT>/assessments/<YYYY-MM-DD>/` (`author.md`, `figures.md`, `assessor.md`, `findings.jsonl`), and `make self-assessment-start IDENT=`, which makes it and copies the checklist into `author.md` for the author to fill. (2) `make self-assessment-bundle IDENT= ROLE=measurer|assessor`: the measurer's bundle holds the ident's recorded measurement commands (`measurements.jsonl`) and each item's evidence requirement, never the current value or any verdict; the assessor's holds the checklist, the decision's directory but `assessments/`, and `figures.md`, never `author.md`, and is refused until `author.md` is committed and passes `make self-assessment-check`. (3) `make self-assessment-close IDENT=`: compares `author.md` and `assessor.md` item by item, each difference a `findings.jsonl` line, each open-question answer a proposed item line; refuses to close while an item stands NEEDS-MEASUREMENT, naming the measurer's next bundle. The code beside T08's tool.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the record and the bundles | fixtures: the assessor's bundle refused before `author.md` is committed and never holding its text; the measurer's holding no value; a differing item a finding; a NEEDS-MEASUREMENT holding the close | no engine output changes | none | - |

### T09 Approach (checklist part A)

1. **The goal, in the world.** The measuring and the judging are done by different hands, the judge never sees the author's answers, and where they differ it is written down.
2. **The constraints.** FR-023, FR-024, FR-026, SC-016, SC-017, SC-019; D20.
3. **Where each comes from.** G: the GM 2026-12-07 ("two DIFFERENT subagents: one which gathers the metrics and then a different one that makes the assessment"); the session's answers he approved (the author fills first, the reviewer re-judges blind).
4. **Do they describe the world here?** Fixtures carry the test; no ident has a checklist yet.
5. **The order.** After T08; before T10 and T13.
6. **The exits.** Green: the crate's tests over the fixtures. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** A fixture run from start to close.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: new tooling (FR-023, FR-026).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T10 to T10 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T14 to T14 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T15 to T15 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-07 -->
### T32 (the one measurement document, `docs/measurement.md`: spec FR-030 to FR-033, SC-023 to SC-025; the GM 2026-12-07, "if it's scattered, then isn't that bad for us as well?", and the shape he approved, "sounds good, please do that"; plan D28)

- **Approach**: three jobs. (1) Sections 1 to 5 of D28 (why we measure, the units, minutes versus blocking minutes with the GM's ruling quoted verbatim from `docs/process-decisions.md`, categories, how the data is captured), each fact read from the module or record D28 names. (2) Sections 6 to 8: a line for every target the check requires, by both of D29's rules (rule 1's 41 by D29's command and rule 2's six, 47 at d0f9d01afa), and the `measure turn-time` subcommand; the uses; the known limits, FR-034's known limit among them. (3) Section 9, porting, and the reference table; every module directly under `rust/gate/crates/measure/src/measure/` named by its repository path, in the table or in its report's line (D28), so T33's check passes when it lands.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the document | n/a: a document, no code; D29's commands and rule 2's six subcommands run against it by hand before the hand-in, every target and module found in its text | no engine output changes | none | - |

### T32 Approach (checklist part A)

1. **The goal, in the world.** A session, the process reviewer's parts and a Claude from outside the project learn how the project measures from one file, and know where each concept's code and test are.
2. **The constraints.** FR-030 to FR-033, SC-023 to SC-025; D28; house style (hyphens, American spelling, "domain").
3. **Where each comes from.** G: the GM's four messages of 2026-12-07 (`request.md`, "Amendment 4"), the shape he approved; O: the code and records D28 names, read at the build.
4. **Do they describe the world here?** Each fact is read from the tree at the build; T34 checks every one by a reader that did not write it.
5. **The order.** Waits on nothing (D24); before T33, T34 and T35.
6. **The exits.** Green: every target of D29's two rules and every module found named; `make stale-terms` and the house-style checks clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** D29's rule 1 command, rule 2's six targets and the module count against the document: no target or module missing.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a new document (FR-030).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - it describes the measurements; nothing is adopted or declined on one here.

<!-- plan-archive: archived 2026-12-07 -->
### T37 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T37 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-07 -->
### T35 (pointers to `docs/measurement.md` from the root `CLAUDE.md` index, `docs/process-idents.md`, and the self-assessment run's bundles and agents, which stand for the process reviewer's bundle and criteria, and the ledger row that holds the reviewer to them: spec FR-035, FR-036, SC-027, SC-028; the GM 2026-12-07, "shouldn't the process reviewer need a high-level description of these metrics"; plan D30)

- **Approach**: four jobs. (1) The root `CLAUDE.md`'s "Key paths" `docs/` list gains `measurement.md`; `docs/process-idents.md`'s MEASURED definition and "A self-assessment run" each gain a line naming it. (2) `make self-assessment-bundle` (T09's code under `rust/gate/crates/checks/src/checks/process_self_assessment/`): the measurer's and the assessor's bundles each carry a line naming `docs/measurement.md`, the bundle's test pinning it. (3) `.claude/agents/process-measurer.md` and `process-assessor.md` (T10) name it as D30 (d) says. (4) The ledger row of FR-036 appended to `dev/process/coverage.jsonl` as D30's "The ledger item" gives it, unless the session has appended it first, and the completeness check run with it.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the bundles | the bundle test: both roles' bundles hold the line naming `docs/measurement.md` | no engine output changes | none | - |

### T35 Approach (checklist part A)

1. **The goal, in the world.** Whoever judges a measured value in this feature, and every session through the index, is pointed at how it was measured.
2. **The constraints.** FR-035, FR-036, SC-027, SC-028; D30; the agents' tiers unchanged (`agent_models.rs`).
3. **Where each comes from.** G: the GM 2026-12-07, his third message of amendment 4, and the shape he approved; the session's reading that the self-assessment run's bundles and agents stand for the process reviewer's (FR-035).
4. **Do they describe the world here?** T09's bundle code and T10's agent files read at the build.
5. **The order.** After T32, T09 and T10 (`waits=T32,T09,T10`, D24).
6. **The exits.** Green: the bundle test and `make quick`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `grep -l docs/measurement.md` finds the root `CLAUDE.md`, `docs/process-idents.md` and both agent files; both bundles carry the line; `grep -c 'Amendment 4: one measurement document' dev/process/coverage.jsonl` gives 1, and the completeness check passes.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: pointers (FR-035).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - pointers; nothing is adopted or declined on a measurement here.

<!-- plan-archive: archived 2026-12-07 -->
### T29 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T29 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: T31 to T31 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T32 to T32 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-07 -->
### T34 (the measurement document's facts read against the code by a reader that did not write them: spec FR-037, SC-024, SC-029; plan D31)

- **Approach**: two jobs. (1) One `measure-reader` dispatch a section of `docs/measurement.md`, the reference table its own (ten, a GUESS), each told to list every factual claim and return HOLDS, WRONG or CANNOT-TELL with the file and line read; the verdicts recorded in `dev/audits/measurement-doc.md`, one row a claim. (2) Each WRONG fixed in the document's text and each CANNOT-TELL reworded or removed, each read again by a fresh dispatch; a code defect found filed with `make task-add`, never fixed here.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the reading | n/a: a reading; every claim's verdict recorded, none WRONG or CANNOT-TELL at the tick, T33's check passing after the fixes | no engine output changes | none | - |

### T34 Approach (checklist part A)

1. **The goal, in the world.** Every fact `docs/measurement.md` states is true of the code, checked by a reader that did not write it.
2. **The constraints.** FR-037, SC-024, SC-029; D31; the document's text changed, never the code (Out of scope).
3. **Where each comes from.** G: the shape the GM approved 2026-12-07 ("the document's author is not its reviewer"); O: the readers' verdicts.
4. **Do they describe the world here?** Each verdict names the file and line it read, at the build's commit.
5. **The order.** After T32 and T33 (`waits=T32,T33`, D24).
6. **The exits.** Green: every claim HOLDS in `dev/audits/measurement-doc.md`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The audit's rows: every claim with a verdict, none WRONG or CANNOT-TELL.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A WRONG claim is a defect of the document: a reader acting on it would look in the wrong place or misread a figure; it is fixed in the text.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - a reading of facts; nothing is adopted or declined on a measurement here.

<!-- plan-archive: T35 to T35 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-07 -->
### T33 (the drift check: every measurement make target and every measure-crate module named in `docs/measurement.md`, as tooling with a test: spec FR-034, SC-026; plan D29)

- **Approach**: three jobs. (1) `l7r-gate check measurement-doc` in `rust/gate/crates/checks/src/checks/documents/`, beside `docs_mechanism.rs`: the target set read from the Makefile's recipe lines by D29's two rules (rule 1, `l7r-gate.sh" measure ` or `scripts/measure/`; rule 2, the targets the check's one constant finds by its three entry kinds: a gate subcommand or a script outside `scripts/measure/`, finding every target with a recipe line running it and stale when no recipe runs it, and a target name, finding the target of that name and stale when no Makefile target has it; six subcommand entries at d0f9d01afa; a stale entry failing, naming it and its kind), the ruled-out list read from `dev/measurement-ruled-out.jsonl`, every other Makefile target (D29's definition) required to be on it, the module set from the files directly under `rust/gate/crates/measure/src/measure/`, each looked for in the document as `make <target>` or as its repository path, a missing one failing with its name and where to place it (for a target no rule places: rule 2's constant and section 6, or the list with its reason); a ruled-out entry with an empty reason, one either rule finds, or one naming no target failing. (2) The list's seed, 240 lines at b94db3372c, from D29's stated search as D29 gives each its reason, not judged again; the counts run again at the build. (3) Its tests over fixtures (a document lacking a rule 1 target fails, lacking `make review-census` fails, lacking one module fails, a listed subcommand no recipe runs fails, a target whose recipe runs no gate subcommand, entered in the constant by its name and named in section 6, passes, the same target dropped from the document fails, a name entry whose target is gone fails as stale, a new target neither placed nor ruled out fails, whether or not the document names it, a ruled-out entry with no reason, one rule 1 finds and one naming no target each fail, naming all passes) and its wiring where the other document checks run; a root `Makefile` edit is HELD (`make guard-edit`).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the check | fixtures: a rule 1 target missing fails, `make review-census` missing fails, one module missing fails, a stale listed subcommand fails, a target with no gate subcommand entered by name and named in section 6 passes, the same target dropped from the document fails, a name entry whose target is gone fails as stale, an unclassified new target fails, named in the document or not, a ruled-out entry with no reason, one rule 1 finds and one naming no target each fail, all named passes; the real tree passes at the hand-in | no engine output changes | none | - |

### T33 Approach (checklist part A)

1. **The goal, in the world.** A measurement target or module added without a word in `docs/measurement.md` fails the check, and any other Makefile target added fails until it is recorded as ruled out with its reason, so the document does not drift by forgetting.
2. **The constraints.** FR-034 (every target no rule places recorded as ruled out with its reason; its known limit, a target wrongly recorded as ruled out, the document's stated known limit), SC-026; D29; the settings rule (T06) for the check's own constants.
3. **Where each comes from.** G: the shape the GM approved 2026-12-07 ("enforced as tooling with a test, never by remembering"); O: D29's counts (41 targets by rule 1 at 9d7d42dbde and d0f9d01afa, six by rule 2's stated search at d0f9d01afa, 38 modules at 9d7d42dbde, 287 Makefile targets and 240 ruled out at b94db3372c).
4. **Do they describe the world here?** D29's commands run again at the build; the check's counts match them.
5. **The order.** After T32 (`waits=T32`, D24).
6. **The exits.** Green: the crate's tests and `make quick` with the real document. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The check on the tree: every target of both rules (47 at d0f9d01afa and b94db3372c, more if added since) and every module found, and every other Makefile target on the ruled-out list with a reason (240 at b94db3372c); its test fixtures failing as above.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: new tooling (FR-034).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - a check; nothing is adopted or declined on a measurement here.

<!-- plan-archive: T34 to T34 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-07 -->
### T38 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T38 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-07 -->
### T36 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T36 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: T37 to T37 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T38 to T38 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-08 -->
### T39 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T39 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-08 -->
### T40 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T40 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>


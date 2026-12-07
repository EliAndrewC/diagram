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


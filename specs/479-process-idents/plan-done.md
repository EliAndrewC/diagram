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


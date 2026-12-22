# 503-top-level-tidy - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-22 -->
### T01 (root CLAUDE.md)

- **Serves**: FR-014, FR-017.
- **What changes**: `CLAUDE.md` alone. The first paragraph says what the project makes - settlement maps, and maps of buildings and compounds - with no mode and no claim about a Python package. Every other sentence is opened or run, then kept, corrected, cut or listed for a move. "Folders" says what is there today; the tasks that move a folder change its line.
- **Not lost**: the `container-mounts` line and each `PROCESS:` comment, which tools read; the phrases other files quote from it, "Worktrees" and "Research" among them (the search is in the approach below). A sentence that belongs elsewhere is written whole, with its new place, in `sweep/root-moves.md`; T79 puts it there.
- **Done**: `sweep/root.md` in this feature's folder lists each claim with how it was opened, and what was cut or moved, a line each.

### T01 Filing checklist (in place of the plan review)

1. **Every figure the line names.** the statements of the files named, each opened or run; no count is claimed on the line
2. **The population and the share sampled.** the whole file, every sentence read
3. **What it must run before.** the first adversarial reading, T09, which judges this file by itself
4. **What is left and where filed.** what `sweep/root-moves.md` lists for other documents, `filed as T79`; its last item, two comments of `.gitignore`, `filed as T52`

<!-- plan-archive: archived 2026-12-22 -->
### T06 (CLAUDE.md files of the task crates and the plan crate)

- **Serves**: FR-014, FR-015.
- **What changes**: the `CLAUDE.md` files of `task`, `task_add`, `task_base`, `task_brief`, `task_tick`, `task_tree`, `plan`. A file grown into a manual is cut to what is there and when to open which; an account of how a module works that its head comment lacks is written whole in `sweep/task-moves.md`, for T78; no source file is touched here.
- **Not lost**: each `PROCESS:` comment; each phrase other files quote from these; a rule or a reason nothing else holds, which is listed for its move and not cut.
- **Done**: `sweep/task.md`, each claim opened, and the folders passed over with a reason a line.

### T05 (CLAUDE.md files of the lane crates)

- **Serves**: FR-014, FR-015.
- **What changes**: the `CLAUDE.md` files of `lane`, `lane_base`, `lane_batch` with its `fixup_carry`, `lane_dispatch` with its `review`, `lane_runner`, `lane_snapshot`, `lane_tier`, `lane_watch`. A file grown into a manual is cut to what is there and when to open which; an account of how a module works that its head comment lacks is written whole in `sweep/lane-moves.md`, for T78; no source file is touched here.
- **Not lost**: each `PROCESS:` comment; each phrase other files quote from these; a rule or a reason nothing else holds, which is listed for its move and not cut.
- **Done**: `sweep/lane.md`, each claim opened, and the folders passed over with a reason a line.

<!-- plan-archive: archived 2026-12-22 -->
### T04 (CLAUDE.md files of the land crates)

- **Serves**: FR-014, FR-015.
- **What changes**: the `CLAUDE.md` files of `land`, `land_base`, `land_carry`, `land_filing`, `land_hand_in`, `land_run`. A file grown into a manual is cut to what is there and when to open which; an account of how a module works that its head comment lacks is written whole in `sweep/land-moves.md`, for T78; no source file is touched here.
- **Not lost**: each `PROCESS:` comment; each phrase other files quote from these; a rule or a reason nothing else holds, which is listed for its move and not cut.
- **Done**: `sweep/land.md`, each claim opened, and the folders passed over with a reason a line.

<!-- plan-archive: archived 2026-12-22 -->
### T15 (mode words: comments of `mode_a`)

- **Serves**: FR-004, FR-017.
- **What changes**: comments in `rust/mode_a/`, sources, tests and `Cargo.toml`. "Mode A" becomes "building and compound maps" or the shorter word the sentence needs ("a building map"); "Mode B" becomes "settlement maps".
- **Left**: every string, and the names `mode_a` and `mode-a` wherever a comment points at them, until T62.

<!-- plan-archive: archived 2026-12-22 -->
### T07 (CLAUDE.md files of the gate itself and its checks)

- **Serves**: FR-014, FR-015.
- **What changes**: the `CLAUDE.md` files of `rust/gate/CLAUDE.md`, and `rustc`, `checks`, `process_checks` with its `decision_quiz`, `claims`, `core`, `reviews`. Considered for a new one: `rust/` itself and the folders of `rust/gate/programs/`. A file grown into a manual is cut to what is there and when to open which; an account of how a module works that its head comment lacks is written whole in `sweep/gate-moves.md`, for T78; no source file is touched here.
- **Not lost**: each `PROCESS:` comment; each phrase other files quote from these; a rule or a reason nothing else holds, which is listed for its move and not cut.
- **Done**: `sweep/gate.md`, each claim opened, and the folders passed over with a reason a line.
- **Built**: the eight files cut from 72,573 bytes to 23,483 (observed 2026-12-22, method: `wc -c` before and after), each a table of which
  file to open and when; the ninth, `rust/CLAUDE.md`, is new. The folders of `rust/gate/programs/` get none. Choices the task did not dictate:
  - The rows that told how a module works are cut, not moved: each was compared with the code by script, and those with a weak match read by
    hand beside it. Three facts no comment holds are in `sweep/gate-moves.md`.
  - A new module's account goes in its own opening comment and one line in the crate's file, in place of "add an entry as its own row":
    the old rule is what made manuals of these files. The other crates' files keep it until their own sweeps.
  - The table of what each crate builds on is cut: each `Cargo.toml` says it, and it was wrong for eight of
    50 crates (observed 2026-12-22, method: a script over each `[dependencies]`).
  - The module tables have a new heading, so that the tool that rolls a long file into `guide/` parts moves none of the new rows.
- **Found and left**: the six `guide/` parts of five crates (74,926 bytes, observed 2026-12-22, method: `wc -c`) hold older accounts of the same kind. Not fixed here: they are no
  `CLAUDE.md`, and their crates are partly other tasks'. Filed as T86; lands before T77.

<!-- plan-archive: archived 2026-12-22 -->
### T08 (CLAUDE.md files of the other crates and the scripts folder)

- **Serves**: FR-014, FR-015.
- **What changes**: the `CLAUDE.md` files of `scripts/`, `rust/guard`, `rust/parked`, the driver of `rust/phases`, each `measure` crate, and any gate crate no other sweep task names. Considered for a new one: the crates of `rust/guard/`, `rust/browser`, `rust/embed`, `rust/mode_a`, `rust/phases`. `scripts/CLAUDE.md` lists a `record/` folder that does not exist. A file grown into a manual is cut to what is there and when to open which; an account of how a module works that its head comment lacks is written whole in `sweep/rest-moves.md`, for T78; no source file is touched here.
- **Not lost**: each `PROCESS:` comment; each phrase other files quote from these; a rule or a reason nothing else holds, which is listed for its move and not cut.
- **Done**: `sweep/rest.md`, each claim opened, and the folders passed over with a reason a line.

<!-- plan-archive: archived 2026-12-22 -->
### T17 (mode words: every other comment)

- **Serves**: FR-004, FR-017.
- **What changes**: comments in every crate T15 and T16 do not take, `rust/guard` and `rust/browser` among them; whole-line `#` comments of their `Cargo.toml` files and `rust/Cargo.toml`, the Makefile, `scripts/` and `tests/`; and the documents that stand beside code, those in a crate's `guide/` (T62 renames `rust/gate/guide/01-mode-a.md`) and `scripts/container/append-system-prompt.md`.
- **Left for T62**: a target's `## help` text, which the hand-in reads as code, and every string. **Left for good**: `T198-placer.md` among the trials crate's sheets, a record of a trial.

<!-- plan-archive: archived 2026-12-22 -->
### T19 (the secrets file and two comments)

- **Serves**: FR-005, FR-026.
- **What changes**: `docs/process/container.md` says where `development-secrets.ini` goes, that git ignores it, and its whole contents: a `[github]` section with the key `codebuild_pat`, to be filled. The comments of `clippy.toml` and `.cargo/config.toml` are cut to why each setting stands.
- **Not lost**: each setting, unchanged; a measured reason in a comment, kept in a clause.
- **Done**: a reader with the document alone can write the file.

### T19 Approach (checklist part A)

1. **The goal, in the world.** A person with a fresh container and one document can write the secrets file.
2. **The constraints.** FR-005 and FR-026: the file's place, contents and that git ignores it; settings unchanged.
3. **Where each comes from.** G: his words of 9:55 and 11:00. O: the example file, read.
4. **Do they describe the world here?** The example holds one section and one key, read on 2026-12-22.
5. **The order.** Waits on nothing; before T52, which deletes the example.
6. **The exits.** Green: the hand-in takes it as documents and comments. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: what to open is listed before it starts.
8. **The budget.** One landing a task.
9. **Done, measured.** The document's block, saved as the file, is read by `rust/gate/crates/ci/src/ci/config.rs` as the example with a value filled is.
10. **Before moving a constant.** N/A: no constant moves.
11. **Before fitting things into room.** N/A: nothing is fitted into room.

### T19 Decisions

1. **The file's place is the main checkout's root, `/diagram/development-secrets.ini`.** FR-005 asks where it goes. `config.rs` looks in
   four places in order and takes the first it can read; the main checkout's is the one every tree finds. The document names the other
   three in one sentence, since a file standing earlier in the order is used alone.
2. **The document says what the value is**: a GitHub fine-grained personal access token that may push to the repository, as
   `scripts/git-askpass-token.sh` and `scripts/sync-with-main.sh` say it is used. Without it a reader could write the file and not fill it.
3. **`clippy.toml` keeps** what the setting does and the pointer to its document. The Python cap it was carried from is gone, so its name goes.
4. **`.cargo/config.toml` keeps** the measured reason for rust-lld, why the path is written out, the fix when the
   toolchain moves, and why builds run from the root. The names of the scripts and the test that check it go: each says so itself.
5. **Stale statements of the same document are corrected in passing**: it told its reader to add a dependency to
   `requirements.in`, which no longer exists; to load it for a Python version, where no Python is installed; and that tests read
   the live renders, tests no Rust or test file holds.

**Item 9's result** (2026-12-22): the document's block with a value filled, and the example with the same value, were each named by
`DIAGRAM_SECRETS` to `l7r-gate github-token`; both printed that value. The lines of the two settings files that are not comments are
the same as before.

### T21 (agents: maps and builders' work)

- **Serves**: FR-025.
- **What it does**: for each agent below: what starts it, whether that still happens, and whether each command, path and rule its text names is live; the text is corrected, and the process decisions it carries out, those that exist, are named in it. "Mode A" and "Mode B" go from it as in T15.
- **Agents**: building-review, glyph-check, settlement-review, size-audit, size-exception, impl-drift, perf-audit, work-budget, restart-review, fix-reader, fix-check, message-check, close-out-runner, measure-reader, builder, tier-cycle.
- **Not lost**: the front matter's model and effort, which a check holds; a quotation; the sections and phrases `settlement_review_contract.rs` requires of settlement-review, fix-check and glyph-check: First stage before Inputs and Output, the paired gate with its words, the canopy example, the right to measure independently, the verdict record as the last act. No agent is deleted here: that verdict is T72's to carry out.
- **Done**: `sorting/agents-b.md` has a line an agent: started by, last seen started, verdict, decisions named.

<!-- plan-archive: archived 2026-12-22 -->
### T18 (mode words: documents)

- **Serves**: FR-017.
- **What changes**: the current files of `docs/process/` that name a mode, `.tooling/templates/*.md`, the notes in `pool/`, `research/record-checks.md`.
- **Not taken here**: `CLAUDE.md` files (T01 to T08), agent files (T20 to T22), `docs/process/reviewer-notes/` (T25), `docs/process/container.md` (T19), guidance (as it moves), the `.html` pages (T64), `.tooling/affects.json` (T62).
- **Not lost**: a quotation, a decision's `history.md`, a quiz's files and a dated measurement keep their words, and the legacy maps' notes do (a choice: those maps are frozen).

### T18 Filing checklist (in place of the plan review)

1. **Every figure the line names.** none on the line; the mentions are listed when it starts, by `git grep`
2. **The population and the share sampled.** every document outside specs/ and docs/records/ that names a mode, less those the section gives to other tasks
3. **What it must run before.** the rename in code, T62
4. **What is left and where filed.** The mention in `scripts/container/append-system-prompt.md`, a file `make decide` counts as code: filed as T87.

<!-- plan-archive: archived 2026-12-22 -->
### T22 (agents: specs and process)

- **Serves**: FR-025.
- **What it does**: for each agent below: what starts it, whether that still happens, and whether each command, path and rule its text names is live; the text is corrected, and the process decisions it carries out, those that exist, are named in it. "Mode A" and "Mode B" go from it as in T15.
- **Agents**: spec-cycle, spec-amend, spec-fidelity, spec-fidelity-verify, round-arbiter, escalation-check, process-format, process-drift, process-assessor, process-measurer, coverage-check, verdict-apply, decision-quiz-writer, decision-quiz-reader, decision-quiz-grader.
- **Not lost**: the front matter's model and effort, which a check holds; a quotation; each phrase a check or a tool looks for by name; escalation-check's line on `docs/gm-rulings.md`, which is T73's to change. No agent is deleted here: that verdict is T72's to carry out.
- **Done**: `sorting/agents-c.md` has a line an agent: started by, last seen started, verdict, decisions named.
- **Also**: `.claude/settings.json`, `.claude/issue-watch.json` and the two `workflows/` get a verdict; a documentation tree cannot change them, so a correction is T72's.

<!-- plan-archive: archived 2026-12-22 -->
### T20 (agents: record and pop-ups)

- **Serves**: FR-025.
- **What it does**: for each agent below: what starts it, whether that still happens, and whether each command, path and rule its text names is live; the text is corrected, and the process decisions it carries out, those that exist, are named in it. "Mode A" and "Mode B" go from it as in T15.
- **Agents**: modal-research, modal-form, modal-depiction, modal-triage, quote-check, record-format, record-style, source-reader, source-applicability, source-filter, research-pass, intro-check, entry-drift, translation-check, claims-triage.
- **Not lost**: the front matter's model and effort, which a check holds; a quotation; the blocks between `<!-- generated: ... -->` marks in the three modal agents, copies of the guidance that `make agent-sync` writes, so their mode words change at the source (T80); the clauses on a split's `moved` pointer that `modal_split_pointer.rs` looks for; the phrase quote-check quotes from `research/CLAUDE.md`. No agent is deleted here: that verdict is T72's to carry out.
- **Done**: `sorting/agents-a.md` has a line an agent: started by, last seen started, verdict, decisions named.

<!-- plan-archive: archived 2026-12-22 -->
### T25 (rulings behind reviewer's notes)

- **Serves**: FR-018.
- **What it does**: for each entry of `docs/gm-rulings/` headed by a note's number (`RN-<nnn>`): a line in `sorting/rulings-notes.md`, then its words copied whole, heading and all, into this feature's `rulings-<YYYY-MM-DD>.md` for the day he gave them, and the note's `The GM's words:` pointer aimed there. A day that would pass the size bar puts its notes' entries in `rulings-<YYYY-MM-DD>/part-<n>.md`: the reader of that pointer (`quoted.rs`) takes any path.
- **Also**: `docs/process/reviewer-notes.md` says today that a new note's words go to a `docs/gm-rulings` part where no request holds them; it says from now on a dated rulings file of the feature at work.
- **Not lost**: the copy is made and compared by a script, whitespace at the line ends aside, the result written beside each line. The source entry stays until T73 deletes the folder. The mode words of the notes' own prose are reworded here, his never.
- **Done**: every such entry has its line, its new place and "same" beside it, and `check process-coverage` finds the words behind each pointer.

### T25 Filing checklist (in place of the plan review)

1. **Every figure the line names.** 74 entries headed by a note's number, measured 2026-12-22 (the copying script's count)
2. **The population and the share sampled.** every such entry in docs/gm-rulings/, none sampled
3. **What it must run before.** the folder's deletion, T73
4. **What is left and where filed.** The source entries and the last pointers to them (three decisions name RN-096's old place), filed as T73.

<!-- plan-archive: archived 2026-12-22 -->
### T23 (scripts review: hooks, container, top level)

- **Serves**: FR-013.
- **What it does**: a line a file in `sorting/scripts-a.md`: what calls it (path, name, folder walk or pattern), the process it serves and whether that is still wanted, and the verdict - needed, misplaced, or dead - with what goes with it: target, test, fixture, reader, the row in `scripts/CLAUDE.md`, and whether anything names it. Reads only.
- **Files**: `scripts/hooks/`, `scripts/git-hooks/`, `scripts/container/`, and the files directly in `scripts/`.
- **Not lost**: `git log` is read for why a script was written before it is called dead; that little names it is no verdict.

### T23 Filing checklist (in place of the plan review)

1. **Every figure the line names.** the files under scripts/ are counted by `git ls-files` when it starts: 58 on 2026-12-22, 37 of them this half's
2. **The population and the share sampled.** every tracked file of the folders the section names, opened
3. **What it must run before.** the deletions, T59 and T60
4. **What is left and where filed.** Nothing left of the review: 37 of 37 files have their line. Two things found in kept scripts and left: the Python inside `scripts/take-tip.sh`, filed as T89, and old words in three files, filed as T90.

<!-- plan-archive: archived 2026-12-22 -->
### T23, T24 Approach (checklist part A)

1. **The goal, in the world.** The scripts left are those something uses, and it is written down what.
2. **The constraints.** FR-013: a verdict a file with what was looked at. A script few files name is not thereby dead.
3. **Where each comes from.** G: his words of 10:30. O: callers found by path, by name, by folder walk and by pattern.
4. **Do they describe the world here?** The tracked files were listed with `git ls-files scripts` on 2026-12-22 and divided by folder.
5. **The order.** Neither waits; before T59, T60 and T61.
6. **The exits.** Green: the two lists handed in. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: what to open is listed before it starts.
8. **The budget.** One landing a task.
9. **Done, measured.** Every tracked file of the folders has one line, compared with `git ls-files` by command.
10. **Before moving a constant.** N/A: no constant moves.
11. **Before fitting things into room.** N/A: nothing is fitted into room.

<!-- plan-archive: T23 to T23 moved to plan-done.md, 2026-12-22 (feature 375 FR-044) -->
### T24 (scripts review: gates and the rest)

- **Serves**: FR-013.
- **What it does**: a line a file in `sorting/scripts-b.md`: what calls it (path, name, folder walk or pattern), the process it serves and whether that is still wanted, and the verdict - needed, misplaced, or dead - with what goes with it: target, test, fixture, reader, the row in `scripts/CLAUDE.md`, and whether anything names it. Reads only.
- **Files**: `scripts/gates/`, `scripts/measure/`, `scripts/pages/`, `scripts/reviews/`.
- **Not lost**: `git log` is read for why a script was written before it is called dead; that little names it is no verdict.
- **Two already ruled**: `scripts/measure/` goes, and the line for `callgrind.sh` says whether anything runs it; `closed-before-375.txt` goes in T61.

### T24 Filing checklist (in place of the plan review)

1. **Every figure the line names.** the files under scripts/ are counted by `git ls-files` when it starts: 58 on 2026-12-22, 21 of them this half's
2. **The population and the share sampled.** every tracked file of the folders the section names, opened
3. **What it must run before.** the deletions, T59 and T60
4. **What is left and where filed.** Nothing left of the review: each of the 21 files has its line (observed 2026-12-22, method: the lines compared with `git ls-files` by command). Two things found: the retirement of `make closing-checks`, too large for T60, filed as T92; the arbiter's room table, out of date, filed as T93.

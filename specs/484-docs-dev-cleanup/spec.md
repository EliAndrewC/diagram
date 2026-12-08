# Feature 484: docs/ and dev/ cleanup - an inventory first, then one documentation home, an index, and files kept small

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-07

**Status**: Open - the GM approved building it 2026-12-08 ("please proceed with 484"; request.md, "Go-ahead to build")

**Affects**: tooling, review process

**Approved**: the GM, 2026-12-07, "Sounds good. Please proceed with that. Thank you."

**Input**: `request.md`, whole. The GM's words are under its headings "The request (2026-12-07)", "His filing, and his view on two
documentation directories (2026-12-07)", "On the inventory, and on his words in the docs (2026-12-07)", "Order (2026-12-07)" and
"Go-ahead for the spec (2026-12-07)", "The size bar (2026-12-07)", "Go-ahead to build (2026-12-08)" and "No gate on moves and
deletes (2026-12-08)"; the session's escalation-checked answer is under "The coordinating session's answer", and the
defaults he approved are the first paragraph of "Go-ahead for the spec". Their order - his review of the table before any move,
"nothing deleted without his yes" - is replaced by his words of 2026-12-08 under "No gate on moves and deletes": the moves and
deletes are made, and he reviews the result. This spec points to them and quotes only a short phrase a requirement rests on. Two rulings of the coordinating session, each given to this spec's drafter in its
dispatch, are sources too: "the session's ruling (2026-12-07)" settled the first spec's open items (the meter record, this Affects
line); "the bar ruling (2026-12-07)" settled how the bar holds files already over it and files a tool appends to - the session's
mechanism applying the GM's approved default "one size bar for every .md", not his words; "the no-gate ruling (2026-12-08)" kept
the inventory's table, no longer a gate, as the record of what was done and why, handed to him with the result - the session's,
not his words.

## Why

Nothing says what docs/ and dev/ hold or when to look in them, no line kept in practice separates the two, some folders look stale, and some
files are too large to view or to read (request.md, "The request"). The root CLAUDE.md does state a split (docs/ the process, dev/
engine development and the run records), but dev/ holds process material too, so the split is not kept (the session's answer, point 3). Measured at 878ed5a016 (`git ls-files`, `find`, 2026-12-07): docs/
holds 28 tracked files, dev/ 2,067. The session's answer gave dev/ 2,113: it counted the checkout `/diagram`, which also holds the
ignored dev/placement-stages/ (`.gitignore`), 46 files, 8.0 MB (`find`, `du`, 2026-12-07), and 2,067 + 46 = 2,113. Only
dev/idle-log and docs/guards carry a CLAUDE.md. dev/'s folders: measurements 1,175 files, process 319, audits 140, work-budget 127,
session-records 108, rust-gate 95, placement-stages-frozen 44, idle-log 18; 41 files sit loose at dev/'s top, 24 at docs/'s.
dev/review-ledger.md is 4.1 MB in one file. Reading everything to sort it would spend too much of the week's usage; the GM set a soft cap
of 25% for this work (request.md, "The request").

## Scope

In: docs/ and dev/ - their layout as one documentation home, the inventory and its table, the moves, merges and deletes, the indexes,
one size bar in bytes for every .md the repository tracks, the review ledger's roll-over, and the rule on his words for every file in the docs/ tree 484 leaves.

**483 depends on 484.** 483's pilot and rollout (`specs/483-process-ident-format/request.md`) start from where 484 leaves dev/process/
(the process ident folders) and from which measurements 484 moves into ident folders. 484 decides and makes those two moves; 483 works on
the result. 483's own work is out of 484: the decision.md format, a CLAUDE.md per ident folder, the one-line summary on each `// PROCESS:`
citation, and restyling or trimming what is inside an ident folder's files.

Out: any engine change; any folder outside docs/ and dev/ except as a reference to a moved path, the size-bar check's code and its
reach (FR-009: the bar holds every tracked .md, specs/ among them, but 484 splits no file and makes no tool roll over outside docs/
and dev/, US4 scenarios 3-5), the root CLAUDE.md's folder list (FR-007) and the tooling-state repository that uncited
logs go to (US2).

## User Scenarios & Testing

### User Story 1 - The inventory, and its one-page table (Priority: P1)

The inventory sorts docs/ and dev/ under a hard token budget into one page: per path keep / move / merge / delete, each with its
evidence. The table is the record of what was done and why, handed to the GM with the result; it is not a gate (the no-gate ruling).

**Acceptance Scenarios**:

1. Metadata is gathered for every path in docs/ and dev/: tracked at the pass's commit, and untracked or ignored in the checkout tools
   write to (`/diagram`, which holds the ignored dev/placement-stages/), with each `.gitignore` entry naming a path under them
   (dev/placement-stages/ and dev/perf-raw/ at b26fba943b). Per path: its size in bytes, its last change (`git log`, or the file time
   for a path git does not track), what references it and whether a tool writes it. What references it is searched in every tracked
   file of every type, not a list of kinds (`.gitignore` and `clippy.toml` name dev/ paths too), for the path written whole and for the
   path built from parts in code: `root.join("dev").join("review-ledger.md")` in
   rust/gate/crates/arbiter/src/arbiter/bundle/reviews.rs and `["dev", "review-ledger.md"]` in rust/guard/shared/src/coordinator.rs are
   two such at b26fba943b (how the search finds built paths is the plan's). Past docs/ and dev/, the program also finds every tracked .md a
   tool appends to (US4 scenario 3), from metadata alone, with no peek (this spec's reading of the bar ruling's "The inventory finds
   which files these are"). A program writes the metadata to a
   file; the session reads a summary per folder and per loose file, never the whole per-path listing printed into its context (this
   spec's choice, so the metadata costs near nothing).
2. Each loose file gets a capped peek: its first 40 lines or 2 KB, whichever is smaller, plus its headings. Headings are capped at 30
   lines (GUESS, this spec's choice: the defaults leave them uncapped, and a file the size of dev/review-ledger.md would leave them
   unbounded). A folder of
   many similar files gets a peek of a small sample: 3 of its files (GUESS), the newest, the oldest and one between. No file is read whole
   past the peek; dev/review-ledger.md is never opened beyond it.
3. A folder holding 20 files or more (GUESS) is a folder of many similar files; at 878ed5a016 that is dev/measurements, dev/process,
   dev/audits, dev/work-budget, dev/session-records, dev/rust-gate and dev/placement-stages-frozen, and in `/diagram` the ignored
   dev/placement-stages. Every other file is loose: 65 at the
   two tops, plus docs/records (3), docs/guards (1) and dev/idle-log (18), 87 in all.
4. The pass has a hard budget of 2,500,000 tokens (GUESS), counted as cumulative per-call usage - each model call's input, cached or not,
   plus its output, summed over the pass, as `make agent-census` reads a transcript - and readable while the pass runs (how is the plan's).
   Priced from the counts, every per-item figure a GUESS: the metadata summary, about 110 rows at about 40 tokens (4,400); 87 loose peeks
   and 24 sampled files (8 folders x 3) at about 900 tokens each, 2 KB at about 3.5 bytes a token plus 30 heading lines (100,000); the
   table written (about 15,000); so about 120,000 tokens enter context once. Carried through about 20 model calls over a fixed prompt of
   about 30,000 tokens, that sums to about 2,000,000; the budget is that plus a quarter. When it reaches the budget, the pass stops and
   reports what it covered and what it did not.
5. The pass records the account's weekly usage meter before and after it runs. The soft cap is the backstop: 25%, the GM's (request.md,
   "The request"), with its hard stop at 30%, the session's setting (the session's answer, point 1); the pass stops and reports when the
   meter reaches the soft cap. What share of the weekly usage a token is goes to no question for the GM: the two readings measure it, for
   the next pass (the session's ruling, 2026-12-07).
6. The table has one row per loose file or per folder of many similar files; a folder whose files go different ways gets a sub-row per
   way (dev/measurements: a process decision's measurements apart from engine and performance measurements). Rows sharing a
   action and its evidence are folded into one, so the table fits one page (this spec's choice). Each row: the path, keep /
   move / merge / delete, the destination of a move or merge, and the evidence (the metadata facts and what the peek found).
7. No GM yes is waited for: once the table is written, its moves, merges and deletes are made, and the GM reviews the result
   afterward and gives his feedback. The GM, 2026-12-08: "because we are using version control, it's not really that big of a deal if
   we delete things" and "you should proceed with making the moves and deletes, and then I can review more easily how it looks when
   you're done" (request.md, "No gate on moves and deletes"). The table is committed before or with the first move, merge or delete
   (this spec's choice), and handed to him with the result.

### User Story 2 - One documentation home, nested by kind (Priority: P2)

The table's moves give the repository one docs/ tree nested by kind: guidance someone reads to know how to work,
records that tools append to, and generated artifacts. dev/ dissolves into it. EXCEPTION (this spec's, for `spec-fidelity` to rule
on): a row of the table giving a compelling reason to keep a separate folder keeps it, and the GM judges that reason when he reviews
the result (request.md, "His filing": "we need a very compelling reason to maintain two separate documentation directories").

**Acceptance Scenarios**:

1. A record something reviewed cites stays in the repository, under docs/'s records. A log nothing reviewed cites goes to the
   tooling-state repository (docs/worktrees.md). A measurement a process decision rests on goes into that decision's ident folder;
   engine and performance measurements no ident cites stay out of the ident folders, placed by the two rules before.
2. Every reference to a moved path, found by US1 scenario 1's search (every tracked file of every type, the path whole and built from
   parts in code), is changed in the same change as the move, a `.gitignore` entry among them; a tool that writes a record writes to its
   new place; and that search for each old path finds no live reference afterward.
3. Each tool that reads or writes a moved path is run against the new layout in the same change, and reads or writes the new place
   (which tools, from US1 scenario 1's search; how each is run is the plan's).
4. A path is deleted only where its row in the table marks it delete and names the evidence; the delete is recoverable from version
   control if the GM, reviewing the result, wants it back (request.md, "No gate on moves and deletes").

### User Story 3 - An index that says when to look (Priority: P3)

A human or a new session finds what a folder is for without opening its files.

**Acceptance Scenarios**:

1. The root CLAUDE.md names every top-level folder with a short "look here when".
2. docs/ and each kind folder under it carry a short CLAUDE.md index: each entry what it is and when you would need it. A deeper folder
   gets one only where the table names it (this spec's choice; the GM did not want one in every folder, request.md, "The request").
3. An index is brief: at most 2,000 bytes (GUESS).

### User Story 4 - Files kept small (Priority: P3)

No file grows unseen to a size a session or the GM cannot read.

**Acceptance Scenarios**:

1. One size bar holds every .md the repository tracks ("one size bar for every .md", the defaults he approved, request.md, "Go-ahead
   for the spec", 2026-12-07), in bytes alone, with no line count: 20,000 bytes. The GM's change, 2026-12-07: "Wouldn't file size be
   better than line count?  Something like 20 KB?" (request.md, "The size bar"). The bar is a knob, but its value is the GM's, not a
   GUESS; reading "Something like 20 KB" as 20,000 bytes is the session's, matching the research record's page bar (same heading). A new
   .md, and any .md under the bar when the check arms, may never cross it: the check refuses the change, its message naming the split or
   the roll-over to use (the bar ruling, item 1).
2. dev/review-ledger.md rolls over by scenario 3 and by month as well ("review-ledger.md split by month", the approved defaults): its
   present contents are split so that every review-ledger file is within the bar and holds one month at most, and the tool that
   appends to it writes to the current file.
3. A .md a tool appends to, anywhere in the repository (a ledger, a log, research/to-download.md, a feature's tasks-done.md), is
   declared as rolling over: at the bar its tool starts its next file, as the plan archive's
   `specs/<feature>/archive/plan-done/NNN-T...md` chunks do (the bar ruling, item 3). 484 makes the tools appending in docs/ and dev/
   roll over; for each other file, 484 files a roll-over task for a later feature (this spec's choice, as Scope keeps 484 to docs/ and
   dev/; the ruling names "the roll-over task" but not whose). Until its tool rolls over, a file over the bar sits on scenario 4's baseline, its
   appends refused only past its recorded size, and one under the bar is refused at the bar (this spec's reading: the ruling's "its file
   sits on the baseline" is about files over it); either message names the roll-over task. How the check knows a file is declared is
   the plan's.
4. A .md over the bar when the check arms is recorded in a baseline at its size: it may shrink, and may never grow past its recorded
   size - a ratchet, as dev/process-citation-baseline.jsonl is (the bar ruling, item 2). Measured at b26fba943b (`git ls-files '*.md'`
   with `stat`, 2026-12-07): 663 of the 5,801 tracked .md files are over 20,000 bytes - docs/ 15 of 27, dev/ 30 of 582, specs/ 588,
   and 30 elsewhere. 484 splits, or rolls over by scenario 3, each of the 45 in docs/ and dev/ that stays in the docs/ tree it leaves,
   docs/process-decisions.md among them; the table names which.
5. FINDING, not an exception (the bar ruling, item 2): the other 618 - specs/ 588, and 30 elsewhere (among them
   .specify/memory/constitution.md, 10 agent and skill definitions under .claude/, 10 pool `.notes.md` files and
   research/to-download.md) - stay on the baseline, each to be split by a later feature.

### Edge Cases

Each is this spec's choice, for `spec-fidelity` to rule on.

- A path the metadata cannot sort and the peek leaves doubtful is shown in the table as doubtful, with what was found, not guessed into
  an action; it stays where it is, for the GM to rule on when he reviews the result.
- A path that changes while the pass runs is listed as of the commit the pass started on; the table names that commit.
- A folder a live program names (dev/rust-gate, dev/idle-log, per the session's answer) is not marked delete on its age alone; the row
  gives what reads or writes it.

## Requirements

- **FR-001**: The work runs in order: the inventory and its table; then the table's moves, merges and deletes, with no GM yes waited
  for; then the indexes and the size bar; then the GM reviews the result, the table handed to him with it, and gives his feedback
  (request.md, "No gate on moves and deletes", 2026-12-08, replacing the order in "Go-ahead for the spec").
- **FR-002**: The inventory gathers metadata for every path in docs/ and dev/, tracked, untracked and ignored, into a file and reads it as summaries, and finds every tracked .md a tool appends to (US1 scenario 1).
- **FR-003**: The inventory peeks at each loose file and samples each folder of many similar files under US1's caps, and reads no file
  whole.
- **FR-004**: The pass stops and reports at its token budget or at the weekly soft cap the GM set for this work, whichever comes first (US1 scenarios 4-5).
- **FR-005**: The output is a one-page table, keep / move / merge / delete per row with its evidence, the record of what was done and
  why; each delete names its evidence in its row, and the table is handed to the GM with the result, not held for his yes (US1
  scenarios 6-7, US2 scenario 4).
- **FR-006**: The table's moves make one docs/ tree nested by kind, place records and measurements as US2 says, update every
  reference US1 scenario 1's search finds in the same change, and run each tool that reads or writes a moved path against the new
  layout (US2 scenarios 2-3).
- **FR-007**: The root CLAUDE.md names every top-level folder with "look here when"; docs/ and its kind folders carry short CLAUDE.md
  indexes (US3).
- **FR-008**: dev/process/'s new place and the measurements moved into ident folders are fixed by 484 before 483's pilot starts; 483's own
  work stays out (Scope).
- **FR-009**: One size bar of 20,000 bytes, the GM's, holds every .md the repository tracks: a new .md or one under it never crosses
  it; one over it sits on a baseline at its recorded size, may shrink and may never grow past it; a .md a tool appends to is declared as rolling over at the
  bar, review-ledger.md by month as well; 484 splits the oversized files in the docs/ tree it leaves and lists the rest as a finding (US4).
- **FR-010**: The GM's words live in a feature's request.md, and in docs/gm-rulings.md for a ruling no feature recorded. Every file
  in the docs/ tree as 484 leaves it points to them (the feature and the heading) instead of quoting them, with a short inline phrase
  only where the exact wording is the rule (request.md, "On the inventory, and on his words in the docs"). The table notes, as
  evidence, a file that quotes him at length. The quotes inside ident folders are 483's (Scope), and files outside docs/ and dev/ are
  outside 484.

## Success Criteria

- **SC-001** (FR-002 - FR-005): the GM receives one page with the result; every path in docs/ and dev/, tracked at the pass's commit or untracked or
  ignored in the checkout tools write to, falls under one of its rows;
  the pass's recorded usage is under its budget, or it stopped and reported at it.
- **SC-002** (FR-005, FR-006): every move, merge and delete made matches a row of the table, a delete's row naming its evidence; US1
  scenario 1's search finds no live reference to an old path; and each tool that reads or writes a moved path, run against the new
  layout, reads or writes the new place.
- **SC-003** (FR-007): the root CLAUDE.md lists every top-level folder, and each index named in US3 exists within its size.
- **SC-004** (FR-009): the size check refuses a test change growing an under-bar .md past the bar, its message naming a split or a
  roll-over, refuses a baseline file's growth past its recorded size and accepts its shrinking; refuses an append past a declared file's recorded
  size while its tool does not yet roll over, its message naming the roll-over task; a test append to a file whose tool rolls
  over lands in a file within the bar; every review-ledger file is within the bar and holds no more than one month; no .md in the docs/
  tree as 484 leaves it is over the bar.
- **SC-005** (FR-008): at 484's landing, dev/process/'s new place and the list of measurements moved into ident folders are recorded in
  484's feature folder, for 483's pilot to start from.
- **SC-006** (FR-010): no file in the docs/ tree as 484 leaves it, outside the ident folders (483's), quotes the GM beyond a short
  phrase that is the rule.
- **SC-007** (FR-001): in the history, the commit adding the table comes before or is the first commit making one of the table's
  moves, merges or deletes, and every commit adding an index of US3 or arming the size check (wiring it into `make quick` and
  `make static`) comes after the last commit making one of them (how the order is read from the history is the plan's).

## Review history

- 2026-12-07, round 1: CHANGES REQUIRED, 6 items (bar restored to every .md; roll-over at month or bar; search every file, built paths; inventory covers ignored, untracked paths; words rule reaches docs tree; unlabeled stale line figure dropped), applied.
- 2026-12-07, round 2: FAITHFUL.
- 2026-12-08, round 1: CHANGES REQUIRED, 1 item (SC-007 orders arming, not building), applied.
- 2026-12-08, round 2: FAITHFUL.

## Assumptions

- The tooling-state repository (docs/worktrees.md) can take committed files as well as the git-directory state it holds today.
  EXCEPTION (this spec's, for `spec-fidelity` to rule on): if it cannot, an uncited log's row says so and the log stays in the records.
- Where the pass runs (the coordinator's tree or a worktree) and how its budget is read mid-pass are the plan's.

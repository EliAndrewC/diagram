# Feature 481: guards carry process idents; docs/guards.md goes away

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-07

**Status**: Draft - may start today, 2026-12-07, once 479 has no work left that can go ahead without the GM, without waiting for 479 to close (his words); it starts with its first build commit, the split of SC-009; not started that day, it waits for 479 to close (FR-012)

**Approved**: the GM, 2026-12-07, "yes please file that - I agree with your proposal for how it should work"

**Affects**: tooling, review process

**Depends on**: feature 479 (process idents) - this feature may start on 2026-12-07 once 479 has no more work that can go ahead
without the GM, without waiting for 479 to close, by his sequencing change (2026-12-07). It starts with its first build commit,
the split of `docs/guards.md` (SC-009); that commit is made on 2026-12-07 at a time when 479 has no work the session can do without
the GM, with a dated record saying so, or else after 479 closes, the proposal's item 6 "built after 479 closes" (FR-012). The
session's record, dated 2026-12-07, not his words: his condition held when the record was made - every 479 task (T29-T38) built
and handed in, only landing remaining. Within this feature the split of `docs/guards.md` goes first (FR-014), and a step that writes or checks an ident
needs 479's ident format and checker in the tree it is built in (FR-012). The form of this line is the spec's; no other spec
carries one to copy.

**Input**: `request.md` - the GM's question of 2026-12-07, verbatim; the coordinating session's proposal in answer, checked by
`escalation-check` (its six numbered items and the measurements before them); his approval of it, verbatim; his addition after
approving, verbatim (dictated; `request.md` records "spuitting" read as "splitting"); and his sequencing change, verbatim.

## Why

The GM, 2026-12-07 (`request.md`, "The question"): "docs/guards.md is 198 KB, which is way above our limit - why is this not split
up into many files within a docs/guards/ directory with a small docs/guards/CLAUDE.md serving as an index? Which also might benefit
from being machine assembled in some way - do you think our guards should have idents as well? Or should any guard be itself the
result of a process decision, and therefore each guard (or in some cases each set of guards) gets a process ident? The latter makes
sense to me, which implies that guards.md goes away completely and each item there gets its own process ident directory. Does that
sound right to you?"

The proposal's measurements, taken in the coordinator tree on 2026-12-07: `docs/guards.md` is 202,276 bytes - the guard table 138 KB
in 86 rows, "Writing a guard" 8 KB, a verbatim copy of what the root `CLAUDE.md` said of the guards as of 2026-12-04 50 KB, the knob
table 6.5 KB. No guard source file under `rust/guard/` cites a process ident yet, though 479's rule already says a new or changed
hook must. Four ident directories exist under `dev/process/`.

He approved the proposal as a whole: "yes please file that - I agree with your proposal for how it should work" (2026-12-07).
Then he added (2026-12-07, `request.md`, "His addition"): "we should make sure we're not blowing through our token budget by
reading and processing any especially large files over and over again, e.g. doing the guard work might require splitting up
guards.md first- same with any other .md file we need to read a lot." This spec is that proposal's six items and the part of his
addition that the guard work reads (FR-014 and FR-015 for `.md` files, FR-016 for the others); by the session's ruling of 2026-12-07, the other much-read large `.md` files
of his last clause are 477 T102's (FR-015). Then he changed when it may start (2026-12-07, `request.md`, "His sequencing
change"): "If you run out of work you can do on 479 without me today, you can start on 481 on your own without waiting for 479 to
close" (FR-012).

## Requirements

Four voices are kept apart below: **the GM's words** (his question, his approval, his addition and his sequencing change,
verbatim, `request.md`); **the proposal** (the coordinating session's six items of 2026-12-07, which he approved as a whole);
**the session's rulings** (the coordinating session's rulings of 2026-12-07 on what this spec's first draft left open - which
large files this feature splits, that the split of `docs/guards.md` goes first within it, how a tool's fixed path follows a split,
that his sequencing change's condition holds on 2026-12-07 (its dated record), what
holds if this feature has not started that day, and that new 479 work does not stop it once started; not his words and not the proposal's); **the spec's** (a choice this spec makes where none
of them settles it, the simpler route, each marked so). Each requirement names the voice it rests on. Where an item below names
479's ident format - `PROCESS:`, `decision.md`, `history.md`, `ident.json`, `measurements.jsonl` - it means that format as 479 has
it in the tree the step is built in (FR-012).

### The guards and their decisions

- **FR-001 Each guard cites the decision it enforces.** The proposal, item 1: "Each guard cites the process decision it enforces with
  `PROCESS:` in its code". Every guard of the guard table cites, in its source, the ident of each process decision it enforces. The
  GM's words behind it: "should any guard be itself the result of a process decision, and therefore each guard (or in some cases
  each set of guards) gets a process ident? The latter makes sense to me".

- **FR-002 A row's rule, ruling and why move into its decision's files.** The proposal, item 1: "each table row's rule, ruling and
  why move into that decision's `decision.md` and `history.md`". Which of the three goes to `decision.md` and which to `history.md`
  is left to the plan, within 479's format; the proposal does not divide them. The spec's, not the proposal's: a row's other
  columns (its escape, its knobs) go with it to the same files, so that nothing a row says is dropped in the move - the spec's
  reading of his "guards.md goes away completely".

- **FR-003 Grouped by decision, not one ident per guard.** The proposal, item 2: "Group by decision, not one ident per guard:
  several guards often enforce one decision (the coordinator-edit, make-only and builder-tree guards all serve 'who may write
  where'), and one guard can serve two. The 86 rows come to fewer idents" (86, the proposal's count of 2026-12-07; below, "the
  table's rows" means them as the table stands when this feature is built). His question said "each item there gets its own process
  ident directory"; the proposal he then approved groups instead, and his own "(or in some cases each set of guards)" allows a set
  of guards one ident. So a guard serving two decisions cites both, and several guards serving one decision cite the one ident.

- **FR-004 Counting the idents is the first measurement.** The proposal, item 2: "counting them is the first measurement". The
  table's rows are sorted into the decisions they enforce and the count of idents recorded. The spec's reading of "first", not the
  proposal's words: the count is taken before any ident of this feature is written, and recorded with its date and how it was
  counted, as 479's format records a measurement. The rows are read for it from the parts of FR-014's split, which comes before
  it; so the order is the split, the count, then the idents (the spec's ordering, from his "first" in FR-014), the count and the
  idents each needing 479's format in place (FR-012). Where the count is recorded is the plan's choice. This spec states no
  expected count.

### docs/guards.md goes away

- **FR-005 docs/guards.md is removed.** The proposal, item 3: "guards.md goes away." The GM's words: "guards.md goes away
  completely". When this feature closes, `docs/guards.md` does not exist. The spec's, not the proposal's: none of its content is
  left only in git history; each part is where FR-002, FR-009, FR-010 and FR-011 put it. The spec's choices, not his or the
  proposal's: `docs/guards.md` itself is removed in the commit that splits it (FR-014), so no agent reads the whole file after the
  split; the split's parts are a working step and not the end, each part removed once every line of it stands where FR-002,
  FR-009, FR-010 or FR-011 puts it, so that when this feature closes no part remains - the spec's reading of "goes away
  completely". The split's index stays only if the plan makes it the index of FR-007.

- **FR-006 "What is enforced" is a generated view.** The proposal, item 3: "'What is enforced' is a view generated by a make target
  from the guards' `PROCESS:` citations and each `ident.json`, so it cannot drift". A make target prints, for each guard, the idents
  it cites and what each ident's `ident.json` gives, read from the guards' source and `dev/process/` each time it runs. The spec's
  choice, the simpler route: the view is printed on demand and not committed as a file, so there is no copy to drift. The target's
  name is the plan's.

- **FR-007 A small index file points at the view.** The proposal, item 3: "a small index file points at it". Where it lives is the
  plan's choice. His question named `docs/guards/CLAUDE.md` as the index of a `docs/guards/` directory of split files; the proposal
  he approved replaced that split with ident directories as the end state, and his addition brings the split back as a working
  step (FR-014), not as the end state, so his naming of the path does not settle the index's place. Whether the split's index
  becomes this index or another file does is the plan's choice. This spec sets no size for "small".

- **FR-008 Pointers to docs/guards.md follow it.** The spec's, not his or the proposal's: a file read to find a guard's rule - a
  `CLAUDE.md`, a doc, an agent file, a guard's or a check's source and the messages it prints (the root `CLAUDE.md`'s "What is
  enforced" among them) - that names `docs/guards.md` names instead the index file of FR-007, so no live pointer names a file that
  is gone. Between the split (FR-014) and the close, such a pointer names the split's index `docs/guards/CLAUDE.md`; when this
  feature closes, it names the index of FR-007, and no live pointer names a part of the split. A tool's list that names
  `docs/guards.md` by path follows it the same way, to the parts and then to where their content goes (the `tooling()` pattern
  `*/CLAUDE.md` matches `docs/guards/CLAUDE.md` but not the other parts). What names it today, by `grep -rln 'docs/guards\.md'
  --exclude-dir=specs --exclude-dir=target --exclude-dir=.git .` in the coordinator tree on 2026-12-07 (44 files), by class:
  - live pointers in docs and agent files: the root `CLAUDE.md` ("What is enforced"), `scripts/CLAUDE.md`, `docs/worktrees.md`,
    `dev/loop.md`, `.claude/agents/escalation-check.md`;
  - comments in tool and guard sources, of the general kinds above: `scripts/land-tooling.sh` (its header comment),
    `rust/guard/src/guards/builder_confine_hooks/background.rs`, `rust/guard/shared/src/tree/program.rs`;
  - tools' path lists: the `tooling()` list of `scripts/land-tooling.sh` and its refusal message, and the REGISTRY of
    `rust/gate/crates/land/src/land/carry/overlap.rs`, with its test `rust/gate/crates/land/src/land/carry/tests/overlap.rs`,
    which asserts the REGISTRY's entry and moves with it;
  - the five `kind: adopted` registers under `dev/audits/` that name it (39 times): `doc-rules-process-steps.md`,
    `doc-rules-waits.md`, `doc-rules-serializations.md`, `doc-rules-research-steps.md`, `doc-rules-engine-and-map-steps.md`;
  - test fixtures, which use the path as sample data and are not pointers (`spec-fidelity`, round 1), so this rule does not reach
    them: `rust/gate/crates/core/src/build.rs` (its tests), `rust/guard/shared/src/builder_queue/tests.rs`,
    `rust/guard/shared/src/builder_queue/policy/tests/held.rs`, `rust/guard/src/guards/coordinator_hooks/tests.rs`,
    `rust/guard/src/guards/static_runs_hooks/order/tests.rs`, `rust/gate/crates/land/src/land/eject_revert/tests/foreign.rs`,
    `rust/gate/crates/measure/src/measure/task_time/sized_tests.rs`, `rust/gate/crates/owed/src/record/leaves/tests.rs`,
    `rust/gate/crates/task/src/builder_queue/tests.rs`, `rust/gate/crates/lane/src/review/tests.rs`,
    `rust/gate/crates/plan/src/plan/lint/deferral/tests.rs`, `rust/gate/crates/plan/src/plan/bundle/fixtures/451-d14-d17.md`,
    `tests/hooks/test-record-edit-hooks.sh`;
  - dated records, under the EXCEPTION below: files under `dev/measurements/`, and `dev/review-ledger.md`.
  The spec's choice, not his or the proposal's: the plan runs the same command again when it plans FR-008's step. EXCEPTION, ruled LEGITIMATE by `spec-fidelity` (round 1) for
  dated records only: a dated record, which says what was true when it was written - a `specs/` directory, an archive,
  `dev/measurements/`, `dev/review-ledger.md`, a dated audit - is left as it stands. A `kind: adopted` register under
  `dev/audits/` is not a dated record: its `covers:` lines say where a rule lives now, so its pointers follow this rule like any
  other live pointer.

### The three parts that are not decisions

The proposal, item 4: "Three parts are not decisions and go elsewhere".

- **FR-009 "Writing a guard" moves to rust/guard/CLAUDE.md, into a part its index names.** The proposal, item 4: "'Writing a
  guard' to `rust/guard/CLAUDE.md`". Since FR-015's split (481 T04, e969c6fdda, 2026-12-07), `rust/guard/CLAUDE.md` is an index
  and its text stands in parts under `rust/guard/guide/`. The spec's reading, not his or the proposal's words (the coordinating
  session's direction, 2026-12-07, after T04's report): "Writing a guard" goes to a new part,
  `rust/guard/guide/04-writing-a-guard.md`, which `rust/guard/CLAUDE.md` names in its table of parts, and not into the index
  itself; with it go the lines of the guard table's preamble that are guidance on writing or reading a guard (the plan names
  which). The ground is the GM's addition (2026-12-07): "we should make sure we're not blowing through our token budget by
  reading and processing any especially large files over and over again" - the harness attaches the index whole to every agent
  that reads a file under `rust/guard/`, and "Writing a guard" is read by the agent that writes or changes a guard, through the
  index. The part is opened with a heading and a note, as FR-015's parts are.

- **FR-010 The 50 KB copy of the old CLAUDE.md moves to its decisions' history.** The proposal, item 4: "the 50 KB copy of the old
  CLAUDE.md to the `history.md` of the decisions it covers (or an archive)". The proposal leaves the choice open. The spec's choice:
  each passage goes to the `history.md` of the decision it covers, the proposal's first route; a passage that covers no decision
  of this feature goes to an archive file the plan names. This is the spec's reading of "(or an archive)", not his.

- **FR-011 The knob table moves to the knobs' own idents.** The proposal, item 4: "the knob table to the knobs' own idents". Each
  knob's value, its label and what the table says of it go into an ident in 479's format. The spec's reading of "the knobs' own
  idents", not the proposal's words: a knob goes into the ident of the decision it serves, so a knob gets a new ident of its own
  only where no ident of this feature covers its decision; the plan names which.

### Sequencing

- **FR-012 Sequencing: may start today, 2026-12-07, once 479 has no work left that can go ahead without the GM; otherwise after
  479 closes.** The proposal, item 6: "A feature of its own, built after 479 closes, so 479's checker and ident format are settled
  first." The GM's words, his sequencing change (2026-12-07): "If you run out of work you can do on 479 without me today, you can
  start on 481 on your own without waiting for 479 to close". So, by his words: this feature may start on 2026-12-07, his
  "today", once 479 has no more work that can go ahead without the GM, without waiting for 479 to close; this is recorded here as
  a dependency (the header's **Depends on**), not as a task. The spec's reading of his "on your own": the coordinating session
  judges when 479 has no such work left, without asking him. His "start on 481" is read plainly, as beginning work on 481
  (`spec-fidelity`, round 1): this feature has "started" when its first build commit, the split of SC-009, is made; a dated
  record with no build commit is the judgment that permits the start, not the start. So that commit is made on 2026-12-07, at a
  time when 479 has no work the session can do without the GM, with a dated record saying so. The session's record, dated
  2026-12-07, not his words: his condition held when the record was made - every 479 task (T29-T38) built and handed in, only
  landing remaining. The spec's reading of the round-1 ruling, not his words: that record serves for the first build commit only
  while no 479 work that can go ahead without the GM has arisen since it. The
  session's ruling (2026-12-07), not his words: if 2026-12-07 ends and this feature has not started, it waits for 479 to close,
  as originally approved (the proposal's item 6). His permission is for his "today"; for it to last past 2026-12-07, the GM must
  be asked - this spec does not grant it.
  The session's reading (2026-12-07), not his words, a knob, the easier route: once started - from its first build commit - this
  feature is not stopped by new 479 work - he did not address it, and stopping a started feature mid-build would leave its tree
  half-done.
  What a step needs from 479 where this feature starts before 479 closes - the spec's reading of "so 479's checker and ident format are settled
  first", not the proposal's words: a step that writes or checks an ident (FR-001, FR-002, FR-003, FR-004's recorded count,
  FR-006, FR-010, FR-011, FR-013) is built only when 479's ident format and its checker are in the tree it is built in; FR-014's
  split, FR-009's move and FR-015's splits need nothing of 479's format or checker, though each waits, as the whole feature does,
  on the start condition above. Every ident this feature writes is checked by 479's checker as
  it stands when the ident is written; the spec's reading: where 479 changes its format after an ident of this feature is
  written, that ident is brought to the format as it then stands by this feature's close (SC-001).
  The session's ruling (2026-12-07): within this feature, FR-014's split of `docs/guards.md` comes first, and FR-015's splits, if
  any, come after it; the splits of other much-read large `.md` files are 477 T102's (FR-015) and are not held for 479.

### Measurements

- **FR-013 A decision's measurements can take its guards' firings.** The proposal, item 5: "each decision's `measurements.jsonl`
  can take its guards' firings and escapes from `make audit` and `make guard-log`". The proposal says "can", not "must". The spec's
  reading: this feature makes it possible - the firings and escapes of the guards citing an ident can be recorded in that ident's
  `measurements.jsonl` from `make audit` and `make guard-log` - and does not require a measurement of every ident when it is
  written.

### The token budget: large files are not read over and over

- **FR-014 No step reads docs/guards.md whole over and over; it is split first.** The GM's words, his addition (2026-12-07): "we
  should make sure we're not blowing through our token budget by reading and processing any especially large files over and over
  again, e.g. doing the guard work might require splitting up guards.md first" ("spuitting" in the dictation, read as
  "splitting", as `request.md` records). His first clause reaches "any especially large files". The spec's reading, not his
  words: this requirement takes the file his example names - this feature's build does not read `docs/guards.md` whole over and
  over - and FR-015 takes the other `.md` files this feature's build must read repeatedly; the other much-read large `.md`
  files his last clause names are 477 T102's (the session's ruling, FR-015); a large file that is not a `.md` file that the
  build reads is FR-016's, and only splitting it is out of this feature (Out of scope). The route is his example: before any step of the build reads
  its rows - FR-004's count, FR-001's citations, FR-002's moves - `docs/guards.md` is split into files under `docs/guards/` with a
  `docs/guards/CLAUDE.md` index naming each file and what it holds, the shape his question named ("split up into many files
  within a docs/guards/ directory with a small docs/guards/CLAUDE.md serving as an index"); each later step reads, through the
  index, the parts it needs. Below, "a part" of the split is one of those files other than the index. The spec's readings, not
  his words: "might require" is read as a requirement; and "first" orders the split ahead of every other step of this feature's
  build, which itself starts with that split, made on 2026-12-07 at a time when 479 has no more work that can go ahead without
  the GM, or else after 479 closes (FR-012); the split needs nothing of 479's format or checker. The spec's choices: the split moves text and drops none - every line of `docs/guards.md` stands, unchanged, in
  exactly one part, in its order - and the split's commit removes `docs/guards.md` (FR-005); no part is over 20,000 bytes, a GUESS, a knob no claim states for a `.md` file, taken from the cap the research record holds a question's prose
  to (`docs/research-record-rules.md`, "A question has a size") and the size 477 T102 measures `.md` files from. How the file is
  divided (by its sections, by the decision groups of FR-003, or another way) is the plan's. The session's ruling (2026-12-07):
  where a tool reads `docs/guards.md` at a fixed path, the split's own task moves that path to the split's parts or index, in
  the same task.

- **FR-015 Another .md file the guard work reads repeatedly is split into an index and parts; the rest are 477 T102's.** The GM's words,
  his addition (2026-12-07): "doing the guard work might require splitting up guards.md first- same with any other .md file we
  need to read a lot." The session's ruling (2026-12-07), not his words: this feature splits only what the guard work reads -
  `docs/guards.md` (FR-014) and any other `.md` file this feature's build must read repeatedly - tying his last clause to his
  "doing the guard work". Every other much-read large `.md` file is 477 T102's, which measures them; each one over T102's
  threshold becomes its own split task outside this feature. This narrows his "any other .md file we need to read a lot" within
  this feature; EXCEPTION, for `spec-fidelity` to rule on: his clause is carried for files outside the guard work by 477 T102,
  not by this spec. So FR-015 does not reach `dev/review-ledger.md`, the constitution or a `specs/` file unless the build itself
  must read it repeatedly (the session's ruling).
  Which files qualify: the plan names the `.md` files the build's steps read whole; a file other than `docs/guards.md` that is
  over FR-014's 20,000 bytes and that more than one step of the build reads whole is split (the spec's reading of "read
  repeatedly", the simpler route; "more than one step" is a GUESS, a knob no claim states). This spec, as first written, named no
  file; the plan names one, `rust/guard/CLAUDE.md`, a directory's `CLAUDE.md` that the harness attaches whole to every agent that reads a file
  under `rust/guard/`, whose body is one file table; 481 T04 split it (e969c6fdda, 2026-12-07). Each such file is split into an
  index and parts, the parts under a directory, the index a `CLAUDE.md` naming each part and what it holds, no part and not the
  index over FR-014's 20,000 bytes, its text kept and none dropped, and its pointers and the path lists that name it following it
  as FR-008's do; it is split after FR-014's split (FR-012) and before the first step that reads it. The session's ruling
  (2026-12-07): where a tool reads such a file at a fixed path, its split moves the tool's path in the same task. The shape, the
  spec's choice and not his words (the coordinating session's direction for T04, 2026-12-07, "an index plus a part per area", as
  477 T110 split `rust/gate/CLAUDE.md`), for a file whose body is a table, as `rust/guard/CLAUDE.md`'s is:
  - (a) the index keeps the file's lines before its table (the preamble) and after it (the closing lines), verbatim, beside a
    note on the split and a table of the parts; where the file is a directory's `CLAUDE.md`, the index stays at its path, so a pointer to the file itself still
    resolves, and only a pointer to a row or a passage that moved to a part follows it there;
  - (b) the table's header and separator lines are repeated at the head of each part, so each part's table renders;
  - (c) each part opens with a heading and a short note saying what it holds, added text, the only text a part adds;
  - (d) the table's rows are divided by area, a part for each area a reader looks for (for `rust/guard/CLAUDE.md`: the crate's
    own rows, `shared/`, the guards - `rust/guard/guide/01-crate.md`, `02-shared.md`, `03-guards.md`); each row stands, unchanged,
    in exactly one part, in the file's order within its part; the order across parts is the areas', not the file's.
  So, unlike FR-014's split, the parts joined in order are not the file: its preamble and closing lines are in the index, its
  table's header is in every part, and its rows are grouped by area. Such a file whose body is not a table is split as FR-014
  splits `docs/guards.md`, every line in exactly one part, in its order.
  The spec's choice: unlike FR-014's split, these splits are the end state - the file does not go away into idents.

- **FR-016 A large file that is not a .md file is not read whole over and over either.** The GM's words, his addition
  (2026-12-07): "we should make sure we're not blowing through our token budget by reading and processing any especially large
  files over and over again". His first clause reaches "any especially large files", not `.md` files alone (`spec-fidelity`,
  round 1). The build reads and edits large files that are not `.md` files: the guard sources FR-001 cites idents in - 35 of the
  125 non-test `.rs` files under `rust/guard/src/guards` and `rust/guard/shared/src/guards` are over 20,000 bytes (`find
  rust/guard/src/guards rust/guard/shared/src/guards -name '*.rs' -not -name tests.rs -not -path '*/tests/*' -size +20000c`, in
  the coordinator tree, 2026-12-07). The plan names the files that are not `.md` files, over FR-014's 20,000 bytes (the same
  GUESS, a knob no claim states), that the build's steps read, and for each, how each step that reads it avoids reading it whole
  over and over. The spec's choice: any route other than a split will do - reading only the lines a step needs, one step's single
  read serving every later step, or another the plan names; splitting such a file is out of this feature (Out of scope).

## Out of scope

- The spec's, not the proposal's: changing what any guard does. A guard gains a citation and its documentation moves; its check
  and its escape are unchanged, and its message changes only where FR-008 repoints it.
- The spec's, not the proposal's: writing a new guard, or retiring one.
- The spec's, not the proposal's: the process reviewer's own work on its notes (479's out-of-scope list); sorting the reviewer
  notes into idents is not this feature's, though an ident this feature writes may later cover a note.
- The spec's inference from the proposal, not its words: the split of `docs/guards.md` into many files under `docs/guards/`, the
  first shape his question asked about, as the place its content ends up; the proposal he approved replaces it with ident directories
  (FR-003, FR-005). The split itself is in scope, as the working step of his addition that comes before the rest (FR-014); only
  its parts as the end state are out.
- The spec's reading of his addition, not his words: splitting a large file that is not a `.md` file. His words name splitting
  only as his example for `.md` files; his first clause, "any especially large files", is carried for the others by FR-016,
  which asks that they not be read whole over and over, by a route the plan names, and not that they be split.
- The session's ruling (2026-12-07), not his words: splitting a much-read large `.md` file that this feature's build does not
  read repeatedly. 477 T102 measures those, and each over its threshold becomes its own split task outside this feature, not held
  for 479 (FR-012, FR-015).

## Success criteria

- **SC-001** (FR-001, FR-003): every guard of the table's rows cites at least one process ident in its source, and every ident it
  cites exists under `dev/process/`; 479's checker passes over them (the spec's, from FR-012's reading).
- **SC-002** (FR-002): for each of the table's rows, its rule, its ruling and its why can be found in the `decision.md` or
  `history.md` of an ident its guard cites; a row whose text is found nowhere fails.
- **SC-003** (FR-004, FR-014): the count of idents the table's rows come to is recorded, dated and with how it was counted, after
  the commit that splits `docs/guards.md` and before the first ident of this feature is written.
- **SC-004** (FR-005, FR-009, FR-010, FR-011): `docs/guards.md` does not exist, nor does any part of its split (FR-014), and its
  index `docs/guards/CLAUDE.md` exists only if the plan makes it FR-007's index; "Writing a guard" stands in
  `rust/guard/guide/04-writing-a-guard.md`, a part `rust/guard/CLAUDE.md` names (FR-009); each passage of the 50 KB copy stands in a `history.md` or the archive file; each knob of the knob table
  stands in an ident.
- **SC-005** (FR-006, FR-007): the make target prints each guard with its idents and what each `ident.json` gives; adding a
  `PROCESS:` citation to a guard changes the next run's output with no other edit; the index file names the target.
- **SC-006** (FR-008): no file of FR-008's kinds, no `kind: adopted` register under `dev/audits/`, and no tool's path list names
  `docs/guards.md` or a part of its split, outside the dated records its EXCEPTION names; a test fixture that uses the path as
  sample data is not a pointer and does not fail this criterion (`spec-fidelity`, round 1).
- **SC-007** (FR-012): this feature's first build commit (SC-009's) is either made on 2026-12-07, at a time when 479 has no work
  the session can do without the GM, after the coordinating session's record, dated 2026-12-07, saying so, or made after 479
  closes; a first build commit made after 2026-12-07 while 479 is open fails this criterion; 479 work that arises after that
  commit does not fail it (FR-012, the session's reading); no commit of a step that writes or checks an ident comes before 479's
  ident format and checker are in the tree it is built in.
- **SC-008** (FR-013): at least one ident's `measurements.jsonl` holds a line taken from `make audit` or `make guard-log`, with its
  `date` and its `command`, showing the route works. One line, and not one for every ident, is the spec's choice (FR-013's
  "can"); the number one is a GUESS, a knob no claim states.
- **SC-009** (FR-014): the commit that splits `docs/guards.md` is this feature's first build commit and removes it; every line of
  it as that commit's parent held it stands, unchanged, in exactly one part under `docs/guards/`, in its order; no part is over
  20,000 bytes; `docs/guards/CLAUDE.md` names every part.
- **SC-010** (FR-015): the plan names the `.md` files the build's steps read whole, and which of them FR-015 splits (none is a
  passing answer); each file it splits is split after SC-009's commit and before the first step that reads it; for a file whose
  body is a table (FR-015's (a) to (d)), against the file as the split's parent held it: its lines before and after the table
  stand, unchanged, in the index; every row of the table stands, unchanged, in exactly one part, in the parent's order within
  that part; each part holds the table's header and separator lines and opens with a heading and a note; for any other file,
  SC-009's line and order checks; and for either, no part and not the index is over 20,000 bytes and the index names every
  part; a tool that read it at a fixed path reads it from its new place, changed in the split's own task; no split of a file the build does not read repeatedly is a task of this feature.
- **SC-011** (FR-016): the plan names the files that are not `.md` files, over 20,000 bytes, that the build's steps read, and for
  each, the route by which no step reads it whole over and over; a file over that size that a step reads and the plan does not
  name fails.

## Review history

- 2026-12-07, round 1: CHANGES REQUIRED, 4 items (start is first build commit; FR-016 carries non-.md files; adopted registers follow pointers; FR-008 search command, classes), applied.
- 2026-12-07, round 2: FAITHFUL.

# Feature 481: guards carry process idents; docs/guards.md goes away

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-07

**Status**: Draft - not to be built until feature 479 closes (FR-012)

**Approved**: the GM, 2026-12-07, "yes please file that - I agree with your proposal for how it should work"

**Affects**: tooling, review process

**Depends on**: feature 479 (process idents), closed first - the proposal's item 6 (FR-012). The form of this line is the spec's;
no other spec carries one to copy.

**Input**: `request.md` - the GM's question of 2026-12-07, verbatim; the coordinating session's proposal in answer, checked by
`escalation-check` (its six numbered items and the measurements before them); and his approval of it, verbatim.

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

He approved the proposal as a whole: "yes please file that - I agree with your proposal for how it should work" (2026-12-07). This
spec is that proposal's six items.

## Requirements

Three voices are kept apart below: **the GM's words** (his question and his approval, verbatim, `request.md`); **the proposal**
(the coordinating session's six items of 2026-12-07, which he approved as a whole); **the spec's** (a choice this spec makes where
neither settles it, the simpler route, each marked so). Each requirement names the voice it rests on. Where an item below names
479's ident format - `PROCESS:`, `decision.md`, `history.md`, `ident.json`, `measurements.jsonl` - it means that format as it
stands when 479 closes (FR-012), not as it stands today.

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
  counted, as 479's format records a measurement. Where the count is recorded is the plan's choice. This spec states no expected
  count.

### docs/guards.md goes away

- **FR-005 docs/guards.md is removed.** The proposal, item 3: "guards.md goes away." The GM's words: "guards.md goes away
  completely". When this feature closes, `docs/guards.md` does not exist. The spec's, not the proposal's: none of its content is
  left only in git history; each part is where FR-002, FR-009, FR-010 and FR-011 put it.

- **FR-006 "What is enforced" is a generated view.** The proposal, item 3: "'What is enforced' is a view generated by a make target
  from the guards' `PROCESS:` citations and each `ident.json`, so it cannot drift". A make target prints, for each guard, the idents
  it cites and what each ident's `ident.json` gives, read from the guards' source and `dev/process/` each time it runs. The spec's
  choice, the simpler route: the view is printed on demand and not committed as a file, so there is no copy to drift. The target's
  name is the plan's.

- **FR-007 A small index file points at the view.** The proposal, item 3: "a small index file points at it". Where it lives is the
  plan's choice. His question named `docs/guards/CLAUDE.md` as the index of a `docs/guards/` directory of split files; the proposal
  he approved replaced that split with ident directories, so his naming of the path does not settle the index's place. This spec
  sets no size for "small".

- **FR-008 Pointers to docs/guards.md follow it.** The spec's, not his or the proposal's: a file read to find a guard's rule - a
  `CLAUDE.md`, a doc, an agent file, a guard's or a check's source and the messages it prints (the root `CLAUDE.md`'s "What is
  enforced" among them) - that names `docs/guards.md` names instead the index file of FR-007, so no live pointer names a file that
  is gone. EXCEPTION, for `spec-fidelity` to rule on: a dated record, which says what was true when it was written - a `specs/`
  directory, an archive, `dev/measurements/`, `dev/audits/`, `dev/review-ledger.md` - is left as it stands.

### The three parts that are not decisions

The proposal, item 4: "Three parts are not decisions and go elsewhere".

- **FR-009 "Writing a guard" moves to rust/guard/CLAUDE.md.** The proposal, item 4: "'Writing a guard' to `rust/guard/CLAUDE.md`".

- **FR-010 The 50 KB copy of the old CLAUDE.md moves to its decisions' history.** The proposal, item 4: "the 50 KB copy of the old
  CLAUDE.md to the `history.md` of the decisions it covers (or an archive)". The proposal leaves the choice open. The spec's choice:
  each passage goes to the `history.md` of the decision it covers, the proposal's first route; a passage that covers no decision
  of this feature goes to an archive file the plan names. This is the spec's reading of "(or an archive)", not his.

- **FR-011 The knob table moves to the knobs' own idents.** The proposal, item 4: "the knob table to the knobs' own idents". Each
  knob's value, its label and what the table says of it go into an ident in 479's format. The spec's reading of "the knobs' own
  idents", not the proposal's words: a knob goes into the ident of the decision it serves, so a knob gets a new ident of its own
  only where no ident of this feature covers its decision; the plan names which.

### Sequencing

- **FR-012 Sequencing: built after 479 closes.** The proposal, item 6: "A feature of its own, built after 479 closes, so 479's
  checker and ident format are settled first." No part of this feature is built until feature 479 closes; this is recorded here
  as a dependency (the header's **Depends on**), not as a task. The spec's reading of "so 479's checker and ident format are
  settled first", not the proposal's words: every ident this feature writes is checked by 479's checker as it then stands.

### Measurements

- **FR-013 A decision's measurements can take its guards' firings.** The proposal, item 5: "each decision's `measurements.jsonl`
  can take its guards' firings and escapes from `make audit` and `make guard-log`". The proposal says "can", not "must". The spec's
  reading: this feature makes it possible - the firings and escapes of the guards citing an ident can be recorded in that ident's
  `measurements.jsonl` from `make audit` and `make guard-log` - and does not require a measurement of every ident when it is
  written.

## Out of scope

- The spec's, not the proposal's: changing what any guard does. A guard gains a citation and its documentation moves; its check
  and its escape are unchanged, and its message changes only where FR-008 repoints it.
- The spec's, not the proposal's: writing a new guard, or retiring one.
- The spec's, not the proposal's: the process reviewer's own work on its notes (479's out-of-scope list); sorting the reviewer
  notes into idents is not this feature's, though an ident this feature writes may later cover a note.
- The spec's inference from the proposal, not its words: splitting `docs/guards.md` into many files under `docs/guards/`, the
  first shape his question asked about, as the place its content ends up; the proposal he approved replaces it with ident
  directories (FR-003, FR-005).

## Success criteria

- **SC-001** (FR-001, FR-003): every guard of the table's rows cites at least one process ident in its source, and every ident it
  cites exists under `dev/process/`; 479's checker passes over them (the spec's, from FR-012's reading).
- **SC-002** (FR-002): for each of the table's rows, its rule, its ruling and its why can be found in the `decision.md` or
  `history.md` of an ident its guard cites; a row whose text is found nowhere fails.
- **SC-003** (FR-004): the count of idents the table's rows come to is recorded, dated and with how it was counted, before the
  first ident of this feature is written.
- **SC-004** (FR-005, FR-009, FR-010, FR-011): `docs/guards.md` does not exist; "Writing a guard" stands in `rust/guard/CLAUDE.md`;
  each passage of the 50 KB copy stands in a `history.md` or the archive file; each knob of the knob table stands in an ident.
- **SC-005** (FR-006, FR-007): the make target prints each guard with its idents and what each `ident.json` gives; adding a
  `PROCESS:` citation to a guard changes the next run's output with no other edit; the index file names the target.
- **SC-006** (FR-008): no file of FR-008's kinds names `docs/guards.md`, outside the dated records its EXCEPTION names.
- **SC-007** (FR-012): the first commit that builds any part of this feature comes after 479 closes.
- **SC-008** (FR-013): at least one ident's `measurements.jsonl` holds a line taken from `make audit` or `make guard-log`, with its
  `date` and its `command`, showing the route works. One line, and not one for every ident, is the spec's choice (FR-013's
  "can"); the number one is a GUESS, a knob no claim states.

## Review history

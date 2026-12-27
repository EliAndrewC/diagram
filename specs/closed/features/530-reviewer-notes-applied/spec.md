# Feature 530: what the process reviewer's notes ask for, applied where it can be done now

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-25

**Status**: Open

**Affects**: tooling, review process

**Approved**: the GM, 2026-12-25, "If so, then go ahead and file that feature and then get started on it."

**Input**: this feature's `request.md`: the GM's words of 2026-12-25, 3:06 and 3:09 PM ET.

## Why

The GM asks that we "go over our process reviewer notes and then figure out which of the things that are there can we today either add as
new process decisions or add as updates to existing checklists or add as new checklists or add as fixes to existing write-ups of existing
process decision rules, et cetera". He also asks for "marking off" which notes "have already been addressed in full", which "partially, but
maybe not measured", and which are "not even started", so that we "haven't missed stuff". Of those marks he says that they feel like
"metadata that shouldn't result in checked-in files", as "task metadata is not checked in".

There are 264 notes, RN-001 to RN-264. Their checked-in ledger, `docs/process/coverage.jsonl`, has a status for each, and all read
`UNCOVERED` (observed 2026-12-25, method: `jq -r .status` over the ledger, counted).

## Scope

In: every note the ledger holds when the sort starts; the changes that can be made now; the marks and where they are kept.

Out: the parts he sets aside as "more involved", which "involve entirely new types of sub-agents and other sessions that run". Nothing here
starts the process reviewer or a new kind of agent. What features 528 and 529 hold stays theirs. No research is done.

## User Scenarios & Testing

### User Story 1 - The GM sees where every note stands (Priority: P1)

**Independent Test**: run one command; its counts add up to the number of notes, and any note picked from a list is as its mark says.

**Acceptance Scenarios**:

1. **Given** the sort is finished, **When** the command is run, **Then** it prints the count and the list of each state of FR-001.
2. **Given** a wrong mark, **When** a new one is set, **Then** the new one counts and the old one can still be read.

### User Story 2 - What can be done now is done (Priority: P1)

**Independent Test**: take any note the sort said can be done now; the change stands in the file named, or an open task holds it.

**Acceptance Scenarios**:

1. **Given** a note whose concern a rule, a write-up's fix, a question or a list can answer now, **When** its batch is done, **Then** that
   stands where it belongs and names the note.

### User Story 3 - The GM sees an example before the rest (Priority: P1)

**Independent Test**: his yes, with its date, is on record before any note outside the example is applied.

**Acceptance Scenarios**:

1. **Given** about ten notes of different kinds carried all the way, **When** he is shown them on one short page, **Then** nothing more is
   applied until he says yes.

### Edge Cases

- Two notes disagree: the later one rules, and the earlier is marked overtaken, or partly addressed with what still holds.
- A note arrives after the sort starts: with no mark it counts as not begun. It is not this feature's to apply, but it rules over an earlier
  one.

## Requirements

- **FR-001** (US1): The sort reads every note and changes nothing but the marks. Each note gets one state:
  - **addressed in full**: what it asks is in force, and is shown to work or leaves nothing to measure;
  - **addressed, not measured**: in force, but nobody has measured whether it works; names the figure that would settle it, where known;
  - **partly addressed**, with what is left;
  - **not begun**, and where it can be done now, as what: a new decision or rule, a change to a decision's text, a question on a standing
    list, a new list, or a small hook or tool;
  - **waits**, on one named thing: the reviewer itself, a talk with the GM, or the feature or open task that holds it;
  - **overtaken or declined**, by a later word of the GM's, quoted;
  - **asks for nothing**: a record, a figure or a correction; names the note that carries its concern, where there is one. A note holding any
    concern of its own does not take this state, so that it cannot become a way to decline a note without the GM's word.
- **FR-002** (US1): The marks are not checked in. One store under the git common directory, beside the builder pool's holds, takes them from
  a command alone, one note at a time, safely from several builders at once. Each mark is added with its time, who set it, its evidence (the
  rule, list, tool or commit, which the marker has opened) and what is left. None is changed or removed; a note's last one counts.
- **FR-003** (US1): `coverage.jsonl` stays checked in only as the list of the notes: each one's id and where its words stand, since 84 of
  them stand outside the notes' own files. Its `status` and `returns` go. The landing's check still refuses a note with no id or row, and a
  row removed. `make coverage-bundle` reads the store, and `make coverage-checked` records its rulings there. Splitting a note into
  rows goes too: "partly addressed" serves. `REVIEWER_NOTE_NEVER_LOST` is changed to match.
- **FR-004** (US1): A decision or list that answers a note names it by its id, as why the rule is there. The command prints the counts and
  lists, and names each note marked as addressed, wholly or partly, by a decision or list that does not point back, and each pointer to a
  note with no such mark.
- **FR-005** (US1): The sort does not wait for the command: until it stands, each batch writes one file in the shared folder, and the command
  takes those in.
- **FR-006** (US3): About ten notes, of different kinds, are carried from the sort to the finished change and shown to the GM on one short
  page. The rest of the applying waits for his yes; the sort does not.
- **FR-007** (US2): The rest is applied in batches grouped by the file or decision they touch, so that no two builders write the same one. A
  note that needs a hook or tool becomes a standalone task that names it, and waits on that task, or is partly addressed, until it lands.
- **FR-008** (US2): A new rule or question is written only to answer a note: to meet a concern the note raises, or to write up something
  already built that answers it. The note need not name the form. A question says which fault it would have caught.
- **FR-009** (US1): The `coverage-check` agent judges every note marked addressed, in full or not measured, on whatever its evidence names: a
  checklist or tool as well as a decision. One ruled `PARTIAL` or `MISSED` is mended or marked again. One last look then finds notes' changes
  that say the same thing twice, and one of the two is removed.

## Success Criteria

- **SC-001** (FR-001 to FR-005): the command's counts add up to the number of notes, every note in Scope has a mark, and no pointer or mark
  stands without its other half.
- **SC-002** (FR-007, FR-008): no note that can be done now is left with neither its change nor a task.
- **SC-003** (FR-006): the GM's yes is on record before any note outside the example was applied.
- **SC-004** (FR-009): each note marked addressed, in full or not measured, has a `CAPTURED` ruling in the store.

## Assumptions

Choices of this spec, none of them the GM's words:

- He calls it "probably an overhaul feature", so it runs as one: the ten questions of `docs/process/question-lists/overhaul.md` are
  answered once, at its phases' gates, in the plan. The example and his yes come from there.
- He names three groups. His middle one is split in two, since "partially" and "not measured" call for different work; waiting,
  overtaken and asking for nothing are apart so that "not begun" holds only what could be begun.
- The store has no copy off this disk, as the pool's holds have none. If it were lost, the pointers would still say which notes a decision or
  list answers; the other marks, and all their history, would cost a new sort.
- The feature closes when each hook or tool it calls for is a filed task, not when those tasks have landed.
- He did not ask for the check of FR-009. The agent has recorded no ruling yet, and these are the first marks to use it on.

## Review history

- 2026-12-25, round 1: CHANGES REQUIRED, 2 items (rules answer notes, any form; state for notes asking nothing), applied.
- 2026-12-25, round 2: FAITHFUL.

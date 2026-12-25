# Feature 530: what the process reviewer's notes ask for, applied where it can be done now

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-25

**Status**: Open

**Affects**: tooling, review process

**Approved**: the GM, 2026-12-25, "If so, then go ahead and file that feature and then get started on it."

**Input**: this feature's `request.md`, the GM's words of 2026-12-25.

## Why

The GM asks that we "go over our process reviewer notes and then figure out which of the things that are there can we today either add as
new process decisions or add as updates to existing checklists or add as new checklists or add as fixes to existing write-ups of existing
process decision rules, et cetera". He also wants it marked, so that "later on when we look at our process reviewer notes, we know which
things we consider to be fully done and which things we have partially done and which things we haven't even started yet".

The notes hold 264 items, RN-001 to RN-264. Their ledger, `docs/process/coverage.jsonl`, has a row for each, and all 264 read
`UNCOVERED` (observed 2026-12-25, method: `jq -r .status` over the ledger, counted). `COVERED` there says that a decision speaks to the
item, not that what it asks for is done, and nothing says "partly".

## Scope

In: every item the ledger holds when the sort starts; the changes that can be made now; the marks.

Out: the parts he sets aside as "more involved", which "involve entirely new types of sub-agents and other sessions that run". Nothing here
starts the process reviewer or a new kind of agent. What features 528 and 529 hold stays theirs. No research is done.

## User Scenarios & Testing

### User Story 1 - The GM sees where every note stands (Priority: P1)

**Independent Test**: run one command; its counts add up to the ledger's items, and any item picked from a list is as the list says.

**Acceptance Scenarios**:

1. **Given** the sort is finished, **When** the command is run, **Then** it prints how many items are fully done, partly done and not
   begun, and lists each group.
2. **Given** an item whose rule is written but whose tool is not built, **When** it is listed, **Then** it is partly done.

### User Story 2 - What can be done now is done (Priority: P1)

**Independent Test**: take any item the sort placed as "can be done now"; the change stands in the file named, or an open task holds it.

**Acceptance Scenarios**:

1. **Given** an item that asks for a rule, a write-up's fix, a question or a list, **When** its batch is done, **Then** that stands where
   it belongs and names the item.
2. **Given** an item that needs a hook or tool, **When** its batch is done, **Then** a task holds it, and it is not fully done until that
   task lands.

### User Story 3 - The GM sees an example before the rest (Priority: P1)

**Independent Test**: his yes, with its date, is on record before any item outside the example is applied.

**Acceptance Scenarios**:

1. **Given** about ten items of different kinds carried all the way, **When** he is shown them on one short page, **Then** nothing more is
   applied until he says yes.

### Edge Cases

- Two notes disagree: the later one rules, and the earlier is declined or narrowed, naming it.
- An item asks for several things: it is split as the ledger already allows, or marked partly done with what is left.
- A note arrives after the sort starts: it enters the ledger as not begun and is not this feature's to apply, but it still rules over an
  earlier one.

## Requirements

- **FR-001** (US1): The sort reads every item and changes nothing but the marks. It gives each item, or each part of a split one, one
  place:
  - **done already**, by the decision, checklist or tool named, which the sorter has opened;
  - **partly done**, with what is left;
  - **can be done now**, and as what: a new decision or rule, a change to a decision's text, a question on a standing list, a new list,
    or a small hook or tool;
  - **waits**, on the reviewer itself, on a talk with the GM, or on the feature or open task that already holds it, named;
  - **declined or overtaken**, by a later word of the GM's, quoted.
- **FR-002** (US1): The marks extend `docs/process/coverage.jsonl`; no second list is kept once they can be made there. They can say
  "partly done, and what is left" and "in force", which is built and not only written, and can name a checklist or tool as well as a
  decision. `REVIEWER_NOTE_NEVER_LOST` says what each means.
- **FR-003** (US1): One command prints the three counts and their lists, and beside them the declined items. This and FR-002 are one small
  code task. The sort does not wait for it: until it lands, each batch's places stand in one file.
- **FR-004** (US3): About ten items, of different kinds, are carried from the sort to the finished change and shown to the GM on one short
  page. The rest of the applying waits for his yes; the sort does not.
- **FR-005** (US2): The rest is applied in batches grouped by the file or decision they touch, so that no two builders write the same one.
- **FR-006** (US2): A new rule is written only where the GM's note asks for it, or where something already built has no write-up. A question
  is added only where a note asks for it, and says which fault it would have caught.
- **FR-007** (US2): An item that needs a hook or tool becomes a standalone task that names it.
- **FR-008** (US1): Every item marked fully done is judged by the `coverage-check` agent. One ruled `PARTIAL` or `MISSED` is mended or
  loses the mark. After that, one last look finds the notes' changes that now say the same thing twice, and one of the two is removed.

## Success Criteria

- **SC-001** (FR-001 to FR-003): the command's counts, the declined included, add up to the ledger's items, and no item lacks a place.
- **SC-002** (FR-005 to FR-007): no item placed as "can be done now" is left with neither its change nor a task.
- **SC-003** (FR-004): the GM's yes is on record before any item outside the example was applied.
- **SC-004** (FR-008): each item marked fully done has a `CAPTURED` ruling on record.

## Assumptions

Choices of this spec, none of them the GM's words:

- He calls it "probably an overhaul feature", so it runs as one: the ten questions of `docs/process/question-lists/overhaul.md` are
  answered once, at its phases' gates, in the plan. The example and his yes come from there; he did not ask for them here.
- Fully done means in force. The three groups he names leave out what was declined, so that is counted apart.
- The feature closes when each hook or tool it calls for is a filed task, not when those tasks have landed. The marks go on showing them.
- He did not ask for the check of FR-008. The agent has recorded no ruling yet, and these are the first marks to use it on.

## Review history

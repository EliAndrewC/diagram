# Feature 468: the landing, lane and tier pipeline - feature 462's open tasks of that category

**Feature Branch**: none (main, in a session clone)

**Created**: 2026-12-01

**Status**: Done 2026-12-06 - every task ticked (its last open tasks, T279 and T280, landed by the lane, T280 in batch lane-235), closed at the GM's asking (477's `request.md`, 2026-12-06: "Close out... 468 and 470"); review findings on its changes are filed into 477 from 2026-12-06 on; its GM review box is left open for the GM (`make gm-reviewed F=468`); it was: Open - one of eight features splitting 462's open tasks by category (the GM 2026-12-01)

**Affects**: tooling

**Approved**: the GM, 2026-12-01, "So are you able to split out 466 into 8 different features, one for each of those categories that you listed, and then work all 8 of those features alongside what you are already doing?"

**Input**: `request.md` (the GM's words of 2026-12-01); this feature's `tasks.md` and `plan.md`, which 462 T645 moved there from
feature 462's.

## Why

Feature 462's open tasks were first drafted into one container, feature 466. The GM, 2026-12-01 (`request.md`): "Looking over the
tasks moved to 466 I want those done as well. However, I worry that that is too many tasks for a single feature." He asked for
"each of the categories you mentioned getting its own feature", because "That will hopefully prevent any of the features from
growing too large until our process reviewer has a chance to measure the effect that feature size has on token consumption." So
466 is superseded by eight features, 467 to 474, one for each category; this one is the landing, lane and tier pipeline. 462 T645
moved 9 boxes here (observed 2026-12-01, method: counting the `- [ ]` lines that carry `(462 T` in this feature's `tasks.md` on
the branch staging, so a task filed here after the move is not counted; 0b8524eed5's commit message gives the same count).

## Requirements

- **FR-001 What it holds.** The tasks open in 462 on 2026-12-01 that 462 T645 sorted into this category - the landing, lane and
  tier pipeline: stalls, ejections, conflicts between side-by-side tasks, what each tier catches (the category's description is
  `request.md`'s, not the GM's words). Each moved whole and was renumbered T01 onward here, naming its 462 id in its line, `(462
  T<n>)`. The categories are the session's: the GM's "each of the categories you mentioned" (2026-12-01) took the session's list,
  and which task falls in which category is the session's sort at 462 T645.

- **FR-002 Each task carries its own plan.** Each task's plan section moved whole from 462's `plan.md` into this feature's
  `plan.md` under its new id; the feature has no design of its own. This is a fact of the move (462 T645), not the GM's words.

- **FR-003 Worked alongside feature 463, which comes first.** The GM, 2026-12-01: "work all 8 of those features alongside what you
  are already doing", and of feature 463 (the develop branch layout): "I would expect that you might need to give priority to the
  develop branch refactor ... And I do think that that one is a higher priority than the rest". So 463 is worked first, and this
  feature's tasks are interleaved beside it ("You can interleave and prioritize them"), ranked "in whatever priority order the
  scheduler and existing prioritization mechanisms indicate" (his words). Reading "first" as: a task of this feature does not take
  a builder while a ready task of 463 waits for one - the session's reading, not his words.

  **Exception, for spec-fidelity to rule on:** the coordinating session holds this feature's tasks during the step 463's plan
  names as its one pause (step 8, the cutover, D7): none of them is started while that step is in progress. The exception rests
  on his "there might be challenges to having literally anything else worked while that
  is in progress" (2026-12-01), which states an expectation, not an order; the hold, and the session keeping it, are the
  coordinating session's ruling of 2026-12-01, not his words.

- **FR-004 Done.** The GM, 2026-12-01: "I want those done as well". The feature closes when every task in its `tasks.md` is ticked
  or withdrawn; that trigger is the session's.

- **FR-005 New filings, and 462's close.** A new task of one of the eight categories is filed into that category's feature (467
  to 474), so a new task of this category is filed here. Feature 462 closes once its own kept tasks land: the ten bug fixes 462
  T607, T630, T631 and T635-T641, and 462 T645 (Out of scope). Both are the coordinating session's ruling of 2026-12-01, not the
  GM's words.

  **462 T647.** It was filed in 462 at 12ed391642, before 462 T645's move (0b8524eed5), is not one of the kept tasks and was not
  moved. By the GM's "pull those tasks into a new feature and then close out the existing one" and "the ten open bug fixes"
  (2026-12-01, 466's `request.md`), it moves whole, as 462 T645 moved the rest, to its category's feature by the session's sort,
  and 462 closes without it. Keeping it in 462 instead would be an exception, presumed NOT LEGITIMATE.

## Out of scope

Any design of its own (FR-002). The ten `[bugfix]` tasks in flight that stay in 462 (462 T607, T630, T631 and T635-T641) and 462
T645 itself; the other seven categories' tasks (features 467, 469, 470, 471, 472, 473, 474); feature 463's layout.

## Success criteria

- **SC-001** (FR-001, FR-002): each task 462 T645 moved here has its box in this feature's `tasks.md`, naming its 462 id, and its
  plan section in this feature's `plan.md`; its 462 box is ticked with the pointer `moved to 468 T<n>`.

- **SC-002** (FR-003, under the session's reading): while 463 is open, no task of this feature takes a builder while a ready task
  of 463 waits for one, and none is started during the step 463's plan names as its one pause (step 8, the cutover, D7; the
  exception).

- **SC-003** (FR-004): this feature's `tasks.md` holds no open box, and `make speckit-todo` no longer lists 468.

- **SC-004** (FR-005): each task of this category filed after 462 T645's move has its box in this feature's `tasks.md`, and 462 is
  closed once its kept tasks (the ten bug fixes 462 T607, T630, T631 and T635-T641, and 462 T645) have landed and 462 T647 has
  moved to its category's feature (FR-005).

## Review history

- 2026-12-01, round 1: CHANGES REQUIRED, 4 items (462 T647 moved, ten named; FR-003 names the one pause; counts keyed on 462 ids;
  474 header and Occasions restated), applied.
- 2026-12-01, round 2: FAITHFUL.

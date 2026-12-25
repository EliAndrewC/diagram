# Feature 475: the layout's follow-ups - feature 463's open tasks not tied to a migration step

**Feature Branch**: none (main, in a session clone)

**Created**: 2026-12-01

**Status**: Done 2026-12-04 - every task ticked or moved, its report.md written; it was: Open - a container for nine of feature 463's open tasks, filed at the GM's asking (2026-12-01)

**Affects**: tooling

**Approved**: the GM, 2026-12-01, "yes please file the followup feature for those 9 tasks."

A feature he asked to be filed is approved by the asking (the GM 2026-10-18: "you should treat features that I have asked to be
filed as automatic approval, and therefore you should not ask in the future").

**Input**: `request.md` (the GM's words of 2026-12-01); feature 463's `tasks.md` and `plan.md`, which the moved tasks come from.

## Why

Feature 463 (the develop branch layout) had grown large: 33 open tasks and a 138 KB `plan.md` when this feature was filed
(`request.md`'s figures, the session's measure). The GM, 2026-12-01: "Okay, so what is still open, and do we need to close out any
of these overly large features for token management as we do?  Moving to followup tasks?" The session answered by naming nine of
463's open tasks, and he replied: "yes please file the followup feature for those 9 tasks." Moving them takes their plan sections
out of the `plan.md` that plan reviews and spec-fidelity read whole: 463's `plan.md` went from 136,446 to 117,500 bytes, 18,946
bytes or about 14% (observed 2026-12-01, method: `wc -c` before and after the move). `request.md` estimated 12-13 KB, about 9%,
before the move.

## Requirements

- **FR-001 What it holds.** The nine tasks the GM's "those 9 tasks" names: 463 T76, T83, T84, T85, T106, T109, T110, T111 and
  T124. Which nine they are is the session's list, which his answer took. Describing them as "not tied to a migration step" is the
  session's wording, not his (`request.md`).

- **FR-002 Each moves whole, its meaning unchanged.** Each task's box, its continuation line and its plan section (`### T<n>` and
  `### T<n> Approach` in 463's `plan.md`) move into this feature's `tasks.md` and `plan.md`. They are renumbered T01 to T09 in 463's
  order, and each line names its 463 id first, `(463 T<n>)`. A bare `T<n>` in a moved line or section means 463's task of that
  number. The line's text is otherwise unchanged except for T09's note (FR-003). Each plan section moves whole with only its
  headings renumbered (at the move every section was an unfilled stub but
  463 T85's, now T04, whose heading names its finding). These are the session's rules, after 462 T645's move into 467 to
  474, not the GM's words.

- **FR-003 T09 may already be done.** 463 T124 (here T09) is the clippy `naive_bytecount` red at
  `rust/gate/crates/task/src/builder_tree/layout.rs:322`. Lane-78's fix-up r124 (02c17b77dc) covers it, and that commit is being
  carried onto staging as 463 T125, whose own line says "covers 463 T124". So T09's line opens with
  `check first: possibly done by 463 T125`, and its builder checks that before building. This note is the session's, not the GM's.

- **FR-004 No box dropped.** Each of the nine boxes in 463's `tasks.md` is ticked at the move with the pointer `moved to 475 T<n>`,
  and the task as filed is kept on that line. 463's `tasks.md` says in one paragraph what moved. The pointer, the paragraph and the
  no-drop rule are the session's (`request.md`: "each with a pointer from its old box in 463; none dropped"), not the GM's words.

- **FR-005 463 stays open.** 463 keeps the migration's step chain (steps 6 to 13) and the tasks tied to it, T39, T79 and T125
  among them (`request.md`, the session's words). Moving these tasks closes nothing.

- **FR-006 Scheduling: ordinary tasks.** The GM said nothing about when these tasks are worked. The nine rank as ordinary tasks,
  the same as features 467 to 474's: no tag, no `[benefit: ...]` and no `(waits: ...)`, as they had none in 463, and no rank or
  hold of their own; the scheduling policy (`dev/builder-policy.txt`) ranks them as any open feature's tasks. They do not inherit
  463's D9 rank ("handout priority: 463 first, as far as the record ranks it"). D9 rests on the GM's "And I do think that that one
  is a higher priority than the rest" (463's `request.md`, 2026-12-01), said of the develop branch layout, so its rank is for the
  layout's migration; these nine are follow-ups not tied to a migration step, which is why they moved. **This is the session's
  ruling (2026-12-01, on round 1's open point), not the GM's words.**

- **FR-007 Done.** The feature closes when every task in its `tasks.md` is ticked or withdrawn. That trigger is the session's.

## Out of scope

Any design of its own: each task carries its own plan section. 463's step chain and the tasks tied to it. Closing 463. Any other
feature's size: the GM asked "do we need to close out any of these overly large features", and the session's answer to that is
not this feature's record.

## Success criteria

- **SC-001** (FR-001, FR-002): each of the nine has its box in this feature's `tasks.md` naming its 463 id, and its plan section
  in this feature's `plan.md` under its new id. None of the nine has a `### T<n>` section left in 463's `plan.md`.

- **SC-002** (FR-003): T09's line carries the check-first note naming 463 T125.

- **SC-003** (FR-004): each of the nine 463 boxes is ticked with the pointer `moved to 475 T<n>` and the task as filed.

- **SC-004** (FR-005): after the move, `make speckit-todo` still lists 463, and no box of its step chain or of the tasks tied to it
  changed in the move (the move's diff of 463's `tasks.md` touches the nine boxes and the one paragraph alone).

- **SC-005** (FR-006): no line of this feature's `tasks.md` carries a tag, a `[benefit: ...]` or a `(waits: ...)`, and this
  feature writes no line into `dev/builder-policy.txt`.

- **SC-006** (FR-007): this feature's `tasks.md` holds no open box, and `make speckit-todo` no longer lists 475.

## Review history

- 2026-12-01, round 1: FAITHFUL.

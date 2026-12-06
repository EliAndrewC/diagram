# Feature 478: the Rust port's remainder - feature 449's open tasks

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-06

**Status**: Open - a container for feature 449's three open tasks, filed at the GM's asking (2026-12-06)

**Affects**: tooling, interactive page

**Approved**: the GM, 2026-12-06, "Okay. I think I still like closing those things for tidiness, even if it does not end up saving tokens. And... So I think I would like to... Close out... 468 and 470 in addition to 463 and 449."

A feature he asked to be filed is approved by the asking (the GM 2026-10-18: "you should treat features that I have asked to be
filed as automatic approval, and therefore you should not ask in the future").

**Input**: `request.md` (the GM's words of 2026-12-06); feature 449's `tasks.md` and `plan.md`, which the moved tasks come from.

## Why

The GM, 2026-12-06, asked which of the features being worked should be closed, since "when a feature grows very large, then some
of its files get large enough that they end up being very token inefficient", and that such features "can be closed and their
remaining work moved into new features that will not have this problem." The session measured 449 at 431 of 435 tasks done, its
live `tasks.md` 31K and `plan.md` 113K, the port paused for the T437 talk (`request.md`, the session's figures). He answered: "I
think I still like closing those things for tidiness, even if it does not end up saving tokens. ... Close out... 468 and 470 in
addition to 463 and 449." This feature takes 449's part of that: its open tasks move here, and 449 closes. Moving them took their
plan sections out of 449's `plan.md`, 113,434 to 95,843 bytes, and T158's tick at the move archived the finished sections it
still held, to 18,555 bytes (observed 2026-12-06, method: `wc -c` before the move, after it and after the tick).

## Requirements

- **FR-001 What it holds.** Feature 449's open tasks: T158 (Phase 4 S13, the deletion close), T437 (the talk before the port
  resumes) and T438 (the grove at each farm of a row or scattered hamlet). "Close out ... 449" is the GM's; that its open tasks
  move rather than drop is `request.md`'s wording, the session's ("none dropped"), not his.

- **FR-002 Each moves whole, its meaning unchanged.** Each task's box, its continuation line and its plan section move into this
  feature's `tasks.md` and `plan.md`, renumbered T01 to T03 in 449's order, each line naming its 449 id first, `(449 T<n>)`. A bare
  `T<n>` in a moved line or section means 449's task of that number, and a phase, D-number, FR, SC or `ask:` id it names is 449's.
  The line's text is otherwise unchanged, its `ask:` ids (T158's `ask:449-phase4-slices`) and the order it states (T437 "lands
  before the port resumes", T438 "lands with or after that stage's port") kept. Each plan section moves whole with only its headings
  renumbered: T158's section and its Approach were filled, T437's and T438's were unfilled stubs. These are the session's rules,
  after 475's move from 463, not the GM's words. **A choice, the session's:** T158's third section, the part B answer
  `### T158, T197, ... T274 part B (2026-11-22T13:33Z)`, stays with 449, since it is one answer shared with 35 ticked 449 tasks; T158's
  tick at the move archived it in 449's plan archive (`specs/449-rust-codebase/archive/plan-done/032-T158-T439.md`), and this
  feature's `plan.md` points to it. T158's plan review verdict stays in 449's `plan-review.json`; none is carried here.

- **FR-003 T02 is a talk, not a build task.** T02 (449 T437) stays what it was filed as: "NOT a build task: the talk the GM asked
  for before resuming the port", in his words of 2026-11-25 quoted on its line ("you could file a task or something where the task
  is not to do all of this, but rather just to discuss all of this"). `request.md`: "T437 stays what it is: the talk the GM asked
  for before the port resumes, not a build task." It is ticked as its line says, when the GM has discussed each possibility and each
  is filed, dropped or deferred in his words; no builder builds it.

- **FR-004 T02's material stays in 449's directory.** The talk's material is not moved: `specs/449-rust-codebase/port-talk-agenda.md`,
  which T02's line names, and `specs/449-rust-codebase/port-talk-gm-goal.md`, the GM's goal for how development runs (his words,
  2026-11-26) with the process reviewer's notes, which other features' records point to by that path. This feature points to both
  from its `tasks.md`. Leaving them where they are is the session's ruling (the dispatch of 2026-12-06), not the GM's words.

- **FR-005 No box dropped.** Each of the three boxes in 449's `tasks.md` is ticked at the move with the pointer `moved to 478 T<n>`,
  the task as filed kept on that line: T437 and T438 by `make task-withdraw`, T158 by `make tick` with that note, since a withdrawal
  refuses a task whose plan section carries a review verdict. 449's `tasks.md` says in one paragraph what moved. The pointer, the
  paragraph and the no-drop rule are the session's (`request.md`: "each with its plan section and a pointer from its old box, none
  dropped"), not the GM's words.

- **FR-006 449 closes.** 449's `spec.md` Status reads Done (2026-12-06), naming the move. Its `GM review` box stays open: it is
  the GM's, and nothing here ticks it.

- **FR-007 Scheduling: as filed.** The GM said nothing about when these tasks are worked. Each keeps the order its own line states
  (FR-002) and its entry in 449's builders' queue, carried into this feature's `queue.txt` with the same wait, `waits=GM:449#8` (the
  GM's question 449#8, still 449's row: "Stop before homesteads, and talk first", 2026-11-21), its note opening with its 449 id; no tag, `[benefit: ...]`, rank or hold is added, and this feature writes no line into `dev/builder-policy.txt`. This is
  the session's choice, the simpler route, not the GM's words.

- **FR-008 Done.** The feature closes when every task in its `tasks.md` is ticked or withdrawn. That trigger is the session's.

**Affects, the session's choice:** the dispatch named "tooling, plus whatever 449's own Affects line names that these three tasks
touch". T158 deletes the interactive page's Python under `l7r/diagram/interactive/` (its `assets/` kept), so `interactive page`;
T437 is a talk about the tooling; T438 draws groves on hamlet maps, but `hamlet` is not on 449's line, so it is not added here.

## Out of scope

Any design of its own: each task carries its own plan section. Building T02 (449 T437) as anything but the talk. Moving or editing
the port-talk files. Ticking 449's GM review box. Closing 463, 468 or 470, which the GM's same answer names: other features'
records.

## Success criteria

- **SC-001** (FR-001, FR-002): each of the three has its box in this feature's `tasks.md` naming its 449 id, and its plan section
  in this feature's `plan.md` under its new id (`make plan-section T=T01 F=478` prints T01's; T02's and T03's are unfilled stubs,
  which it names as such). None of the three has a `### T<n>`
  section of its own left in 449's `plan.md`.

- **SC-002** (FR-002): T01's line carries `ask:449-phase4-slices`, T02's "lands before the port resumes" and T03's "lands with or
  after that stage's port", as in 449.

- **SC-003** (FR-003, FR-004): T02's line reads "NOT a build task" as filed, and this feature's `tasks.md` names both port-talk files
  at their 449 paths; both files are where they were.

- **SC-004** (FR-005): each of the three 449 boxes is ticked with the pointer `moved to 478 T<n>` and the task as filed, and 449's
  `tasks.md` holds the paragraph and no open box but its GM review.

- **SC-005** (FR-006): 449's `spec.md` Status opens with `Done`, and `make speckit-todo` no longer lists 449.

- **SC-006** (FR-007): `make queue F=478` lists T01, T02 and T03 each waiting on the GM (question 449#8); no line of this feature's
  `tasks.md` carries a tag or a `[benefit: ...]`, and this feature writes no line into `dev/builder-policy.txt`.

- **SC-007** (FR-008): this feature's `tasks.md` holds no open box, and `make speckit-todo` no longer lists 478.

## Review history

# Feature 465: the lane's follow-ups - the follow-up defects and findings of features 461 and 464

**Feature Branch**: none (main, in a session clone)

**Created**: 2026-12-01

**Status**: Done 2026-12-01 - every task ticked on origin/main (T22 by lane-59), report.md written; no known follow-up bug left open (the GM 2026-12-01)

**Affects**: tooling

**Approved**: the GM, 2026-12-01, "yes I agree with that, but To be clear, I do want that feature, the new one where we move the non-measurement tasks to, worked immediately until it is done and then all known follow-up bugs are closed."

**Tooling touched**: anything feature 461 or 464 built or changed (FR-001). Examples, not a full list: the open tasks of 461 and
464 on 2026-12-01 name `rust/gate/crates/lane`, `rust/gate/crates/measure`, `rust/guard` and `scripts/` (a grep of their
`tasks.md`); `rust/gate/crates/land` and `rust/gate/crates/task` are the session's earlier description.

**Input**: `request.md` (the GM's words of 2026-11-30 and 2026-12-01); features 461's and 464's `tasks.md`, `plan.md` and
`request.md`, which the moved tasks come from.

## Why

Features 461 (the landing lane) and 464 (the develop-to-main tier) are to close once the builders in flight land; the session
proposed sending the follow-up findings after that to a new feature, and the GM agreed: "I do want that feature, the new one where
we move the non-measurement tasks to, worked immediately until it is done and then all known follow-up bugs are closed" (2026-12-01,
`request.md`). Their long-running measurements leave them too, by his words of 2026-11-30: "if our only remaining tasks keeping one
of these features open are long-running measurement tasks then I'd prefer the features to be closed and for those tasks to be moved
into a new or different feature".

## Requirements

- **FR-001 What it holds.** Once the builders in flight on 461 and 464 when this feature was filed have landed, 461 and 464 are
  closed, and their open tasks move at that point: the ones that are not long-running measurements here, the long-running
  measurements to 462 (FR-002). Each moved line keeps the id it had there (`(461 T<n>)`, `(464 T<n>)`) and its plan section moves
  with it. Every follow-up bug of their machinery found after the move is filed here (`make task-add F=465`). "Their machinery" is
  anything feature 461 or 464 built or changed. Examples, the session's and not the GM's words: lane, tick, hand-in,
  review-route, heartbeat and guard defects, the sampler's readings (461 T256), the scheduling policy's ranking (461 T248), and
  the tier review's findings on their fixes.
- **FR-002 Long-running measurements do not come here.** They go to feature 462 (the efficiency backlog), the moved ones now and
  any like them as they come up ("We can probably move the ones we know about now, and then move any other similar long-running
  measurement tasks there as well as they come up", the GM, 2026-11-30). Which feature takes them is the session's choice of his
  "a new or different feature": 462 already holds one so moved (462 T625, from 461 T251).
- **FR-003 Worked immediately until done** (the GM, 2026-12-01). The session reads this as: this feature's tasks are worked ahead
  of other features' work while any is open - the session's reading, not his words.
- **FR-004 Done.** Every task moved or filed into it is built and landed, and no known follow-up bug of 461's or 464's machinery
  is left open; then it closes.

## Out of scope

Any design of its own: each task carries its own plan section. The long-running measurements (FR-002); feature 463's layout.

## Success criteria

- **SC-001** (FR-001, FR-002): once the builders in flight on 461 and 464 when this feature was filed have landed, 461 and 464
  are closed, each of their open tasks at that point moved here or to 462 with a pointer from its old box, none dropped and none
  changing its meaning in the move.
- **SC-002** (FR-004): this feature's `tasks.md` holds no open box, no open task in any `specs/*/tasks.md` names a follow-up bug
  of that machinery (anything 461 or 464 built or changed, FR-001), and `make speckit-todo` lists 465 as closed.
- **SC-003** (FR-003, under the session's reading): from its filing until it closes, no task of another feature is started while
  a task of this one is open and ready to build.

## Review history

- 2026-12-01, round 1: CHANGES REQUIRED, 3 items (FR-001 move needs a trigger; SC-002 scans every feature's tasks; machinery defined by its origin), applied.
- 2026-12-01, round 2: FAITHFUL.

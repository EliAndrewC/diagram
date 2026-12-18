# Feature 492: lane and builder follow-ups, third feature - a further successor of 477, holding 50 of its open tasks moved at 489's move

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-18

**Status**: Open

**Predecessor**: 477

**Siblings**: 489, 493, 494 (477's other successors, claimed or named at the same move)

**Affects**: tooling

**Approved**: the GM, 2026-12-18, "yes I approve the creation of these new features"

**Input**: `request.md`, "2026-12-16: close out a long-lived feature, a 100-task cap until the process reviewer looks" (cited here
as "the request"), whole. 492's `request.md` is a copy of 489's (489 plan D9); the part its index lists for that section stands in
489's directory, `specs/489-lane-builder-followups-2/request/01-2026-12-16-close-out-a-long-lived.md` (observed 2026-12-18, method:
listing both directories), and is read there. Its quotation speaks of "this feature" (477). These are not the GM's words and are
written as choices: 492 as a further successor claimed at the move, and which of 477's open tasks reached it (489's move, 489 FR-011
and plan D9); the fill of 50 a successor (the session's, a GUESS, 489 FR-011); and this spec as a container for the tasks it holds,
restating none of 477's requirements (this spec's choice: no moved task line or plan section cites a 477 spec id, observed
2026-12-18, method: a grep of 492's tasks.md and plan.md for `FR-`, `SC-` and `US` ids, which found only 451 FR-013 and 375
FR-044; each task carries its own detail in its line and plan section, 489 FR-004).

## Why

477 has filed 600+ tasks, and some files in its directory are megabytes that tools read whole (the request's count). The GM: "no
feature growing beyond 100 tasks or something", and "I think that we should close out the feature entirely as a preference" (the
request). Feature 489 built the cap and the move; its move of 2026-12-18 (489 T07, commit 460a76dde3, `make task-move F=477
TO=489`) carried 147 of 477's open tasks: 9 into 489, 50 into 492, 50 into 493 and 38 into 494, each pair recorded in
`specs/task-map.tsv` (observed 2026-12-18, method: the move commit's subject and the map's rows naming 492, 50). 492 is where
those 50 tasks are worked.

## Scope

In: the 50 tasks the move filled 492 with (492 T01-T50, each naming the 477 task it was), each as its moved line, plan section,
plan-review record, queue entry and holds carry it (489 FR-004); 492's own tasks filed after the move, under the 100-task cap (US2).

Out: the move tool, the task map, the cap's tooling and closing 477 (489's); 477's other open tasks (489's, 493's and 494's, 477
T589's per-task files among them, now 493 T22); 477's requirements beyond what a moved task carries; 492's own successor, filed by
the GM's routes when 492 reaches the cap (489 FR-013); the general question of feature size (RN-199's, for the process reviewer).

## User Scenarios & Testing

### User Story 1 - The moved tasks worked here (Priority: P1)

492's 50 tasks are started, built, reviewed, ticked and pushed in 492 as any feature's are. This feature builds none of the move,
the map or the resolver; it relies on 489's.

**Acceptance Scenarios**:

1. **Given** a moved task, **When** it is started, handed in, ticked or pushed by its old reference (`477 T<n>`), **Then** it
   acts on the task in 492 (489 FR-005).
2. **Given** a moved task whose plan section passed its plan review in 477, **When** its builder ticks or pushes it, **Then** the
   plan gate finds that review (489 FR-006).
3. **Given** 492's tasks held at the move, **When** this spec is FAITHFUL, **Then** the holds with the move's reason are lifted
   and every other hold is kept (489 plan D9 and D11 (e), the plan's own rule, not the GM's words).

### User Story 2 - 492 under the cap (Priority: P1)

492 holds 50 tasks at the move (489 FR-011; 50 is 489's GUESS) and files its own tasks until its 99th; its 100th is refused as any
feature's is (489 FR-001), and goes to 492's successor by the GM's routes (489 FR-013).

**Acceptance Scenarios**:

1. **Given** 492 holding 99 tasks, **When** `make task-add F=492` files another, **Then** it is refused, as 489 US1 sets.

### Edge Cases

- A bare reference in a moved line or plan section (`T<n>`, `after T<n>`) means 477's task of that number, wherever the move put
  it - 492, 489, 493 or 494 - and resolves through the map to it (489 FR-005; how is 489's).
- A moved task waiting on a done task left in 477: the wait is satisfied without live work reading 477's directory (489 FR-008).
- **Exception (489 FR-013's, for `spec-fidelity` to rule on as it stands there)**: 492 reaching the cap while every open task is
  being worked or is on the lane's run list need not be closed and moved; its new tasks may go to its successor while it finishes
  (the GM: "then there's no need to preemptively close it out and move the tasks because we can instead just let the feature close
  on its own", the request).

## Requirements

- **FR-001**: 492 holds the 50 open tasks of 477 that 489's move filled it with, each as its moved line and plan section carry
  it, each naming its old id; this spec restates none of 477's requirements (Input; US1).
- **FR-002**: A moved task's old reference acts on it here and its plan review stands, by 489's resolver and plan gate; 492
  builds neither (489 FR-005, FR-006; US1 scenarios 1-2).
- **FR-003**: 492's tasks held at the move are lifted when this spec is FAITHFUL, the move's holds only (489 plan D9, D11 (e);
  US1 scenario 3).
- **FR-004**: 492's 100th task is refused by `make task-add` and goes to its successor by the routes 489 FR-013 ranks (489 FR-001,
  FR-002; US2).
- **FR-005**: The feature closes when every task in its `tasks.md` is ticked or withdrawn (the session's choice, as 477 FR-010).

## Success Criteria

- **SC-001** (FR-001): 492's `tasks.md` holds 50 boxes, T01-T50, each naming `(moved from 477 T<n>)`, and `specs/task-map.tsv`
  holds one row for each, 50 rows naming 492.
- **SC-002** (FR-002): a 492 task named by its `477 T<n>` reference is started, ticked and pushed with its plan review found (489
  SC-002, run on 492).
- **SC-003** (FR-003): after this spec's FAITHFUL, `pool-hold.json` holds no 492 task under the move's reason.
- **SC-004** (FR-004): `make task-add F=492` at 99 tasks is refused with the routes named (489 SC-001).
- **SC-005** (FR-005): 492's `tasks.md` holds no open box, and `make speckit-todo` no longer lists 492.

## Review history

- 2026-12-18, round 1: FAITHFUL.

## Assumptions

- The moved tasks' lines and plan sections carry their own detail (489 FR-004); this spec carries only what 492 is and how it
  stands under the cap.
- 489's resolver, plan gate and cap behave as 489's spec states; a defect in them is 489's or its successors' to fix, not 492's.

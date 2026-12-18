# Feature 495: task procedures by kind, third feature - a further successor of 485, holding the open tasks 489's move carried past 490's fill

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-18

**Status**: Open

**Affects**: tooling

**Approved**: the GM, 2026-12-18, "yes I approve the creation of these new features"

**Predecessor**: 485 (task procedures by kind). **Sibling successor**: 490 (task procedures by kind, second feature).

**Input**: `request.md`, "2026-12-16: close out a long-lived feature, a 100-task cap until the process reviewer looks" (cited here
as "the request"), whole; this feature's request.md is a copy of 490's, written by the move (489 plan D9). Its quotation speaks of
"this feature" (477). Three things here are not the GM's words and are written as choices: 495 as a further successor of 485,
claimed by 489's move when 485's open tasks outran 490's fill (489 FR-011, plan D9; the fill of 50 is 489's GUESS); 495 as a
container for the tasks moved into it, carrying no requirement of its own past them (this spec's choice, the simpler route: 485's
scope carried on - the procedure framework and its kinds - is 490's, US1 to US5 of 490's spec); and this spec standing alone,
naming 485 and 490 by number but needing neither's files to be read (this spec's choice, on the GM's concern with work "still part
of the feature that our sub-agents might end up loading in", the request).

## Why

485 had 65 open tasks at the move (489's round 1 measure, observed 2026-12-16, as 490's spec records it). The GM: "no feature
growing beyond 100 tasks or something", and "I think that we should close out the feature entirely as a preference" (the request).
489's move, `make task-move F=485 TO=490`, filled 490 to 50 and claimed 495 for the rest: 15 tasks, 485 T88, T96 to T101, T103 to
T105, T107 to T110 and T112, now 495 T01 to T15 (observed 2026-12-18, method: the `485 T<n>` to `495 T<n>` rows of
`specs/task-map.tsv` and the open boxes of 495's tasks.md, 15 each; the move's commit 460a76dde3).

## Scope

In: the 15 tasks the move placed in 495 (US1), each worked as its own line and plan section say, under the procedure its kind
names (US2); 495's own tasks under the 100-task cap (US3).

Out: the procedure framework, the kinds and their procedures, the verdict-apply kind and the scripted close-out (490's, US1 to US5
of its spec); the move tool, the task map, the moves, the holds and the cap's tooling (489's); which of 485's tasks reached 490 and
which 495 (the move's, 489 FR-011); 485's and 490's Status and Successors lines (their own amendments, 489 US3); tasks.md's size and
tasks as individual files (477 T589's, moved by 489); the general question of feature size (RN-199's, for the process reviewer).

## User Scenarios & Testing

### User Story 1 - The moved tasks, not handed out until this spec is settled (Priority: P1)

495 holds the 15 tasks of 485 that 489's move carried past 490's fill, each with its line, plan section, plan-review record, queue
entry and holds (489 FR-004). No task of 495 is handed out before this spec's review is FAITHFUL (489 plan D9, D11 (e)): the queue
puts forward a feature with no queue lines only when its spec's last verdict is FAITHFUL (`builder_queue/unqueued.rs` `ready`), and
`make builder-next` offered none of 495's tasks (observed 2026-12-18, uncut `make builder-next`). The move placed no hold on 495's
tasks: T01 to T14 carry holds from 485's pool runs, which the move carried over (489 FR-004), and T15 none (observed 2026-12-18,
`pool-hold.json`). Those holds are not this feature's to lift; once the spec is FAITHFUL, T15 can be handed out and T01 to T14 stay
held until their own holds are lifted.

**Acceptance Scenarios**:

1. **Given** the move done, **When** a moved task is started, ticked or pushed by its old reference (`485 T<n>`), **Then** it acts
   on the task in 495 (489 FR-005).
2. **Given** this spec not yet FAITHFUL, **When** the session hands out work, **Then** no task of 495 is handed out (489 plan D11
   (e)).
3. A moved task's plan review stands; the move asked none again (489 FR-006).

### User Story 2 - Each moved task under its kind's procedure (Priority: P1)

Each task of 495 runs the procedure its kind names, as 490 sets the kinds; a task of no named kind, or of a kind with no procedure
yet, runs the default, today's procedure unchanged (490 FR-002). 495 adds no kind and changes no procedure (this spec's choice).

**Acceptance Scenarios**:

1. A task of 495 is worked as its own line and plan section say; this spec adds no condition to it (the moved tasks' lines and plan
   sections carry their own detail, 489 FR-004).
2. A task whose fix reaches a process decision's directory runs the process-decision conversion kind only where 490's opening check
   for that kind admits it (490 FR-006); otherwise the default.

### User Story 3 - 495 under the cap (Priority: P2)

495 holds 15 tasks at the move and files its own until its 99th; its 100th is refused as any feature's is (489 FR-001), and goes
to 495's successor by the GM's routes (489 FR-013). This feature builds none of the cap.

**Acceptance Scenarios**:

1. **Given** 495 at 99 tasks, **When** a 100th is filed, **Then** `make task-add` refuses it as 489 FR-001 and FR-002 say.

### Edge Cases

- A moved task citing another of 485's tasks by number in prose (495 T04 cites 485 T66): 489's to resolve (489's Edge Cases).
- 495 reaching 99 tasks while every open task is being worked or scheduled: the GM's exception, 489 FR-013, applies as to any
  feature.

## Requirements

- **FR-001**: 495 holds the 15 tasks 489's move placed in it, each with what the move carried (489 FR-004); an old reference
  resolves to the task here (489 FR-005) (US1 scenarios 1, 3).
- **FR-002**: No task of 495 is handed out before this spec's review is FAITHFUL; the queue puts forward a feature with no queue
  lines only when its spec's last verdict is FAITHFUL (`builder_queue/unqueued.rs` `ready`), and `make builder-next` offered none of
  495's tasks (observed 2026-12-18, uncut `make builder-next`). The move placed no hold on 495's tasks: T01 to T14 carry holds from
  485's pool runs, which the move carried over (489 FR-004), and T15 none (observed 2026-12-18, `pool-hold.json`). Those holds are
  not this feature's to lift; once the spec is FAITHFUL, T15 can be handed out and T01 to T14 stay held until their own holds are
  lifted (489 plan D9, D11 (e); US1 scenario 2).
- **FR-003**: Each task of 495 runs the procedure its kind names under 490's kinds, or the default where none applies (490 FR-002,
  FR-006); 495 adds no kind and no requirement past its tasks' own lines and plan sections (US2).
- **FR-004**: 495 is bound by the cap as any feature is (489 FR-001, FR-013) (US3).

## Success Criteria

- **SC-001** (FR-001): every `485 T<n>` to `495 T<n>` row of `specs/task-map.tsv` names an open or done box of 495's tasks.md, and
  `make` targets given `485 T<n>` act on that box.
- **SC-002** (FR-002): before this spec's FAITHFUL, `make builder-next` offers no task of 495; after it, the holds on 495's tasks
  are exactly those that stood before.
- **SC-003** (FR-003): each task of 495 closes under its kind's close-out, or the default's, its record readable where that close-out
  records it.
- **SC-004** (FR-004): 489's SC-001 test, a feature of 99 tasks refused its 100th, passes; the cap is one setting for every feature
  (489 FR-003), so it holds for 495 unchanged, and 495 builds no test of its own.

## Review history

- 2026-12-18, round 1: CHANGES REQUIRED, 1 item (no move hold on 495), applied.
- 2026-12-18, round 2: FAITHFUL.

## Assumptions

- The moved tasks' lines and plan sections carry their own detail (489 FR-004); this spec carries only what they rest on.
- 490's kinds and procedures, as built, apply to 495's tasks as to any task; a change to them is 490's and reaches 495 unasked.

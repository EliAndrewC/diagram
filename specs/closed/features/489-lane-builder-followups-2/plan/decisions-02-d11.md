<!-- Part 2 of specs/489-lane-builder-followups-2/plan.md, its head's oldest decisions, whole and in order (477 T384); plan.md lists every part -->

**D11 - the session's procedure for the moves (step 3; request.md, "2026-12-16: moving the open tasks while they are being
worked").** The GM, 2026-12-16, on the tasks filed since and the move while they are worked: "those new filed tasks are going to end
up moving into that new feature that we file once that happens, right?", and "presumably, you will do something sensible, like even
if it involves not assigning new tasks to builders until you are able to close out the feature so that it doesn't lag forever". The
session answered with five steps - hold every open task of the closing feature, let in-flight builders and repairs hand in under the
old numbers, run the move once when no one holds a tree, resume from the successors, close the old feature - and the section's note
records his reply, "Okay, that sounds good". Those five are (b) to (f) below; (a), the unlanded-hand-in condition in (d), the
start-base condition in (e) and the FAITHFUL gate on a further successor are the plan's own, not his or the accepted answer's.
(a) The `**Successors**:` amendments (D3), before step 1 lands. (b) Every open task of the closing feature held,
`make pool-hold TASKS="477 T<n> ..." REASON="489 move"`; a task's own earlier hold stays as it was and is carried by the move as
its hold (FR-004), apart from these. His "new filed tasks": one filed in the closing feature before step 1 lands is an open box at
the hold and moves with the rest at (d); from step 1 on, none can be filed there (D1), so the hold leaves no new task of it to
reach a builder. (c) In-flight builders and lane repairs hand in under the old numbers and land and tick in the
old feature as now. (d) When no pool tree holds a task of the closing feature and no hand-in of one is unlanded (a done ref or task
branch not yet carried, as `make land F=477 485 T=477:T611 ...` was carrying on 2026-12-16), the move runs once (`make task-move F=477 TO=489`,
then `F=485 TO=490`), its changes committed and filed by `make file-staged`. (e) Resume, once the move's commit is on the builders' start base (staging promoted to
`develop`: until then a tree started for a moved task holds no map and no moved box, while `pool-hold.json` and `repairs.jsonl`
changed at the move): the holds with the move's reason lifted on the new references, every other hold kept; a further successor's tasks lifted once its spec is FAITHFUL (D9). (f) The closing
amendments: 477's and 485's Status Closed, naming every successor the move claimed (US3 scenario 3). The resolver (D10) still
serves any hand-in that lands between (c) and (d) under an old reference (US2 scenario 4).


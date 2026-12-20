sources:
- /diagram/.git/l7r-decision-quiz/TASK_TICK_BRANCH/writer/bundle.md
- /diagram/.git/l7r-decision-quiz/TASK_TICK_BRANCH/writer/refs.json
- specs/477-lane-builder-followups/archive/tasks-done/023-T172-T196.md
- specs/477-lane-builder-followups/archive/tasks-done/024-T198-T213.md
- specs/477-lane-builder-followups/archive/tasks-done/025-T209-T212.md
- specs/477-lane-builder-followups/archive/tasks-done/026-T210-T210.md
- specs/477-lane-builder-followups/archive/tasks-done/027-T214-T214.md
- specs/477-lane-builder-followups/archive/tasks-done/028-T208-T208.md
- specs/477-lane-builder-followups/archive/tasks-done/029-T218-T218.md
- specs/484-docs-dev-cleanup/archive/tasks-done/001-T01-T38.md
- specs/484-docs-dev-cleanup/archive/tasks-done/003-T45-T48.md
- specs/484-docs-dev-cleanup/archive/tasks-done/004-T47-T47.md
- specs/485-task-procedures-by-kind/archive/tasks-done/026-T46-T46.md
- specs/485-task-procedures-by-kind/archive/tasks-done/049-T106-T106.md
- specs/485-task-procedures-by-kind/archive/tasks-done/055-T111-T111.md
- specs/485-task-procedures-by-kind/archive/tasks-done/056-T118-T118.md
- specs/485-task-procedures-by-kind/tasks.md
- specs/486-one-writer-one-home/archive/tasks-done/001-T01-T18.md
- specs/486-one-writer-one-home/archive/tasks-done/002-T04-T04.md
- specs/486-one-writer-one-home/archive/tasks-done/003-T08-T08.md
- specs/486-one-writer-one-home/archive/tasks-done/004-T05-T05.md
- specs/486-one-writer-one-home/archive/tasks-done/006-T07-T07.md
- specs/486-one-writer-one-home/archive/tasks-done/010-T16-T16.md
- specs/486-one-writer-one-home/archive/tasks-done/012-T06-T06.md
- specs/486-one-writer-one-home/archive/tasks-done/017-T13-T13.md
- specs/486-one-writer-one-home/archive/tasks-done/018-T14-T14.md
- specs/486-one-writer-one-home/tasks.md
- specs/486-one-writer-one-home/request.md
- specs/486-one-writer-one-home/spec.md
- specs/486-one-writer-one-home/spec/01-user-scenarios.md
- specs/486-one-writer-one-home/plan.md
- specs/486-one-writer-one-home/plan/decisions-01-d1-to-d8.md
- specs/477-lane-builder-followups/arbiter.jsonl
- specs/485-task-procedures-by-kind/arbiter.jsonl
- Makefile
- rust/gate/crates/land_run/src/lib.rs
- rust/gate/crates/land_run/src/ticks.rs
- rust/gate/crates/land_run/src/ticked.rs
- rust/gate/crates/land_carry/src/eject_revert/untick.rs
- rust/gate/crates/land_filing/src/file_staged/tick.rs
- rust/gate/crates/land_hand_in/src/hand_in/own_tick.rs
- rust/gate/crates/lane/src/runner/run/snapshot/pending.rs
- rust/gate/crates/lane/src/snapshot/direct.rs
- rust/gate/crates/lane/src/snapshot/promoted.rs
- rust/gate/crates/measure/src/measure/task_time/ticked.rs
- rust/gate/crates/task_brief/src/builder_queue.rs
- rust/guard/shared/queue/src/builder_queue/facts.rs
- rust/guard/shared/queue/src/builder_queue/policy.rs
- rust/guard/shared/queue/src/builder_queue/policy/on_main.rs

## Q1
kind: scenario
question: A builder, working in its pool tree, finishes its task and runs `make tick F=486 T=T20 NOTE="..."` to mark it done before handing in. What happens, and what should it do instead?
answer: The tick is refused before anything is read, with nothing ticked (exit 2): the tree is a builder's pool tree, and a builder's tick belongs to its hand-in. The builder runs `make builder-done T=<task> F=<feature> MSG="<subject>"`, which commits the work and its ticked box onto staging together in one commit. `make tick` is for the coordinator's tree alone (a session's own task, a research box), where it files the tick onto staging.
source: rust/gate/crates/land_filing/src/file_staged/tick.rs, pool_tree's refusal at line 117 (returned at line 69); 486 T03 (plan D5, and D2 for why a builder's tick is its hand-in's)

## Q2
kind: scenario
question: `make builder-done` hands in a task, the apply verifies, but the tick run inside the hand-in refuses (for example, a plan section is still owed). What state is left behind, and what does the builder do?
answer: A refused tick refuses the whole hand-in: nothing is committed, no branch moves (staging is unchanged), the work stays applied onto the tree's base uncommitted, the scratch refs are gone and the tick's own writes are put back. The tick's words are printed; the builder answers them and runs the hand-in again. The work never reaches staging without its tick. (A box already ticked in the tree is passed over, not refused.)
source: rust/gate/crates/land_hand_in/src/hand_in/own_tick.rs, the refusal at line 65 (module doc lines 10-14); 486 T05 (plan D2; spec FR-002, SC-005)

## Q3
kind: scenario
question: A lane batch's `make land` is landing a hand-in made before 486 T05, and its task's box is still open. Does the landing tick it? What is owed, and by whom?
answer: No. A landing ticks nothing. It prints that the task is "not ticked - a landing ticks nothing (486 T07, plan D3)", because a box ticks inside the hand-in that carries its work. A task handed in before that is owed its tick, which the session makes with `make tick F= T= NOTE=`. In the clone that tick is committed and filed onto staging, never onto main or develop. `make builder-next` lists such a task as owed its tick and does not offer it to a builder.
source: rust/gate/crates/land_run/src/ticks.rs, the not-ticked message at line 34 (citation line 32); 486 T07 (plan D3), 486 T13; rust/guard/shared/queue/src/builder_queue/policy/on_main.rs lines 28-31

## Q4
kind: scenario
question: Task A's queue line says `waits=` task B. B was handed in, so its box is ticked on staging, but the correctness tier has not promoted it onto develop yet. Does `make builder-next` offer A? Is B offered again?
answer: A is not offered. A wait's box is read on develop, from its tasks and archive, and develop does not hold B ticked yet. Once B is promoted, A is offered. B is not offered again either, because the open boxes the queue offers are still read at staging, where B's box is ticked. If develop cannot be read, every wait stays unmet, which is the safe side.
source: rust/guard/shared/queue/src/builder_queue/facts.rs, `promoted` at line 474 (citation line 465, doc lines 466-473); 486 T04 (plan D6; spec US1 scenario 6, FR-006, SC-006)

## Q5
kind: scenario
question: The lane ejects a hand-in whose own commit carries its task's tick and a `pending` arbiter-fix row naming that task. What does the eject's revert do to the task's state?
answer: In the same single revert commit it unticks the task: the box goes back open where the tick took it from (tasks.md or its part, in task order), and it is taken out of the archive (`archive::take_out`; an emptied part is removed and the index rewritten). The plan section goes back to the open plan. The arbiter.jsonl rows the tick added for that task, the hand-in's own done or pending row, are taken out, so the fix reads open again until the repair's own hand-in carries it. Other record paths are kept as the tip has them. A task whose tick or block cannot be found is left ticked and named `ticked`.
source: rust/gate/crates/land_carry/src/eject_revert/untick.rs, `untick` at line 259 (citation line 20, doc lines 1-18); 486 T08 (plan D4), 486 T16 (plan D8), originally 477 T354

## Q6
kind: scenario
question: The correctness tier promotes a batch onto develop, and the batch holds a hand-in for task X. Does the promotion tick X's box on develop, or write a commit of its own for it?
answer: No. The promotion ticks nothing and adds no commit of its own. It writes only one `promoted` line to the lane log (the id and the develop tip it stands at), with no ticked list and no owed-tick line. X's box was already ticked inside its hand-in's commit, so it reaches develop with the work. The direct route also ticks nothing, because each hand-in's commit already holds its tick.
source: rust/gate/crates/lane/src/snapshot/direct.rs, the pushed arm at line 357-359 (each hand-in's commit holds its tick, the route ticks nothing); rust/gate/crates/lane/src/snapshot/promoted.rs, citation line 13 (doc lines 1-12); 486 T06 (plan D3; spec FR-003, SC-008)

## Q7
kind: history
question: What did 477 T198, the decision's first mechanism, establish, on whose authority, and how firm was it?
answer: It was the GM's ruling of 2026-12-08, "a task's box ticks when it reaches develop". The tick moved from `make land` on main to the correctness tier's promotion onto develop. The promotion ticked each promoted hand-in's boxes with the checks the tick ran (plan review, closing, arbiter fixes, built-inside), the lane's landing stopped ticking, and queue `waits=` were met by develop's boxes (the queue read its boxes at staging, which held only promoted ticks, so a wait was met when the work reached develop). The ruling was interim, pending the process review the GM named. Until the mechanism landed, the session ticked promoted tasks by hand at develop ("ticked at develop under the GM's 2026-12-08 ruling").
source: specs/477-lane-builder-followups/archive/tasks-done/024-T198-T213.md, 477 T198's line; specs/486-one-writer-one-home/spec/01-user-scenarios.md US1 scenarios 6-7 (waits= met at staging); the verify notes in 023-T172-T196.md and 484's 001-T01-T38.md

## Q8
kind: history
question: Right after 477 T198, lane-332's landing refused hand-ins whose boxes had been ticked at develop ("484:T38: T38 is already ticked") and ejected them one by one. The session held the lane and asked the round arbiter how these hand-ins land and what fix lets the landing accept a box ticked at develop. What was ruled about the develop tick, and what was the actual cause?
answer: The ruling was "continue": the GM's ruling and 477 T198 stand. The ejections came from a reader defect already on main. The landing's drop of already-ticked tasks (land ticked.rs `drop_ticked`) read only the feature's root tasks.md and tasks-done.md. The tick also read the archive parts, where 484 and 477 kept their ticked boxes. So the drop saw every box open and dropped nothing, and the tick refused them as already ticked. None of the ejected hand-ins was at fault. The ruling directed the session to restore the nine staging reverts by hand, give the fix (drop_ticked reading the task text with the archive parts included) to a builder rather than writing it itself, moot the twelve repairs once the fix stood on staging, and release the hold once the fix was on develop.
source: specs/477-lane-builder-followups/arbiter.jsonl, ask:lane-ejects-develop-ticks (ruling continue)

## Q9
kind: history
question: Why did feature 486 replace 477 T198's mechanism (the promotion ticking on develop) with the tick riding inside the hand-in?
answer: The tick and its archive move were written apart from the work they record: at promotion on develop, and on main by the lane's other routes. So the work kept getting stuck on its own bookkeeping. An ejection's revert reverted the work but left its box ticked. A landing's archive on main and the merge of main back conflicted: lane-448 archived T472 on main, the merge back kept T472's open line beside the archive, and check-2565 refused the second T472 line. On 2026-12-13 the GM said "A builder's commit that lands its work should include landing the tick that indicates the work was done", and that "changes land on staging along with the ticks" had to be fixed before other work. The ruling's moment holds: the box still reaches develop when the work does. Only the writer changes, now the hand-in alone.
source: specs/486-one-writer-one-home/request.md (the GM's words, 2026-12-13); specs/486-one-writer-one-home/spec.md, Why; spec/01-user-scenarios.md US1 scenarios 6-7

## Q10
kind: history
question: Once ticks rode in hand-ins onto staging, why was `waits=` moved to read develop instead of staging, and why did that change (486 T04) have to land before the hand-in tick (486 T05)?
answer: Under the old mechanism, staging held only promoted ticks. Once a box ticks at the hand-in on staging, before the correctness tier has passed the work, a wait read at staging would be met earlier than before. Reading develop keeps the meaning of a wait unchanged, met when the work reaches develop, as the GM's 2026-12-08 ruling put it. Only that read moved: the open-task list stays at staging, so a handed-in task is not offered again. T04 landed first so that there was never a moment when ticked-on-staging boxes met waits early. The spec says this is a consequence it derives, not a request of the GM's.
source: specs/486-one-writer-one-home/plan/decisions-01-d1-to-d8.md D6 (read by make plan-section F=486 T=D6); spec/01-user-scenarios.md US1 scenario 6; 486 T04's task line

## Q11
kind: history
question: When 486 replaced the decision's mechanism, why was the ident TASK_TICK_BRANCH kept rather than renamed or retired, and what did the rewrite have to say?
answer: The ident was kept by the plan's choice. 29 files named it (26 before 486's own files, measured 2026-12-13 by `git grep -l`), and a rename would touch each one for no reader's gain. The decision was rewritten instead (486 T14): a box ticks inside the hand-in, promotion and landing tick nothing, waits= are met on develop, and the history records that 477 T198's mechanism was replaced and why. The spec left keep, rename or retire to the plan (US1 scenario 7).
source: specs/486-one-writer-one-home/plan.md D10; specs/486-one-writer-one-home/spec/01-user-scenarios.md US1 scenario 7; 486 T14's task line (specs/486-one-writer-one-home/archive/tasks-done/018-T14-T14.md)

## Q12
kind: history
question: Why did the eject's untick of a tick inside the ejected commit (486 T08) have to land before the hand-in carried its tick (486 T05)?
answer: Before T08, the untick (477 T354) only took back a tick made in a commit after the ejected change, which was the case when the promotion ticked. Once a hand-in carries its own tick, the tick sits inside the ejected commit. An eject that reverted only a later tick would then leave the box ticked over reverted work, the very defect 486 set out to remove. So T08 was built against a fixture hand-in carrying its own tick and landed first.
source: specs/486-one-writer-one-home/plan.md D11; specs/486-one-writer-one-home/plan/decisions-01-d1-to-d8.md D4; 486 T08's and T05's task lines (T05 waits: T08 lands)

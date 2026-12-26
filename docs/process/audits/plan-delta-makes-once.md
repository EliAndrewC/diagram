---
kind: adopted
title: a plan call makes each reading of the task files once
for: every builder's make plan-delta and make decide take less processor time (standalone S1855)
measured: 2026-12-26
first-audit: the processor time of one make plan-delta F=standalone in a builder's tree, and which reading in it is made more than once
measurement: make plan-delta F=standalone on one tree's own build, three runs of the old code and two of the new, the same answer from each - 20.8 to 38.3 s of processor at a load of 55 to 68 before, 5.1 to 5.2 s at a load of 40 after. The sides were not run by turns, and the load fell between them
command: time the recipe of make plan-delta F=standalone in a builder's tree
falsifier: a reading of the task files, or of what is made of them, made twice in one call, or a call that judged on a file changed under it
threshold: more than 10 s of processor for one make plan-delta F=standalone (a GUESS), or one such judgment
cost: what is made of a feature's files is held in memory for the length of a call, and a file changed meanwhile is not seen by that call
last-audited: never
cadence-days: 30
---

`rust/gate/crates/plan/src/plan/once.rs`, `made`. A call already read each file once. What was made of the files was made again by each
asker: the standalone tasks listed and parsed, the joined texts, the boxes, the review record matched to them. Now each is made once a call,
in the calls that hold their reads (`plan delta`, `plan decide`, `plan section-sha`); a tick and a push hold nothing, and make each anew.
`what_is_made_of_the_task_files_is_made_once_a_call` counts them.

Two more repeats stood in the judging, which the tick and the push share (`status.rs`, `sections.rs`). The plan and its archive were parsed
again at each changed block to find the tasks split off from another, and the stem of every recorded heading was taken again at each heading
the record lacks. Each is now made once a judgment.

Not taken: a reading kept between runs. It would need a check that no file had changed, for a reading that is cheap once it is made once.
Not taken: judging the held task's blocks without the others. A removed block, a split task and a cited section are found only by looking at
every section.

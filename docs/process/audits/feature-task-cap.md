---
kind: adopted
title: a feature holds at most 100 tasks
for: no feature's files (tasks.md, plan.md, plan-review.json, archive/) grow to the megabytes that tools and subagents read whole; a feature at its cap closes out into a successor instead
measured: unmeasured
first-audit: the process reviewer's ruling on the number (RN-199) - per closed feature, the bytes its tasks.md, plan.md, plan-review.json and archive/ held at its last task against the tokens the tools and agents that read them whole spent per read, and the closings the cap forced against their cost in moved tasks and successor features
measurement: none of the cap's own; the GM's round number, set 2026-12-16 ("no feature growing beyond 100 tasks or something", specs/489-lane-builder-followups-2/request/01-2026-12-16-close-out-a-long-lived.md) on 477's 600+ tasks with a 1.6 MB plan-review.json and a 2.6 MB archive/, and 485's 179 tasks
command: make rust-test CRATE=rust/gate/crates/task (task_add::tests::cap); a feature's count: grep -ho '^- \[.\] T[0-9]*' specs/<feature>/tasks.md specs/<feature>/tasks-done.md | sort -u | wc -l
falsifier: features closed at the cap whose files, at 100 tasks, were still small enough that a whole read cost little, while each forced close-out and move cost more session time than the reads it spared; or a feature under the cap whose files reached megabytes anyway
threshold: a closed-at-cap feature whose files summed under 200 KB at its 100th task, or a close-out costing over 30 minutes of session time (GUESS)
cost: make task-add's count of a feature's ids (milliseconds); a close-out and task move per feature reaching the cap, booked to its closing task by make task-time
last-audited: never
cadence-days: 30
covers: TASK_CAP
---

489 T02 (`rust/guard/shared/records/src/features.rs`'s `TASK_CAP`, read by `rust/gate/crates/task/src/task_add/cap.rs`): `make task-add`
refuses the filing that would be a feature's 100th task, counting every id it holds (open, done or withdrawn), and refuses any
task in a Closed feature, naming its successors from the spec's `**Successors**:` line or the GM's two routes (close the feature
out and move its tasks, or file a new feature and leave the old one). The number is the GM's, unmeasured, held "until the process
reviewer is able to take a systematic look at this"; its first audit is that reviewer's ruling (RN-199), which may set another
number, a byte cap in its place, or none once tasks live in files of their own.

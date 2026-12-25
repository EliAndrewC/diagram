---
kind: adopted
title: a feature holds at most 100 tasks
for: no feature's files (tasks.md, plan.md, plan-review.json, archive/) grow to the megabytes that tools and subagents read whole; a feature at its cap stays open and takes no more tasks, its new ones filed in a successor, and closes when its own are done (494 T99)
measured: unmeasured
first-audit: the process reviewer's ruling on the number (RN-199) - per closed feature, the bytes its tasks.md, plan.md, plan-review.json and archive/ held at its last task against the tokens the tools and agents that read them whole spent per read, and the successor features the cap called for
measurement: none of the cap's own; the GM's round number, set 2026-12-16 ("no feature growing beyond 100 tasks or something", specs/489-lane-builder-followups-2/request/01-2026-12-16-close-out-a-long-lived.md) on 477's 600+ tasks with a 1.6 MB plan-review.json and a 2.6 MB archive/, and 485's 179 tasks
command: make rust-test CRATE=rust/gate/crates/task (task_add::tests::cap); a feature's count: grep -ho '^- \[.\] T[0-9]*' specs/<feature>/tasks.md specs/<feature>/tasks-done.md | sort -u | wc -l
falsifier: features at the cap whose files, at 100 tasks, were still small enough that a whole read cost little, while each successor claimed cost more session time than the reads it spared; or a feature under the cap whose files reached megabytes anyway
threshold: a feature at its cap whose files summed under 200 KB at its 100th task, or a successor's claim costing over 30 minutes of session time (GUESS)
cost: make task-add's count of a feature's ids (milliseconds); a successor claimed and recorded per feature reaching the cap
last-audited: never
cadence-days: 30
covers: TASK_CAP
---
<!-- PROCESS: FEATURE_TASK_CAP.task_cap -->
<!-- PROCESS: FEATURE_TASK_CAP.full_left_open -->

489 T02 (`rust/guard/shared/records/src/features.rs`'s `TASK_CAP`, read by `rust/gate/crates/task_add/src/task_add/cap.rs`): `make task-add`
refuses the filing that would be a feature's 100th task, counting every id it holds (open, done or withdrawn), and refuses any
task in a Closed feature, naming its successors from the spec's `**Successors**:` line or, with none, the claim of one. A feature at
its cap is left open and only stops taking tasks: its successor takes the new ones, it closes when its own are done, and nothing is
moved (494 T99; the GM, 2026-12-19, `specs/494-lane-builder-followups-5/request.md`, "a feature at its task cap is left open, not
closed", setting aside 489 FR-013's preference for closing it and moving its open tasks). `make task-move` stays for a feature the
GM asks to close. The number is the GM's, unmeasured, held until the process reviewer looks at it
(`F489/request/01-2026-12-16-close-out-a-long-lived.md`, "2026-12-16: close out a long-lived feature, a
100-task cap until the process reviewer looks"); its first audit is that reviewer's ruling (RN-199),
which may set another number, a byte cap in its place, or none once tasks live in files of their own.

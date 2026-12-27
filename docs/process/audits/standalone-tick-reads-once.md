---
kind: adopted
title: a tick makes each reading of the task files, and of the tree's work, once
for: a standalone task's hand-in waits less on its tick (standalone S2083)
measured: 2026-12-26
first-audit: the median of the hand-ins' `tick:tick` line for standalone tasks, beside a feature task's, over a day after it reaches develop
measurement: one tick's refusals on the real task files, asked in one unoptimized test program with the shared reading and without, by turns, 12 of each, at a load of 55 to 97 - 14 listings of the task files before, 1 after; the wall medians 5.2 s and 2.8 s, the new way less in 11 of 12 pairs; `make how-sure` on the two lists says CANNOT TELL
command: t0 to t1 of the `tick:tick` lines in .git/l7r-events/standalone-tasks.jsonl, code 0
falsifier: a reading made twice before a tick's first write, or a refusal given on a file changed under it
threshold: a median above 5 s for a standalone task's tick over a day (a GUESS)
cost: what is made of the files is held in memory till the tick's first write
last-audited: never
cadence-days: 30
---

`rust/gate/crates/task_tick/src/tick.rs`, `judged`. Each question a tick asks listed and parsed all the standalone tasks' files for itself,
where a feature's tick has only its own feature's to list. Most standalone tasks are small changes, and whether one is was asked of git by a
`git diff` and a `git status` of the whole tree each time. Both are now made once, held (`l7r_os::held`) from the first refusal to the first
write. The landing's first pass (`checks_of`) and the hand-in's `found` step (`section_built.rs`) hold theirs the same way.

Not taken here: the plan gate judges every open standalone task's section to answer for one. It was 3.2 of the 4.0 s of processor time left
in one unoptimized run, and is S2101's.

Not taken: a reading kept between runs, which would need a check that no file had changed.

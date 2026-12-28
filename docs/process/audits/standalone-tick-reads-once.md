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

**The plan gate judged every open standalone task's section to answer for one**, 3.2 of the 4.0 s of processor time left in one unoptimized run.
S2101 (2026-12-26) has it ask which blocks the tick answers for before it judges any (`plan/status.rs`, `owed_in`), and drops the note that
named the rest. One tick's refusals on the real files, the old program and the new by turns, 12 of each, at a load of 42 to 57: the middles 9.3 s
and 4.9 s of wall time, 6.4 s and 4.6 s of processor time, the new way less in 10 of 12 pairs; `make how-sure` says CANNOT TELL, for the load moved
single runs fourfold. The gate's part alone: 4.8 to 7.9 s before, 0.4 to 0.5 s after (four runs each, one program after the other). The count is
sure: of some 2,000 blocks it judges those of the asked task and what it cites, and the answers were the same for the 80 tasks tried.

**A reading is made only where its answer could matter** (S2344, 2026-12-28). By callgrind, 4.6 of a hand-in's 16.8 billion instructions went to
three readings that nearly always find nothing: the claims of every source, for a decision drawn UNRESEARCHED (1.8); the open and archived
plans cut into sections, for the host of a task built inside another (1.6); every standalone task's file, for what the hand-in's own section
names (1.2). Each asks the changed files, the texts' own lines or the task's own file first. The log read at each move of `staging` stops at
the 21st commit, one past its bound: 0.47 s of processor time before, 0.03 s after. Not timed whole: the load was 68 on 22 cores. At this
entry's look run `make research-backlog`, which shows a decision that no task holds as `[no task]`. Taken back
if it shows one a hand-in should have filed, or a task built inside another is left open by its host's hand-in.

Not taken: a reading kept between runs, which would need a check that no file had changed.

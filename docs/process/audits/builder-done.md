---
kind: adopted
title: a pool tree is handed on as soon as its builder's work is committed
for: a warm pool tree goes to its next task the moment its builder's work is committed, before the carry and the landing, because one command commits the tree, keeps the commit under a ref and releases the tree, and prints the next dispatch ahead of the carry
measured: 2026-12-02
measurement: the three warm pool trees stood idle 336 of 1,440 tree-minutes (23%) from 2026-11-26T17:00Z to 2026-11-27T01:00Z with the queue never short - 170 while the session was in its own turn, 105 while a landing ran, 46 while it was stopped - the session working a builder's end as commit, carry, resolve, check, land and only then the next brief (docs/process/POOL_TREES_KEPT_BUSY/measurements/2026-11-27/tree-idle/results.md); re-measured with the command the habit (472 T04), 2026-12-01T17:30Z to 2026-12-02T01:30Z, every warm-tree builder that committed work handing in through it (85 of 87, the other 2 committing nothing): idle 176 of 1,440 tree-minutes (12.2%), 80 gaps of median 0.8 min, no landing class (the lane lands), 59.1 in the session's turn and 61.5 stopped in gaps of 3 minutes or more; make task-time's second-tier blocking 0.0 min against 123.3; the threshold crossed by 32 tree-minutes, but 161.7 of the 176.9 stood beside a busy overflow tree b1-b3, so the falsifier was restated (472 T17) to count builder places left empty, not three named trees: read from the pool's log over the same window, 61.3 of 1,072.8 builder-place minutes (5.7%) stood empty, an upper bound (docs/process/POOL_TREES_KEPT_BUSY/measurements/2026-11-27/tree-idle/results-2026-12-01.md, "The falsifier restated")
command: the builder places left empty over a like eight-hour window, from .git/builder-pool.log (each take and release, and the count each line names), with make guard-log GUARD=pool-idle for the READY entry; the tree-idle table (tree-idle.py beside the results file) for context; make builder-trees (the done commits not yet carried); make rust-test CRATE=rust/gate/crates/task (builder_done::tests)
falsifier: over a like window, the pool's builder trees held fewer than its builder count (the count each line of the pool's log names, the stepped one) while a queue held a READY entry, for 10% or more of the builder-place minutes (that count times the minutes) - counted first from the pool's log alone, every empty place as though a READY entry stood (an upper bound: the queue's states are not logged over time), and only where that reaches the threshold narrowed to the stops the pool-idle guard found a free tree and a READY entry (its tree-idle blocks and POOL_IDLE_OK escapes); which trees stand idle is not counted, since a free tree beside a builder placed on another is no place left empty (472 T17: 161.7 of the warm trees' 176.9 idle minutes on 2026-12-01 stood beside a busy overflow tree), or a done commit lost - one the pool's log names whose work the base it was handed in onto does not hold (staging's tip under the staged tiers) and that no task branch task/<feature>-<tasks> keeps, nor a done ref (the rule before the switch of 463 T159, and a superseded batch's kept fix-up since) - the carry deletes the branch once the work is in the history it was carried onto, an empty pick's too, so a missing branch alone is no loss
threshold: builder places left empty with a READY entry 10% or more of the builder-place minutes over a like window (a GUESS knob, the 10% kept from the warm trees' reading it replaces), or one done commit lost
cost: one command at each builder's end, in place of the hand git add and git commit (about ten git calls, and one read of the base's history since the oldest done commit still waiting); one task branch a handout, task/<feature>-<tasks>, until its commit is carried (463 D5; a done ref a task before the switch of 463 T159); make builder-trees reading those branches and any done ref still standing
last-audited: 2026-12-02
cadence-days: 7
covers: rust/gate/crates/task_brief/src/builder_done.rs
covers: rule of docs/instructions/builder-brief.md: at a builder's end the hand-in, then the next dispatch, the carry never before it
---

451 T394 (`rust/gate/crates/task_brief/src/builder_done.rs`). The GM, 2026-11-27, on `make task-time`'s 123.3 blocking minutes for the
second tier, `F451/request.md`, "2026-11-27: a pool tree is handed on as soon as its builder's work is committed (451 T394)". `make builder-done T= F= MSG=`
commits the builder's pool tree, keeps the commit on the task branch its handout made, `task/<feature>-<tasks>` (463 D5; one
done ref a task, `<feature>-<task>`, before 463 T159, and still for a task `ALSO=` names), releases the tree and
prints the next dispatch and then `handed in to the lane` (461 T08's hand-in; `make carry FROM= COMMIT=` as 451 T394 built it);
`make builder-trees` lists each done commit the base it was handed in onto does not hold.

The setting `hand-in-ref`, which chose between the two, is gone since 2026-12-27 (S1772, by 503's FR-023), the branch the one way. It
had stood at `branch` since 2026-12-05T12:54:17Z, set by Eli Courtwright, its reason "463 step 9: B1, B2 and B3 landed (T158, T161,
T162), E1a's world at branch landed (T163, lane-189)". The other value, `done-ref`, its default, was only a way back and was never taken.

Weighed and not taken: reading the queue's next task from `specs/open/features/<feature>/queue.md` (prose a session edits, which code would
guess at; the command prints a placeholder, and the machine-readable queue is 451 T313's); telling a carried commit by
`git branch --contains` (a carry is a cherry-pick, so never) or by `git cherry` (a patch-id, which a carry that kept both sides of
a conflict changes) - it is told by the author's time and the subject, which a cherry-pick keeps; moving the guard's list of
guard files to `l7r_shared` so the commit's guard-file rule reads it (an edit of the guard's own sources; the command holds a
copy, named as one). Not built by this entry: `make land` carrying what is staged by commit, and the Stop hook's refusal of a
turn's end while a tree is free (451 T313).

472 T17 restated the falsifier (a claim restated, `docs/process/feature-work/part-2.md`: the warm trees' 12.2% on 2026-12-01 was a builder placed on b1 to b3, not a place left empty) and weighed whether `make builder-tree` should hand out a free t269 to t271 before b1 to b3. Not taken: the warm/overflow split is gone - 463's cutover replaced both sets with `.worktrees/b1` to `b6`, made together, and a handout takes the first free tree in the registry's order (`take` in `rust/gate/crates/task_tree/src/builder_tree.rs`), already the lowest-numbered - and under the restated falsifier which tree a builder stands on counts for nothing; the one cost a preference would save, a colder cache, is the pre-warm's (470 T08). What would reopen it: trees of unlike warmth in one pool again, measured as a slower first check on the colder.

474 T24 read docs/instructions/builder-brief.md whole on 2026-12-02: its rules this entry holds are the `rule of docs/instructions/builder-brief.md` covers lines.

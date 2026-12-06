# Tasks - feature 477, the lane and builder follow-ups: what features 468 and 470 leave open, and the findings on their changes

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-06); features 468's and 470's `tasks.md` and `plan.md`, which the moved tasks come from. This feature's spec is `spec.md`.

**Moved from 470 on 2026-12-06**: 1 box, 470 T86, under the id `make task-add` gave it here. It names its 470 id, `(470 T86)`, first after its own id; its plan section moved whole into this feature's `plan.md` under the new id; its 470 box ticked with the pointer `moved to 477 T<n>`. **A bare `T<n>` in a moved line or section means the task of that number in the feature it moved from**; this feature's own tasks are its boxes' ids, `477 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` - to the task it meant (`after 470 T59`).

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their
tests, `scripts/hooks/*.sh`, the root `Makefile`; `guard_file_hooks.rs`'s `named`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T01 (470 T86) T59's measurement: the coordinator's cost per closed task before and after the handover-at rule (200k GUESS knob), cut at the handovers logged in <git common dir>/l7r-handover/log.jsonl; needs live sessions after 470 T59 lands - the task line's 'measured by', not done in its build
      research: rendering
- [ ] T08 the GM review box of a feature with no unreviewed gm-review.jsonl row stays unticked in tasks.md though the state rule reads it closed since 477 T04 (rust/guard/shared/src/speckit.rs state_parts): have the last task's tick (rust/gate/crates/task/src/tick) tick it, after the close check as make gm-reviewed does (rust/gate/crates/reviews/src/reviews/gm_review.rs), so tasks.md agrees with the state; 385, 413, 431, 450, 453 carry such a box today
      research: rendering
- [ ] T10 [bugfix] feature_approval_hooks::at_rev reads a GM-box feature that owes its close check as closed (it cannot run the implementation check at a revision), while make speckit-todo reads it in progress since 477 T07 (8491095026): a task added to 385 or 413 is refused as reopening a closed feature (rust/guard/shared/src/guards/feature_approval_hooks.rs:270); the guard and the gate agree on one state - from 477 T07's report
      research: rendering
- [ ] T11 the tier review of batch lane-242: finding f307 (edge, on e6de040d27, 477 T05; carried, not fixed in place, 468 T165) - `reap.rs` `done()` checks `!b.open()` first for every kind of agent and treats an ended batch as "nothing it does is read any more". That is not true for a fix-up builder. 468 T62 (lane-78's r124) shows a hand-in made after the batch ended is still taken: r124 handed in 10 min after its batch ended at 04:17Z, and `moot.rs`'s `fixup_ended` parks that commit at `refs/l7r/fixup-ended/<batch>` for a carry by hand. The output-file check gives no protection, because `claude -p` writes that file only when it ends (067877b323's own decision). So a builder still at work 900 s after its batch ends is sent TERM in the middle of its work, and the parked commit it would have handed in is lost. Fix: a line carrying `builder` passes the ended-batch arm only once a `done` or `moot` line in the pool's log answers its repair, the way `tier.rs`'s `handed_in` reads it; until then it is left to end by itself.
      research: rendering
- [ ] T12 the tier review of batch lane-242: finding f308 (edge, on e6de040d27, 477 T05; carried, not fixed in place, 468 T165) - The task line says to end an agent "once its reply is recorded or its process tree is the only thing left". The decision drops the second case: it reads it as "the work's record standing", because a hook's waiter cannot be told apart by its command line, and that is a reason of difficulty, not impossibility. So an agent whose run ended without a reply (a review or check with no `reviewed`/`fixed`, or a builder that handed in nothing) and that a Stop hook's waiter keeps open in an open batch is never reaped. The `woke` sweep and `stuck.rs`'s `at_work` keep reading it as alive and at work, so the batch waits and the session is never woken. The case can be detected without a process census: `claude -p` writes its output file only when its run ends, so an output file holding its final message while the process still lives means only the process tree is left. Fix: in `done()`, count such an agent as done at its output file's last write, whatever the record says, and reap it after the grace. The existing `woke` sweep then writes the unanswered line again for the session.
      research: rendering
- [ ] T13 [bugfix] make builder-tree-release leaves the released task's branch (task/<f>-<T>) at the tree's start, a staging merge commit, and the next handout for that task tries to carry it as work: make builder-brief T=T11,T12 F=477 (2026-12-06 ~16:00Z) refused 'git cherry-pick -n ... 74970b15a7 is a merge but no -m option was given'; the coordinator deleted both empty branches by hand; release drops a task branch that holds no commit of its own past its start, or the handout skips a branch already on staging; red-first
      research: rendering

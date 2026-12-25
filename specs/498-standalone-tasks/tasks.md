# Tasks - feature 498, standalone tasks

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
- [ ] T13 [kind: local/tooling] (waits: T12, T20, T30, T31, T37, T38, T40, T41 land) THE MOVE, run by the session at a quiet moment (the GM's review it was held for is done, 2026-12-22, 495 T43): the dry run read first, the runners stopped, the script run, the counts compared, the runners started; the steps are in T20's plan section (make specs-move QUIET=1, the move, its commit, PUT=1, and UNDO=1 for the way back)
      research: rendering
- [ ] T14 [kind: local/tooling] (waits: T13 lands) the reading of the old layout, a feature's open tasks as lines among it, is removed once every working tree, with the task branch it stands on, and every hand-in waiting to land has the move in it (FR-010, SC-006's commands); parked and ended refs do not count; an old path written in a text still resolves by its number, and the archives of tasks closed before the move are still read (plan D4)
      research: rendering
      folded in: [kind: mechanism/tooling] from T11: land_carry's carry/relaid.rs and the old-layout reading it needs stay when the lookup's own is removed, since work from a parked or ended ref goes through them (FR-010)
- [ ] T36 [kind: mechanism/tooling] (waits: T13 lands) the writing of a task as a line goes with the lines themselves: FORM=line of make task-add, the box and section writer in rust/gate/crates/task_add/src/task_add.rs (file, Filing, kept, add_section), a conversion's queue entry (procedure.rs queued) and the note under a line (fold/into.rs), with their tests; what reads a line is T14's
      research: rendering
- [ ] T39 [detection] [kind: local/tooling] make builder-checks misses a test that meets a changed static through another static: own in rust/gate/crates/rustc/src/rustc/kept/reach.rs reaches a function that names a changed item, and never an item whose value names one, in the item's own crate too, where reach.rs's list of what it misses names another crate alone. 498 T33 took a pattern out of carry.rs's WARM in rust/gate/crates/claims, REST in claims.rs names WARM, warm_sets names REST, and claims::tests::the_claims_hints_warm_the_walk_s_patterns_alone_and_every_other_command_all_of_them, which calls it, was not picked: the hand-in was green and the snapshot check-3910 red (repair r713). Close the changed items over the items that name them, with a case in tests/reaching.rs, and count what more it runs
      research: rendering

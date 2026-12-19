# 497-lane-builder-followups-6 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-19 -->
### T02 (filed 2026-12-19: `make builder-next` offered 495 T40 with both tasks its line waits on open)

- **Approach**: `LANDS` (`rust/guard/shared/queue/src/guards/set_down_hooks.rs`) read a `(waits: ...)` clause as a landing only
  where it named one task or one range, so `(waits: T38, T39 land)` was read as no wait. It now takes a list of tasks and ranges,
  joined by commas, `and` or both, and `landing` (`set_down_hooks/day.rs`) tests a task id against each of them. That one reading
  serves the set-down refusal, the scheduling policy (an unlisted task) and the builders' queue (`builder_queue/lined.rs`), so all
  three hold such a task until the last of its waits lands; the form `a full day after T2, T4 land` is read with it.
  `make prioritize` (`rust/gate/crates/task/src/pool_hold/run/prioritize.rs`) already read every task in the clause: its code is
  unchanged, and a test now pins that. Red first, 2026-12-19, `make rust-test` over the two changed test modules on the old code:
  116 passed, 2 failed, the first offering T40, T41 and T42 beside T37.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the list read by `landing` | `a_wait_clause_naming_several_tasks_holds_until_the_last_lands`, `a_clause_naming_several_tasks_joins_each_to_its_entry` | n/a | none | n/a |
| `make prioritize` pinned | `a_wait_clause_naming_several_tasks_pulls_each` | n/a | none | n/a |

### T02 Approach (checklist part A)

1. **The goal, in the world.** A task whose line waits on several tasks is offered only once all of them have landed.
2. **The constraints.** `POOL_TREES_KEPT_BUSY.decision_clears`; a clause that does not parse is still no wait, failing toward a start
   the session sees named (451 T102).
3. **Where each comes from.** O: the runner's offer of 495 T40 on 2026-12-19 at 16:27Z.
4. **Do they describe the world here?** Of the leading wait clauses in `specs/*/tasks*.md`, those of 495 T40, T41 and
   T42 alone name a list, each in the comma form, measured 2026-12-19 (a grep of every such clause). The `and` forms are read too, being the other plain way to write one.
5. **The order.** The fix first; the three holds are cleared once it is on `develop` (below).
6. **The exits.** Green: the tests above pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled
   through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The tests above, and 495 T40 to T42 passed over as waiting with their holds cleared.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The runner tried to brief a task whose inputs did not exist yet.

THE HOLDS. 495 T40, T41 and T42 stand on `make pool-hold`, which the task line says to clear with this fix. `make builder-next` runs
`develop`'s tools build, so clearing them before this fix is on `develop` would have the old reading offer T40 again. The builder
clears none; its report gives the session the command to run once the fix is there.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-19 -->
### T11 (develop's tool refresh waited in line for a build slot while promotion and validation stood)

- **Approach**: `build_slot_take` (`scripts/hooks/lib/build-slot.sh`) gives `critical-<i>` to any build on the critical path: one whose run
  carries `L7R_BUILD_CRITICAL`, as before, or one its caller says is critical, the `critical` argument that until now gave the reserved
  tokens alone. `tools_refresh` is the only caller that passes it, so develop's refresh takes the critical slot first, then a wide one,
  and holds `critical-wait` while it waits, as any critical build does.
  - Staging's kept build passes no such word, and its detached start drops the caller's mark as before: it never takes the slot for itself.
    Where a run that carries the mark waits in the foreground for staging's build, that run's own mark still serves it, unchanged:
    there the promotion itself is the waiter, and taking the mark away would put it back in line.
  - The argument and not the mark: `tools_refresh` runs detached, and an exported mark would pass to whatever it starts.
- **The two further waits, judged by their own minutes and left**, over 2026-12-17T18:18Z to 2026-12-19T19:28Z.
  - A refresh that holds its lock through a newer develop: 83 of 490 builds, 54.0 minutes of slot wait, which this ends, and 26.7 compiling,
    which the next compare would ask for anyway (observed 2026-12-19, method: `build.log`'s start lines joined to the Phase lines of feature 464's log).
    Of those builds 43 were of a commit built before, 6.6 minutes in all (observed 2026-12-19, method: the same join).
  - Validation forming no batch while the tier compares builds: in the 19 stands read, the tier's own rebuild stood about 62 minutes, the most
    of it slot wait (observed 2026-12-19, method: `lane.jsonl`'s `declines` and `rebuilt` lines laid over the same Phase lines). Freeing the lane's tree gains little: the lane's runner asks the same build itself (`bring.rs`'s `outrun`).
- **Red-first**, 2026-12-19: `tests/hooks/test-l7r-gate.4.sh` 49 passed, 1 failed on the old code (every wide and room slot held, the refresh
  waited and `critical-0` stood empty). Staging's case and the case of a held critical slot were green before: the old code gave neither the slot.
  Two cases of `tests/hooks/test-l7r-gate.5.sh` that named the refresh's wide slot now name the critical one: 148 passed, and 50 in the fourth shard
  (observed 2026-12-19, method: each shard run whole on the new code).

### T11 Approach (checklist part A)

1. **The goal, in the world.** Develop's tools begin to build as develop moves, whatever the builders are compiling.
2. **The constraints.** Staging's refresh never takes the kept slot (the task line); one critical slot (477 T676); no more compilers at once than the token pool allows.
3. **Where each comes from.** G: "Can we reserve a builder slot for the promotion queue?" (2026-12-17). O: 480 refreshes, 322 of them waiting, 463.9 minutes
   in line against 177.0 compiling, observed 2026-12-19, method: `holds.jsonl` joined to the Phase lines of feature 464's log.
4. **Do they describe the world here?** Yes: the figures are the live machine's own, and the two waits the task cites are among them, 834 s and 1,210 s
   (measured 2026-12-19 (the same join)).
   Three leaked tokens lengthened those two, so they are no measure of the rule alone; the sum over two days is.
5. **The order.** None: it needs no other task.
6. **The exits.** Green: the cases above. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** With all four wide and room slots held, the refresh starts with no wait in `critical-0`; staging's, in the same world, waits and leaves it empty.
10. **Before moving a constant.** n/a: the critical slot's count stays one.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A defect: the build that promotion and validation both wait on stood in line behind builds nothing waits on. Nothing on a map changes.

**Found and left?** none

**Performance work?** Yes, the builders' loop, not engine speed: it moves one build's wait and removes no work. No live refresh has run under it yet,
so no after figure is claimed; the falsifier is in the record below.

**Decided by a measurement?** No: the cause was read in the code. The figures are recorded in `docs/process/audits/build-slot/part-2.md`,
"Develop's tool refresh, on the critical slot".

<!-- plan-archive: archived 2026-12-19 -->
<!-- plan-archive: archived 2026-12-19 -->
### T11 (develop's tool refresh waited in line for a build slot while promotion and validation stood)

- **Approach**: `build_slot_take` (`scripts/hooks/lib/build-slot.sh`) gives `critical-<i>` to any build on the critical path: one whose run
  carries `L7R_BUILD_CRITICAL`, as before, or one its caller says is critical, the `critical` argument that until now gave the reserved
  tokens alone. `tools_refresh` is the only caller that passes it, so develop's refresh takes the critical slot first, then a wide one,
  and holds `critical-wait` while it waits, as any critical build does.
  - Staging's kept build passes no such word, and its detached start drops the caller's mark as before: it never takes the slot for itself.
    Where a run that carries the mark waits in the foreground for staging's build, that run's own mark still serves it, unchanged:
    there the promotion itself is the waiter, and taking the mark away would put it back in line.
  - The argument and not the mark: `tools_refresh` runs detached, and an exported mark would pass to whatever it starts.
- **The two further waits, judged by their own minutes and left**, over 2026-12-17T18:18Z to 2026-12-19T19:28Z.
  - A refresh that holds its lock through a newer develop: 83 of 490 builds, 54.0 minutes of slot wait, which this ends, and 26.7 compiling,
    which the next compare would ask for anyway (observed 2026-12-19, method: `build.log`'s start lines joined to the Phase lines of feature 464's log).
    Of those builds 43 were of a commit built before, 6.6 minutes in all (observed 2026-12-19, method: the same join).
  - Validation forming no batch while the tier compares builds: in the 19 stands read, the tier's own rebuild stood about 62 minutes, the most
    of it slot wait (observed 2026-12-19, method: `lane.jsonl`'s `declines` and `rebuilt` lines laid over the same Phase lines). Freeing the lane's tree gains little: the lane's runner asks the same build itself (`bring.rs`'s `outrun`).
- **Red-first**, 2026-12-19: `tests/hooks/test-l7r-gate.4.sh` 49 passed, 1 failed on the old code (every wide and room slot held, the refresh
  waited and `critical-0` stood empty). Staging's case and the case of a held critical slot were green before: the old code gave neither the slot.
  Two cases of `tests/hooks/test-l7r-gate.5.sh` that named the refresh's wide slot now name the critical one: 148 passed, and 50 in the fourth shard
  (observed 2026-12-19, method: each shard run whole on the new code).

### T11 Approach (checklist part A)

1. **The goal, in the world.** Develop's tools begin to build as develop moves, whatever the builders are compiling.
2. **The constraints.** Staging's refresh never takes the kept slot (the task line); one critical slot (477 T676); no more compilers at once than the token pool allows.
3. **Where each comes from.** G: "Can we reserve a builder slot for the promotion queue?" (2026-12-17). O: 480 refreshes, 322 of them waiting, 463.9 minutes
   in line against 177.0 compiling, observed 2026-12-19, method: `holds.jsonl` joined to the Phase lines of feature 464's log.
4. **Do they describe the world here?** Yes: the figures are the live machine's own, and the two waits the task cites are among them, 834 s and 1,210 s
   (measured 2026-12-19 (the same join)).
   Three leaked tokens lengthened those two, so they are no measure of the rule alone; the sum over two days is.
5. **The order.** None: it needs no other task.
6. **The exits.** Green: the cases above. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** With all four wide and room slots held, the refresh starts with no wait in `critical-0`; staging's, in the same world, waits and leaves it empty.
10. **Before moving a constant.** n/a: the critical slot's count stays one.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A defect: the build that promotion and validation both wait on stood in line behind builds nothing waits on. Nothing on a map changes.

**Found and left?** none

**Performance work?** Yes, the builders' loop, not engine speed: it moves one build's wait and removes no work. No live refresh has run under it yet,
so no after figure is claimed; the falsifier is in the record below.

**Decided by a measurement?** No: the cause was read in the code. The figures are recorded in `docs/process/audits/build-slot/part-2.md`,
"Develop's tool refresh, on the critical slot".

### T11 repair r647 (a guard test that asked two streams' last lines in one order)

- **Cause**: check-3295's one red is `a_followed_green_whose_text_moved_is_asked_once_more_for_what_reads_it`
  (`rust/guard/src/guards/last_run_hooks/tests/detached.rs`, 494 T95's), and not T11's build slot. The test's check writes `two` on stderr and then
  the plan's text on stdout. `scripts/gates/last-run.sh` keeps the two by a `tee` each, both appending to one file, so either line may be
  kept last. The test asked that the kept output END with the plan's text; the red run kept `one`, `new`, `two`.
- **Approach**: the test asks what it is about: the kept output holds the line `new`, holds no `old`, and the count of runs stays 2. The stand-in is
  unchanged: the caller has its streams apart there, and two pipes carry no order between them to keep.
- **The same words as 494 T91's tree**: tree b1 holds this same mend, uncommitted; the lines here are the same, so whichever lands second merges clean.
- **T11's own work** stands in this tree as it was handed in, unchanged; its section is the archived one.

### T11 repair r647 Approach (checklist part A)

1. **The goal, in the world.** A snapshot is judged on its own code, so T11's change reaches develop and no later one is put out by chance.
2. **The constraints.** The test still fails where the answer kept is the first run's, read before the plan moved, or where a third run is started.
3. **Where each comes from.** O: the red's kept output, `1797709294-rust-guard-1309204.txt`; the case's own comment says the second run's answer is the one kept.
4. **Do they describe the world here?** Yes: the script's `tee -a` lines were read, one to a stream.
5. **The order.** None: it needs no other task.
6. **The exits.** Green: the suite below. Red: the output read again, what failed recorded.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The assertion names no order, so either passes; `make builder-checks` ran it green among 48 tests of `rust/guard` (observed 2026-12-19, method: that run's output).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A defect in the test, not a difference: the code did what it should and the test called it wrong. Nothing on a map changes.

**Red-first**: the old assertion's red is the live one, the same three lines in three kept runs of 2026-12-19 (observed 2026-12-19, method: the
kept outputs `1797708278`, `1797708557` and `1797709294` under `l7r-events/rust-failed/`, each at `detached.rs:211`). It comes by chance, so no run of it was made for this repair.

**Found and left?** none

**Performance work?** No.

**Decided by a measurement?** No: the cause was read in the script and the kept output.

<!-- plan-archive: archived 2026-12-19 -->
### T08 (the GM read `7 / 6 builders active` with six task builders at work, 2026-12-19)

- **Approach**: a brief registers the pool tree it takes at once, then builds there; the moved `owed` line that tells the tree from a
  task builder's is written only once the builder has started (r646: b9 held from 18:00:15Z, its line at 18:12:00Z). The pool log's
  `brief` line cannot tell it either: it is appended only once the tree is made ready. What does span the whole brief is the
  repair's turn (489 T60's `flock` on `briefing/repair-<id>.lock`), held from before the brief to after the `owed` line. The path
  that filed the repair - a batch's fix-up (`builder.rs`'s `owe_with`), the correctness tier's (`builder/tier.rs`'s `owe`) - now
  marks that lock file as its brief begins (`one_path.rs`'s `Turn::briefs`) and clears it as the turn ends. A new reader,
  `l7r_lane::lane_wake::briefing::under_way`, names each repair whose lock is marked AND held, and `repairs::runner_owned_in` counts
  those as the runner's. Every reader of `runner_held` goes through it: the status line, the handout's count and cap, `make
  builder-next` and the pool-idle Stop. The status line gives no mark to a repair whose brief is under way
  (`segment/active.rs`). And `finding the bad commit` reads `finding bad commit` (`segment.rs`, its tests).
- **Decisions**: (1) The run list's brief of a repair holds the same turn unmarked, because its builder is one of the count. (2) The
  mark counts only while its lock is held, so a runner killed in a brief leaves nothing outside the count. (3) A repair being briefed
  is also passed over by the queue's offer and refused to a hand brief, with the runner's own words: that is what `runner_owned`
  means to its other readers, and a second brief there is r385's defect. (4) The lock is asked shared, and only of a marked file, so
  a status line and a Stop asking together never read each other as the holder.
- Red first, 2026-12-19, `make rust-test` over `flow::tests::briefing` and `segment::tests` on the old code: 61 passed, 3 failed -
  the new flow case read `7` and no tree outside the count, and two segment tests wanted the shorter phrase.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| a brief under way is outside the count, unmarked | `flow/tests/briefing.rs`'s `a_tree_a_repair_s_brief_is_making_ready_is_no_builder_of_the_count` (the real `tier::owe`, its brief held open: `6`, then `6 + 1LR` once the builder starts) | n/a | none | n/a |
| `runner_owned` reads it | `a_repair_the_runner_is_briefing_is_outside_the_count_before_its_moved_line` | n/a | none | n/a |
| the mark, its lock, a killed holder's | `a_brief_is_under_way_while_its_turn_is_marked_and_held`, `a_repair_s_turn_is_one_path_s_until_dropped` | n/a | none | n/a |
| the phrase | `segment/tests.rs`'s promotion states | n/a | none | n/a |

### T08 Approach (checklist part A)

1. **The goal, in the world.** The GM reads the builders at work against their count, and a repair's tree being made ready never takes
   a task builder's place.
2. **The constraints.** The builders the lane's runners start stand outside the count (468 T219); each thing is said once (489 T87).
3. **Where each comes from.** O: the GM, 2026-12-19 (request.md, "the count of builders" and "a shorter phrase").
4. **Do they describe the world here?** Yes: b9 was held for r646 11 min 45 s before its moved line, measured 2026-12-19 (the
   stamps of its `make` line in the pool's log and of its `owed` line in the lane's).
5. **The order.** The fix and the phrase in one hand-in; nothing waits on either.
6. **The exits.** Green: the tests above pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled
   through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The tests above.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The tree is registered minutes before the one line that said whose it is.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no


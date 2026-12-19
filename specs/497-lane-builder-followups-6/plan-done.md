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


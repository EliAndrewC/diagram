# Implementation Plan: feature 497

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t04.md`
- `plan/02-t05.md`
- `plan/03-t06-to-t09.md`
- `plan/04-t10.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T11 to T11 moved to plan-done.md, 2026-12-19 (feature 375 FR-044) -->
### T13 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T13 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T14 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T14 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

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

### T15 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T15 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T16 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T16 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>


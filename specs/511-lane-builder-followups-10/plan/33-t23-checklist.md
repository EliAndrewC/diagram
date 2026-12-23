<!-- Part 33 of feature 511-lane-builder-followups-10's plan.md, its open task sections, whole and in order (477 T238); plan.md lists every part -->

### T23 Approach (checklist part A)

1. **The goal, in the world.** The task the GM puts first is the next one a builder gets, because no other door starts one.
2. **The constraints.** `BUILDER_SCHEDULING_POLICY` (one ranking), `POOL_TREES_KEPT_BUSY.runner_dispatches`, `LANE_HOLD_RELEASED` (a hand landing never meets a batch), the
   recorded count of 6.
3. **Where each comes from.** G: "we just need to eliminate the bugged way to do things and make the correct way to do things the only possible way?" (request.md,
   RN-239); "surely, the automated scheduler should do its starting as part of promotion, not validation, right?" (RN-247); the counts' reasons in
   `switches.json`. O: the launcher's text, `kd.log` and `builder-pool.log`.
4. **Do they describe the world here?** Yes: read on 2026-12-23 in the code at `041261326f`, for step 4 at `14c6045137`, and in the running processes.
5. **The order.** Before T22, which needs steps 1 to 3 and the slice, not what waits. The wrappers before 516 T50. T19 (1) and T21 read the hold alone, not
   "no lane runner alive": promotion's runner lives on under a hold and starts the builders; validation's does not live under one.
6. **The exits.** Green: 9's reading. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** Two landings, steps 1 to 3 by T23's builder and the slice by hand, then what waits. The slice is about 240 lines of code in 17
   files and 330 of tests (an estimate from the code read, 2026-12-23).
9. **Done, measured.** Over the first working day on the runner: every `take` in `builder-pool.log` has a `run-dispatch` move or a repair's brief, or, until 516 T50, is
   `doc-dispatch.sh`'s for a documents' task, none of whose starts carries a `sched_ok`; a task put on the
   list by `make prioritize` is the first pick taken after it that could start; the trees counted never pass 6, nor the light ones 9; no `sched_ok`
   text appears twice in a hand brief (132 in 33 hours before); and no start of the runner's was made
   against either memory figure (a hand brief is not tested, nor a repair until its part of what waits is in). Promotion's runner's own memory is
   read that day, resident and at its peak, against the same two read just before the change-over, since it reads both logs from then on: 222 MB and 437 MB
   at 18:53Z on 2026-12-23 (observed 2026-12-23, method: `VmRSS` and `VmHWM` of its process). Of the memory test itself the measure is what gets finished, never the stalls: the tasks handed in a working day,
   before the change-over and after, beside the starts it refused.
10. **Before moving a constant.** None moves: the counts and both memory figures are the launcher's own, and a later move of either memory figure is judged by
   throughput before and after (RN-241).
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The finding it breaks: 502 T44 waited behind a full count while other tasks started past it (RN-239).

**Exceptions, for the reviewer.** (a) 477 T631 took a memory line out of the handout, since an instant reading bounds no compile. This one stands in the runner's starts alone, a promotion's repair with them once its part of what waits is in, and
stops a builder starting while the container is nearly full, as on 2026-12-22 and 12-23. (b) An owed repair still passes the count, on the GM's words below. (c) A
hand `make builder-brief` of the ranking's own pick stays allowed: it is the same order. (d) Until 516 T50, the documents' builders are started by `doc-dispatch.sh` and not by the
runner, each the ranking's own first light pick with no `SCHED_OK`. (e) A validation batch's fix-up is started by validation's runner, not promotion's: it is that batch's own work.

**The texts that change with it**: with steps 1 to 3, `BUILDER_SCHEDULING_POLICY` `departure_refused` and its Escape, `MEASURED_MAX_BUILDERS`, the Makefile's help of `builder-brief` and
`builders-set`; with the slice, `POOL_TREES_KEPT_BUSY` `runner_dispatches` (which runner, and with no run list), `LANE_HOLD_RELEASED` `runner_held` (a hold stops validation's runner, not the builders' starts), the `CLAUDE.md` of
`lane_runner` and `lane_dispatch`, the Makefile's help of `lane-hold` and `lane-start`; with the keys, `docs/process/audits/builder-account.md` and the help of `builder-account`.

**An owed lane repair stays outside the 6**, and the code that lets it pass (470 T66, 499 T81) stays as it is. The GM's words: "lane repair builders not counting
against the active builder limit, I am glad that that is a thing" (2026-12-18, request.md, from 489 T72's), and the form he asked the status line to
take, "5 + 3doc + 1fix / 6 builders" (2026-12-21, request.md, from 499 T81's). A promotion's
repair waits on memory as any start does once its part of what waits is in; a validation batch's fix-up does not.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

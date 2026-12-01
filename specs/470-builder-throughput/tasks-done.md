# 470-builder-throughput - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T16 [bugfix] make builder-next ranks no task of a feature that has neither a queue.txt nor a started task: 467-474 (115 open tasks, specs FAITHFUL, 2026-12-01) were invisible to it - 'builder-next: 0 of 6 builders in flight' with every tree free - so the session picked by hand under SCHED_OK. An open feature with a FAITHFUL spec and open boxes is ranked by the policy's classes and forms like any other
      research: rendering
      verify: DONE. landed on main by another route (a hand push or the direct route) - ticked by the lane (the step), no gate
- [x] T17 [bugfix] make builder-done's NEXT step 1 still reads only the caller's queue.txt: on a feature with none it prints 'no next dispatch named: specs/470-builder-throughput/queue.txt: No such file or directory' instead of the policy's pick (seen at 470 T16's hand-in, 2026-12-01; the gate's builder-done next-dispatch path, after T16's policy::ranked now ranks unqueued FAITHFUL features)
      research: rendering
      verify: DONE. landed on main by another route (a hand push or the direct route) - ticked by the lane (the step), no gate

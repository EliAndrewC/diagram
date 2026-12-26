# build-slot - part 2 of 6

Part 2 of [build-slot.md](../build-slot.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## Every lint pass in the lane (461 T258)

The lint passes told wide were the fourth largest wide holder of 2026-11-30 04:43Z-11:43Z: 125.7 of 789 wide-held minutes (461 T259's correction of T249's 846), 628
holds, median 6.6 s, 90th 30.5 s, max 119.6 s, and the owner of 257 of the window's 769 slot waits
(`docs/process/COMPILER_PLACES_SHARED/measurements/2026-11-30/build-slots/holders.txt`, 461 T249). A pass told wide is serial whatever it compiles: after a
`core` edit, 1.2 threads running mean, 1 median, 3 at most, 2 `clippy-driver` at once, 0.30 GiB anonymous at most (`runs.txt`)
- in a slot whose own builds burst to 22 cores. So every pass now takes the lane (`Told::lane_with`, `lint.rs`), told alone or
not: its telling decides only whether its key is kept, and its `slot-tell` line still counts the passes told alone. With the
lane held it takes a wide slot free at that instant, never a place in the wide queue (451 T425's overflow, its `slot-small`
line code 2). Red first: `rustc::tests::lint::a_lint_told_wide_takes_the_lane_and_never_a_wide_slot` failed on the code
before (`slot-wait 1` at each pass, both wide slots held) and passes after.

**Every slot taker by the same rule** (threads running mean, under 2 moves to the lane; `runs.txt`): a test build 7.4, a
coverage build 7.3, a test run 4.1, a lint pass 1.2 - the lint alone (a coverage run, 2.8, takes no slot: `cover.rs`, 461 T259). The gate tool's own build
(`scripts/hooks/lib/build-slot.sh`, 247.8 of the 789 minutes) was not measured for threads; it reached 11 rustc and 2.54 GiB
(461 T207), past the lane's 1.42 GiB class, so it stays wide (its `L7R_TOOL_BUILD_SLOT=small` knob as it was). The pre-warm's
lint passes take a wide slot only while another is spare and are no holder the measurement counted; left as they are.

**Memory.** A pass told wide compiles its moved dependencies' check units too. The one measured figure, 0.30 GiB after a `core`
edit, is under the 0.66 GiB at the most of a pass alone and the lane's 1.42 GiB class, so the lane's width (then 1) and budget stood.
A COLD pass (a target directory with no check units, which a pool tree's pre-warm normally fills first) was measured by 461 T261
(`docs/process/COMPILER_PLACES_SHARED/measurements/2026-11-30/lint-cold/results.md`, one run each, an empty target directory, the lane taken with no wait): 0.58
GiB anonymous at the most for `rust/guard` and 0.38 for `rust/gate` (all 31 of its workspace crates checked), 11-12 compilers at
once, about 45 s - under the 1.42 GiB class, so the lane stands for it too. What would move it: a pass told wide seen over 1.42
GiB anonymous (the falsifier above), answered by a job limit on a pass told wide or by sending a cold one wide again.

**Owed:** `make task-time`'s `waiting on a build slot` minutes and the wide-held minutes by step over a window like 461 T249's,
with lint's lane waits (the `slot-small` lines inside `lint` lines) beside the 257 wide waits lint owned there.

**The lane's first day, read (451 T380 as 472 T03, 2026-12-01).** Read-only from the clone's event logs (every feature's, a
line in two logs counted once) by `python3 -I docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-01/slot-lane-day/day.py <since> <until> -v` (its output
`before.txt` and `after.txt` beside it), and `make task-time SINCE= UNTIL=` at develop 839d9f42bc. The day after is the 24 h from
451 T347's landing, 2026-11-26T23:30:25Z.

| | 24 h to 2026-11-26 21:19Z | 24 h from 2026-11-26 23:30:25Z |
|---|---|---|
| tasks landed | 45 | 189 |
| `slot-wait` lines, wide | 13, 221.1 s (12 in pool trees, 195.9 s; one a landing's, 25.2 s) | 85, 888.1 s |
| `slot-wait` lines, the lane's (a `slot-small` line of the same tree and start follows) | 0 | 38, 379.8 s (`rust-test` 191.9, `builder-checks` 186.9, `land` 1.0) |
| `slot-wait` lines, scratch (451 T355's holds, booked to no category) | 0 | 4, 221.9 s |
| `make task-time`, waiting on a build slot, minutes (blocking) | tasks' 3.3 (0.8) + landings' 0.4 (0.0) = 3.7 | tasks' 15.9 (0.3) + landings' 5.2 (3.5) = 21.1 |
| `slot-tell`, code 0 (told alone) / code 1 (wide) | none (the lane not yet built) | 2,386 / 6,914 |
| `slot-small`, code 0 / 1 (ran without) / 2 (overflow to a free wide slot, 451 T425) | none | 1,938 / 0 / 172 |

**Why the 1.0 minutes was under the day's waits: no reader drops one now.** Today's `make task-time` books every real wait: both
days' categories sum to their lines' seconds (3.7 min = 221.1 s; 21.1 min = 888.1 + 379.8 s), the scratch ones in its footnote. The
1.0 was the tool as it stood at 2026-11-26 21:19Z (29d115e5fd, rebuilt from `git archive` and run on the same window: 1.0 (0.7) in
its landed tasks' table, the second tier 0.4, the rest of the window 0.1 - 1.5 of 3.7 min). What it left out, about 133 s, were
the waits of pool trees whose `Phase` lines named the tree's LAST `task-start` row instead of the task that held it: t269's five
lines tagged T285 at 19:10Z (20.3 s, the tree held by T316) and 20:45-20:47Z (113.0 s, T315's four, the 112.9 s of the task line),
after T285 had landed at 15:40Z, so they fell outside every span of the task they named. Fixed before this reading by 451 T332/T344
(e8e9ab809a: the writer names the holder from the pool's registry) and 451 T391 (023f3639ef: the readers book a pool tree's lines
by the pool's log); 451 T426 (274e0b0945) added the runs table's column. Nothing is owed in `where_time/columns.rs`.

**The width's threshold FIRED.** The lane's waits, 379.8 s, passed the before-day's 221.1 s (195.9 s in the twelve pool-tree lines):
the frontmatter's threshold reopens the width. The day is not like for like (189 tasks landed against 45: per task, 2.0 s of lane
wait against 4.9 s of wide wait before), and since then every lint pass takes the lane (461 T258) and an overflow sends a build to a
free wide slot (451 T425). Filed as 472 T15: read a current window per task and rule the width against the memory budget above,
a measurement first. Still not measured: two compiling small builds of two trees queued on the lane (one tree's two runs take
turns on the run lock first; `lane-results.md`).

Weighed and not taken: no slot at all for the class (no ceiling on a wrong telling); cargo's `--unit-graph` or build plan
(unstable flags the pinned toolchain refuses); reading cargo's fingerprints (an internal format); the verdict key itself (one
hash, which also holds what the tests read at run time).

**The width ruled (472 T15, 2026-12-03): it stays 1.** Read the same way over 2026-12-02T06:00Z to 2026-12-03T06:00Z (190 tasks
landed; `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-03/472-t15-lane-width/results.md`, its `day.py` taking the common git dir `/diagram/.git`):
the lane's waits 436 lines, 12,261.8 s (64.5 s a task landed against 2.0 on the first day; median 14.3 s, 90th 66.1, max 823.9;
`done` 4,514.4, `check-tier` 2,145.6, `builder-checks` 2,098.4, `rust-test` 1,791.2) beside the wide waits' 3,167 lines,
103,131.0 s (542.8 s a task) - the lane 10.6% of the day's slot waits. 190 of the 436 ended on a free wide slot (the overflow):
a lane wait is a moment the lane and both wide slots are held, a fourth compile asking to run. The lane's holders (holds.jsonl,
19:13Z-06:00Z): 1,110 lint passes and 331 test builds. Memory (`make holder-peaks`): no holder killed, 4 samples at or past
9.3 GiB, each with a coverage build live; NO-WIDE p90s of the wide holders up to 3.29 GiB (the workspace coverage build) and 3.23
(the `l7r-gate` tool build); the pool held handouts past its memory line for 1,708.1 blocking minutes (`make task-time`, 25.7% of
the tasks' blocking). So a second place does not fit: on 470 T45's 4.8 GiB of room, two wide builds at their p90s leave 1.0 at
the most - one lane build after a body edit (0.64), not two (1.28); 451 T425's 11.3 GiB at every ceiling stands. The threshold as
written fired on any busy day with no lever the memory allows, so it is restated (frontmatter): the width reopens only where
the room exists - every wide holder kind's NO-WIDE p90 under 1.76 GiB in a `make holder-peaks` 24 h - with the lane's waits past
60 s a task landed. Weighed and not taken: a second place for lint passes alone (77% of the lane's holds, 0.66 GiB at the most):
4.5 + 2 x 1.90 + 0.64 + 0.66 = 9.6 GiB, past the 9.3 kill at the p90s; the same restated threshold reopens it with 0.66 for the
second 0.64. The day's waits are the wide slots' and the memory's, not the lane's width.

## The slot's -j (477 T628)

Adopted 2026-12-16: every slot-taking cargo runs at its slot's fixed -j (`CARGO_BUILD_JOBS`, `rustc/slot/jobs.rs`, the tool
builds' `build-slot.sh` alike) - the two counted wide slots `L7R_BUILD_JOBS` 3, the room slot `L7R_BUILD_JOBS_ROOM` 1, the lane
`L7R_BUILD_JOBS_SMALL` 2: 9 rustc at once machine-wide, where the slots alone bounded cargo calls, each at -j 22 (19 rustc at
2026-12-16T14:22:52Z). The bound: 477 T621's 37.8 h of samples, under 10 rustc at p99 7.94 / max 9.00 GiB of the shared slice
(`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-16/477-t621-compile-memory/results.md`). The cost, measured first: a cold test build of the
`rustc` crate under a wide slot 90 s at -j 22, 194-211 s at -j 3, 281-283 s at -j 2
(`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-16/477-t628-jobs/results.md`). This is not the job limit alone weighed above: the slots still
bound the calls, and the -j only shares the pool among them. Past the ceiling a call now waits out a holder that is a live compile
(`rustc/slot/hung.rs`, `build-slot.sh`'s `_build_slot_live`) and runs without a slot only past a hung one, so no call lands on top
of a full pool of live compiles. Falsifier: a memguard kill or a shared sample past 9.0 GiB with no
more than 9 rustc live, or the compile minutes of `make task-time` past 2026-12-16's by more than the slot waits they save; either
moves the knobs.

Adopted 2026-12-16 (477 T631): the room slot opens with no memory reading - it opened only while the sampler's fresh shared row
left 2.54 + 0.5 GiB, an instant reading that bounded nothing of the next five minutes (a rise up to 6.02 GiB, 477 T621's results);
at its fixed -j 1 it is part of the 9 rustc above, so the pool is fixed at 9 with it open. Falsifier: as the -j's above; either
sends it back to `L7R_BUILD_SLOTS_ROOM=0`.

Adopted 2026-12-17 (477 T689): the critical slot's -j (`rustc/slot/critical.rs`, 477 T676) is `L7R_BUILD_JOBS_CRITICAL` 8, and
the develop tool refresh (`tool-source.sh`) compiles at it from a counted wide slot - both on the critical path (check-2950..2981:
compile 76% of a code-changing promotion's 13-52 minutes; the lane's runner 6+ minutes on the tools lock at ~03:31Z). With every
slot held the pool reaches 17 rustc, 22 with the refresh too (477 T621's fit 7.8 and 9.0 GiB). Falsifier: a memguard kill or a
shared sample past 9.0 GiB with the critical slot or the refresh held; either sends the knob back to 3.
Left for more data 2026-12-17 (477 T694, `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-17/477-t694-critical-jobs/results.md`): the
before half - check-2951..2985's 19 code-changing snapshots, 273.3 min wall, 192.3 compiling (70%); the refresh's 10 rebuilds
over 30 s, 28.1 min - against one light snapshot after (check-2990, 7.5 min) and no real refresh; the after window's peak 7.85
GiB at 8 rustc. The knob stood at 8 until 477 T700's pool replaced it.
Measured 2026-12-25 (494 T12, `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-25/494-t12-critical-jobs-after/results.md`): -j 8 made no
measurable difference - 11 crates built alone took 492 s at -j 3 and 498 s at -j 8, both at opt-level 2; opt-level 0 (477 T691)
took 26 crates from 708 s to 332 s. The falsifier did not fire (peak 8.81 GiB at 14 rustc; kill notices of that window are gone). The
knob ran 3 h 16 min before the pool (477 T700) took its place, so nothing is left to move.

# 472 T15: the small lane's width, re-read on a current 24 h (measured 2026-12-03)

The question (472 T15, from 472 T03): the lane's width threshold fired on the lane's first day (379.8 s of lane waits against the
221.1 s of wide waits the lane was built to remove). Read a current window per task landed and rule the width (`SMALL_DEFAULT`,
`rust/gate/crates/rustc/src/rustc/slot.rs`) against the memory budget. A measurement; no constant moved.

**The answer: the width stays 1.** The threshold fires again, 55 times over - but the lane is 10.6% of the day's slot waits, a
lane wait happens only while the lane AND every wide slot are held, and a second place does not fit the memory budget on either
day's holder figures. The day's binding constraint is memory (the pool held handouts past its memory line for 1,708.1 blocking
minutes) and the wide slots (1,718.9 min of waits), not the lane's width.

## Method

Read-only, the window 2026-12-02T06:00Z to 2026-12-03T06:00Z, from the common git dir's event logs (`/diagram/.git/l7r-events`,
every feature's; the `diagram-backlog` clone holds no `l7r-events` since 463's layout):

```
python3 -I day.py 2026-12-02T06:00:00Z 2026-12-03T06:00:00Z /diagram/.git        > day.txt    # 472 T03's day.py, the git dir an argument
python3 -I waits.py 2026-12-02T06:00:00Z 2026-12-03T06:00:00Z                     > waits.txt  # by kind and make, quantiles, by hour, holds
make holder-peaks FROM=2026-12-02T06:00:00Z TO=2026-12-03T06:00:00Z              > holder-peaks.txt
make task-time SINCE=2026-12-02T06:00:00Z UNTIL=2026-12-03T06:00:00Z            # 190 tasks landed; its slot rows quoted below
```

A lane wait is a `slot-wait` line followed by a `slot-small` line of the same tree and start (the readers' rule, 472 T03). The
holds count reads `~/.cache/l7r-build-slots/holds.jsonl`, which begins at 2026-12-02T19:13Z (470 T49's landing), so it covers the
window's last 10.8 h only.

## The figures

| | 472 T03's first lane day (24 h from 2026-11-26 23:30Z) | this window (24 h to 2026-12-03 06:00Z) |
|---|---|---|
| tasks landed | 189 | 190 |
| wide waits | 85 lines, 888.1 s (4.7 s a task) | 3,167 lines, 103,131.0 s (542.8 s a task); median 9.8 s, 90th 85.5, max 758.8 |
| lane waits | 38 lines, 379.8 s (2.0 s a task) | 436 lines, 12,261.8 s (64.5 s a task); median 14.3 s, 90th 66.1, max 823.9 |
| lane waits ended by the lane / by a free wide slot (451 T425's overflow) | - | 246 / 190 |
| `slot-small` code 0 / 1 / 2 | 1,938 / 0 / 172 | 3,781 / 0 / 703 |
| `slot-tell` code 0 / 1 | 2,386 / 6,914 | 2,173 / 4,750 |
| `make task-time`, waiting on a build slot, min (blocking) | 21.1 | tasks' 694.6 (421.2) + landings' 110.4 (68.3) = 805.0 |

The lane's waits by make target (s): `done` 4,514.4, `check-tier` 2,145.6, `builder-checks` 2,098.4, `rust-test` 1,791.2,
`crate-checks` 890.1, `under-load` 562.8, the rest 259.2. The wide waits' largest: `check-tier` 29,536.5 (1,639 lines), `done`
18,303.7, no make named 14,044.6, `rust-test` 10,017.4, `task-add` 7,216.5 (152 lines, the gate tool's own build), `builder-checks`
7,150.0, `crate-checks` 6,148.6, `plan-section` 2,577.0 (59 lines; 470 T83, handed in at 05:47Z, removed these after the window).

The lane's holders, 19:13Z-06:00Z (`holds.jsonl`): 1,110 lint passes and 331 test builds; 154 lint passes and 91 test builds more
went to a free wide slot. Lint is 77% of the lane's holds.

**Memory** (`holder-peaks.txt`, `shared.used`, memguard's kill about 9.3 GiB): no holder killed (3,834 of 3,861 marks closed by a
`Phase` line, 0 killed); 4 samples at or past 9.3 GiB, every one with a coverage build live; the highest with none live 8.33 GiB
(a builder's wide test build, an `l7r-gate` tool build and a lane lint). NO-WIDE p90 added, wide holders: workspace coverage build
3.29 GiB, `l7r-gate` tool build 3.23, test build (tier) 1.44, pre-warm 1.41, coverage build 1-9 crates 1.26, test build (builder)
1.13. The lane's: lint p50 0.63, p90 1.42 (n 4, its max span shared with a coverage run that read the same 1.42), test build
(builder) small and wide together 1.13. The regression's floor 2.90 GiB; a live lint adds 0.39 on the mean, a test build 0.61.

## The ruling

- **A second place does not fit.** On 470 T45's restated budget (4.5 GiB under the bursts, the kill at 9.3, 4.8 of room) two wide
  builds at their p90s (1.18-1.90 then; 3.23 for today's `l7r-gate` tool build) leave 1.0 GiB at the most: one lane build after a
  body edit (0.64) fits, two (1.28) do not; at the lane's class ceiling two are 2.84. 451 T425's price stands: 4.5 + 4.0 + 2 x 1.42
  = 11.3 GiB against 9.3.
- **A wider lane would not remove the waits it is blamed for.** A lane waiter waits on the lane and every wide slot at once and
  takes whichever frees first (`take_or`); 190 of 436 lane waits ended on a wide slot. Every lane wait is a moment four compiles
  (two wide, the lane, the waiter) asked to run, and the fourth is what the memory line already refuses at the pool: 1,708.1
  blocking minutes of handouts held past it (`make task-time`, 25.7% of the tasks' blocking).
- **The threshold is restated.** As written it fires on any busy day (lane waits past the 195.9-221.1 s of 2026-11-26), with no
  lever the memory allows; it now reopens the width only where the room exists: a `make holder-peaks` 24 h in which every wide
  holder kind's NO-WIDE p90 is under 1.76 GiB (two wide at 1.76 and two lane places at 0.64 fill the 4.8 GiB room) and the lane's
  waits pass 60 s a task landed. Today's: 3.29 and 3.23 GiB, so not reopened.

Weighed and not taken: a second place for lint passes only (lint is 77% of the lane's holds; 0.66 GiB at the most told alone,
0.58 cold, 451 T355 and 461 T261): 4.5 + 2 x 1.90 + 0.64 + 0.66 = 9.6 GiB, past 9.3 at the p90s - reopened by the same restated
threshold with 0.66 in place of the second 0.64.

## Found and filed

- `make task-add` waits on a build slot for the gate tool's build: 152 lines, 7,216.5 s in the window (median 24.1 s), the wait
  470 T83 removed from `make plan-section`. Filed as 472 T34.
- `make task-time` booked 805.0 of the window's 1,923.2 minutes of `slot-wait` lines; the correctness tier's `check-tier` lines
  (528.0 min, wide and lane) and the lines naming no make (234.1 min) are among what it leaves out, where 472 T03's reading found
  every wait booked. Filed as 472 T35.
- `rust/gate/crates/task/src/builder_done/withdrawn.rs:26`: an unused `#[must_use]` return (`marks::end_in`, 468 T104's
  ba9424f8a6) warns at every build of the `task` crate. Filed as 472 T36.

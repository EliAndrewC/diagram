# 461 T249: what limits the build slots to two, and whether two is the right count

Measured 2026-11-30, 04:43Z-12:48Z UTC, from tree `diagram-backlog-b3` (a measurement brief: no source file changed). The GM,
2026-11-30: `specs/461-landing-lane/request.md`, "The GM, 2026-11-29 (evening): the builder count is found by measurement, raised until a limit shows"

**The answer in one paragraph.** The limit two builds hit is the CPU, not memory: while both wide slots were held and a tree was
waiting, the container used a median of about 20 of its 22 cores, almost all of it rustc (9.6 of the 11.2 cores seen in
live processes over a 5-minute look; Claude sessions 0.3). A warm incremental build is NOT one serial rustc: it is one to three
rustc that run 1-2 threads most of the time and burst to all 22 cores (cargo's `-j` 22 jobserver tokens) for 10-15 s at the
codegen and link of a test binary - a mean of 7.3-7.4 cores over the compile. Memory is not what limits two today but it caps any raise, because the 10.0 GB is SHARED by every Claude container on the laptop (section 4): the window's
anonymous peak was 7.11 GiB of the container's 10 (2.87 of it one `python3`, not a compile), a wide compile 0.3-0.94 GiB here
and 2.54 at most (the tool build, T207's census), but at 12:45Z another container (character-sheet, 8.3 GB) took the shared cap to 9.8 and memguard killed one of ours. Two holders leave
cores idle part of the time (31% of the seconds with both held and a tree waiting had 4 or more of 22 idle); a third
holder's mean demand (about 7 cores) fills about that, and a fourth (4 x 7.4 = 30 cores asked of 22) only stretches every
compile. **Recommendation: keep two as the floor and take a THIRD wide slot only while the shared cap has room for one more wide build
(2.54 GiB at the most) read live; `-j` left at 22** - filed as a trial (461 T251) behind a fix to the other-container reading,
which at 12:46Z saw 1.0 GiB where memwatch saw 8.5 (461 T256). Not changed here: the count is a source constant this
measurement may not change, and no live A/B at 3 or 4 was run - the containers were near the cap (the coordinator's word).

## 1. The window the task named: 2026-11-30 04:43Z-11:43Z

`make task-time SINCE=2026-11-30T04:43:00Z` (run at 12:00Z, so to 12:00:47Z): waiting on a build slot 289.4 min (120.3
blocking), compile 284.4 (115.1 blocking) - the falsifier of `dev/audits/build-slot.md` (waits past the compile minutes) fires
again, as the task line says (282.9 against 275.8 at 11:43Z).

`slot-coincide.py` (2026-11-26's join) over the window's 2,444 samples (`coincide.txt`): 752 slot waits totalling 530.7 min
by its count (scratch waits not removed - it predates T426); the waits by tree are spread (b1 94.6 min, check 93.3, land 86.1,
t270 83.4, b2 59.1, t271 58.1, ...), median 18-48 s, longest 529.8 s (t270): no tree starved, but single waits of 4-9 minutes
happen under the half-second poll (the audit's "waiters are not served in arrival order").

`holders.py` (new, this directory; `holders.txt`) rebuilds each wide HOLD from the Phase lines of both event logs (the clone's
and `/diagram`'s render-sync): the step a non-scratch `slot-wait` belongs to, less its wait; a step whose `slot-small` lines are
all code 0 held the lane instead. 769 waits, 538.7 min. **Who holds the wide slots** (minutes held in the 7 h):

| step | holds | minutes | median s | 90th s | max s |
|---|---|---|---|---|---|
| tool-build (the gate tool's own `cargo build --profile tool`, 461 T207) | 573 | 247.8 | 16.6 | 70.5 | 221.1 |
| build (a test build told wide) | 584 | 219.3 | 13.1 | 58.1 | 126.4 |
| test (`cargo test` RUNNING, its build already done) | 819 | 133.0 | 6.6 | 23.4 | 94.1 |
| lint (a clippy pass told wide) | 628 | 125.7 | 6.6 | 30.5 | 119.6 |
| cover-build | 50 | 63.2 | 50.8 | 212.0 | 273.9 |
| ~~cover-run~~ | ~~260~~ | ~~51.2~~ (0: holds no slot, 461 T259) | ~~4.3~~ | ~~37.6~~ | ~~84.2~~ |

**Corrected by 461 T259 (2026-11-30).** The `cover-run` row was holders.py's attribution, not a hold: the script booked every
compiling step with no `slot-wait` inside it as a wide hold of its whole span (a call that did not wait writes no line), and a
coverage run takes no slot - `cover.rs` `build()` drops its slot before the `cover-build` line is written and `run_once` runs the
binaries and `llvm-cov report` through `run_seen`/`run_in`, which take none (unchanged since 451 T284, e152e60749, 2026-11-26, so
for the whole window). On the window's lines: 260 `cover-run` lines, 51.2 min, none with a `slot-wait` or `slot-small` inside and
none overlapping a `cover-build` of its tree. `link-heal` (2 holds, 1.3 min) was counted twice the same way: it lies inside its
own `build` line (`stale.rs`). The corrected run (`holders.txt`; T249's own output kept as `holders-t249.txt`, reproduced byte
for byte with `T249=1`): **789.0 wide-held minutes, not 846** (T249's own table summed to 841.5; 846 was a slip), the other five
rows unchanged - tool-build 247.8 (31%), build 219.3 (28%), test 133.0 (17%), lint 125.7 (16%), cover-build 63.2 (8%).

Two things the 2026-11-26 audit did not have: the tool build now takes a wide slot (T207) and is the largest holder, and a test
RUN holds its wide slot while the test binaries run - 133.0 min of slot time compiling nothing (`run.rs`'s
`cargo_seen`: every cargo call but `fmt`; T249 wrote 133 + 51 = 184 with the coverage runs, which hold none, 461 T259). The
reconstruction sums to 789.0 min of holds in 420 min (T249: 846) - nearly two slots held, on the average, the whole window; it
over-counts somewhat (3-7 "holders" for about 1.1 h after T259's correction, 1.3 h before, where a phase's span holds time no slot
covers), which is also why a queue replay at N = 2, 3, 4 could not be calibrated (at N = 2 it saturates and never drains)
and is not reported.

By sample (10 s; anon GiB median / 90th / max; rustc median / 90th):

| wide holders, a tree waiting | samples | rustc | load1 | CPU pressure share | anon GiB |
|---|---|---|---|---|---|
| 1, no | 440 (T249: 417) | 2 / 9 | 24.6 | 0.11 | 1.78 / 2.99 / 6.42 |
| 2, no | 431 (414) | 3 / 12 | 26.8 | 0.17 | 1.82 / 3.09 / 4.77 |
| 2, yes | 817 (787) | 3 / 15 | 30.6 | 0.21 | 2.34 / 3.89 / 7.11 |
| 3, yes | 185 (188) | 3 / 12 | 34.7 | 0.29 | 1.91 / 3.53 / 6.14 |

(Rows as corrected by 461 T259, `holders.txt`; T249's counts in brackets, its other cells within 0.1 of these.)

`make sampler-report` over the window: anon median 1.91, 90th 3.40, 95th 4.03, peak 7.11 GiB of memory.max 10.00; one sample
over the 7 GiB margin, none within 1 GiB of the max, no OOM kill; the largest process at that peak `python3` 2.87 GiB. The GM's
other containers: 0.16 + 0.14 + 0.03 cores median, 0.48 + 0.30 + 0.01 GiB peak.

## 2. One warm build, second by second (`busy.py`, `join.py`; `runs.txt`)

A `touch` of `rust/gate/crates/core/src/difflib.rs` (its content unchanged; cargo judges a path crate by time) and then, in this
tree, each through the gate and its slot like any builder's:

| run | step | seconds held | threads running mean / median / 90th / max | rustc at once max | anon max GiB |
|---|---|---|---|---|---|
| `make rust-test CRATE=rust/gate/crates/reviews` | build | 63.0 | 7.4 / 2 / 22 / 23 | 3 | 0.69 |
| | test | 4.0 | 4.1 / 3.5 / 9 / 11 | 0 | 0.05 |
| `make crate-checks CRATE=rust/gate/crates/reviews` | lint | 15.3 | 1.2 / 1 / 2 / 3 | 2 | 0.30 |
| | cover-build | 74.7 | 7.3 / 1 / 22 / 25 | 3 | 0.94 |
| | cover-run | 4.9 | 2.8 / 2 / 6 / 7 | 0 | 0.05 |

The build's time series: 0-24 s cargo alone with no thread running - blocked on its own target directory's lock behind this
tree's background pre-warm, WHILE HOLDING A WIDE SLOT - then two or three rustc at 2-16 threads, then from 51 s to 62 s one rustc
at 22 threads (the test binary's codegen and link), then the test run. A lint pass is serial (one core); a test build or
coverage build is serial with one burst to every core. `make rust-test`: 321.8 CPU s over 67.8 s wall.

## 3. Live, second by second: are the cores busy while trees wait? (`live.py`, `live-read.py`; `live.txt`)

`live.py` from 12:07:57Z to 12:47:56Z (2,388 s): each second, the wide slots and the lane held (a slot file open by any
process), the container's cores used (cgroup `cpu.stat`), CPU pressure, rustc, anonymous memory and the host's MemAvailable;
the waiters from the `slot-wait` lines (33 in the record). The rows that matter (the whole table: `live.txt`):

| wide held, lane held, trees waiting | seconds | cores used median / mean / 10th | 4+ cores idle | CPU pressure share | rustc median / max |
|---|---|---|---|---|---|
| 0, 0, 0 | 382 | 0.6 / 2.3 / 0.2 | 96% | 0.00 | 0 / 1 |
| 1, 0, 0 | 995 | 15.9 / 12.4 / 1.8 | 57% | 0.11 | 1 / 14 |
| 2, 0, 0 | 358 | 18.8 / 14.2 / 2.6 | 48% | 0.18 | 2 / 21 |
| 2, 0, 1 | 137 | 20.1 / 15.4 / 3.2 | 36% | 0.24 | 2 / 17 |
| 2, 0, 2 | 180 | 20.6 / 16.3 / 4.5 | 33% | 0.21 | 2 / 13 |
| 2, 1, 1-3 | 91 | 20.4-20.9 / 19.4-20.5 | 0-14% | 0.37-0.49 | 3-4.5 / 8 |

Both wide slots held and a tree waiting: 452 s (19% of the record); cores used mean 16.8 of 22; 31% of those seconds had 4 or
more cores idle, 26% had 8 or more. The use is bimodal: about 20 cores while a holder bursts, a few between bursts - the idle
seconds a third holder would fill; with the lane busy as well the cores are full (0-14% idle). The container's anonymous memory
peaked at 3.90 GiB; the host's MemAvailable fell to 1.78 GiB at 12:45:39Z with this container at 0.78 GiB and no wide slot held
- another container's use (the laptop's memwatch, 12:45Z: 9.8 of the shared 10.0 GB, character-sheet 8.3, gm-assistant 0.2,
diagram 1.2; memguard killed this container's `l7r-guard PreToolUse`, 0.4 GB).

Whose CPU (`who-cpu.py`, 300 s from 12:16Z; `who.txt`): the container used 14.66 cores; live processes seen 11.20, of them rustc
9.62, clippy-driver 0.51, claude 0.30, l7r-gate 0.16, every test binary together under 0.4 - the rest (3.5) processes that lived
and died between two looks 2 s apart, short rustc, cc and ld among them. The cores are the compiles'.

## 4. Was rust-analyzer running when the count was set?

No. The count was set from the three-builder run of 2026-11-26 13:37Z-14:27Z (`docs/process/MEASURED_MAX_BUILDERS/measurements/2026-11-26/builder-count/mem-samples-three-builders.log`),
whose anonymous floor was 0.58-0.81 GiB with nothing compiling; the rust-analyzer first appears in the record at 2026-11-28
14:11Z (`docs/process/MEASURED_MAX_BUILDERS/measurements/2026-11-28/t35-builders/results.md`, regime B: "from 14:11Z, 1.4 to 2.8 GiB"), was killed 11-29 16:01Z, came
back, and is gone from 11-29 19:53Z (`../../2026-11-29/461-t162-builds/results.md`, item 6). Today no `rust-analyzer` process
runs (`ps`, 12:00Z). So its 3 GiB never shaped the count of two: the 6.4 GiB peak of 2026-11-26 was three coverage builds at
once, and the count was set by the load (median 42 on 22 cores, "the third added no throughput") as much as by memory. The
headroom TODAY: the container's cap is memory.max 10 GiB (the host's 15.1 GiB is the GM's other containers' too, 0.8 GiB
peak); the anonymous 99th percentile with two wide holders 6.03 GiB, peak 7.11 (2.87 of it `python3`); host MemAvailable
1.78 GiB at its lowest in the live record (12:45:39Z; `free -g` 12:00Z: 9 GiB available; the GM's ~10 at 05:40Z). **The
binding limit is not the 15 GiB host nor a 10 GiB of diagram's own**: the 10.0 GB cap (this cgroup's memory.max reads it) is
SHARED by every Claude container (the coordinator, 2026-11-30, from the laptop's memwatch and memguard: 9.8 of 10.0 GB at
12:45Z, character-sheet 8.3, gm-assistant 0.2, diagram 1.2). So no fixed count fits: what diagram's compiles may use is what the
others leave, read live. The sampler's own reading of the others (461 T230, host-diag) read 0.28 + 0.73 + 0.01 GiB at 12:46:02Z
- it does not see the container that fills the cap (filed 461 T256).

## 5. The count and `-j`

- **Memory: a third only with room on the SHARED cap.** Diagram alone: a third wide holder adds at most 2.54 GiB (the tool
  build) to its own 99th percentile of 6.0 GiB - 8.6 of 10, which fits only while the other containers use under about 1.4
  GB; with character-sheet at 8.3 GB (12:45Z) even two do not fit at their worst. So the third slot must be taken against the
  cap's live headroom (all containers), never as a fixed count; a fourth is not recommended at any headroom (CPU, below).
- **CPU says three.** A wide holder asks a mean of 7.3-7.4 cores (bursts of 22, a lint 1.2); the work outside the slots (the
  lane's build, test runs, sessions) is a few cores. Two holders ask about 15 and leave 4+ cores idle in 31% of the
  full-and-waiting seconds (8+ in 26%); three ask about 22, the machine; four ask 30 and every compile stretches by a third with no added
  throughput (2026-11-26's three-at-once load of 42 was three COVERAGE builds of about 15 rustc each, which no longer
  coincide that way: coverage is 63 of today's 789 held minutes, 461 T259's correction of 846).
- **`-j` stays 22.** A lower `-j` with more slots trades the one burst a build has (the codegen and link of one binary, which
  is what a waiting builder waits for) for more concurrency the cores cannot serve; the bursts are short, and the kernel
  shares an oversubscribed core at no cost the idle cores do not already pay. Not measured as a window: the pool-wide A/B
  needs every tree's environment, which one tree cannot set (the knob is read per call from the caller's environment, and a
  call of this tree at `L7R_BUILD_SLOTS=3` would only take a third slot the others never contend for).
- **Cheaper than a slot: two holds that compile nothing.** A test RUN keeps its wide slot (133.0 held minutes in the
  window, 17% of the 789; T249 wrote 133 + 51 = 184 and 22%, the 51 coverage-run minutes holding no slot, 461 T259) and a build blocked on its own tree's cargo lock keeps one (24 s of 63 in run A). Releasing the slot
  for the test run, and taking it only once cargo holds the target directory, frees slot time without adding a single compile
  to the cores - filed beside the count.

## Commands

    python3 dev/measurements/2026-11-26/builder-count/slot-coincide.py <clone>/.git/l7r-events <window samples>   # coincide.txt
    python3 dev/measurements/2026-11-30/build-slots/holders.py <clone>/.git/l7r-events,/diagram/.git/l7r-events \
        <clone>/.git/l7r-events/samples/mem-samples.jsonl 2026-11-30T04:43:00Z 2026-11-30T11:43:00Z           # holders.txt (461 T259's); T249=1 before it: holders-t249.txt
    python3 dev/measurements/2026-11-30/build-slots/busy.py OUT -- make rust-test CRATE=rust/gate/crates/reviews  # after the touch
    python3 dev/measurements/2026-11-30/build-slots/join.py OUT <clone>/.git/l7r-events <tree>                    # runs.txt
    python3 dev/measurements/2026-11-30/build-slots/live.py OUT 2400; live-read.py OUT <event dirs>               # live.txt
    python3 dev/measurements/2026-11-30/build-slots/who-cpu.py 300                                                 # who.txt
    make task-time SINCE=2026-11-30T04:43:00Z; make sampler-report SINCE=2026-11-30T04:43:00Z UNTIL=2026-11-30T11:43:00Z

# The builds the slots do not bound (461 T162)

Read 2026-11-29, 19:57Z to 20:40Z; nothing was built and no source changed. T162's line: the highest warm memory sample of
2026-11-28 (8.43 GiB anonymous, 46 rustc, 03:59Z-04:01Z, four trees) had no check step open, only pre-warm lines - which builds
ran there, whether each takes a slot, and what a fifth tree's extra handouts add. The brief adds 2026-11-29 from 08:46Z and asks
whether the correctness tier's runner (an `l7r-gate` at about 1.26 GB) grows over its run.

**The short answer.**

1. **Three kinds of compile run beside the checks; two of them take no slot.** A handout's PRE-WARM takes a wide slot (only where
   two are free; its cargo carries `L7R_BUILD_SLOT_HELD`). The TOOL REBUILDS take none and write no `Phase` line: `l7r-guard.sh`
   rebuilding the guard on the tree's first hook after it moved, and `l7r-gate.sh` rebuilding `l7r-rust` (the pre-warm's own
   launcher, before the pre-warm can start), `l7r-gate` and the other tool binaries on the tree's first make - each
   `cargo build --profile tool` into the tree's own target. Seen live (section 1) and read back in the samples (section 2).
2. **11-28 03:59Z was four handouts at one instant.** At 03:57:18Z-03:57:35Z the session handed out t269, t270, t271 and b1 in
   17 s; each tree's launcher and guard rebuilt unslotted while t270's pre-warm held a slot. The sample of 46-49 rustc with one
   pre-warm line open is at least 24 rustc past what one cargo call can run (22 jobs). Not a pre-warm of several crates at once:
   a pre-warm builds its crates one at a time.
3. **Unslotted compiles are a tenth of the compiling and none of the peaks on 11-29.** Rustc with no slot-bounded step open is
   7.6% of the rustc-samples on 11-28 and 8.7% on 11-29; its highest sample is 5.97 GiB (11-28) and 6.63 GiB (11-29). Every one
   of 11-29's twelve highest samples (8.08 to 8.93 GiB) is two slot-bounded wide builds over a 4 GiB floor; the floor, not an
   unbounded build, is what moved.
4. **A fifth tree's handouts.** Handouts ran 2.01 a tree-hour on 11-28 and 4.74 on 11-29, so a fifth tree adds about 2 to
   5 handouts an hour. Each brings a pre-warm, 2.95 (11-28) or 1.76 (11-29) build-minutes in a wide slot, yielding; the launcher's
   lead before it starts, a median 54.1 s (11-28) and 44.3 s (11-29), an upper bound on its unslotted `l7r-rust` rebuild; and a
   guard and gate rebuild on its builder's first hook and make, unslotted (in the census: 4 to 28 s, 1 to 9 rustc). More of the
   unslotted compiling comes from a code builder's own edits under `rust/gate` or `rust/guard` (each make after one rebuilds
   that tree's `l7r-gate`) and the check tree moving at every hand-in than from handouts: 14 of the census's 20 tool and guard
   rebuild episodes followed no handout. So a fifth CODE builder brings its handouts' tool builds and its edits' tool builds
   too, and none of them takes a slot. Filed as T207.
5. **The tier runner does not grow.** Its process (pid 3269091, started 19:53:39Z) was 11 MiB at the census's first look and
   7 MiB at its last, 40 minutes into its run, while it ran tier builds and tests. The l7r-gate of 1.231-1.235 GiB the sampler
   saw at 16:01:49Z-16:11:20Z (58 samples, while runner 671862 lived, 14:12Z-18:52Z) held flat too, but no record says which
   l7r-gate it was: the sample's `top` has no pid. No census look saw an l7r-gate over 200 MB but a `measure task-time` (721 MiB,
   20:33:41Z). The 1.26 GB figure is not the runner as the census saw it; the sampler cannot name it (filed as T209).
6. **The rust-analyzer was not off.** memguard killed it at 16:01:38Z (11:01 local); it was the largest process outside the
   builds again from 16:11:30Z to the sampler's end at 19:32:18Z, 1.58 to 2.18 GiB (1,205 samples), so the LSP plugin restarted
   it within ten minutes. It is gone from 19:53:54Z (the next sampler's first sample) and in no census look. Filed as T208.

## 0. How it was read

- `python3 -I t162-census.py <out> 2700 2` - a live census, a look every 2 s from 19:59:50Z: every `rustc` and `clippy-driver`
  process's tree and profile (its `--out-dir`), whether its environment carries `L7R_BUILD_SLOT_HELD` (set on the cargo a slot's
  holder or the pre-warm starts), and its origin, the first ancestor that names it; every `l7r-gate lane` process's RSS and every
  other `l7r-*` over 200 MB. `python3 -I t162-census-report.py <out> > census.txt` - its tables. The raw looks stayed in the
  scratchpad (`t162-census.jsonl`, 1,022 looks, 19:59:50Z-20:33:53Z; stopped at 34 minutes of the 45 asked).
- `T162_UNTIL=2026-11-29T20:00:00Z python3 -I t162-history.py > history.txt` - the recorded samples: each 10 s sample booked to the
  highest class of `Phase` line open at it - CHECKS (build, test, lint, cover-build, cover-run, stage: under a slot or the small
  lane), PREWARM (step `prewarm`), NONE - with the episodes of rustc under NONE, the highest samples and what was open, and the
  launcher's lead (a handout's `prewarm` pool line to its pre-warm's first `Phase` line).
- `make sampler-report SINCE= UNTIL=` for both windows: `sampler-report-1128.txt`, `sampler-report-1129.txt`.
- Sources under `/diagram/.clones/diagram-backlog/.git`: `l7r-events/samples/mem-samples*.jsonl`, `builder-pool.log`,
  `l7r-events/*.jsonl` (`Phase` lines, NUL bytes dropped, scratch-slot lines left out), `l7r-lane/lane.jsonl` (the tier
  runner's start and stop lines); `~/.claude/memwatch/events/274-276.txt` (memguard's notices).
- Windows: 11-28 = 2026-11-28T00:00Z-29T00:00Z (7,792 samples); 11-29 = 2026-11-29T08:46Z-20:00Z (3,910 samples). GiB is 2^30.
- A cargo call runs at most 22 rustc (its default `-j`, the cores; nothing in the tree sets another). So rustc past 22 x the
  compiling lines open is a LOWER BOUND on rustc no line records - a step that ran two cargo calls at once would hide some.

## 1. The live census (19:59:50Z-20:33:53Z, three code trees, the lane and the tier; `census.txt`)

| origin | rustc-looks | most at once | RSS at once, max GiB | under a slot |
|---|---|---|---|---|
| checks: test (builder checks, rust-test, the tier's) | 347 | 7 | 1.39 | yes |
| pre-warm | 299 | 3 | 1.16 | yes |
| TOOL REBUILD (`l7r-gate.sh`: l7r-gate, l7r-rust) | 235 | 10 | 1.49 | **no** |
| checks: lint | 103 | 3 | 0.76 | yes |
| checks: coverage | 72 | 6 | 1.66 | yes |
| GUARD REBUILD (`l7r-guard.sh`) | 33 | 2 | 0.92 | **no** |

- Unslotted: 268 of 1,089 compiler-looks, 24.6%; 59 of 1,022 looks had an unslotted compile beside a slotted one; the most
  unslotted at once, 10 rustc (20:17:35Z, t270's l7r-gate). A `no` under a slot for a checks origin was a process exiting mid-look
  (tree `?`, one look each), dropped.
- What the tool rebuilds compile: the release-incremental `l7r-gate` - `l7r_shared` (55 looks), `l7r_gate_measure` (27), and
  every gate crate (4 to 11 each). The chains: a builder's make (`bash l7r-gate.sh` under `make`, 140 + 22 looks), the lane's
  make in the check tree (`l7r-gate lane` -> make, 48), `task-add` (20), a hook (`timeout bash l7r-guard.sh`, 32).
- Episodes (tree: start, seconds, most rustc): check tree 4 tool + 2 guard, at 20:08-20:21, after hand-ins at 20:08:06Z and
  20:18:18Z moved it; t270 8 tool + 2 guard, three of them within a minute of its takes at 20:09:42Z and 20:29:05Z; t271 6 tool,
  one (20:30:45Z, 28 s, 9 rustc) after its take at 20:29:31Z.
- The guard's hook process (`l7r-guard.good`) is 0.40-0.42 GiB RSS a call; at most one alive at a look (32 of 1,022 looks).

## 2. The recorded samples (`history.txt`)

Each sample's rustc booked to the highest class of `Phase` line open at it:

| window | class | samples | rustc-samples | share | max rustc | max anon GiB | samples with 12+ rustc |
|---|---|---|---|---|---|---|---|
| 11-28 | checks | 5,885 | 25,956 | 81.2% | 60 | 8.97 | 708 |
| 11-28 | pre-warm only | 698 | 3,585 | 11.2% | 49 | 8.43 | 94 |
| 11-28 | none | 1,209 | 2,417 | 7.6% | 23 | 5.97 | 62 |
| 11-29 | checks | 1,635 | 6,954 | 79.3% | 37 | 8.93 | 171 |
| 11-29 | pre-warm only | 344 | 1,050 | 12.0% | 29 | 7.45 | 20 |
| 11-29 | none | 1,931 | 764 | 8.7% | 19 | 6.63 | 10 |

- The lower bound (rustc past 22 x the compiling lines open): 11-28, 601 samples, 3,298 rustc-samples (10.3% of the day's),
  the largest 32 past at 13:49:00Z (a lone landing lint, the cold hour after the container's rebuild); 11-29, 194 samples, 795
  rustc-samples (9.1%), the largest 19 at 15:08:32Z.
- The census's 24.6% against the samples' 7.6-8.7% NONE: most unslotted compiles run while some slotted line is open, so NONE
  undercounts them; the samples can bound them only from below.
- **11-28 03:59Z** (the task line's sample): 46 rustc at 03:59:48Z, 49 at 03:59:08Z, with one line open, t270's pre-warm of
  `rust/guard/shared` (03:57:54Z-04:01:01Z): 24 to 27 rustc past one cargo. The pool log: t269 03:57:18Z, t270 03:57:19Z, t271
  03:57:19Z, b1 03:57:35Z, each a take and a pre-warm start. b1's pre-warm began 04:01:01Z and t271's 04:02:08Z, 3.4 and 4.8
  minutes after their handouts. No `land-tooling`, coverage or check step was open.
- **11-29's peaks are the slots'**: its twelve highest samples, 8.08-8.93 GiB, each have rustc within 22 x the lines open - a
  builder's coverage build or a landing's beside the tier's build (08:58Z-08:59Z, 16:01Z-16:02Z, 09:35Z-09:36Z), two wide slots.
  What raised them is the floor: anon median 4.04 GiB with no tree held (1,619 samples, `sampler-report-1129.txt`) against 0.84
  on 11-28, the rust-analyzer's 1.6-2.2 GiB in it.
- Episodes of rustc under NONE: 11-28, 171 (85 of 6+ rustc or 30 s+); 11-29, 84 (28), of which 22 came within 10 minutes of a
  take or pre-warm start, 5 after a lane event alone, 1 after nothing. At 4.7 takes a tree-hour a 10-minute window holds a take
  most of the time, so this is weak evidence; the census is the strong one.
- The launcher's lead (handout to the pre-warm's first line): 11-28 n 84, median 54.1 s, 90th 332.0 s; 11-29 n 50, median 44.3 s,
  90th 883.1 s. The tail is most likely the pre-warm waiting for two spare slots rather than the build (inferred, not measured: the wait writes no line).

## 3. What each build is, and whether it takes a slot

| build | started by | slot | Phase line |
|---|---|---|---|
| builder checks, rust-test, crate-checks, the landing's gate, the tier's build and test | `l7r-rust` | a wide slot or the small lane | yes |
| a handout's pre-warm | `make builder-tree`, `l7r-rust prewarm` | a wide slot, taken only where two are free; one crate at a time | `prewarm` |
| `l7r-rust` (the pre-warm's and the checks' launcher) | `l7r-gate.sh rust` when its sources are newer | **none** | none |
| `l7r-gate` and its siblings | `l7r-gate.sh` on any make after the tree's gate or guard sources moved | **none** | none |
| `l7r-guard` | `l7r-guard.sh` on a hook after the guard's sources moved (detached, up to 600 s) | **none** | none |
| the rust-analyzer's own builds | the LSP plugin | **none** | none (off from 19:53:54Z) |

## 4. Not settled

- How much of the unslotted compiling a fifth tree adds is priced from 34 census minutes with three handouts; the samples
  cannot name it. Booking a `Phase` line on each tool build (T207) would let `make sampler-report` say it.
- Which l7r-gate was the 1.2 GiB process (T209).


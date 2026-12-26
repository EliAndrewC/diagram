# 470 T45: each build-slot holder kind's memory peak, against the 2.0 GiB a wide build (measured 2026-12-02)

The question (470 T45, from T42): neither kill burst's recorded compiles ran past the slots, so measure each wide holder kind's
peak against `slot.rs`'s 2.0 GiB a wide build, and the unslotted test runs, before another slot or builder-count change; then the
budget or slot count that keeps the worst coincident sum under memguard's kill point (about 9.3 GiB on the sampler, 470 T40).

**The answer.** One holder kind is far past the budget, and no other is. The lane gate's (and a coverage-repair builder's)
WORKSPACE coverage build - `cover.rs` `build()`, one `cargo test --no-run` over all 29-30 crates at cargo's default `-j` 22 -
adds 3.3 to 4.7 GiB at the median and **4.85 to 5.23 GiB at its peak, 2.4 to 2.6 times the 2.0 GiB a wide slot is budgeted**.
It is live in only 3% of the samples, but in 7 of the 8 samples at or past 9.3 GiB and 16 of the 17 at or past 8.6. Every other
wide holder kind adds 1.2 to 1.9 GiB at its 90th percentile and 1.0 to 2.7 at its maximum. So the slot count is not the lever and
neither is the builder count: the workspace coverage build is. Recommended: it takes BOTH wide slots and runs at `-j 10`, which
prices the worst coincident sum at about 8.8 GiB; the slot count stays at 2 wide and 1 small. Filed (this measurement changes no
source).

## Method

Since 470 T50 the same analysis is `make holder-peaks [FROM= TO=] [AT="FROM TO"]` (`l7r-gate measure holders`), about 3 s where
`holders.py` took a minute. It finds every span beside a holder, where the script looked only 600 spans either side (and, for
the regression, 4,000 s back): rerun over this window on 2026-12-02, the builders' test build's ALONE maximum is 1.57 GiB, not
the 3.33 below - that span had a neighbor past the 600; its NO-WIDE reading, the one the answer reads, is 3.33 either way. The
script stays as the record of what was run.

```
cd /diagram/.clones/diagram-backlog/.git && python3 -I <tree>/dev/measurements/2026-12-02/470-t45-holder-peaks/holders.py \
  l7r-events l7r-events/samples/mem-samples.1.jsonl l7r-events/samples/mem-samples.jsonl 2026-12-01T02:37 2026-12-03 > out.txt
# a moment's samples, each with every span live at it (the kill bursts):
python3 -I holders.py --at 2026-12-02T08:40:40 2026-12-02T08:43:30 l7r-events <samples...> 2026-12-01T02:37 2026-12-03
```

`holders.py` reads every `Phase` line of the event logs (`l7r-events/*.jsonl`) whose step compiles or runs tests - `build`,
`cover-build`, `tool-build`, `prewarm`, `lint`, `test`, `cover-run`, `suite` - and the sampler's rows, one every 10 s, from
2026-12-01T02:37Z to 2026-12-02T10:2xZ: 10,894 samples and 3,939 spans of 20 s or more. The figure read is `shared.used`, the
shared slice's anon plus kernel in GiB, as memguard and the handout line read it (470 T40). Each span is a HOLD:

- **Its start** moves past its own `slot-wait` / `slot-small` wait. A wait's owner is the step of its tree and make that holds it
  inside its span and began last before it. The lane gate's make runs its steps side by side, so a wait inside a long step (the
  coverage build) is usually a later step's. The first draft gave each wait to every step around it, which moved the lane gate's
  08:40:43Z workspace coverage build's start to 08:45:53Z and hid it from the burst; the rule above is the fix.
- **Its slot.** A `build` or `lint` whose `slot-small` line has code 0 took the small lane. Every other build, and every
  `cover-build`, `tool-build` and `prewarm`, took a wide slot. A test run, a coverage run and a hooks suite take none (461 T252,
  T259).
- **What it added**: its span's highest sample less its BASE, the lowest sample in the 30 s before it holds. That is read three
  ways: ALONE (no other span of any kind overlaps it), NO-WIDE (no other wide holder overlaps it; the small lane and unslotted runs
  may), and ANY (an upper bound, every neighbor's growth counted in). NO-WIDE is the reading for the wide slot's 2.0 GiB, since
  the small lane has its own share (1.42 GiB).
- **The cross-check** is an ordinary least-squares fit of every sample's `shared.used` on the count of live spans of each kind:
  the MEAN memory one live span adds, over the whole window, where few spans ran alone.

The samples carry no memory for each process, so a span is tied to memory by time alone. A holder killed mid-run writes no `Phase`
line, so the killed tier's in-flight compile at each kill is invisible here.

## The peaks by holder kind (NO-WIDE; `out.txt` has ALONE and ANY too)

GiB added over the span's base. `n` is the spans with no other wide holder beside them.

| kind | spans | slot | n | p50 | p90 | max | the max's sample (shared GiB, rustc) | mean (OLS) |
|---|---|---|---|---|---|---|---|---|
| **coverage build, workspace (lane gate)** | 22 | wide | 6 | **3.26** | **5.23** | **5.23** | 12-01 19:27:29Z, 9.74, 18 | **2.49** |
| **coverage build, workspace (builder)** | 6 | wide | 4 | **4.68** | **4.85** | **4.85** | 12-01 22:16:51Z, 9.33, 20 | (with the above) |
| tool build, l7r-gate | 214 | wide | 57 | 0.97 | 1.90 | 2.69 | 12-02 01:06:44Z, 6.97, 15 | 0.76 (all tools) |
| tool build, l7r-mode-a | 147 | wide | 33 | 0.59 | 1.32 | 2.46 | 12-01 05:54:02Z, 4.60, 18 | |
| test build (the tier) | 269 | wide 202 / small 67 | 51 | 0.78 | 1.81 | 2.40 | 12-02 08:00:05Z, 7.00, 15 | 0.69 (all test builds) |
| tool build, l7r-guard | 136 | wide | 21 | 0.64 | 1.59 | 2.29 | 12-01 20:09:36Z, 5.92, 3 | |
| pre-warm | 212 | wide | 33 | 0.69 | 1.18 | 1.93 | 12-01 14:09:27Z, 3.63, 1 | 0.20 |
| tool build, l7r-tools (the develop refresh) | 58 | wide | 8 | 0.98 | 1.87 | 1.87 | 12-01 11:15:07Z, 4.82, 17 | |
| coverage build, 1-9 crates (builder) | 130 | wide | 21 | 1.11 | 1.32 | 1.86 | 12-01 11:49:14Z, 4.55, 12 | 0.73 |
| tool build, l7r-rust | 214 | wide | 42 | 0.50 | 1.18 | 1.67 | 12-01 21:24:59Z, 6.29, 3 | |
| coverage build, 1-9 crates (lane gate) | 70 | wide | 15 | 0.49 | 1.46 | 1.53 | 12-01 19:33:04Z, 5.83, 2 | |
| test build (builder) | 898 | wide 617 / small 281 | 155 | 0.74 | 1.44 | 3.33 | 12-01 18:42:11Z, 5.51, 2 | |
| test build (lane gate) | 34 | wide 21 / small 13 | 5 | 0.80 | 1.24 | 1.24 | | |
| test run (unslotted) | 227 | none | 11 | 0.72 | 2.50 | 2.74 | 12-02 01:37:33Z, 6.99, **19** | -0.01 |
| coverage run (unslotted) | 217 | none | 20 | 0.59 | 0.82 | 0.82 | | 0.09 |
| hooks suite (unslotted) | 794 | none | 6 | - | - | 0.87 | | 0.01 |

Notes on the table:

- **The workspace coverage build is the one holder past 2.0 GiB at its median.** ALONE, with nothing else live, the builder's
  reached 4.85 GiB (2026-12-01T22:16:51Z, 261 s, 20 rustc, 9.33 GiB shared) and the lane gate's 4.49 (05:37:01Z, 18 rustc). At
  18 to 20 rustc that is 0.24 to 0.29 GiB a concurrent rustc. 28 ran in the window (22 the lane gate's, 20 of them the whole workspace;
  6 a repair builder's, 4 the whole workspace), taking 22 to 309 s, median about 145 s, about 63 min together.
- **The other wide kinds sit at the budget.** Their 90th percentiles are 1.18 to 1.90 GiB. Their maxima of 2.29 to 2.69 come
  with rustc counts the span cannot account for alone (15 to 18), so a neighbor's growth is in them. One `test build (builder)`
  span reached 3.33 with 2 rustc, which is the base falling under it, not its own build. The 2.0 GiB is right for these kinds.
- **The unslotted test runs add little on the mean.** The OLS coefficient is -0.01 GiB, and coverage runs and hooks suites 0.01 to
  0.09. The test run's 2.74 maximum (01:37:33Z) came with 19 rustc and only that run live: an unrecorded compile beside it, the
  killed tier's (below), not the run.

## The kill bursts, attributed (`holders.py --at`)

- **2026-12-02 08:42:21Z, 9.78 GiB, 20 rustc.** The lane gate's workspace coverage build had held a wide slot since 08:40:43Z
  (30 crates, 309 s: the longest in the window), and t269's measure test build had held the other since 08:41:58Z. The small
  lane held land's lints. Before the coverage build the sample read 5.51 (08:40:45Z). It rose to 7.97 by 08:41:27Z with the
  coverage build and the tier's guard lint beside it, then to 9.78 once t269's build joined. That is T42's reading, now in
  numbers: 2 wide plus 1 small, with the coverage build about 4.3 GiB of the rise.
- **2026-12-01 19:27:29Z, 9.74 GiB, 17 rustc, 3 trees.** The lane gate's workspace coverage build was the ONLY wide holder (+150
  s), with land's single-crate lints in the small lane. The base was 4.51 GiB; the build added 5.23.
- **2026-12-02 01:40:18Z, 9.53 GiB, 22 rustc.** No coverage build. Recorded: b3's guard test build (wide, from 01:39:32Z) and
  the tier's lint of one crate (small). From 01:38:42Z to 01:39:04Z the sampler counts 12 to 19 rustc, and 7.33 to 8.00 GiB, with
  only that one-crate lint recorded (a lint runs 1 to 3 `clippy-driver`, 451 T347). That is a compile no line records. The
  likeliest is the tier's own in-flight work, killed at 01:40:20Z before it could write its line. It is
  unattributed here, as in T40 and T42. Filed (below) so a killed holder is still seen.

Without a coverage build live, the highest sample with its holders recorded is 8.60 GiB (01:39:16Z), then 8.33 (07:49:03Z: two
wide test and tool builds and a lint). With a coverage build live: 7 of the 8 samples at or past 9.3 GiB, 8 of 9 at or past 9.0,
16 of 17 at or past 8.6, and 41 of 48 at or past 8.0.

## The budget, priced

The base under the bursts was 4.48 to 4.51 GiB: T40's idle floor of 2.48, the tier runner's 1.58 to 1.68 resident, and 0.2 to
0.3 a tree held. That leaves 9.3 - 4.5 = 4.8 GiB for compiles. `slot.rs`'s budget assumes 1.4 GiB of sessions, two wide builds at
2.0 and a 7 GiB margin, so its sessions term is about 3.1 GiB under what was measured. Each option's worst coincident sum, at the
measured maxima:

| option | its worst sum, GiB | under 9.3? | cost |
|---|---|---|---|
| today: 2 wide (one the workspace coverage build at 5.23) + small 1.42 | 4.5 + 5.23 + 2.69 + 1.42 = 13.8 (observed 9.78, killed) | no | - |
| the workspace coverage build takes both wide slots, `-j` left at 22 | 4.5 + 5.23 + 1.42 = 11.2 (observed 9.74 with it alone) | no | every other wide holder waits about 63 min per 31 h |
| the workspace coverage build at `-j 6` in one wide slot (about 1.5-1.7) | 4.5 + 1.7 + 2.69 + 1.42 = 10.3 at maxima; 4.5 + 1.7 + 1.90 + 1.42 = 9.5 at the p90 | no | a 22-to-6 cut on a build that ran 145 s at its median |
| **the workspace coverage build takes both wide slots at `-j 10` (about 2.4-2.9)** | **4.5 + 2.9 + 1.42 = 8.8** | **yes** | other wide holders wait about 63 min per 31 h; the build's own `-j` slowdown unmeasured |
| one wide slot for everything | 4.5 + 5.23 + 1.42 = 11.2 (the coverage build still unbounded) | no | halves compile throughput (461 T249: two are CPU-limited) |
| a 1.69 GiB wide budget (fits 2 x W + 1.42 in 4.8) | 8.4 - 9.3 | yes | a `-j` cap on every wide build: the 90th percentiles are 1.18-1.90, so most already fit and the rest pay for the coverage build |

- **Recommended: the workspace coverage build takes both wide slots at `-j 10`.** A cargo call over 10 or more crates is the
  threshold; every workspace build in the window was 10 to 30 crates, and every smaller one stayed under 1.86 GiB. `-j 10` is a GUESS
  from 0.24-0.29 GiB a concurrent rustc, a knob. The fix is checked by rerunning this script after it lands: the workspace build's
  NO-WIDE max under 3.0 GiB, and no sample past 9.3 with one live.
- **The slot count stays at 2 wide and 1 small.** Every other wide kind's 90th percentile fits the 2.0 GiB. With the coverage build
  bounded, the observed worst is 8.60 GiB. The strict sum at every other kind's maximum, 4.5 + 2.69 + 2.46 + 1.42 = 11.1, is past
  9.3, but those maxima were never seen together: the measured base is the term that is wrong. The next lever on it is 470 T43,
  the tier runner's 1.6 GiB resident.
- **The builder count is not the lever.** As T40 found, a held tree adds 0.2-0.3 GiB at the median.

No source is changed here: the brief's STOP POINT forbids it. The levers are filed:

- **470 T48**: the workspace coverage build at weight two and `-j 10`, with `slot.rs`'s budget restated on the measured base;
- **470 T49**: a holder's start written, so a killed holder can be attributed;
- **470 T50**: `holders.py` made a `measure` subcommand, since T48's check reruns it.

## The live census (2026-12-02 10:12:47Z-10:28:32Z, `census.txt`)

`make census SECONDS=2400 EVERY=2` was stopped at 473 looks, once it had caught one workspace coverage build. That build was the
lane gate's, 29 crates, 10:19:29Z-10:21:43Z, 30 compiled. It peaked at 21 rustc at 10:20:30Z, for under 20 s:

- **The census reading.** The cgroup's anon went from 2.2 to 4.51 GiB, and the sampler's `shared.used` from 4.27 to 6.42.
- **What the build added.** About 2.2-2.3 GiB: again over 2.0, but under the 4.5-5.2 of the window's worst. A build of 10 or more
  crates adds 0.5 to 5.2 GiB; only these builds pass 2.0, and every smaller one stayed under 1.86. The table and the Method's
  counts are read from the committed `out.txt`, the rerun that takes this build in.
- **The RSS sum overcounts.** The census's per-process RSS summed to 5.21 GiB over the 21 rustc at that same look, more than the
  container's whole anon (4.51). RSS counts each rustc's shared mappings again, so it is an upper bound and is not used as a
  holder's figure here.
- **The other origins** at their most: a tool rebuild 3.43 GiB RSS over 15 rustc (b1, 118 s), with anon at 3.25 total, and a
  test build 1.87 over 8.

## Files

- `holders.py`: the analysis. `out.txt`: its output over the window, rerun at 10:3xZ.
- `census.txt`: the census's report. The look file is the session scratchpad's `470-t45-census.jsonl` and is not kept.

## What was decided

See the entry "The workspace coverage build is the one holder past the wide slot's budget" in `docs/process-decisions.md`.

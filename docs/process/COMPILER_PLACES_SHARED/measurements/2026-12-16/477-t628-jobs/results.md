# 477 T628: what a fixed -j costs a cold wide build

Measured 2026-12-16 17:03Z-17:28Z by 477 T628's builder in pool tree b2, before the slots' -j was set (the task: "the -j's
cost to a cold wide build measured first"). `jobs.sh 22 3 2 22 3 2` -> `jobs.txt`.

## Method

Each run is one cold test build (`cargo test --no-run --quiet -j <n>`) of `rust/gate/crates/rustc`: the crate, `core`, `tree`,
`l7r_shared` and their outside dependencies, about 50 units, in a fresh target directory under the tree's `rust/target/`,
deleted afterwards. Each run held a WIDE build slot (`build-slot.sh`'s `build_slot_take`), so it ran as a slot holder does
beside the machine's other holders. The machine's other compiles went on as usual, at load 15-29 on 22 cores. A sampler counted
the rustc processes every 0.5 s: those naming the run's target directory, and every rustc on the machine.

## Figures

| -j | wall, s | runs | vs -j 22 |
|---|---|---|---|
| 22 | 90.2, 89.9 | 2 | 1.0 |
| 3 | 194.2, 211.3 | 2 | 2.2-2.4 |
| 2 | 282.5, 280.4 | 2 | 3.1 |

- At -j 22, cargo ran 8 and 16 of the build's own processes at the peak, against 5 at -j 3 and 5 and 2 at -j 2 (the count
  includes build-script runs and cargo's `rustc -vV` probes that name the directory, so it reads above -j).
- The machine's peak rustc during the runs was 8-15 (every tree's compiles).

## What it settled (`rust/gate/crates/rustc/src/rustc/slot/jobs.rs`)

- 477 T621 bounds the pool at about 9 rustc machine-wide. Every wide slot at -j 2 fits it (3 x 2 + 2 = 8), but a cold build
  then takes 1.4 times as long as at -j 3. Every wide slot at -j 3 does not fit (3 x 3 + 2 = 11).
- So the split is: the two counted wide slots at -j 3 (they carry the cold builds: pre-warms, coverage builds, tool builds), the
  room slot, an extra that opens only with memory room, at -j 1, and the small lane at -j 2. That is 2 x 3 + 1 + 2 = 9.
- A cold wide build at -j 3 is about 2.3 times as long as at -j 22. That is the throughput T628 trades for the bound.
- A warm build of a crate or two runs few rustc at once, so it loses less. A warm build was not measured.

## Limits

- Two runs a -j at uncontrolled load (15-29), so these are readings, not a curve. The two -j 3 runs differ by 17 s.
- One crate's dependency tree. The workspace coverage build (29 crates) is wider and may lose more at -j 3. Its time on the
  `cover-build` Phase lines after landing is the figure that would move `L7R_BUILD_JOBS`.
- rustc's own codegen threads take tokens from cargo's jobserver too, so -j bounds threads as well as processes. Some of
  the cost is that, not fewer units at once.

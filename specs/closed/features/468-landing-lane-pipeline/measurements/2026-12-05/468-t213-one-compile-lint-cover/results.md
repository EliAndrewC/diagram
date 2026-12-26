# 468 T213: one compile for lint and coverage (clippy-driver as the coverage build's workspace wrapper)

The GM, 2026-12-05: can the cover step's instrumented test build lint at the same time, with `RUSTC_WORKSPACE_WRAPPER` running
`clippy-driver`, and does that report what `rust lint`'s passes report and cost less than the two run apart?

## Verdict

- **Same findings, but only for the code the cover build compiles.** On the tree as it stands (base 0c8b665810), both name the
  same two reds and nothing else. With a seeded red, the combined build finds the configurations it compiles and misses four kinds
  of code the lint passes reach (table below). A combined build needs the leftover passes beside it.
- **Time: no saving against the lint validation runs now.** On a cold build the lint costs the cover build nothing measurable:
  530 s against 552 s wall, with 4,487 against 4,513 CPU s, inside the runs' own spread. On a warm build (after a touch of
  `core`) it adds 33 s wall and 122 CPU s, because clippy re-lints all 32 crates the cover build recompiles.
  - Against a whole-family lint (every crate, every pass), the combined build plus its leftover passes saves time: 275 s becomes
    192 s warm (-30%), and cold saves most of the lint's 445 s.
  - Against the own-crate lint validation runs now (`lint --own`: after a `core` touch, `core`'s three passes, 1.9-4.7 s warm), it
    costs more CPU: 238 and 193 CPU s in the two warm rounds against the cover build's 82 and 105, plus the own-crate lint's few
    seconds - the combined build lints every crate the change rebuilds, not only the changed ones. The wall time is not settled:
    the two rounds overlap and the warm difference changes sign with the load at each start (r1 combined 102.4 s against cover
    28.1 s, r2 59.5 s against 67.8 s), so the means (about 81 s against about 51 s) are no verdict.
  - **Declined** as a replacement for validation's lint, on the CPU figure. Recorded as a priced lever, not filed.
- **`-D warnings` breaks the cover build.** A red under `-D warnings` stops cargo, so coverage is lost for every crate not yet
  built. The 2026-12-05 run stopped at 374.7 s with exit 101 on `lane`'s reds. A combined build must run with `--cap-lints warn` and
  read the warnings (below).

## Method

- Tree `/diagram/.worktrees/b2` at 0c8b665810. Toolchain: rustc 1.87.0, clippy 0.1.87, cargo-llvm-cov 0.6.16. 22 cores, the
  container's memory.max 10 GiB, the machine shared with the lane (1-minute load 10-41 at run starts, in `runs.txt`).
- `run.sh` runs one variant over a crate group. Each run holds one wide build slot through `scripts/hooks/lib/build-slot.sh`
  (a `Hold` mark, step `measure`) and uses its own target directory under `rust/target/468-t213/`. Runs were one at a time, never
  two workspace builds at once. It reports:
  - **wall:** the run's span;
  - **CPU:** user+sys of the waited children (bash `times`);
  - **peak:** sampled every 0.5 s - the summed VmRSS of the run's process tree (counts shared pages once per process, so an
    over-count) and the summed RssAnon (the anonymous memory, the figure memguard's budget is in). The first cover runs predate
    the RssAnon column.
- **Variants:**
  - `cover` is the cover step's build as `rust/gate/crates/rustc/src/rustc/cover.rs` makes it: `cargo test --no-run --lib --quiet
    --message-format=json-render-diagnostics -p <each>`, with `-j 10` for 10 or more crates. It takes `cargo llvm-cov show-env`'s
    environment, and the coverage flags move from RUSTFLAGS into a `RUSTC_WORKSPACE_WRAPPER` script.
  - `both` and `bothwarn` are the same build, the wrapper `exec clippy-driver "$@" <coverage flags>` and
    `CLIPPY_ARGS=-D warnings --no-deps`. `bothwarn` adds `--cap-lints warn`. In wrapper mode clippy-driver drops cargo's leading
    `rustc`, and with `--no-deps` it lints only primary packages (`CARGO_PRIMARY_PACKAGE`), as the lint's `--no-deps` does.
  - `lint` is `rust lint`'s passes as `rustc/lint.rs` runs them (`--all-targets`, `--all-targets --all-features`, and `--lib` for a
    crate that names itself), each `-- -D warnings --no-deps`, one cargo call a pass. Every pass runs even after a red; the gate's
    lint stops at its first red pass.
  - `rest` is passes 2 and 3 alone.
  - `restmin` is only what the combined build leaves undone: `--lib --bins` for `gate`, `browser` and `embed`; `--bins` for `rustc`;
    `--bins` plus `--all-targets --all-features` for `pool`; `--lib --bins` plus `--all-targets --all-features` for `mode_a`; `--lib`
    for the five crates that name themselves.
- **Group:** the joined cover family (`L7R_COVER_JOINED`'s default): `rust/gate`, its 28 crates, `browser`, `embed`, `mode_a`.
  That is 32 crates, the lane gate's workspace cover build.
- **Cold:** the variant's target directory removed. **Warm:** straight after, a `touch` of `rust/gate/crates/core/src/lib.rs`.
  Cargo then reruns every unit built on `core` (all 32 crates); incremental reuse keeps rustc's own share small.
- **Seeds:** an uncommitted edit, reverted before the hand-in. `findings.sh` lists each diagnostic as `<lint> <file>:<line>` from
  the rendered stderr's clippy link lines, the same lines `lint.rs`'s `named` reads.

## Findings parity

The tree as it stands (base 0c8b665810): both name exactly `format_push_string gate/crates/lane/src/segment/tests.rs:887` and
`semicolon_if_nothing_returned gate/crates/lane/src/runner/run/tests/stream/head.rs:307` (`findings.txt`, `cost-*-cold-1`). The
`--cfg=coverage` build adds no finding of its own.

Seeded (`findings.txt`; seeds in `core`, `tree` and `rustc`'s `main.rs`):

| seed | where the code compiles | lint passes | combined (`bothwarn`) |
|---|---|---|---|
| S1 `needless_return` | every build of `core`'s library | found | found |
| S2 `bool_assert_comparison` | `core`'s `#[cfg(test)]` | found (with the cap; uncapped, the pass stops at the library's red first) | found (with the cap; `-D` stops first) |
| S3 `needless_bool` | `core`, `#[cfg(not(test))]` | found | found - the test binary links the library built plain, through `core`'s self dev-dependency |
| S4 `let_and_return` | `#[cfg(not(coverage))]` | found | **missed** |
| S5 `manual_range_contains` | `#[cfg(not(feature = "testkit"))]` | found (the `--lib` pass) | **missed** - dev-dependencies turn `testkit` on |
| S6 `int_plus_one` | `#[cfg(feature = "testkit")]` | found | found |
| S7 `needless_return` | `tree`'s library | found | found |
| S8 `needless_bool` | `tree`, `#[cfg(not(test))]` | found | found here only because `rustc`, in the group, builds `tree` plain |
| S9 `needless_return` | `rustc`'s binary (`main.rs`) | found | **missed** - `--lib` builds no binary |

What the combined build does not compile, so cannot lint, over the 32-crate group:

- **Binaries:** the six `main.rs` targets (`gate`, `rustc`, `pool`, `browser`, `embed`, `mode_a`).
- **Plain (non-test) libraries:** those of `browser`, `embed`, `gate` and `mode_a`, the four crates nothing in the group builds on.
  The cover build's JSON gives the other 28 a plain library unit.
- **The `testkit`-off build:** the `--lib` pass of the five crates that name themselves (`archive`, `core`, `owed`, `registry`,
  `research`), and `l7r_shared` outside the group.
- **The every-features pass:** `counters` in `pool` and `mode_a`, plus `phases` outside the group.
- **`#[cfg(not(coverage))]` code:** one site, `gate/crates/checks/src/checks/research_pointers/tests.rs:116`.
- In a one-crate cover build (`make crate-checks`), a crate that does not name itself also gets no plain library unit.

## Cost (the 32-crate group)

Two runs a cell where two are given (r1, r2), one where one is given; the task line asked for three. The coordinator cut the third
round at 1 h 50 min, and the third cold cover run was stopped part-way, so it is not counted. With two rounds, a wall comparison
whose rounds overlap is unsettled; the CPU figures agree in both rounds. The per-run lines are in `runs.txt`.

| variant | cold wall s | cold CPU s | cold peak anon / RSS-sum GiB | warm wall s | warm CPU s | warm peak anon / RSS-sum GiB |
|---|---|---|---|---|---|---|
| cover | 528.7, 575.9 (552.3) | 4,453, 4,572 (4,513) | 4.18 (r2) / 5.41, 5.43 | 28.1, 67.8 (48.0) | 82, 105 (94) | 1.62 (r2) / 2.83, 2.71 |
| bothwarn (combined) | 570.6, 489.2 (529.9) | 4,711, 4,264 (4,487) | 4.60, 3.38 / 5.86, 4.66 | 102.4, 59.5 (81.0) | 238, 193 (216) | 1.48, 1.52 / 2.76, 2.87 |
| lint (all passes) | 521.3, 369.2 (445.3) | 675, 525 (600) | 0.83, 0.76 / 2.18, 1.91 | 279.3, 174.1 (226.7) | 199, 169 (184) | 0.58, 0.58 / 0.76, 0.77 |
| rest (passes 2 and 3) | 322.1, 418.8 (370.5) | 524, 536 (530) | 0.85, 0.83 / 1.80, 1.86 | 209.9, 182.2 (196.1) | 148, 123 (135) | 0.58, 0.58 / 0.76, 0.76 |
| restmin (leftover) | not run | - | - | 111.2 (one run, in `rest`'s target dir) | 118 | 0.33 / 0.90 |
| both (`-D`, red) | 374.7 (stopped by the red, exit 101) | 3,403 | 3.16 / 4.48 | 116.6 (exit 101) | 846 | 2.65 / 4.19 |

Means in brackets. Reading:

- **Cold:** cover plus lint apart is 997 s of wall, run one after the other. The combined build is 530 s plus a leftover not
  measured cold, at most `rest`'s 370 s (a superset of it).
- **Warm:** apart is 48 + 227 = 275 s wall and 278 CPU s. Combined is 81 + 111 = 192 s and 334 CPU s: -83 s wall, +56 CPU s.
  The lint's warm figure carries `lane`'s two red passes, 24-28 s each, which run again every time because a red pass keeps no
  result. On a clean base it would be about 50 s lower.
- **Own-crate lint (validation, `lint --own`):** after the `core` touch that is `core`'s three passes, 4.1 + 0.3 + 0.3 s (r1) and
  1.6 + 0.2 + 0.1 s (r2) - `core`'s step lines of the whole-family lint's warm runs (`own-lint-steps.txt`), not a `lint --own`
  run of its own, so they may sit under one. On CPU the combined build costs 238 and 193 s against the cover build's 82 and 105 s
  plus those few seconds, more in both rounds. On wall, cover plus own lint is about 51 s and the combined build about 81 s, plus
  `core`'s leftover `--lib` (0.2 s), but the rounds overlap (r1 102.4 against 28.1 + 4.7 s, r2 59.5 against 67.8 + 1.9 s), so
  the wall comparison is not settled.
- **Memory:** the combined build's peaks sit in the cover build's class (anonymous 3.4-4.6 GiB cold, 1.5 warm). Clippy adds no
  memory class.

## How a lint step would read the build's findings, and what it drops

- The build runs `--cap-lints warn` in the wrapper, so a lint red never fails or cuts the cover build. Its findings are the
  warnings on the build's rendered stderr (`json-render-diagnostics`, as now). Each clippy diagnostic carries
  `= help: for further information visit .../index.html#<lint>`, which `lint.rs`'s `named` already counts. With plain
  `--message-format=json`, each warning is a `compiler-message` whose `message.code.code` is `clippy::<lint>` and whose
  `package_id` names the crate.
- A unit cargo finds fresh replays its cached warnings, so a warm build still names an unchanged crate's reds. Observed:
  `cost-bothwarn-warm-*` named `lane`'s two without recompiling them for a lint of their own.
- The step is red where any warning is a workspace crate's, since `-D warnings` is what the lint asks.
- **Dropped,** each still owing a pass of its own: the binaries, the four top crates' plain libraries, the `testkit`-off `--lib`
  pass, the `counters` every-features pass, and `#[cfg(not(coverage))]` code.
- The plain build's own rustc warnings (`dead_code` for a function only tests call) surface only where that crate's plain library
  is built.

## Files

- `run.sh`: one run of one variant.
- `drive.sh`: the rounds. The scratch path is replaced by `${S}`. Round 1's cover ran under an earlier list that had `both` in
  `bothwarn`'s place (`runs.txt`, the restart line).
- `findings.sh`: a stderr's findings.
- `runs.txt`: every run's result line and the load at its start.
- `findings.txt`: the seeded and clean findings per variant.
- `own-lint-steps.txt`: `core`'s three lint step lines from the whole-family lint's two warm runs, the own-crate lint figures.

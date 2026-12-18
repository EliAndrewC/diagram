# Where l7r_shared and l7r_guard can be split, and what a split buys (494 T16)

Measured 2026-12-18 16:35Z to 17:19Z on a `git archive` of `d6977f7420`, toolchain 1.87.0, the tree's own profile (workspace crates at
`opt-level = 0`, `l7r_guard` and every dependency at 2). No source was changed, so there is no "after" here: every figure for a split
is a PROJECTION, marked so, and the tasks that make the splits measure it.

## Method

- Compile figures: `run.sh <W> <pass>` (all passes in order: `all.sh <W>`), with 477 T664's `wrap.sh` as `RUSTC_WORKSPACE_WRAPPER`: each workspace rustc under
  `/usr/bin/time -v`, its maximum resident set and wall seconds in `rss.tsv`, each pass's wall and load in `runs.txt`. Two samples a pass.
  An edit is a real one: a new statement in the first function of the file named (`builder_queue.rs`; `make_only_hooks.rs`).
  The map crates (`l7r_mode_a`, `l7r_phases`) are left out, `map-work` being off. GB is GiB.
- Module graph: `graph.py` reads each module's lines (test code apart), the paths it names in the crate, and the paths each dependent
  names, from the sources' text. `deps.py` reads the crates' dependencies. `split.py` judges each candidate split on both; its
  output is `split.txt`.
- Rebuilds: the commits since 2026-12-04 that touched a library file (396 for l7r_shared, 290 for l7r_guard) are replayed. A commit
  compiles the pieces it touched and every crate that depends on one, through any path.

## Today

| unit | clean, two samples | after one body edit, two samples |
|---|---|---|
| l7r_shared library | 0.84, 0.84 GB | 0.61, 0.59 GB |
| l7r_shared test harness | 1.45, 1.45 GB; 134, 115 s | 1.04, 1.04 GB; 43, 24 s |
| l7r_guard library | 0.62, 0.61 GB; 153, 134 s | 0.47, 0.49 GB; 59, 50 s |
| l7r_guard test harness | 1.05, 1.09 GB; 376, 337 s | 0.87, 0.85 GB; 51, 63 s |

- A crate's test build after the edit took 54 and 62 s for l7r_shared and 112 and 115 s for l7r_guard, at `-j 1`.
- One body edit of l7r_shared recompiled 36 workspace units (libraries and binaries) in 129 and 102 s at `-j 3`.
- In the first build (318 s, `-j 3`), l7r_shared ran from 62.5 s to 99.7 s. The first crate on it started at 86.4 s, when its metadata was ready.

## The graph of l7r_shared: 76 modules, 107,252 lines

27 modules holding 89,342 lines (83%) form ONE import cycle: the queue, the lane's readers, `checks`, `speckit`, `tree`, `ledger`, `layout`, `log`,
`session`, `event_log_hooks` and `set_down_hooks` among them. No crate boundary can part them as they stand. Most of the edges that
close the cycle are a constant or a small helper. Moving these down opens it (`MOVES` in `split.py` has each):

- constants: `builder_queue::{LOG, FILE, DONE_REFS}`, `policy::MEASUREMENT_TAG`, `policy::on_main::STAGING`, `lane_wake::{FILE, DIR, dir}`
- helpers: `builder_queue::{count, is_task}`, `checks::{now, falsy}`, `checks::reply::py_lines`, `checks::arbiter::{epoch, py_text}`,
  `handover::utc`, `event_log_hooks::{common_git_dir, log_path}`
- small files: `lane_log/kept.rs`, `builder_queue/task_refs.rs`, `pool_hold/soft_cap.rs`
- for the five-way split, the `builder_queue::repairs::Repair` type and `FILE` (its methods name only `builder_pool::Tree` and one constant)

`count` calls `tiers::builders_at`, so it moves as a function that is handed the recorded count, or `builder_pool`'s one caller moves.
`builder_queue` and `set_down_hooks` use each other in earnest (11 and 15 distinct names) and stay in one crate.

## Candidate splits of l7r_shared (projected)

Peaks are 477 T664's opt-0 fit, which gives 1.38 GB for today's harness against 1.45 measured; 477 T740 found a real split 4-10% over it.

| split | largest harness | lines in the largest piece | mean crates compiled a commit |
|---|---|---|---|
| today | 1.38 GB (1.45 measured) | 107k | 32.0 |
| two: base, rest | 1.23 GB | 93k | 32.1 |
| four: base, records, hooks, pool | 0.76 GB | 50k | 27.4 |
| five: base, records, hooks, lane, queue | 0.63 GB | 38k | 27.8 |

The five pieces: base 14.3k lines (0.37 GB), records 38.3k (0.63), hooks 4.2k (0.26), lane 13.9k (0.36), queue 36.5k (0.61). Module lists
are in `split.py`. Four test files name a piece theirs would not build on, and would move or take a dev-dependency.

## l7r_guard: 61 modules, 81,998 lines, no library dependents

Its one cycle is two modules, `finished_run_hooks` and `stall_watchdog_hooks`. It parts by family with no cycle between families: `run_state`
41.0k lines (0.70 GB by the opt-2 fit), `session` 24.0k (0.50), `tree_rules` 10.7k (0.34), and a leaf of 6.4k (`guards()` in its fixed
order, the command line, the suite tools). `session` uses `run_state` in 9 places; `tree_rules` uses neither. 215 of the 290 commits
(74%) touched `session`, which holds 29% of the lines; 171 touched it alone.

## What it shows

1. **A split of l7r_shared is a memory lever, not a rebuild one.** The largest harness falls from 1.45 GB to about 0.63-0.69. The crates a
   commit compiles fall only from 32.0 to 27.8 (13%), because most gate crates use both the records and the queue's side.
2. **Two halves would be the wrong cut.** Base against the rest saves 0.15 GB by the fit and no rebuild at all.
3. **Five pieces beat four.** For one more type moved, the largest peak is 0.13 GB lower, no piece passes 40k lines, and the mean rebuild differs by 0.4 crate.
4. **l7r_guard's split helps the edit loop too.** Most commits touch one family of 24k lines, and today each recompiles all 82k at opt-level 2.
5. **A facade crate would lose the rebuild gain**, small as it is: dependents must name the pieces they use.

## Limits

- The graph is read from text: a path built by a macro or reached through a type's method is not seen. The compiler is the test of each cut.
- Walls were taken beside other builders, at load 24 to 48; the two clean guard harnesses differ by 12%. The peaks agree to 0.04 GB.
- The replay counts crates, not seconds, and gives a moved item's commits to the module it left.
- `l7r_guard` is at opt-level 2 for the Stop budget test (477 T691's r595, `rust/Cargo.toml`). A split must keep every crate that test runs at 2.

## To rerun

`git archive HEAD | tar -x -C <W>/src`, `wrap.sh` beside it, `run.sh <W> warm`, then `all.sh <W>`. For the graph: `graph.py <repo> <repo> <since>
<W>/graph.json`, `deps.py <repo> <W>/deps.json`, `split.py <W>`.

## After 494 T39: the cycle opened

Read 2026-12-18 on T39's tree by `graph.py` and `split.py <W> moved` (its `MOVES` and `REPAIR` emptied), whose output is `split-after-t39.txt`.

| the import graph of l7r_shared | before | after |
|---|---|---|
| modules in the largest cycle | 27 | 3 (`builder_queue`, `set_down_hooks`, `handout`) |
| lines in it | 89,342 | 27,197 |
| cycle among the five pieces, no move assumed | all five | none |

- Three more cycles of two modules each remain, each inside one piece: `builder_pool` and `layout`, `log` and `session`, `lane_hold` and `lane_wake`.
- Two placements differ from the table above. `task_refs` is in the lane piece, not the base: it names `lane_log::own` and
  `speckit::moved`. `wait_for` is in the lane piece, not the queue: `owed_due` (lane) reads it, and it names only the lane and the base.
- Test files still name a piece theirs would not build on (`split-after-t39.txt` counts them by piece). 494 T40 moves them or gives
  them a dev-dependency.
- The projected split is unchanged: the largest harness 0.63 GB, 27.9 crates compiled a commit.

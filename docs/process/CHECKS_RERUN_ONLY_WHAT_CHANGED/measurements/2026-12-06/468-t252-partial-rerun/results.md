# 468 T252: the partial re-run (land-tier-checks fixup-partial), 6 batches, and where a fix-up builder's minutes go

Measured 2026-12-06, 05:50-06:10Z, by 468 T252's builder. This follows 468 T223
(`dev/measurements/2026-12-06/468-t223-partial-rerun/results.md`, lane-218 to lane-221). Its tables are in two files beside this
one. `reruns.txt` is `make fixup-reruns` (468 T251's tool). `builder-split.txt` is the fix-up builders' own time.

## Verdict: 6 of 6 batches. The re-run is not what makes a batch with a fix-up long; the fix-up builder is.

- **The samples.** After lane-221 there were three fix-up batches. lane-223 and lane-224 re-ran. lane-222 had no re-run: its
  fix-up r268 was fixed at 02:57:25Z, and the same second the batch ended because develop's snapshot did not merge clean with
  origin/main (integrate repair r269). That makes 6 re-runs in all at `fixup-partial` with T222 in the runner: lane-218 to 221,
  lane-223 and lane-224. This meets the task line's 6.
- **What bounds the re-run: rust cover in 5 of 6, rust lint in lane-224, hooks-test in none.**
  - lane-223 re-ran in 5.8 min. Cover took 187.2 s, lint 102.1 s, and its one hooks shard 10.6 s.
  - lane-224 re-ran in 7.8 min. Lint took 306.3 s over 8 crates and cover took 298.8 s, a near tie. Its 4 hooks shards took at
    most 18.7 s.
  - Hooks-test kept 69 and 66 suites. Those suites had cost 1,912 and 2,922 suite-seconds at the red attempts, and their longest
    shards took 389 and 774 s there. So the hooks half of the keep is still what holds hooks-test off the bound, as T223 found.
- **Crate checks were kept for the first time.** lane-224's runner (b23fd50636) carried 468 T253's class row for a review red
  (8a6925d9c2). lane-223's runner (6cd519f315) did not. Under that row, cover kept 27 of 35 crates and ran 7, against 34 run in
  T223's batches where shared was touched. Even so, cover's whole time rose to 298.8 s, because its build took 242.9 s of it. With
  shared changed, the 7 crates' instrumented build is the cost, not the count of crates. No later gate went red in a kept crate or
  suite: lane-223's next gate (lane-224) was clean. lane-224's next gate (lane-225) was not yet on the log at 05:55Z.
- **The re-runs over all 6: 4.1, 6.1, 9.8, 6.3, 5.8 and 7.8 min (median 6.2).** The knob stays at `fixup-partial`. What would
  reopen it is a later gate red in a crate or suite that a re-run kept. None has been seen.

## Where the batch's time went (the process reviewer's "a batch with a fix-up still takes 40+ minutes")

From lane.jsonl. The red attempt and the builder overlap, because a fix-up is briefed at the first red, before the attempt ends.

| batch | whole | red attempt | fix-up builder (dispatch to fixed) | after the attempt ended | re-run | landing run |
|---|---|---|---|---|---|---|
| lane-223 | 48.2 min (03:01:40-03:49:53) | 14.3 | 18.0 (03:16:32-03:34:30) | 18.2 | 5.8 | 9.2 |
| lane-224 | 100.2 min (04:08:42-05:48:53) | 20.9 | 81.5 (04:16:13-05:37:44) | 68.0 | 7.8 | 3.0 |

The fix-up builder is the long pole: 18 and 68 min past the red attempt, against re-runs of 5.8 and 7.8 min.

**r273's 81.6 minutes, by make target** (from the builder's transcript and its Phase lines, `builder-split.txt`):

- **`make lint-fix`: 41.1 min over 5 runs.**
  - The first three runs (04:16:52-04:36:26) iterated on measure's two non-machine lints.
  - The reds of rustc, task and shared were appended at 04:20 and 04:28. The builder met them when its first hand-in was refused at
    04:36:32.
  - The fourth run took 6.1 min. The fifth took 15.9 min (04:43:50-04:59:46): this is the coordinator's 14-minute run.
- **`make crate-checks`: 32.1 min over 3 runs.**
  - Run f took 14.1 min. It was red on one shared test.
  - Run g was started with `run_in_background` and was killed by the harness at exactly 10:00 (05:16:18 to 05:26:18.9Z). Its
    tests were already green; it was in shared's cover build.
  - Run h repeated g whole in 8.1 min.
  - The three runs' first step is `lint --fix`, which took 7.4, 6.4 and 6.9 min of them.
- **`make builder-done`: 1.3 min.**
- **Outside any make: 7.1 min.** This is model turns, reads and edits, and 1.7 min idle in a wait that did not see g die.

Clippy, counting the lint-fix runs and crate-checks' lint step together, took 61.8 of the 81.6 min (76%). The host was loaded over
the window: load median 34.6 on 22 cores, 95th percentile 56.9 (`make sampler-report`).

**r270's 18.0 minutes:**

- One `crate-checks` took 13.75 min: lint --fix 5.1, build and test 1.9, cover 4.9, and its slot wait and tool build 1.6.
- A `lint-fix` of the lane crate took 2.5 min.
- The hand-in took 0.5 min, and 1.3 min was outside any make.

## Levers priced and filed

- **T262: `lint --fix` stops re-linting a crate whose strict lint already stands green.** `rust/gate/crates/rustc/src/rustc/lint/fix.rs`
  runs every pass and then the strict lint on every call. It never asks the plain lint's kept key, the key that lets `rust lint`
  say "unchanged". In r273 the builder re-linted crates it had not touched since their last clean `lint --fix`: 14.4 min outside
  run h, plus 6.9 min in h. That is land in runs b, c and e, measure in e and g, and both crates in h. r270 had no such repeat,
  because each of its crates was linted once.
  **GUESS:** about 14 min off a lint-heavy fix-up like r273, and nothing off one like r270.
- **T263: a builder's `run_in_background` make is killed at 10 minutes.** Over 79 headless builder transcripts since 2026-12-04
  there were 2 kills, both of `make crate-checks`. A foreground call that was moved to the background at 600 s ran on to its end:
  r273's e (15.9 min) and f (14.1 min). `common.md` already says checks run in the foreground; nothing refuses the background.
  Measured in r273: 9.9 min lost (run h, plus the idle wait).
- **T264: `measure fixup-builders`.** This reading of a fix-up builder's split was made by hand from the transcript and the event
  log. The brief's rule makes a repeat analysis a `measure` subcommand, so it is filed as one.
- **Not filed, too unpriced:**
  - Running `lint --fix` over its crates side by side. They run one after another, at 1.0 to 5.4 min a crate under the load above.
  - Briefing a fix-up once the red attempt ends rather than at its first red. r273 met its last reds 20 min after it was briefed.
    Waiting would have cost the 13.5 min it started early, so the saving there is unknown.

## Method (commands, units)

- **Re-runs.** `make fixup-reruns SINCE=2026-12-06T02:45:00Z` found 2 (lane-223, lane-224). `make fixup-reruns
  SINCE=2026-12-06T02:00:00Z UNTIL=2026-12-06T02:45:00Z` found lane-222 with no re-run. lane.jsonl lines 10149-10153 show why.
  Each re-run's bound is from its log's `== static: <step> == green <s>` lines and its `hooks-test: ran` line
  (`attempts/lane-22{3,4}.beside-1.fixup-*.log`).
  T253's presence in each runner build was checked with `git merge-base --is-ancestor 8a6925d9c2 <built>`.
- **Batch timeline.** The `batch`, `beside`, `fixup`, `move dispatch`, `fixed`, `run` and `landed` lines of
  `/diagram/.git/l7r-lane/lane.jsonl` for lane-223 and lane-224.
- **Builder split.**
  - The dispatch line's `builder` tree and time led to the transcript
    (`~/.claude/projects/-diagram--worktrees-b4/a0531a2e-...jsonl`; r270's is `-diagram--worktrees-b1/b6e975e5-...jsonl`).
  - Each Bash call's wall time is its tool_use timestamp to its tool_result timestamp. A run moved to the background ends at its
    task notification's `enqueue`, which carries its `<status>`.
  - Make steps come from the `Phase` lines with the transcript's `sid` in `/diagram/.git/l7r-events/468-landing-lane-pipeline.jsonl`
    (r270's also in `470-builder-throughput.jsonl`).
  - Whether a crate changed between lint runs was read from the transcript's edits (sed -i, Edit, python3 rewrites) and their
    paths.
- **Kills.** The `queue-operation` `enqueue` lines with `<status>killed</status>`, over the `*.jsonl` under
  `~/.claude/projects/-diagram--worktrees-b*/` modified since 2026-12-04T00:00Z (79 files). These are headless lane launches only.
  A builder dispatched by the Agent tool keeps its transcript under its session's, so it is not counted.
- **Host.** `make sampler-report SINCE=2026-12-06T04:16:00Z UNTIL=2026-12-06T05:38:00Z`.

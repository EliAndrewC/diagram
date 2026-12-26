# 468 T220: where a runner-started fix-up builder's time goes, by class of red (2026-12-05)

The GM's question: 27 fix-ups on 2026-12-05, median 11.0 min start to hand-in, 346 min in all, against a 1.7 min median to
start - is lint really the cost, or is something else?

**Answer: lint is not the cost.** A lint-only fix-up is cheap: 7 of them, a median of 8.0 builder minutes, 49.7 minutes in all.
The time goes to the 11 batches that were red in lint AND coverage: 208.1 of the 349.6 builder minutes (60%). Within every
class the largest share is the builder's own `make crate-checks` run, which rebuilds coverage each time: 163.3 minutes (47%).
Next come the model's own time (68.9 min, 20%) and the wait before the builder starts (66.1 min, outside the builder's span).

## Method (reads only, no build run)

- **The fix-ups:** the lane log's `fixup` events dated 2026-12-05 (`/diagram/.git/l7r-lane/lane.jsonl`). There are 28. One,
  r218 (lane-168, a `measure` lint), was dispatched by the session and has no runner transcript, so 27 are measured. That
  matches the GM's count.
- **The window:** a fix-up's WHOLE time runs from its `fixup` line to the batch's `fixed` line. TO LAUNCH runs from the
  `fixup` line to the first `owed` line that names an `agent_log` and a `builder` tree (the runner's launch). The SPAN is the
  builder's own time, from its transcript's first entry to its last, summed over every session the repair started.
  - The span's median is 11.0 min and to-launch's median is 1.7 min, the GM's two figures. Its total is 349.6 min against
    the GM's 346.
- **The transcripts:** `~/.claude/projects/-diagram--worktrees-b<n>/<sid>.jsonl`, whose first prompt holds `KIND=fixup` and
  `REPAIR r<n>`. `l7r-lane/agents/*.log` holds only each run's final message, so it gives no times.
- **The class of red:** taken from the brief's `RED:` line, which lists every red the gate showed. The lane's `fixup` line
  keeps only the first red (468 T222), and 11 of the 27 would have been misread as lint-only from it. There are four classes:
  - `lint`: lint only. One also had a prose finding.
  - `lint+coverage`: lint and lines no test reaches. One also had an edge finding.
  - `coverage`: coverage only.
  - `review`: tier review findings (edge or prose) only.
  - No fix-up had a test red: a test red ejects to a `fix` repair builder.
- **The split:** each tool call runs from its `tool_use` entry's timestamp to its `tool_result` entry's. Bash calls are sorted
  by command and by the `make` target the PreToolUse event names (`/diagram/.git/l7r-events/*.jsonl`, keyed by session id):
  - `checks`: `make crate-checks`.
  - `lint-run`: `make lint-fix` or clippy.
  - `test-run`: `make rust-test`.
  - `hand-in`: `make builder-done`.
  - `read`: cat, sed -n, grep, git log/show/diff, and Read or Grep.
  - `edit`: Edit or Write.
  - `(wait)`: a `timeout 170 tail --pid` wait, charged to the run it waits on.
  - `model`: the rest of the span, where no tool was open. This is the model's thinking and writing between calls.
  - Overlapping calls give each moment to the highest-priority class open.
- **Inside each `make`:** the Phase events (`make`/`step`, t0 to t1) of the same sessions.
- **Compiles:** the union of the builder's own Phase spans `build`, `cover-build` and `tool-build`, overlaps counted once. A
  compile runs inside a check or a test run, so it is a share of the span, not a column beside `checks`.
- **Warm or cold tree:** read at the brief from the pool log (`/diagram/.git/builder-pool.log`). The `brief` line's `reuse` is
  `fresh` for all 27, so no fix-up reused a builder. Every take wrote a `prewarm` line. Its builds are the `prewarm` Phase lines
  of that tree from the take on. WARM: all of them ended before the builder's first compile. WARMING: one was still running
  then. NONE: the pre-warm wrote no Phase line.
- **Commands:** `python3 -I dev/measurements/2026-12-05/468-t220-fixup-time/split.py 2026-12-05 - 2026-12-05T22:03:10Z`. The
  third argument keeps the fix-ups before this record's commit, as later ones are in the log now. `-` writes no rows file.
  Its output is `split.txt`, beside this file.

## Figures (minutes, 2026-12-05, 27 runner fix-ups)

| class | n | whole | to launch | span | span median | model | read | lint-run | test-run | checks (+wait) | hand-in |
|---|---|---|---|---|---|---|---|---|---|---|---|
| lint | 7 | 68.3 | 19.0 | 49.7 | 8.0 | 4.5 | 0.8 | 12.2 | 0.0 | 28.2 | 3.0 |
| lint+coverage | 11 | 260.6 | 40.3 | 208.1 | 17.8 | 48.8 | 9.5 | 22.1 | 19.2 | 94.3 | 4.8 |
| coverage | 4 | 47.8 | 5.7 | 42.5 | 10.7 | 7.7 | 2.9 | 3.7 | 3.3 | 20.9 | 2.5 |
| review | 5 | 50.0 | 1.1 | 49.3 | 5.5 | 7.9 | 1.4 | 0.0 | 11.7 | 19.9 | 1.3 |
| **all** | 27 | 426.6 | 66.1 | 349.6 | 11.0 | 68.9 | 14.7 | 38.0 | 34.2 | 163.3 | 11.5 |

- **Small classes:** edits took 1.3 min in all, other shell commands 10.9 and other `make` targets 6.5.
- **Startup:** from the runner's launch to the transcript's first entry took 0.8 min in all, under 2 s a launch. Starting a
  builder costs nothing.
- **Orientation:** from a builder's first entry to its first Edit took 117.6 min in all. This overstates the reading: a lint
  fix made by `make lint-fix` or a shell edit has no Edit, so its whole span is counted. The reading itself is the `read`
  share, 14.7 min (4%).

Inside the checks, by Phase (all classes):

| phase | minutes |
|---|---|
| crate-checks cover-build | 61.1 |
| crate-checks cover-run | 29.2 |
| crate-checks build | 27.9 |
| crate-checks lint | 25.6 |
| crate-checks test | 23.8 |

Coverage's build and run alone are 90.3 min, 26% of every builder minute.

### Compiles, by class and by the tree's pre-warm state (review f277)

| class | n | span | compile | share | warm: n, compile, span | warming: n, compile, span | none: n, compile, span |
|---|---|---|---|---|---|---|---|
| lint | 7 | 49.7 | 18.3 | 37% | 5, 12.4, 38.3 | 2, 5.9, 11.4 | - |
| lint+coverage | 11 | 208.1 | 72.0 | 35% | 6, 37.3, 129.3 | 4, 30.5, 67.5 | 1, 4.2, 11.2 |
| coverage | 4 | 42.5 | 17.4 | 41% | 1, 2.9, 10.9 | 3, 14.5, 31.6 | - |
| review | 5 | 49.3 | 27.8 | 56% | 2, 1.9, 6.3 | 3, 25.9, 43.0 | - |
| **all** | 27 | 349.6 | 135.6 | 39% | 14, 54.6, 184.8 | 12, 76.8, 153.6 | 1, 4.2, 11.2 |

- **Compiling is 39% of the builders' time** (135.6 of 349.6 min). It is the largest part of `checks`, `lint-run` and
  `test-run` above, and the largest part of it is `cover-build` (61.1 min, 45%).
- **A tree still pre-warming costs more.** A fix-up whose tree was still pre-warming at its first compile spent 6.4 min
  compiling (76.8 / 12) against 3.9 min (54.6 / 14) on a warm tree: 50% of its span against 30%. 12 of the 27 started
  compiling while the pre-warm still ran.
- **What no pre-warm covers:** the pre-warm builds the test builds and the lint passes, never the coverage build (`rustc/prewarm.rs`),
  and `cover-build` is the largest compile share. Trees b3, b4 and b5 also kept the same pre-warm base, `454d97c622`, all day
  (8 of the 27 fix-ups), so each of their pre-warms built from that commit again.
- **The lever, not filed here:** warm a fix-up's tree for its coverage build too, since coverage is its job, and start its
  pre-warm early enough to end before the builder's first compile (a pre-warm ends at a real run, after the crate in flight,
  so a WARMING tree leaves the rest to the builder's build). A fix-up's tree cannot file a task (`make task-add` refuses a
  fix-up's held tree, `task_add/held.rs`), so the fix-up's `Decisions:` list names it for the fix-up check to file.

## The three largest shares, and their levers

1. **The builder's checks: 163.3 min, 47% of the span.** Every fix-up's CHECKS line names `make crate-checks`, which runs
   test, lint, format and coverage over each crate. Builders ran it 1 to 5 times each, by the commands naming it in their
   transcripts. r256 started it twice at once, in the background and then in the foreground, at 19:50:34 and 19:50:36.
   - For a **lint-only** fix-up the tests and coverage repeat what the lane already keeps: `dev/audits/fixup-kept-results.md`,
     468 T19, keeps tests and coverage across a lint or format fix-up. The 7 lint-only fix-ups spent 28.2 of their 49.7 min in
     crate-checks, and 23.5 min of that in its build, test, cover-build and cover-run phases.
   - **Filed as 468 T226:** brief a lint-only fix-up `make lint` plus `make format`.
   - For **coverage** reds, the coverage run is the fix-up's own job, so no lever is drawn there.
2. **The model's own time: 68.9 min, 20% of the span.** 48.8 min of it is in the `lint+coverage` class: writing tests for
   unreached lines, plus the review findings that ride in the same fix-up (468 T91).
   - Four fix-ups of that class (r221, r231, r255, r256) took 131 to 171 turns.
   - This is the work a coverage fix-up exists to do. Its root is that a builder's first tier runs no coverage, by the GM's
     ruling of 2026-11-26 (`docs/process-decisions.md`, "Two tiers of checking"). **Not filed:** reopening that is the GM's
     call, and this record is its figure.
3. **The wait before the builder starts: 66.1 min of the 426.6 whole minutes (15%).** It is outside the builder's span. Its
   median is 1.7 min, but 3.8 for the `lint+coverage` class (40.3 min in all) against 0.2 for `review`.
   - The runner starts a fix-up builder only after the attempt ends and its lint head start is made. This is a decision for
     one brief per fix-up (`rust/gate/crates/lane/src/dispatch/builder.rs`, "BEFORE THE GATE ENDS"). Yet reds appended after
     the start already reach the builder (468 T92).
   - **Filed as 468 T227:** start the builder at the gate's early red.

## Found and filed

- **A red appended to a running fix-up stops its builder and starts a fresh one.** On 2026-12-05 this killed 6 sessions:
  r236, r241, r255, r256 twice, and r258. 10.5 builder minutes were thrown away, and each successor read the brief again.
  **Filed as 468 T228.**

## Found and not filed

- **Three fix-ups that bought no landing.** r221, r222 and r225 (lane-169, lane-170 and lane-171) were three lint fix-ups on
  the same carried changes: 69.3 whole minutes, 16% of the day. None of the three batches landed its changes:
  - lane-169 was ended by the round arbiter's ruling `ask:468-lane-169-stopped`.
  - lane-170 and lane-171 ejected and reverted.
  - Not filed: the lane already settled it by that ruling and those ejections.

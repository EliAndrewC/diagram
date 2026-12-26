# 468 T205: the partial re-run (land-tier-checks fixup-partial) on its first fix-up batches

Measured 2026-12-05, 21:15-21:45Z, by 468 T205's builder. The knob went to `fixup-partial` at 18:48Z (commit 7a09cee216).

## Verdict: too few batches for a fair verdict - none yet exercised the partial reach rule

Since the knob moved, four batches had a fix-up. Only two (lane-215, lane-216) kept anything, and what they kept came from the
class table's lint row (which `full` keeps too), not from the reach rule 468 T203 added. They got there through a defect: the keep
reads only the batch's first red (filed T222). The time saved by the partial re-run is still unmeasured. T223 measures it again
once 6 or more batches have run at `fixup-partial` with T222 fixed.

| batch | runner build (T203 / f261 fix in it) | reds the fix-up answered | fix-up's files | re-run on the fix-up's commit | kept (rust-checks / guard suites) | guard suites run | next gate red in a kept crate or suite? |
|---|---|---|---|---|---|---|---|
| lane-213 | 2023307fa5 (no / no) | lint, lint | - | run 1: 6.1 min | 0 / 0 | 35 | n/a, nothing kept (the knob was set, its reader not yet built) |
| lane-214 | 0b758ac4f1 (yes / no) | lint; appended cover-run x2, lint, f261 redo | 18 files: the Makefile, tests/hooks/hookrun.sh, the lane, rustc and task crates | beside 1: 3.4 min, then landing run 1.4 min | 0 / 0 | 37 | n/a, nothing kept (the commit reaches everything) |
| lane-215 | 22442db5ce (yes / yes) | lint; appended cover-run, f262 redo, f263 scope | 10 files: the lane and tree crates, rust/gate/CLAUDE.md | beside 1: 4.5 min, then landing run 1.1 min | 15 cover / 0 | 36 | no: the next gate (lane-216's first attempt) was red only in rust/gate/crates/lane lint, which lane-215 did not keep |
| lane-216 | d195b1d882 (yes / yes) | lint; appended f265 prose | 3 files: 2 lane test files, a tasks.md | beside 1: 2.1 min, then landing run 1.9 min (red: the push's hooks stamp) | 3 cover / 35 | 0 | no crate or suite red; lane-216-3 re-ran the kept cover (checks 5.1 s, task 28.4 s, lane 58.0 s) and 37 suites, all green. Its landing run went red because of the keep itself (below) |

`full` before the knob, the same day, as the task line's baseline: the re-run on the fix-up's commit for the 15 fix-ups whose first
red was lint took a median 3.7 min (1.3 to 11.9). All 19 lint or cover-run fix-ups: a median 5.2 min. Every one logged 0
`kept across fix-up` lines and ran 0 to 140 guard suites (`reruns.txt`): most 35 to 70, lane-168 and lane-171 0 and lane-170
140. lane-196-1 took 7.9 min, kept 0 and ran 36 suites, as the task line says.
WHY ZERO: until 468 T203 the gate beside a snapshot batch's review marked no green (`told`'s doc in `fixup/across.rs`), so no fix-up
kept anything at any knob value. 468 T203 changed that for `full` as well. So a comparison with the morning's batches mixes two
changes: greens now marked, and the reach rule.

## What each batch shows

- **lane-213**: the runner's build (2023307fa5, started 18:28:02Z) predates 468 T203's code (40713d3ab9; `git merge-base
  --is-ancestor`), so its re-run was effectively at `full`. Not a sample.
- **lane-214**: built with T203 but not its review fix f261 (66608815f9, which was this batch's own fix-up). The fix-up changed the
  Makefile and `tests/hooks/hookrun.sh`, which select every guard suite and reach every crate, so 0 kept is correct and the
  batch says nothing about the saving.
- **lane-215**: kept cover on 15 crates. One of them, rust/gate/crates/tree, is a crate the fix-up changed (`tree/src/stamp.rs`,
  `stamp/tests.rs`). The reach rule re-runs a touched crate, and the class table keeps nothing for the appended `redo` and `scope`
  reds. The keep came from `kept` reading `units` from the batch's `fixup` line, which holds only the first red (`lint`), so the
  lint row (test, test-counters, cover and hooks everywhere) applied. Filed as T222. The backstop held: tree's cover ran green at
  lane-216-2 (1.6 s) and lane-216-3 (0.9 s).
- **lane-216**: kept 35 of 39 guard suites and cover on 3 crates, again by the lint row through the first-red read (the appended
  `prose` red keeps nothing at `full`). The re-run itself was the day's second-fastest (2.1 min). Its landing run, which also
  kept the 35 suites, wrote no hooks stamp, so `make land`'s push refused ("hooks: the last green gate ran against DIFFERENT code").
  The lane read that red as a change's fault, bisected, and ejected 468 T210 (068f7e80e9, repair r259). That cost 4.2 + 7.6 =
  11.8 more gate minutes and a repair builder. Mended on staging by c93861f36a (r259: hooks-test stamps the hooks area beside
  suites kept across a fix-up), which is in the runner's build fb59ba506d since 21:14:10Z. The misattributed ejection is filed as
  468 T218.

## Levers priced

- **T222** (bugfix): read a fix-up's units as it answered them, first and appended. 14 of the day's 22 lint or cover fix-ups had
  appended reds, so the first-red read decides most keeps. Its cost: a check over changed code unrun before the push (lane-215's
  tree cover). The next landing's gate stays the backstop.
- **T223** (measure again): what the reach rule saves is still unmeasured. A GUESS for the ceiling: hooks-test takes a median
  119 s a full gate (468 T208's line), and the reach rule keeps the suites a fix-up's paths do not select whatever its reds'
  classes. Taking the lint row as the case where the rule matters (14 of 22 lint or cover fix-ups that day had appended reds of another class), the ceiling is
  roughly 2 min on each such re-run, up to ~30 min/day at 2026-12-05's rate. An upper bound to test, not a finding.
- **T224** (bugfix): a fix-up's re-run beside its review writes over the red attempt's log at the same path. lane-214, 215 and
  216's `beside-1.log` hold only the re-run, so the red attempt's suites run, crates covered and reds could not be read here.

## Method (commands, units)

- Source data: `/diagram/.git/l7r-lane/lane.jsonl` (the `fixup`, `fixed`, `beside`, `run`, `landed`, `start` lines and the
  `owed` lines' `appended`), and the attempt logs `/diagram/.git/l7r-lane/attempts/<batch>[.beside]-<n>.log` the `beside` and
  `run` lines name.
- The re-run's minutes are the `minutes` of the `beside` line whose `head` is the `fixed` line's commit, else of the first `run`
  after the `fixed` line. Wall minutes from `fixed` to `landed` are in `reruns.txt`. They include the fix-up check's review wait,
  so they are not compared here.
- Kept lines: `grep -c "kept across fix-up"` per log, split by prefix `rust-checks:` or `hooks-test:`. Suites run: the first
  `hooks-test: <N> guard suites green` line. Cover crates run: distinct `rust-checks: cover report <crate>` lines.
- Runner builds: the `start` lines' `built`, and `git merge-base --is-ancestor 40713d3ab9 <built>` (T203) and `66608815f9
  <built>` (f261).
- Fix-ups' files: `git show --stat <fixed commit>`. The keep rule: `rust/gate/crates/lane/src/runner/run/fixup/across.rs`
  (`kept`, `keeps`, `partial`, `told`) and `fixup.rs` (`asked`).
- `reruns.txt` is the table of every 2026-12-05 batch with a fix-up, written by a one-off reader over the two sources above
  (`468-t205-rerun.py` in the session scratchpad, not kept). The repeat reading becomes a `measure` subcommand under T223.
  Columns: batch, the first fixup line's red classes, attempts after the fix (b = beside, r = run, minutes), re-run gate minutes
  summed (lane-216's includes its bisection runs 2 and 3), fixed-to-landed wall minutes, suites run, hooks kept, cover crates run,
  rust-checks kept, the first red landing run.

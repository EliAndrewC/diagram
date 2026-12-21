# Implementation Plan: feature 497

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t04.md`
- `plan/03-t06-to-t09.md`
- `plan/04-t10.md`
- `plan/05-t13-to-t15.md`
- `plan/06-t16-to-t17.md`
- `plan/07-t18-to-t21.md`
- `plan/08-t23-to-t26.md`
- `plan/09-t27-to-t34.md`
- `plan/10-t35.md`
- `plan/11-t36-to-t33.md`
- `plan/13-t41-to-t44.md`
- `plan/14-t39-to-t45.md`
- `plan/15-t46-to-t48.md`
- `plan/16-t52-to-t53.md`
- `plan/17-t54-to-t50.md`
- `plan/18-t55-to-t58.md`
- `plan/19-t60-to-t09.md`
- `plan/20-t56-to-t64.md`
- `plan/21-t65-to-t67.md`
- `plan/22-t68-to-t71.md`
- `plan/23-t72-to-t73.md`
- `plan/24-t75-to-t78.md`
- `plan/25-t79-to-t80.md`
- `plan/28-t87-to-t88.md`
- `plan/30-t92-to-t94.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T98 to T98 moved to plan-done.md, 2026-12-20 (feature 375 FR-044) -->
### T97 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T97 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (docs/process/feature-work/part-2.md)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T97 Filing checklist (in place of the plan review)

1. **Every figure the line names.** minutes each refresh of develop on the critical slot took, its median, worst and sum, and how many other builds ran beside the worst
2. **The population and the share sampled.** every Hold line of slot critical naming develop's refresh in ~/.cache/l7r-build-slots/holds*.jsonl over two days, joined to its tool-build Phase line named l7r-tools
3. **What it must run before.** 22 of 27 joined in the two days to 2026-12-20T11:45Z: median 1.0, worst 13.2, second 5.9, 42 in all
4. **What is left and where filed.** <`Nothing left.`, or each part left and its open task, `filed as T<m>`>

### T95 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T95 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (docs/process/feature-work/part-2.md)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T99 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T99 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (docs/process/feature-work/part-2.md)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>


<!-- plan-archive: T85 to T92 moved to plan-done.md, 2026-12-20 (feature 375 FR-044) -->

### T26 (the crate-split scripts copied from task to task: 494 T16, T40 and T41, 461 T211's rule that a measurement's script becomes a tool)

- **Approach**: one subcommand, `l7r-gate measure crate-split` in `measure_lane` (`crate_split.rs`, `crate_split/build.rs`,
  `crate_split/replay.rs`), with three make targets, in place of `wrap.sh`, `run.sh`, `drive.sh` and `replay.py`
  (`docs/records/measurements/2026-12-19/494-t41-after-split/`):
  - `build` (`make crate-split-build`): the tree at `REV` checked out into `WORK/src` through an index of its own (the repository's
    index and working tree untouched), then `cargo test --no-run` of the crates pass by pass - `warm` at `-j 3`, `clean1` and
    `clean2` at `-j 1` (incremental directories removed, library roots touched), and for each `EDITS` file two passes after a body
    edit at `-j 1` - each workspace rustc's peak memory and wall logged by GNU time as cargo's `RUSTC_WORKSPACE_WRAPPER` (a
    two-line `sh` wrapper the command writes; the parsing `wrap.sh` did is `row` in Rust), each pass's wall and load to
    `runs.txt`, the table printed at the end. A pass done is written to `WORK/done` and not run again, which is what `drive.sh`'s
    loop gave: a run cut off goes on from its first pass not done.
  - `report` (`make crate-split-report`): that table again from the logs.
  - `replay` (`make crate-split-replay`): `replay.py` generalized - a touched file's crate is the one holding the deepest part
    of its module path at `LAYOUT` (`replay.py` looked up `guards/<module>` in the three families' `guards/` alone), ties and
    paths no crate holds the leaf's; a commit compiles those crates and every crate built on them through the manifests'
    `[dependencies]` at `LAYOUT`; lines are `git grep -c ''` at `LAYOUT`, never a working tree.
- Two departures from the scripts, each a fault they had: `run.sh`'s perl edit needed a newline before the function, so it
  missed one on a file's first line (the edit now matches at any line start); and a `tar` of `git archive` refused the
  tree's symlinks' modes (`tests/hooks/*.sh`, observed 2026-12-20 on the first run), so the copy is a checkout instead.
- Tested on scratch repositories: a two-crate cargo workspace built end to end with the real cargo and GNU time (every pass,
  the edit counted twice, a second run building nothing, a broken crate's failure and its log's tail, a file with no function,
  a bad revision); and a six-commit history split at its last commit, each figure of the replay worked by hand.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: a measurement tool, no map or pool sheet | - | - | - | - |

### T26 Approach (checklist part A)

1. **The goal, in the world.** A crate split's figures - the harnesses' peak memory clean and after an edit, the test build's
   seconds, the share of code a commit compiles - got by one `make` command each, not a fourth copy of the scripts.
2. **The constraints.** The task line: one Rust subcommand of `l7r-gate measure`, tested on a scratch workspace, giving the
   figures of 494 T41's `results.md` again on the same commit; new Rust owes 100% line coverage from its own tests.
3. **Where each comes from.** G: the task line (461 T211's rule). O: 494 T41's `results.md`, `replay.txt`, `rss.tsv`, `runs.txt`.
4. **Do they describe the world here?** Both runs are on `a581587520`, 494 T41's commit, measured 2026-12-20 (the two commands below), T41's log range staging's `c3cfdc79ea`:
   - the replay, measured 2026-12-20 (`make crate-split-replay REV=c3cfdc79ea LAYOUT=a581587520 SINCE=2026-12-04 OLD=rust/guard/src
     CRATES="rust/guard/run_state rust/guard/session rust/guard/tree_rules rust/guard"`), gives 300 commits, session 220, run_state 83,
     tree_rules 52, the leaf 32, a mean of 2.33 crates and 50%, the leaf's paths the same 17 with the same counts, each as `replay.txt` has it
   - its lines, measured 2026-12-20 (the same command), are 84,544 whole and 42,665 a commit against `replay.txt`'s 84,211 and 42,399, because `replay.py` read T41's working tree as it stood before its commit: run on a checkout of `a581587520`, measured 2026-12-20 (`python3 -I replay.py <checkout> 2026-12-04 c3cfdc79ea`), it prints 84,544 and 42,665 too
   - the build, measured 2026-12-20 22:57Z to 23:24Z (`make crate-split-build WORK=/tmp/497-t26-build REV=a581587520 TOOLCHAIN=1.87.0 CRATES="l7r_guard l7r_guard_run_state l7r_guard_session l7r_guard_tree_rules" EDITS="guardt=guard/run_state/src/guards/make_only_hooks.rs sessiont=guard/session/src/guards/pool_idle_hooks.rs"`, beside other builders, load 19 to 92), gives these GiB peaks and seconds, two passes each, against T41's:

     | | here | T41 |
     |---|---|---|
     | run_state library, test harness | 0.43, 0.43; 0.65, 0.65 | 0.43, 0.43; 0.66, 0.65 |
     | session library, test harness | 0.33, 0.33; 0.52, 0.53 | 0.33, 0.32; 0.51, 0.52 |
     | tree_rules library, test harness | 0.25, 0.24; 0.32, 0.33 | 0.24, 0.24; 0.32, 0.32 |
     | the leaf's library, test harness | 0.25, 0.25; 0.30, 0.31 | 0.25, 0.25; 0.30, 0.30 |
     | after the run_state edit: its library, harness | 0.35, 0.34; 0.54, 0.54 | 0.36, 0.35; 0.54, 0.50 |
     | after the session edit: its library, harness | 0.25, 0.24; 0.39, 0.39 | 0.24, 0.24; 0.39, 0.38 |
     | the test build after the run_state edit, s | 61.6, 60.0 | 113, 71 |
     | after the session edit, s | 20.8, 27.0 | 26, 25 |

   - every peak is within 0.04 GiB of T41's, most equal, measured 2026-12-20 (the table above), and the walls follow load (T41's own Limits), the run_state edit's here at load 19 to 26 against T41's 36 to 66, measured 2026-12-20 (`runs.txt`)
5. **The order.** No task waits on it; it stands beside `measure`'s other promoted scripts.
6. **The exits.** Green: the replay's and the build's figures given again on `a581587520`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The two runs of item 4, measured 2026-12-20 (the commands there), and `make builder-checks` green over `measure_lane`, `measure` and the gate, observed 2026-12-20, method: its run in this tree.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The perl edit's miss and the archive's refusal above are faults of the scripts, fixed in the command
    that replaces them; no map or check moves.

**Found and left?** none.

**Performance work?** yes - a measurement tool for where the builders' compile memory and time go (451 FR-013); no engine speed.

**Decided by a measurement?** no - the figures re-measure 494 T41's; nothing is adopted or declined.


### T92 repair r674 (lane-628's candidate held T92 out and kept a file of its new crate: every cargo call refused, a red naming no unit)

- **The cause.** lane-628's recheck ejected T92 (`e669a92ae9`, the crate split) and held it out (`held-out` line at 20:49:22Z). The hold-out
  then picked the next chain commit, `6fe654eb50` (fix-up r670 merged into `staging` on T92), as what it changes against its first
  parent, onto T92's parent. The pick went through: git's rename detection laid r670's edits on the old `land/` paths, and the one file
  r670 added there went in at its new path, `land_filing/src/fast_track/spec_files/rolled_parts/tests.rs`, alone in a directory with no
  `Cargo.toml`. Attempt 24 (`lane-628-24.log`) built that candidate (`da4e5d3715`, its tree `e98f0d1d0a` in the `run` line's
  `content`): cargo refused the workspace's `gate/crates/*` member, a red that names no unit. `develop` itself is not red here: its tree
  holds the whole crate (`land_filing/Cargo.toml` at `6fe654eb50`, `develop`, `staging`), and check-3430's probe of `develop` was green.
- **The mend** (`lane_batch/src/run/snapshot/out/rests.rs`, read in `out.rs`'s `hold_out`): what the held changes made - each path one
  added and each directory it made, from its own diff without renames - is read before any pick, and a chain commit whose change touches
  one of them is BUILT ON the held change and leaves with it, as a stopped pick's does. The batch's own fix-up and reverts are never
  built on (468 T176), so the rule leaves them to the pick and hunk carry.
- **Left**: the fix-up's own pick can lay a file under such a directory the same way (Found and left, below:
  499 T59).
- **Tests**: `out/tests.rs` `a_commit_touching_what_a_held_change_made_rests_on_it` (a file added into the held change's new directory,
  an edit to a path it added, a file beside, an empty hold); `run/tests/snapshot/held_out.rs`
  `a_change_adding_into_a_directory_a_held_change_made_leaves_with_it` (the lane's whole step: T03 adds `n/T03.txt` into T02's new
  `n/`, T02 held by its filing row, T03 named built on it, T01 and T04 landed).

### T92 Approach (checklist part A)

1. **The goal, in the world.** A snapshot batch that holds a change out never builds a candidate holding part of that change's new
   paths, so its gate reads the batch's own reds, and the snapshot batches form again.
2. **The constraints.** 468 T164, T176 (a hold-out lands every change its hold does not touch; the batch's own commits never built on);
   497 T62 (a merge picked against its first parent); no guard weakened.
3. **Where each comes from.** O: `/diagram/.git/l7r-lane/attempts/lane-628-24.log`; the lane's log `lane.jsonl` (`held-out` at
   20:49:22Z, `run` n 24 at 23:59:42Z); `git diff --no-renames e669a92ae9 6fe654eb50`, read 2026-12-20.
4. **Do they describe the world here?** Yes: `git ls-tree` of `da4e5d3715` holds one file under `land_filing/`, measured 2026-12-20 (git ls-tree -r), and its tree is the one
   attempt 24 ran, measured 2026-12-20 (git rev-parse da4e5d3715^{tree} against the run line's content).
5. **The order.** On `staging`'s tip; before the next snapshot batch forms, which waits for this repair.
6. **The exits.** Green: `make builder-checks CRATE="rust/gate/crates/lane_batch"`, its tests and the crates built on it. Red: what
   failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Observed 2026-12-21, method: `make builder-checks CRATE="rust/gate/crates/lane_batch"` in this tree: test clean
   on `lane_batch` and the 3 crates built on it, check clean.
10. **Before moving a constant.** n/a: none moves.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The finding it breaks: lane-628's attempt 24 red, seen in its log and the lane's log, so no red-first is owed.

**Found and left?** Not fixed here: the batch's fix-up is never built on (468 T176), so its pick or hunk carry under a held change's new directory needs its own reading of what to take. Filed as 499 T59; lands before 499 T28.

**Performance work?** no

**Decided by a measurement?** no

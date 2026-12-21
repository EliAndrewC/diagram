# Implementation Plan: feature 497

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t04.md`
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
- `plan/31-t97-to-t99.md`
- `plan/32-t26.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T92 to T92 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->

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

### T26 repair r673 (snapshot check-3429 red in rust-changed and hooks-changed for T26; check-3430 red in `rustc` test for 490 T49; check-3436 red in hooks l7r-gate.sh for 499 T55)

- **check-3429, T26's reds**, each the gate's own words: `checks::measurement_doc`'s real-tree test named the `crate-split-*`
  targets and `crate_split.rs` missing from the measurement doc; `make-only-hooks.sh` refused `Makefile:655: $(OLD)` (a
  free-text variable, `OLD` in `FREE_TEXT`, reaching the shell); `rust-tooling` named `make crate-split-build` in no row.
  Mended: a **Splitting a crate** table in `docs/process/measurement/part-4.md` naming each target and file the test named,
  `"$$OLD"` in `crate-split-replay`'s recipe, and `make crate-split-build` added to the make-only guard's row's keys in
  `docs/guidance/engine/rust-tooling.md` (its recipe runs the gate, which the make-only guard holds to make), observed
  2026-12-20, method: check-3429's log read against the tree. Checked: `make rust-test CRATE=rust/gate/crates/checks
  ONLY="checks::measurement_doc::"` green, 17 ran, observed 2026-12-20, method: its output.
- **check-3430, 490 T49's red** (`rustc::tests::ninth::a_short_build_starts_on_the_ninth_with_all_eight_held_and_no_other_build_does`,
  `left: 7 right: 8` in the helper `eight`, observed 2026-12-20, method: check-3430's log): T49 changed comments of
  `prewarm.rs` alone, so the red is the test's, not T49's. Seen happen in that log, so no run on the old code first. The
  cause: `comes_to` probes each token by taking and dropping its flock; a child another test of the same binary forks in that
  moment carries the probe's open file, and so the lock, until its exec, and `eight`, taking each free token in one look,
  came up one short.
- Mended: `eight` takes what is free at each look till it holds every token, bounded by the file's own `comes_to` wait (5 s,
  a look each 5 ms, GUESS: the tests' existing bound for a token let go), naming the count on a red. Its test
  `the_eight_are_all_held_once_a_lingering_lock_on_one_is_let_go` holds one token on another open file and lets it go after a
  pause (50 ms, GUESS: well inside the bound), a case one look misses. `make builder-checks CRATE="rust/gate/crates/rustc"`
  green, 465 tests, observed 2026-12-20, method: its output.
- **The third builder (tree b1, 2026-12-21)**: the second's work never handed in (its hand-in refused, task/497-T26 standing at the
  eject revert 5b8cb41753) and was kept at `a01ace9bfa`; that commit's code and docs are applied here again, its old ticks and
  archive moves left out (they conflict with the archive as it stands, and the hand-in ticks the tasks itself), and
  `docs/generated/make-targets.html` written again by `make docs`. Two conflicts, each both sides kept: `measure.rs`'s usage line
  names `prompt-head` (landed since) and `crate-split`; `l7r-gate.sh`'s Phase call keeps 499 T56's pre-warm skip and passes 499
  T55's `BUILD_SLOT_CARGO_JSON`.
- **check-3436, 499 T55's red** (joined to r673): `test-l7r-gate.12.sh`'s three rust-compiles cases wanted the Phase line
  without `--tokens-lent`, and T55 gives every `build_slot_phase` caller the drop's count, the check's hold as well (its plan's
  own Found and left: the other callers get `tokens_lent`), observed 2026-12-21, method: check-3436's kept log
  (`l7r-hooks-failed/...l7r-gate.sh.12...log`), seen happen there, so no run on the old code first. Mended: the line keeps the
  flag, its count read as `n`, because how many tokens the broker took before the stand-in cargo ended is the scheduler's: the
  gate's run read 1, this tree's first run 2, observed 2026-12-21, method: the shard run here. Shards 5, 12 and 13 of
  `test-l7r-gate` pass (12 twice), and `make builder-checks` over `measure_lane`, `measure`, `rustc` and `measure_session` is
  green, observed 2026-12-21, method: their runs in this tree.
- **The fourth builder (tree b1, 2026-12-21, batch check-3429's five ejected commits)**: the lane handed out 7cc90a2670
  (497 T26), 210476751d (490 T49), d261d1567f (repair r674), 1c570fc4a0 (499 T55) and 5ef3bb5c59 (497 T59), stacked here by
  `make carry-stacked` on staging's 0226ead86a, each commit's own ticks kept, observed 2026-12-21, method: the brief and the
  carries' output. Conflicts resolved, both sides kept:
  `measure.rs`'s usage line (`prompt-head` and `crate-split`), `l7r-gate.sh`'s Phase call and `build-slot.sh`'s broker locals
  (499 T56's pre-warm skip and T57's `gate`/`want` with T55's cargo JSON and `peak`), 499's `tasks.md` (T55's box ticked,
  staging's later boxes kept), the ledger and 499's plan-review record (staging's side, which held every row). The third
  builder's mends above (measurement doc, `"$$OLD"`, the rust-tooling key, shard 12's `n`) laid over them. The `ninth.rs` mend
  is NOT carried: staging already holds r677's mend of the same red (check-3460, `eight` waiting each token up to 5 s), so the
  test file stands as staging has it, observed 2026-12-21, method: `git diff` of the saved patch's file against the tree. Two spec-lint findings the stacking left (observed 2026-12-21, method: `make task-add`'s spec-lint run) mended: 497 T59's open box beside its ticked
  copy (the eject's revert re-added it to `tasks/05-t44-to-t69.md`, the tick archived it) and its plan section beside its
  archived copy, both removed from the open files; 499 T62's plan stub laid into `plan.md` beside its written section in
  `plan/23-t62-to-t64.md`, removed. Seen happen in check-3429's log and the carries' output, so no run on the old code first.
- **The stacked work's own reds, this builder's first `make builder-checks`** (observed 2026-12-21, method: its output, seen
  happen there, so no run on the old code first): (1) `lane_batch` did not compile: r674's test in `run/snapshot/out/tests.rs`
  called `repo` and `made`, which staging's 491 T20 took out of that file when it moved out's git-calling tests to
  `out/tests/e2e.rs`; the test moved there beside 491 T20's, its `made` a helper of that file. (2) `checks::research_pointers`'
  real-tree test refused 497 T59's `claims_owed/tests.rs` naming `research/questions/0027-dike.html`, no such page; the test
  reads no page (its value is a key in a scratch fixture), so it names a real one, `0018-dike-ponds-...`. (3)
  `rustc::tests::prewarm_tool::a_launcher_still_building_when_the_ceiling_passes_says_its_time_past_it` (staging's r677 test) red
  under load, green alone: `go` was timed from before the run's thread was spawned with a 100 ms margin, so a run starting later
  than that saw its launcher end inside its 5 s ceiling (observed 2026-12-21, method: the red run's output, `is fresh (4.9 s)`);
  `go` is now timed from the launcher seen asked, always after the run's start. `make builder-checks` over the nine crates changed green (`rustc`, `checks`, `lane_batch`, `claims`, `land_hand_in`,
  `lane`, `measure`, `measure_lane`, `measure_session`), observed 2026-12-21, method: its output.
- Found and left: a repair's task branch left at the lane's eject commit, which refused r673's second hand-in. Not fixed here: the
  lane's hand-in crates, outside this repair's files; its first filing (499 T61) was in the parked commit alone and lost with it,
  its second (499 T70) in the third builder's uncommitted tree. Filed as 499 T77; lands before 499 T67.
- Decisions: staging's `ninth.rs` kept over the third builder's mend (the same red, mended first by r677); the pointer test answered by a real page's name, not a new fixtures exemption (the checks crate unchanged); `prewarm_tool`'s `go` timed from the launcher seen asked, not a wider margin (a margin is a guess under load); the bound reuses `comes_to`'s rather than a new knob; the rust-compiles line keeps `tokens_lent` (T55's rule for every
  caller) and its test reads the count as `n`, not a pinned figure; no guard message changed, so no `make guard-messages`.

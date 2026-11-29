# 461-landing-lane - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-11-27 -->
### T02 (D12's other figures, the night's concurrency and the likeness test, completing phase 0's baseline)

- **Approach**: A sibling script, `dev/measurements/2026-11-27/461-t01-night-tokens/night-figures.py`, sits beside T01's
  `night-tokens.py`. Tokens stay in T01's script, and this one gives the rest of D12's table. Its record is T02's section of
  that directory's `results.md`.
  - **Sources.** It reads, under the common git directory, the pool log (replayed from its start), the event log's `make land`
    rows and the sampler's samples.
  - **Kept extracts.** `extract` keeps no-content extracts of all three under `kept/`, so the figures re-derive after the
    sampler's file rotates.
  - **The likeness test.** `like` is D12's test, which phase 5 reruns. Its three GUESS knobs are at the script's head:
    `LIKE_MIN_H` 8, `LIKE_TREES_BAND` 0.5 and `LIKE_LOAD_BAND` 0.75,1.25.
  - **The silent point.** D12 does not say whether "eight hours or more of builder work" is a wall span or tree-hours. The
    script takes the wall span, the plain reading, and prints tree-hours beside it.
  - **The headline figures.** Over 04:30Z to 14:29Z, 120 tasks landed on 31.80 tree-hours held, 3.77 a tree-hour. Of 39
    landing attempts, 11 landed, 17 were refused before a gate, 8 gates were red and 3 were refused after a green gate. Trees
    held came to 3.19 time-weighted, and the median load was 14.1 on 22 cores (observed 2026-11-27, method: `night-figures.py
    figures` over the kept extracts, `output-figures-0430-1429.txt`).
  - **The whole window.** Over 02:00Z to 14:29Z the same figures are 130 tasks on 41.75 tree-hours, 49 attempts with 19
    refused before a gate, 3.34 trees held and a load of 12.6 (observed 2026-11-27, method: `output-figures-0200-1429.txt`).
  - **Checks.** Trees held agree with the sampler's `held` field, 3.18 and 3.34. The load medians are `make sampler-report`'s.
    Over 02:00Z to 15:00Z the refusals reproduce the update note's 50 / 18 / 19 / 10 / 3 exactly (observed 2026-11-27, method:
    the outputs' cross-check lines, `make sampler-report SINCE= UNTIL=` and a `figures` run ending 15:00Z).
  - **Four trees.** The pool held four trees, not D12's three, with b1 held 58% of the headline window (observed 2026-11-27,
    method: the same output). The likeness test reads trees held, so it is unaffected.
  - **R3's baseline.** `baseline-task-time.txt` is kept unchanged as the before figure. Its cross-blocking row moved after its
    window closed (Found and left).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: a measurement, no engine or tooling code | - | - | - | - |

### T02 Approach (checklist part A)

1. **The goal, in the world.** Every figure of D12's table has a before figure in the form phase 5 will take, with the night's
   concurrency read. A likeness test exists that the after-measurement (T31) runs as written.
2. **The constraints.** FR-006, FR-007 and FR-010; D12's table and its likeness rule; the plan's knob table; and R3's kept
   baseline.
3. **Where each comes from.** R: plan D12, research R3 and the update note in `specs/449-rust-codebase/`. O: T01's record and
   this task's runs. G: the three likeness knobs, from the plan's knob table.
4. **Do they describe the world here?** Yes, each checked by a second source.
   - Trees held: the sampler's own `held` count.
   - Load: `make sampler-report`.
   - Refusals: the update note's count, reproduced exactly over its own span.
   - Kept against live: the same output, by `diff`.
5. **The order.** After T01, the same directory. Before any phase 1 edit, and before T31's after-measurement.
6. **The exits.** Green: both windows' outputs written from the kept extracts, the likeness test shown LIKE and NOT LIKE.
   Red: what failed is recorded and the task set down. A claim that it cannot be done is ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Both `figures` runs re-derive from `kept/` to the same output as a live run, apart from the source
   line (observed 2026-11-27, method: `diff`). `output-like.txt` shows the night LIKE itself, a 06:00Z start LIKE, and three windows NOT LIKE, each with the band it
   missed (observed 2026-11-27, method: `diff` and the runs there).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing fixed here. A measurement changes no behavior.

**Found and left?**
- `make task-time`'s cross-blocking row for a closed window grows after the window ends. The 02:00Z window gave 32.3 min at
  7af15e21ab, run about 14:40Z, and 53.7 min at eb205722a4, run about 17:55Z (observed 2026-11-27, method: both runs'
  headers). The row counts a tree free until its next
  handout, and t271's and t270's next handouts came after the first run (observed 2026-11-27, method: both runs' headers, the
  pool log's take and release rows). Visible effect: phase 5's before and after cross-blocking differ by when each was run.
  This record gives both windows at one commit. Not fixed here: a measurement task changes no tooling. Filed as T33; lands
  before T31.

**Performance work?** Yes, as a `[perf]` measurement (451 FR-013). It measures where time goes in the landings and the pool, but
it changes no engine speed, so the performance checklist does not apply.


<!-- plan-archive: archived 2026-11-27 -->
### T05 (phase 1's first task: the XIII baseline, D3's no-commit form and its own verified end, D4's flight question)

- **Approach**: built in two builders (a build half and this closing half), in pool tree `diagram-backlog-t270` at base 054d48a41c.
  - **The XIII baseline** (observed 2026-11-27, method: the runs below in the pool tree itself, clean at 054d48a41c before any
    edit). DEPARTURE, accepted by the session: the line's `git worktree add --detach` was not made - the brief forbade making a
    worktree and a hand `git worktree add` is refused (451 T285) - so the clean pool tree stood in for the detached worktree.
    `make rust-test CRATE=rust/gate/crates/land` 175 passed, `.../task` 147, `.../tree` 59, `rust/guard` 616, each 0 failed, one
    crate a call (the line's one four-crate call exits 2 on a joined manifest path: T32). `make hooks-test HOOKS_ALL=1`: 64 guard
    suites green, guard-messages 366 wordings - run ONCE as the task's baseline measurement, against the CHECKS line's bar on it as a
    builder's check; the session accepted it as a measurement, not a check.
  - **The no-commit form** (`rust/gate/crates/land/src/land/carry/apply.rs`, new): `carry::apply::apply(root, sha) -> Applied`
    (`Verified { files, resolved }`, `Conflict`, `Refused`, `NotVerified`) runs `git cherry-pick -n` with the carry's rules whole
    (`resolve_all`), and `carry::apply::verified(root, sha, kept)` is its own verified end, askable alone: nothing in progress
    (`unfinished::refusals` but its staged and unmerged lines), nothing unmerged (in this form's words: "committing nothing", never the
    carry's "and commit", which would move HEAD off the base), and each non-spec file of `sha` held by the WORKING TREE - changed there
    against HEAD, or at the commit's blob (`git hash-object`), a file the commit deletes held where the tree lacks it too, a file a rule
    resolved held whatever its text. HEAD never moves; nothing calls `--continue`, `--skip` or `spent()`, so no done ref is deleted.
    A conflict no rule resolves leaves EVERY unmerged path in the tree (the rules' all or none), each named, those a rule would
    resolve marked so. In `carry.rs`: `enum Form { Commit, NoCommit }`, `missing(.., form)`, the failed page regeneration's hand step
    by form (`Form::then`), the commit lookup shared as `located()`.
  - **A defect of the new form fixed** (fixed here): `resolve_all` restored a cleanly merged tasks.md's boxes from
    `CHERRY_PICK_HEAD`, which a `-n` pick never writes (probed 2026-11-27, method: `git cherry-pick -n` in scratch repositories), and
    `git()` ignores exit codes, so the error text went in as a side and a bare box stayed bare. It now names the picked sha; in the
    commit form that sha is `CHERRY_PICK_HEAD`, so the carry is unchanged.
  - **The `--no-commit` flag is KEPT** (`l7r-gate land --carry --no-commit <tree> [<commit>]`, and `"" <sha>` for a commit the
    clone's objects hold): T07 is in the land crate and calls `apply` in process, but T09's handout is in the `task` crate, which
    `land` builds on, so `task` cannot call it in process. Moving the form below `task` would carry the carry's rules with it, which
    build on `cohort` (`make_docs::write`), a crate `task` does not build on; the command form is T09's door, and `task` already runs
    `l7r-gate` as a command (`builder_tree`'s `measure sampler start`). Tested through `carry::cli` in five of the form's tests, and by
    `a_commit_the_clone_holds_is_applied_by_its_sha_alone_and_its_done_ref_kept` (the sha-alone form T09 would call: applied, HEAD
    unmoved, the done ref kept). No Makefile target: none was asked for.
  - **D4's flight question, answered by a test**: YES - `land::inproc::tests::a_claims_round_marked_in_a_builder_s_tree_is_in_flight_from_the_lane_s_tree`
    writes the mark where `make claims-bundle` writes it from a pool tree (the tree's `--git-common-dir`/claims-in-flight) and
    `Inproc::Real.in_flight` sees it from a second linked worktree (the lane's) and from the clone; a separate clone does not. The pool
    trees and `diagram-backlog-land` are linked worktrees of the clone (observed 2026-11-27, method: `git worktree list`).
  - **Red first** (observed 2026-11-27, method: `make rust-test CRATE=rust/gate/crates/land`, the form's tests `carry::tests::no_commit`):
    with the carry's own end, 3 passed and 5 failed (NotVerified on the staged paths); with the filter, 7 and 1 (the tasks.md read
    from `CHERRY_PICK_HEAD`); with the sha, 8 and 0. The conflict refusal naming only the paths no rule resolves: 7 and 1, then 8.
    The flight mark in the builder tree's private git dir: 2 and 1, then 3 with the common dir. The two tests written after their
    fix - the unmerged wording of `verified()` and the delete where the base already lacks the file - were shown red by breaking each
    line (the wording back to "and commit"; the absent file read as `(0, "")`): 6 passed, 2 failed, the two tests, then restored
    (observed 2026-11-27, method: `make rust-test CRATE=rust/gate/crates/land ONLY="land::carry::tests::no_commit"` on the broken lines).
    After: the land crate 185 passed (175 + 10); `make builder-checks CRATE=rust/gate/crates/land` green. The brief's CHECKS line also
    had this builder run the crate's coverage, which named no line; it is no exit of this task (FR-002, SC-002: a builder runs no
    coverage), the gate's coverage at the landing is.
  - **For T07** (left to T07, nothing of it built here):
    - T07 must `git add` EVERYTHING before its commit: the verified end reads the working tree, not the index, so an unstaged file
      would verify and then be left out of the commit.
    - At a resume `verified(root, sha, &[])` cannot tell a file a rule resolved back to the base's own text (a regenerated page, records
      the base already held) from one missing: both read as unchanged against HEAD at a blob not the commit's. The resume comes in two
      shapes. (a) After a verified apply whose first pass (step 4) refused: the apply's `resolved` list is gone with its process. T07
      writes it at the apply to a file in the tree's own git dir - `<git dir>/l7r-hand-in/<feature>-<task>.resolved`, one `path (rule)`
      line each, written beside the scratch ref and deleted with it at step 6 - and passes its lines as `kept` to `verified()`. (b) After
      a conflict: nothing was resolved (all or none), so there is no list yet; the paths the refusal marks "its rule would resolve it"
      need not be resolved by hand - T07 can run `resolve_all` at the resume on the paths still unmerged (its rules read the index's
      stages, which an unmerged path keeps), write what it resolved to the same file, and pass it as `kept`. If T07 takes (b), the
      Conflict wording ("resolve each") should then tell the builder to resolve only the paths with no rule.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the baseline, the no-commit form, the flight test | n/a - no map | n/a | none | n/a |

### T05 Approach (checklist part A)

1. **The goal, in the world.** A builder's scratch commit can be applied onto a base with the carry's rules and left uncommitted,
   with an end that says whether it held, so T07's hand-in can run the first pass and commit; T09 can reach it as a command; and a
   claims round marked from a builder's tree is seen from the lane's.
2. **The constraints.** D3 (the no-commit form and its own verified end), D4 (the flight question), D14 (a done ref superseded by its
   successor's hand-in, so the form deletes none), FR-002; constitution XIII (the baseline before the feature's first code edit).
3. **Where each comes from.** G: the GM's request behind FR-002 (spec.md); R: `carry.rs`'s own doc on its end; O: the scratch-repository
   probes of `git cherry-pick -n` and the tests above (2026-11-27).
4. **Do they describe the world here?** Yes: the probes ran on the container's git, and the flight test builds linked worktrees as
   the pool's are (observed 2026-11-27, method: `git worktree list` in the clone).
5. **The order.** First of phase 1, after the baseline; before T06-T10.
6. **The exits.** Green: the land crate's tests and `make builder-checks` as above; coverage is the gate's, at the landing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make rust-test CRATE=rust/gate/crates/land` 185 passed, 0 failed, and `make builder-checks
   CRATE=rust/gate/crates/land` green (observed 2026-11-27, method: the two commands).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The `CHERRY_PICK_HEAD` read: a hand-in whose tasks.md merged cleanly beside another conflict would have left a
   box bare, its research line lost - the defect the test pins.

**Found and left?**
- `make rust-test CRATE="<several crates>"` exits 2 on a manifest path of the crates joined (observed 2026-11-27, method: T05's
  four-crate baseline call in pool tree `diagram-backlog-t270`), so any Verify line naming several crates fails as written.
  Not fixed here: a Makefile and `rustc` crate change outside the land crate, not this task's. Filed as T32; lands before T12.

**Performance work?** no.


<!-- plan-archive: archived 2026-11-27 -->
### T06 (phase 1: the first pass in its hand-in mode, D4)

- **Approach**: built in pool tree `diagram-backlog-t270` on T05's commit 913c926a45. Only the land crate changes; nothing calls the
  hand-in mode outside its tests until T08 wires it into `hand_in.rs` step 4.
  - **The mode** (`rust/gate/crates/land/src/land/cheap.rs`): `pub enum Pass { Landing, HandIn { base } }`, re-exported as
    `land::Pass`. `cheap_refusals(d, tasks, note, pass, deferred)` takes it; the four gates' loop moved to its own
    `gate_refusals`, so the pass stays under clippy's 100-line bar. The base is the caller's, because the knob
    `HAND_IN_BASE` is T07's (the clone's HEAD in phase 1, `origin/main` from phase 2, D3). For the length of the pass the base sits
    in `Land::hand_in`, which three readers consult, so no signature below the pass changes:
    - `delta_names` reads `git diff --name-only <base>`, the working tree against the base, where the landing reads
      `origin/main...HEAD` (D4). `open_claims_refusal` and `others_in_progress` read the delta through it.
    - `named::held` reads `git ls-files -z -co --exclude-standard`, the tree as applied, where the landing reads `ls-tree HEAD`. At
      hand-in HEAD is the base, which lacks every file the work adds, so a task naming its new module would be falsely refused.
    - `record_commit` leaves a record uncommitted where the landing commits it. Six commit sites go through it (observed 2026-11-27, method: reading `cheap.rs` and `land.rs`): the ledger rows,
      the make-targets page, the claims' moved rows, the carries, the known drifts and the escape records. Two of them, the carries
      and the known drifts, ran `git commit` with no pathspec, so on a tree holding a staged `cherry-pick -n` they would have
      committed the builder's whole work. Their `git add` still runs; T07 adds everything before its commit (T05's note).
  - **D4's left column, asked at hand-in**: each task's tick check (`landed=false`, as today), the phase checklist, the open
    claims, the named files, the stale coverage-exempt entry, the ledger rows owed, the four gates and the push's table
    (`push-checks --every`). `review-gate.sh` and `plan-gate.sh` are given the base as their range argument (`RANGED`), since both
    default to `origin/main...HEAD`. The claims gate is routed through `claims_route` at hand-in, whether or not a `deferred` list
    is given. An owed claim with no check in flight is a stop carrying the cure, which names `make claims-bundle OWED=1`. An owed
    claim with a round in flight is the lane's: it goes to `deferred` when given and is otherwise quiet. Any other claims refusal,
    a form problem for example, is the builder's stop. At hand-in, every stop's "run make land again" reads "run make builder-done
    again".
  - **D4's right column, not asked at hand-in**: `writer_refusal`, the mark's hold (`ready.rs`'s `hold`) and the red-gate tripwire.
    The gate's stamp rows are skipped in both forms, as before (`AFTER_GATE`). No coverage runs, and the fixture's log shows that
    none is asked (FR-002).
  - **Kept in both forms, a choice**: `unrelated_history` and `others_in_progress` are in neither column. On the plain reading,
    the mode turns off only what the right column names, so both stay. `others_in_progress` reads the hand-in's delta.
  - **Closes 451 T307 part 2** (the push refusing after the gate; every push check also in the first pass). T307 part 2 put the
    push's table in the landing's first pass; T06 keeps it in the hand-in form too, so a builder meets the push's refusals at
    hand-in. A pointer is on 451 T307's box.
  - **Tests**: the new `land/cheap/tests/hand_in.rs` has six tests (observed 2026-11-27, method: the file).
    - Every left-column refusal fires at hand-in with its fixing command, and no coverage is asked.
    - An owed claim with a round in flight is the lane's, and a form problem is the builder's.
    - The right column refuses at landing and is quiet at hand-in.
    - The records are left in the tree with HEAD unmoved, and the landing still commits them.
    - A named file is held by the applied tree, not by the base.
    - A Rust stage's checklist and open claims are read from the staged work.
  - **Red first** (observed 2026-11-27, method: `make rust-test CRATE=rust/gate/crates/land ONLY="land::cheap::tests::hand_in"`
    with each line below broken in turn and then restored, by `t06-mutate.py` in the scratchpad):

    | line broken | passed, failed of 6 | the test(s) red |
    |---|---|---|
    | the base not given to `review-gate.sh`/`plan-gate.sh` | 5, 1 | every_left_column_refusal |
    | the claims gate not routed at hand-in | 4, 2 | every_left_column_refusal, an_owed_claim_with_a_round_in_flight |
    | every routed claims refusal the lane's | 5, 1 | an_owed_claim_with_a_round_in_flight |
    | "run make land again" left as it is | 5, 1 | every_left_column_refusal |
    | `writer_refusal` asked at hand-in | 3, 3 | every_left_column_refusal, the_lane_s_checks_are_quiet, the_records_are_written |
    | the mark's hold asked at hand-in | 5, 1 | the_lane_s_checks_are_quiet |
    | the tripwire asked at hand-in | 5, 1 | the_lane_s_checks_are_quiet |
    | the records committed at hand-in | 5, 1 | the_records_are_written |
    | the named files read from HEAD | 5, 1 | a_named_file_is_held_by_the_applied_tree |
    | the delta read from `origin/main...HEAD` | 5, 1 | a_rust_stage_s_checklist_and_open_claims |
    | the tick refusal deleted | 5, 1 | every_left_column_refusal |
    | the phase checklist deleted | 5, 1 | a_rust_stage_s_checklist_and_open_claims |
    | the open claims deleted | 5, 1 | a_rust_stage_s_checklist_and_open_claims |
    | the named files deleted | 5, 1 | a_named_file_is_held_by_the_applied_tree |
    | the stale coverage-exempt entry deleted | 5, 1 | every_left_column_refusal |
    | the ledger rows owed deleted | 5, 1 | every_left_column_refusal |
    | the push's table deleted | 5, 1 | every_left_column_refusal |
    | `entry-gate.sh` not asked (its slot given to the claims gate again) | 4, 2 | every_left_column_refusal, an_owed_claim_with_a_round_in_flight |

    The mode is new, so on the old code these tests do not compile. Each line was broken, its tests were seen red, and the line was restored.

    After (observed 2026-11-27, method: the two commands): `make rust-test CRATE=rust/gate/crates/land` 191 passed, 0 failed (185 + 6),
    and `make builder-checks CRATE=rust/gate/crates/land` green in 16 s.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the first pass's hand-in mode | n/a - no map | n/a | none | n/a |

### T06 Approach (checklist part A)

1. **The goal, in the world.** At hand-in, a builder's tree gets every refusal the builder can cure, each with its command, and
   none that belongs to the lane. The pass leaves HEAD at the base and its records in the tree, so the hand-in's one commit takes
   them along with the work.
2. **The constraints.** D4's table and its "no coverage", FR-002, D3's base by phase (the knob is T07's), constitution XIII (the
   landing's pass is unchanged: every existing first-pass test passes as it did).
3. **Where each comes from.** G: the GM's request behind FR-002 (spec.md). R: plan D4; `review-gate.sh` and `plan-gate.sh` both
   take `RANGE="${1:-origin/main...HEAD}"`. O: the tests above.
4. **Do they describe the world here?** Yes for the pass's own readers, whose tests run on a scratch clone holding staged work.
   For the gates that compute their own delta, see Found and left.
5. **The order.** After T05, beside T07, before T08, which calls this mode from `hand_in.rs` step 4.
6. **The exits.** Green: the land crate's tests and `make builder-checks`; coverage is the gate's, at the landing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make rust-test CRATE=rust/gate/crates/land` 191 passed, 0 failed (185 + 6), and `make builder-checks
   CRATE=rust/gate/crates/land` green (16 s) (observed 2026-11-27, method: the two commands).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The pathspec-less commits of the carries and the known drifts. Run as they stood on a hand-in tree, they
   would have committed the builder's applied work as a "claims findings filed" commit on the base. `record_commit` prevents
   that, and the records test pins it.

**Found and left?**
- At hand-in, three checks compute their own delta from the merge base of HEAD with origin/main, not from the hand-in base: the
  push's table (`cohort`'s `push.rs` `delta()`), `record-owed` behind `entry-gate.sh` (`owed.rs` `merge_base`) and the claims gate.
  In phase 1 the tree stands on the clone's HEAD, which is ahead of origin/main by every staged batch, so a hand-in may be refused
  for another task's owed record, claim or push row (observed 2026-11-27, method: reading those functions against T06's pass). From
  phase 2 the base is origin/main and these checks judge the work alone. Not fixed here: the code is in crates outside the land crate,
  and phase 1 needs a ruling on whether to accept it. Filed as T34; lands before T10.

**Performance work?** no.


<!-- plan-archive: archived 2026-11-27 -->
### T04 (plan, "Found and left": the land help and the gate line say a coverage run happens that does not)

- **Approach**: the Makefile's `land` help said the first pass ran "the changed modules' coverage", and `long_runs.rs`'s gate line said "(the changed modules' coverage beside it)", though `long_runs.rs`'s own doc says that check went with the Python tests (449 FR-001b). Both restated: the help says no coverage runs beside the gate, the gate line names the gate alone. The help's `[COVER_OK="<reason>"]` went with it, and the `land` recipe's `COVER_OK` export and its escape log: nothing reads `COVER_OK` in the land crate (a grep over `rust/`, 2026-11-27), so an escape that escapes nothing was being recorded. `docs/make-targets.html` regenerated by `make docs`. Red first: `long_runs/tests.rs`'s `the_gates_the_stamp_names_run_and_the_cohort_beside_make_done` now pins the gate line whole and no "coverage" in the output; on the old code 1 failed, 8 passed (`make rust-test CRATE=rust/gate/crates/land ONLY="land::long_runs::tests"`, 2026-11-27), green after.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the words | n/a: words only, pinned by the test above | n/a | n/a | n/a |

### T04 Approach (checklist part A)

1. **The goal, in the world.** A reader of `make help` and of `make land`'s output is told only of checks that run.
2. **The constraints.** XIV (a wrong statement is a defect fixed where found); `long_runs.rs`'s doc (449 FR-001b).
3. **Where each comes from.** R: `long_runs.rs` lines 1-3; O: the grep of `COVER_OK` and of "modules' coverage" over `rust/`, `scripts/` and the Makefile, 2026-11-27.
4. **Do they describe the world here?** Yes: no coverage step is in `long_runs.rs`, and `COVER_OK` is read by no Rust.
5. **The order.** Phase 0; before nothing.
6. **The exits.** Green: the test above green, `make builder-checks CRATE="rust/gate/crates/land"`, `make help` read back. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make help | grep 'land one task'` names no coverage; the land crate's tests green.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A reader of the help and the landing's output is no longer told a coverage run happens beside the gate.

**Found and left?**
- `scripts/land-alone.sh` line 573 still forwards `COVER_OK` to the inner landing, and the Makefile's `FREE_TEXT` still names it; both are harmless (it is empty and read by nothing) and go with land-alone in T30. Not a defect: no visible effect, so not filed.

**Performance work?** no.

<!-- plan-archive: archived 2026-11-27 -->
### T07 (phase 1: the hand-in's apply, its conflict stop and its resume, D3 steps 1-3, 5, 6)

- **Approach**: built in two builders (a build half and this closing half), in pool tree `diagram-backlog-t269`.
  - **What is built** (`rust/gate/crates/land/src/land/hand_in.rs`, new, its tests `land/hand_in/tests.rs`; the module doc lists
    the steps as built): `l7r-gate land --hand-in <tasks> <feature>`, `MSG`, `GUARD` and `HAND_IN_BASE` from the environment. In the
    builder's pool tree: the knob checked; `task`'s `builder_done::found` (the arguments, the pool tree) - a new `pub struct Found`
    in `rust/gate/crates/task/src/builder_done.rs` that `run` and `commit` are now rebuilt on, behavior unchanged (its 12 old tests
    pass, one new, 13 in all: observed 2026-11-27, method: `#[test]` counted in `builder_done/tests.rs` at HEAD and in the tree, the
    crate's run in item 9); the resume test (does `refs/l7r/hand-in/<feature>-<first task>` stand?); on a first run today's refusals
    (`Found::unready`), the base found, the sweep, `git add -A` and the SCRATCH commit, a scratch ref a task (a bundle `T=a,b` gets
    one each, as the done refs), `<git dir>/l7r-hand-in/<key>.base` written, the tree detached at the base, and T05's
    `carry::apply::apply`. Each outcome: Verified writes the rules' resolved list (`<key>.resolved`, one `path (rule)` line each)
    and goes on to commit; a Conflict leaves the tree with it, in the hand-in's own words (resolve only the paths not marked "its
    rule would resolve it"; `apply::told` is left for T09's command door); Refused puts the work back uncommitted on its old base,
    the refs and files deleted; NotVerified says so and leaves the tree for a resume. The RESUME reads the base file and requires
    the tree's HEAD to equal it (else a stale-ref refusal naming `git show` and `git update-ref -d` - another tree's ref, or a tree
    moved off its base, is never resumed), puts the still-unmerged paths through `resolve_all(.., Form::NoCommit)` (only the paths
    no rule resolves are named again; what the rules resolve is added to the list), and asks `verified` with the list as `kept`.
    The commit: `git add -A` (T05's note: the end reads the working tree), a conflict's markers in a staged file refused, the first
    pass (`FirstPass = &dyn Fn(&Path) -> Vec<String>`, `cli` passes none: T08 wires T06's hand-in mode there), `git add -A` again so
    the records a clear first pass writes go in with the work (D4), an empty staged delta "nothing to hand in" with the release
    named, else `git commit -C <scratch>` (its message and author, so MSG and GUARD given at a resume are not re-read and the guard
    check not asked twice), `Found::kept(sha, true)` (the done ref, the `done` line with `"handed_in": true`, the tree released, the
    next two commands - the `make land` line kept, since in phase 1 the session lands by hand; T08 replaces it), and the scratch
    refs and files deleted. `land.rs` gains the arm only (`mod hand_in;` and `Some("--hand-in")`, 873 to 875 lines, observed 2026-11-27, method: `wc -l`; D15).
    Visibility: `carry::Form` and `carry::resolve_all` `pub(super)`, `carry::apply::ended` `pub(crate)`. The knob's audit entry
    `dev/audits/hand-in-base.md` (`covers: HAND_IN_BASE`). `rust/gate/CLAUDE.md`'s land row names `hand_in.rs` and `--hand-in`.
  - **Decision: the base is found BEFORE the scratch commit** (the session's ruling (1), accepted). D3's step order makes the
    scratch commit (step 2) before the fetch (step 3). Finding the base first means a `git fetch origin` that fails refuses with
    nothing done - no scratch commit or ref to undo, the work still uncommitted in the tree
    (`a_fetch_that_fails_refuses_with_nothing_done`) - and changes nothing else: the base is read from outside the tree, so
    finding it before or after the tree's own commit gives the same sha. Label: deliberate deviation from the plan's step order,
    for a refusal that leaves nothing behind.
  - **Decision: `git fetch origin` runs only where `HAND_IN_BASE=origin`** (the session's ruling (2), for the plan review to rule
    on). The task line says "`git fetch origin`" with no condition. In phase 1 (`clone`, the default) the base is the clone's HEAD,
    nothing reads `origin/main`, and the clone's HEAD is already in the tree's object store (a pool tree is a linked worktree of the
    clone, observed 2026-11-27, method: `git worktree list` in the clone, as T05 found): a fetch there would cost a network round a
    hand-in and could only refuse a hand-in for a remote it does not use. D3's "The base by phase" reads the fetch as phase 2's,
    where `origin/main` is the base (`the_base_is_origin_main_after_a_fetch_where_the_knob_says_origin`); its words: "in phase 1 the
    coordinator still carries into its clone, so the clone's HEAD is where work lands ... the hand-in applies onto the clone's HEAD
    then (`clone`). From phase 2, when landings leave the clone, it is `origin/main` (`origin`)". Label: the literal line
    read through D3's phases; if the review holds to the literal reading, the fetch moves outside the `if`, nothing else changes.
  - **T39, red first** (observed 2026-11-27, method: `make rust-test CRATE=rust/gate/crates/land ONLY="land::hand_in::tests"`):
    T05's test comment holds that no scratch apply reaches NotVerified on a FIRST apply (a `-n` pick that exits 0 leaves its files
    in the tree), but a resume drives the same `ended` line: `a_file_a_rule_resolved_back_to_the_base_s_text_stays_resolved_past_a_failed_end`
    conflicts on `rust/lib.rs` (no rule) and `docs/a.md` (the words rule, which merges the builder's "ONE two three" and the
    clone's "ONE TWO three" to the clone's own text); the builder takes the base's side on lib.rs, so the resume resolves docs/a.md
    by its rule and its end fails on lib.rs (NOT VERIFIED); mended, the third run must land. Before the fix: 15 passed, 1 failed -
    no `.resolved` after the NOT VERIFIED; with that assertion set aside, the third run itself red, `hand-in: NOT VERIFIED ... the
    working tree does not hold the applied commit's docs/a.md` (the visible effect: a hand-in that could never be resumed to its
    commit). After: green, with T07's other tests (the counts in item 9). `carry::tests::no_commit`'s `ended` test now asserts the list survives NotVerified;
    `apply::told`'s wording is unchanged.
  - **`handed()`'s Err path, driven** (the build half's untested branch): `a_git_step_that_fails_is_said_with_nothing_done` - an
    origin that fetches but holds no `main` (its branch renamed `trunk`), so `git rev-parse origin/main` fails before the scratch
    commit: `hand-in: git rev-parse origin/main failed in ...`, exit 2, no scratch ref, the work uncommitted. It passed on first
    write; shown red by breaking its line (`run`'s Err exit 2 changed to 0): 16 passed, 1 failed, that test, then restored
    (observed 2026-11-27, method: `make rust-test CRATE=rust/gate/crates/land ONLY="land::hand_in::tests"` on the broken line). A `git` step
    failing AFTER the scratch commit CAN be staged, and it was a defect, fixed here: a `reference-transaction` hook aborts
    `update-ref` (probed 2026-11-27, method: a vetoing hook in a scratch repository, git 2.53.0: `fatal: ref updates aborted by
    hook`, exit 128), and the scratch commit then stood on the tree's HEAD with no ref, so the next run found nothing to commit and
    the hand-in could not go on. Now every step past the scratch commit (`placed`: the refs, the base file, the detach, the apply)
    undoes it on failure as an apply Refused is undone (`Hand::undo`: the tree at the scratch commit's content, HEAD at its old
    base, the work uncommitted, the refs and files deleted). Red first:
    `a_git_step_that_fails_after_the_scratch_commit_puts_the_work_back_uncommitted` (a hook vetoing `refs/l7r/hand-in/`), 17 passed,
    1 failed on the code before (observed 2026-11-27, method: `make rust-test CRATE=rust/gate/crates/land
    ONLY="land::hand_in::tests"`); green after, the hook removed and the next run landing the work.
  - **Red first, the build half** (observed 2026-11-27, method: `make rust-test CRATE=rust/gate/crates/land
    ONLY="land::hand_in::tests"`): with `run` a stub returning "not built", 0 passed, 13 failed; built, 13 and 0. Written after the
    build and each shown red: the markers refusal; the clear first pass's records committed with the work (14 passed, 1 failed -
    the done commit held only `rust/held.rs` - until the second `git add -A`). Two mutations each shown red, then restored: the
    resume's `resolve_all` replaced by a bare Conflict (12 passed, 1 failed, the conflict-and-resume test); the `git add -A` before
    the commit removed (12 passed, 1 failed, the unadded `rust/extra.rs` left out), observed 2026-11-27, method: the same command on
    each broken line.
  - **The tests** (`land/hand_in/tests.rs`, 18, observed 2026-11-27, method: `#[test]` counted): a clean hand-in onto a clone HEAD that moved on (one commit, parent the clone's
    HEAD, `handed_in: true`, the scratch ref and files gone, the tree free); a conflict with the base refused naming rust/lib.rs and
    marking tasks.md rule-resolvable, re-run unresolved naming only lib.rs, resolved and resumed with tasks.md resolved by its rule
    and an unadded file committed; a first-pass refusal committing nothing and its resume reading the `.resolved` list; a
    resolution that drops the work NOT VERIFIED; T39's above; a scratch commit a pre-commit hook refuses; the final commit refused
    and resumed; an apply Refused put back; a base already holding the work; a stale scratch ref; `origin`; a failed fetch; the
    two Err paths above; the knob, the arm's usage and today's guard-file refusal; `must()`'s error; markers in an added resolution; a
    clear first pass's records committed.

Built here: T39 - the no-commit apply's NotVerified keeps the rules' resolved list (`Applied::NotVerified { fails, resolved }`, `carry::apply::ended`), and the hand-in writes it to `<key>.resolved` on NotVerified as on Verified (`Hand::ruled`), so a resume's end still holds a file a rule resolved back to the base's own text

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the hand-in's apply, stop and resume; T39 | n/a - no map | n/a | none | n/a |

### T07 Approach (checklist part A)

1. **The goal, in the world.** A builder's `make builder-done` (once T08 points it here) lands the work as one commit on where
   work lands - the clone's HEAD in phase 1 - with the conflicts against work landed since answered in the builder's own tree,
   resumable after a stop, and nothing committed or rewritten on a refusal.
2. **The constraints.** D3 steps 1-3, 5, 6 and "The base by phase"; D15 (the arm only in `land.rs`); FR-002; T05's no-commit form
   and its notes for T07 (everything staged before the commit; the rules' list kept for the resume, shapes (a) and (b)); no
   history rewritten.
3. **Where each comes from.** G: the GM's request behind FR-002 (spec.md); R: D3, T05's section; O: the scratch-clone tests above
   (2026-11-27).
4. **Do they describe the world here?** Yes: the tests build a clone with a pool tree as a linked worktree held in the pool's
   registry, as `make builder-tree` leaves one (observed 2026-11-27, method: `git worktree list` in the clone).
5. **The order.** After T05; beside T06; before T08 and T09.
6. **The exits.** Green: the land and task crates' tests and `make builder-checks` as below; coverage is the gate's, at the landing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/land rust/gate/crates/task"` green, the land crate
   203 (185 before T07, +18) passed and the task crate 148 (147 + 1), 0 failed (observed 2026-11-27, method: that command, its log's tail).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** T39: a hand-in whose resume follows a NOT VERIFIED could never commit - its end named a file a rule had
    resolved as missing (the red above); and a hand-in whose scratch ref git refused was left stuck with its work committed on the
    tree's HEAD and no ref, the next run finding nothing to commit (the red above).

**Found and left?** none - T39, filed by the build half, is fixed here (the `Built here:` line above); the failed step past the
scratch commit, fixed here.

**Performance work?** no - it moves the landing's conflict turns from the session to the builder (D3's cost line) but makes no
step faster and measures no time.


<!-- plan-archive: archived 2026-11-27 -->
### T34 (T06's plan reviewer, 2026-11-27: three hand-in checks read their own delta from the merge base with origin/main)

- **Approach**: built in pool tree `diagram-backlog-t270` on main's f412c319b7. The hand-in base reaches every check that reads its own
  delta through one variable, `L7R_DELTA_BASE`, read by one function.
  - **The reader** (new, `rust/gate/crates/core/src/delta_base.rs`): `named(root)` gives the commit the variable names, resolved by
    `git rev-parse --verify <base>^{commit}`. It gives None when the variable is unset, empty or names no commit; each check then
    falls back to its own merge base. So a base that cannot be read never narrows what is judged. A test build reads a thread-local
    value (`delta_base::with`) and never the process's, as `build::with` does.
  - **Where it is read**: each site keeps its old call as the fallback (`named(root).unwrap_or_else(<the merge base, as before>)`).
    - The push-gate's `delta()` (`cohort` `push.rs`). It serves `push-gate skip|pass` for the claims and entry gates. At hand-in
      a work holding no engine code or record now skips those gates ("nothing to judge"), where another task's staged code below the
      base had made them run.
    - `record-owed`'s base (`owed` `delta.rs` `Delta::merge`, which `merge_base`, `entry_base` and `translation_base` all read) and
      `owed.rs` `merge_base`.
    - The claims gate's sorting of introduced, pre-existing and carried findings (`claims` `carry.rs` `classified`).
  - **Who sets it**: only `make land`'s first pass. `gate_refusals` hands it to each of the four gates, and `push_refusal` hands it
    to `push-checks --every`. Each gets the hand-in base at hand-in, and an empty value at landing. The empty value makes an exported
    variable inert for the landing's own first pass.
  - **The task line's pointer, made precise**: the push's table is not judged through `push.rs` `delta()`. That function serves
    only the push-gate skip of the claims and entry gates. The table's delta-scoped rows (spec-lint, audit-register,
    gm-attributions, gm-questions, closing) each compute their own merge base in other crates. They now receive the variable but
    do not yet read it: see Found and left.
  - **Red first** (observed 2026-11-27, method: `make rust-test CRATE=<crate> ONLY=<module>` with each line below broken in turn and
    restored, by `t34-mutate.py` in the scratchpad):

    | line broken | crate, ONLY | passed, failed | red |
    |---|---|---|---|
    | `push.rs` `delta()` reads the merge base only | cohort, `push::tests::at_a_hand_in` | 0, 1 | at_a_hand_in_the_delta_is_read_from_the_base_it_names |
    | `Delta::merge` reads the merge base only | owed, `record::delta::tests::at_a_hand_in` | 0, 1 | at_a_hand_in_the_record_owed_is_read_from_the_base_it_names |
    | `owed::merge_base` reads the merge base only | owed, same | 0, 1 | the same |
    | `classified` reads the merge base only | claims, `claims::carry::more::at_a_hand_in` | 0, 1 | at_a_hand_in_a_finding_below_its_base_is_not_introduced |
    | the four gates not handed the base | land, `land::cheap::tests::hand_in` | 6, 1 | the_checks_that_read_their_own_delta_are_handed_the_hand_in_base |
    | `push-checks` not handed the base | land, same | 6, 1 | the same |
    | the landing handing a non-empty value | land, same | 6, 1 | the same |

    The reader is new, so on the old code these tests do not compile. Each line was broken, its test was seen red, and the line was restored.
    - Each fixture puts another task's staged commit between origin/main and the hand-in base.
    - The push-gate: from the merge base it judges that commit's code and runs the claims gate. From the base, it judges nothing.
    - `record-owed`: from the merge base it lists the commit's record units as owed. From the base, "no record check is owed".
    - The claims gate: a DRIFTED finding on that commit's code is "introduced" from the merge base and "pre-existing" from the base.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the hand-in base handed to the checks that read their own delta | n/a - no map | n/a | none | n/a |

### T34 Approach (checklist part A)

1. **The goal, in the world.** At hand-in, the checks that work out their own delta judge the builder's work alone. In phase 1 they
   do not judge every batch staged in the clone below it.
2. **The constraints.** FR-002 (a builder's tree meets the refusals the builder can cure), D3's base by phase, D4. Constitution XIII:
   with the variable unset, every check reads the merge base as before, and every existing test passes.
3. **Where each comes from.** G: the GM's request behind FR-002 (spec.md). R: plan D3, D4 and T06's section. O: the red-first table.
4. **Do they describe the world here?** Yes for the three checks named in the task line: each fixture stands as a phase-1 hand-in tree
   does, with a staged commit below the base and the work uncommitted on it. The claims gate's owed claims are not base-dependent: see
   FOR THE SESSION in the report.
5. **The order.** After T06, before T08, which wires the hand-in mode into `hand_in.rs`.
6. **The exits.** Green: the tests and `make builder-checks` of core, cohort, owed, claims and land. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The red-first table above, and `make builder-checks` over core, cohort, owed, claims and land.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The checks judge less only where a hand-in names its base. With the variable unset or empty, as at every
   landing and push, nothing changes.

**Found and left?**
- The push table's delta-scoped rows still read the merge base with origin/main: spec-lint, audit-register, gm-attributions,
  gm-questions, the rows' `needs_run` gate, and closing's literal `origin/main...HEAD`. In phase 1 each may refuse a hand-in for another
  staged task's finding (observed 2026-11-27, method: reading each row's base). Not fixed here: those sites lie in the checks, reviews, tree and cohort crates beyond the task line's three (observed
  2026-11-27, method: grep of `merge-base` under `rust/gate/crates`); each is a one-line read of `delta_base::named`. Filed as T37; lands before T08.
- The first pass's in-process claims calls cannot see a variable handed to child processes: the carry's `touches_engine` and the
  open-claims report, both in `make land`'s own process. In phase 1 the carry may file another staged task's findings into the
  builder's tree (observed 2026-11-27, method: reading `cheap.rs`'s `self.claims` calls). Not fixed here: it needs the base passed
  through the in-process claims door, a change of its signature. Filed as T38; lands before T08.

**Performance work?** no.

<!-- plan-archive: archived 2026-11-27 -->
### T37 (T34's Found and left: the push table's delta-scoped rows read their own merge base at hand-in)

- **Approach**: built in pool tree `diagram-backlog-t270` on T34's 77423b3b2d. Each row T37 names now asks
  `l7r_gate_core::delta_base::named(root)` (T34's reader) first and keeps its old merge base as the fallback, its own empty-base
  handling unchanged. There is no second reader and no shared fallback.
  - spec-lint `--delta` (`checks` `spec_lint.rs`): `touched_spec_dirs`, and the base `introduced` is measured against.
  - audit-register `--delta` (`audit_register.rs` `base`).
  - gm-attributions (`gm_attributions.rs` `base_ids`): the baseline is held to the base's copy.
  - gm-questions (`reviews` `gm_review.rs` `owed_in_delta`).
  - The rows' `delta:` gate (`tree` `checks.rs` `needs`, which `needs_run` reads).
  - closing (`cohort`): the row drops its literal `origin/main...HEAD`, and `close-check --push` with no range asks `push_range`. That
    is the range named, else the base the hand-in names, else `origin/main...HEAD`. At hand-in the work stands uncommitted on the
    base, so the range is the bare base: the working tree against it, as `gate_refusals` hands the ranged gates. `<base>...HEAD`
    would be empty and pass everything.
  - The variable reaches every row: `push-checks` spawns its rows with the environment it was given (no `env_clear`, `push.rs`
    `row_command`), and `make land`'s hand-in pass hands it the base (T34).
  - **Red first** (observed 2026-11-27, method: `make rust-test CRATE=<crate> ONLY=<test>` with the tests written and the old code in
    place). Each fixture puts another task's staged commit, holding a finding, between origin/main and the hand-in base. Each asserts
    that the old base still refuses it, that the hand-in base does not, and that the work's own finding, uncommitted on the base, is
    refused:

    | row | crate, ONLY | passed, failed | red at |
    |---|---|---|---|
    | the `delta:` gate | tree, `checks::tests::at_a_hand_in` | 0, 1 | the staged batch's file starting the row |
    | closing | cohort, `close_check::tests::at_a_hand_in` | 0, 1 | the staged batch's closed feature refused |
    | spec-lint, audit-register, gm-attributions | checks, the three `at_a_hand_in` tests | 0, 3 (observed 2026-11-27, method: the run above) | each the staged batch's finding refused |
    | gm-questions | reviews, `gm_review::tests::at_a_hand_in` | 0, 1 | the staged batch's owed question refused |

    After the fix each module's tests pass: tree `checks::tests` 3 of 3; cohort `close_check::tests push::tests` 30 of 30; checks, the
    three modules, 48 of 48; reviews `gm_review::tests` 12 of 12 (observed 2026-11-27, method: the same `make rust-test` runs).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the push table's delta-scoped rows read the hand-in base | n/a - no map | n/a | none | n/a |

### T37 Approach (checklist part A)

1. **The goal, in the world.** At hand-in, every delta-scoped row of the push's table judges the builder's work alone, not every batch
   staged in the clone below it.
2. **The constraints.** FR-002 (a builder's tree meets the refusals the builder can cure), D3's base by phase, D4. T34's one reader.
   Constitution XIII: with the variable unset or empty, every row reads the merge base as before, and every existing test passes.
3. **Where each comes from.** G: the GM's request behind FR-002 (spec.md). R: plan D3, D4 and T34's section. O: the red-first table.
4. **Do they describe the world here?** Yes: each fixture stands as a phase-1 hand-in tree does, a staged commit below the base and the
   work uncommitted on it. For closing the work is staged in the index, as T07's no-commit carry leaves it.
5. **The order.** After T34, before T08.
6. **The exits.** Green: the tests and `make builder-checks` of tree, cohort, checks and reviews. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The red-first table above, and `make builder-checks` over tree, cohort, checks and reviews.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The rows judge less only where a hand-in names its base. At every landing and push the variable is unset or
   empty, and nothing changes. Before the fix, a hand-in could be refused for another staged task's spec-lint finding, audit entry,
   attribution, GM question or closing.

**Found and left?**
- The claims gate's form-problem delta still reads `origin/main...HEAD`: `claims` `report.rs` `delta_form_problems`, which
  `commands.rs` `gate_cmd` asks. The claims crate's `stale.rs` and `counters.rs` still read the merge base. In phase 1 the gate may
  refuse a hand-in for another staged task's form problem and miss the work's own uncommitted one (observed 2026-11-27, method: grep
  of `"merge-base"` and `origin/main...` under `rust/gate/crates` after this fix). Not fixed here: the claims crate is not one of
  this task's rows. Filed as T41; lands before T08.
- Two of the four gates still read the merge base below T34's reader. `review-gate.sh` asks `reviews owed`, whose `owed.rs`
  `base_of` reads it: the gate's range reaches only its own `git diff` lines. `entry-gate.sh` asks `record-owed`, whose entry half
  (`owed` `entry.rs` `base_of`) reads it too. In phase 1 a hand-in may be refused for another staged task's owed review unit or owed
  entry (observed 2026-11-27, method: reading each gate's calls after the grep above). Not fixed here: neither is a push-table row,
  and each needs a fixture of its own. Filed as T42; lands before T08.
- The sweep's other readers are not reached by the hand-in's first pass. `house-style-delta` and `question-size` run under
  `make quick` and `make static`. `speckit_todo` `unlanded` lists clones. `land`, `core` `build.rs` and `tree` `delta.rs` take a
  base of their own. Not a defect: none refuses a hand-in, so none is filed.

**Performance work?** no.


<!-- plan-archive: archived 2026-11-27 -->
### T41 (T37's Found and left: the claims gate's form-problem delta, stale and counters read their own merge base at hand-in)

- **Approach**: built in pool tree `diagram-backlog-t269` on T07's ac41f0137b, beside T42. Each of the three claims-crate sites T41 names
  now asks `l7r_gate_core::delta_base::named(root)` (T34's reader) first, its old base kept as the fallback. Only the lines the task
  names change: `commands.rs` `gate_cmd` and the carry's `touches_engine` are untouched, as 461 T38 (with T40) builds in the claims
  crate in another tree.
  - `report.rs` `delta_form_problems`: at a hand-in its delta is `git diff --name-only <base>` plus the untracked files
    (`ls-files --others --exclude-standard`, as `push.rs` `delta()` reads them), since the work stands uncommitted on the base and
    `<base>...HEAD` would be empty. With no base named it reads `origin/main...HEAD` as before.
  - `stale.rs` `stale`: the old figure is read at the named base, else the merge base. It already diffs the working tree.
  - `counters.rs` `counters_clear`: the base version is read at the named base, else the merge base. `counter_only` holds the base's
    version to the recorded code, so at a hand-in the recorded row is the staged batch's, as it would be in the clone.
  - **Red first** (observed 2026-11-27, method: `make rust-test CRATE=rust/gate/crates/claims ONLY=at_a_hand_in` with the tests
    written and the old code in place). Each fixture puts another task's staged commit between origin/main and the hand-in base. Each
    asserts that the old base still judges it (first assertion, green on the old code), that the hand-in base does not, and that the
    work's own change, uncommitted on the base, is judged:

    | site | test | red at |
    |---|---|---|
    | form problems | `report::tests::at_a_hand_in_the_form_problems_are_the_work_s` | the staged `a.rs` refused, the work's staged `b.rs` and untracked `n.rs` missed |
    | stale | `stale::tests::at_a_hand_in_the_old_figure_is_the_base_s` | the page stating the merge base's 23 named, not the one stating the base's 24 |
    | counters | `counters::tests::at_a_hand_in_the_clear_reads_the_base_s_version` | the work's counter-only change not cleared |

    The run: 1 passed (T34's carry test), 3 failed. The stale fixture was corrected after that run (its later page named no
    `0003-inset`) and seen red again alone, 0 passed and 1 failed (observed 2026-11-27, method: the fix reverted, the same run). After
    the fix the claims crate passes whole, 206 of 206 (observed 2026-11-27, method: `make builder-checks`).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the claims gate's form problems, stale and counters read the hand-in base | n/a - no map | n/a | none | n/a |

### T41 Approach (checklist part A)

1. **The goal, in the world.** At hand-in, the claims gate's form problems, the stale-figure check and the counter-only clear judge the
   builder's work alone. They no longer judge every batch staged in the clone below it, and they no longer miss the work itself.
2. **The constraints.** FR-002 (a builder's tree meets the refusals the builder can cure), D3's base by phase, D4, T34's one reader.
   Constitution XIII: with the variable unset or empty, each site reads its old base, and every existing test passes.
3. **Where each comes from.** G: the GM's request behind FR-002 (spec.md). R: plan D3, D4, T34's and T37's sections. O: the red-first
   table.
4. **Do they describe the world here?** Yes: each fixture stands as a phase-1 hand-in tree does, with a staged commit below the base
   and the work on it, staged or untracked (T07's no-commit carry).
5. **The order.** After T37, before T08.
6. **The exits.** Green: the tests and `make builder-checks` of claims. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The red-first table above, and `make builder-checks` over claims, owed and reviews (with T42).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The sites judge less only where a hand-in names its base. At every landing and push the variable is unset or
   empty, and nothing changes. Before the fix, a hand-in could be refused for another staged task's form problem and pass its own.

**Found and left?**
- The claims crate's other merge-base readers. The carry's `touches_engine` (`carry.rs` 52) is T38's. The impl-drift bundle's
  `changed_lines` (`bundle.rs` 52) is built by `make claims-bundle` in the session's claims round, not at hand-in. Not a defect at
  hand-in: neither is asked by the four gates here (observed 2026-11-27, method: grep of `"merge-base"` and `origin/main...` under
  `rust/gate/crates` after this fix, each caller read). None is filed.

**Performance work?** no.

<!-- plan-archive: archived 2026-11-27 -->
### T42 (T37's Found and left: two of the four gates read their own merge base below T34's reader at hand-in)

- **Approach**: built in pool tree `diagram-backlog-t269` on T07's ac41f0137b, beside T41. Each `base_of` asks
  `l7r_gate_core::delta_base::named(root)` (T34's reader) first, its old merge base, HEAD and no-commits fallbacks unchanged. A named
  base reads `the hand-in base (<8 hex>)` as its description.
  - `reviews` `owed.rs` `base_of`: behind `review-gate.sh`'s `reviews owed`. Every reader of the base asks it: `owed_discharged`,
    `all_owed`, `check_declared_as`, `deferred.rs` and `declared.rs`. Each diffs the working tree against the base (`renamed`,
    `touched_code`), so the work uncommitted on the base is judged.
  - `owed` `entry.rs` `base_of`: behind `entry-gate.sh`'s `record-owed`, whose entry half (`owed.rs` `entry_lines`) asks
    `entry::owed`. `moved_anchors` diffs the working tree against the base.
  - **Red first** (observed 2026-11-27, method: `make rust-test CRATE=<crate> ONLY=<test>` with the tests written and the old code in
    place). Each fixture puts another task's staged commit between origin/main and the hand-in base. Each asserts that the old base
    still owes it, that the hand-in base does not, and that the work's own change, staged on the base, is owed:

    | gate | crate, test | passed, failed | red at |
    |---|---|---|---|
    | `reviews owed` | reviews, `owed::tests::at_a_hand_in_the_units_owed_are_the_work_s` | 0, 1 | the staged batch's map `m` still owed its settlement-review and glyph-check |
    | `record-owed`'s entry half | owed, `entry::tests::at_a_hand_in_the_entries_owed_are_the_work_s` | 0, 1 | the staged batch's moved `0001-a.html` still owed |

    After the fix each crate passes whole: reviews 219 of 219, owed 143 of 143 (observed 2026-11-27, method: `make builder-checks`).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| `reviews owed` and `record-owed`'s entry half read the hand-in base | n/a - no map | n/a | none | n/a |

### T42 Approach (checklist part A)

1. **The goal, in the world.** At hand-in, `review-gate.sh` and `entry-gate.sh` owe the builder's work alone: no review unit or entry of
   another batch staged in the clone below it.
2. **The constraints.** FR-002 (a builder's tree meets the refusals the builder can cure), D3's base by phase, D4, T34's one reader.
   Constitution XIII: with the variable unset or empty, each `base_of` returns what it did, and every existing test passes.
3. **Where each comes from.** G: the GM's request behind FR-002 (spec.md). R: plan D3, D4, T34's and T37's sections. O: the red-first
   table.
4. **Do they describe the world here?** Yes: each fixture stands as a phase-1 hand-in tree does, with a staged commit below the base
   and the work staged on it.
5. **The order.** After T37, before T08.
6. **The exits.** Green: the tests and `make builder-checks` of reviews and owed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The red-first table above, and `make builder-checks` over claims, owed and reviews (with T41).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The gates owe less only where a hand-in names its base. At every landing and push the variable is unset or
   empty, and nothing changes. Before the fix, a hand-in could be refused for another staged task's owed review unit or owed entry.

**Found and left?** none. The gates' other readers were checked (observed 2026-11-27, method: each `l7r-gate` call of
`review-gate.sh` and `entry-gate.sh` read). `plan-gate.sh`'s `plan push` and the ranged `git diff` lines take the range the hand-in hands
them. `reviews owed --undrawn` and `--check-declared` read `base_of` or no base. The cohort crate's `rust_landing` and
`counter_only_delta` (`cohort.rs` 486, 571) serve `make cohort-landing`, which runs at landing and not in the hand-in's first pass.

**Performance work?** no.

<!-- plan-archive: archived 2026-11-27 -->
### T08 (phase 1: the first pass at hand-in wired, and `make builder-done` pointed at the hand-in, D3 step 4 and 6, D4)

- **Approach**: in pool tree `diagram-backlog-t269`, on T05-T07, T34/T37/T38/T40-T42 as landed there.
  - **The seam widened** (`rust/gate/crates/land/src/land/hand_in.rs`): T07's `FirstPass` took the tree's path only, and T06's
    `cheap_refusals` needs the spec directory, every task, a note and the base. It now takes `Asked { tree, base, feature, tasks,
    note }`, built in `committed` from the hand-in (`hand.base`, `Found::feature`, `Found::tasks` - a bundle's every task); the
    tests' three closures and `none` (now `#[cfg(test)]`) take it.
  - **The pass** (`pass`, `first_pass`): `cli` hands `first_pass` to `run`, which roots a landing at the builder's TREE, not at
    `cwd` (the registry finds the tree, so `make builder-done` may be run from the clone), its tools where a landing's are
    (`scripts_of`), finds the feature's spec directory in the tree and asks `cheap_refusals(.., &Pass::HandIn { base }, None)`.
    No `deferred` list: an owed claim with a round in flight is quiet (T06), the landing's to wait on - phase 1 has no lane to hand
    it to. The base reaches the gates as `L7R_DELTA_BASE` and the in-process claims as `--delta-base` through T06/T34/T38's own
    code, unchanged here. A pass that cannot be asked is a REASON, never a clear: no spec directory for the feature in the tree
    (said with `make builder-done T=<tasks> F=<feature>`), or a raise (`the first pass could not be asked: <why>`).
  - **Decision: the note is the commit's subject.** A hand-in takes no `NOTE=`, and the tick check refuses an empty note
    (`tick/text.rs` `tick`); it reads the note for nothing else at `landed=false` (`landed_refusal`, the only other reader, is
    asked only at `landed=true`; observed 2026-11-27, method: reading `tick.rs` `checks` and `tick/refusal.rs`). So MSG's subject
    (`Found::message`'s first line) stands in. Label: the algorithmically easier route, the record silent.
  - **The printed line** (`rust/gate/crates/task/src/builder_done.rs` `kept_in`): with `handed_in` the second item is
    `handed in to the lane (make lane for its place)` in place of the `make land` line (D3 step 6, `contracts/lane-cli.md`,
    the task line's words); a plain `builder-done`'s output is unchanged, its tests untouched.
  - **Decision: the literal line, though `make lane` is T11's.** Phase 1's own text says "The coordinator still runs `make land`
    by hand", and no `lane:` target exists until T11 (observed 2026-11-27, method: `grep -n "^lane:" Makefile`, none). The
    task line, the contract and D3 step 6 agree on the words, so they are printed as written (constitution XVI); the session's
    route in phase 1 is kept in `scripts/container/builder-brief.md`'s AT A BUILDER'S END, which now says the hand-in prints the
    lane's line and that the session still runs `make land F= T=` until the lane does. Label: the literal thing, the gap named for
    the session.
  - **The Makefile** (`builder-done`, through `make guard-edit`): the recipe runs `l7r-gate.sh land --hand-in "$(T)" "<F>"`,
    its help line says the hand-in (the apply, the conflict stop and resume, the first pass, `HAND_IN_BASE`), and
    `docs/make-targets.html` regenerated (`make docs`). `MSG`, `GUARD` and `HAND_IN_BASE` reach the binary as make's
    command-line variables, exported to the recipe. Doc rows: `hand_in.rs`'s module doc steps 6 and 8, `builder_done.rs`'s step 6,
    `rust/gate/CLAUDE.md`'s land row.
  - **Red first** (observed 2026-11-27, method: `make rust-test CRATE=rust/gate/crates/land ONLY="land::hand_in::tests"`): with
    `pass`'s `cheap_refusals` call deleted (the pass returning no reason, as `none` did), 19 passed, 3 failed - the plan review
    owed (the hand-in landed, exit 0, where it must refuse), the ledger row owed (the same), and the pass that cannot be asked (no
    raise said); restored, 22 passed, 0 failed.
  - **The tests** (`land/hand_in/tests.rs`, 3 new; the fixture `at_hand_in` takes the landing's `fx` - its tools stubbed, its
    in-process asks faked - adds a pool tree off its clone held by 449 T1 and re-roots the landing at that tree, as `first_pass`
    roots it; each drives `run` end to end): a hand-in whose plan review is owed (`plan-gate.sh` at the base) refused with
    `make plan-delta F=449`, nothing committed, the tree held - then answered and landed on the base, one commit, parent the
    clone's HEAD; one whose ledger row is owed refused with `make ledger-owed WRITE=`, its stub log holding the push's table over
    the TREE and no coverage, `crate-checks`, `done` or `rust` run (FR-002); the real `first_pass` with no spec directory, alone and
    through the hand-in (nothing committed), and `pass` over a tasks.md that is not text (the raise said). The task crate's
    hand-in test asserts the lane's line and no `make land F=`.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the first pass at hand-in, `make builder-done` pointed at it | n/a - no map | n/a | none | n/a |

### T08 Approach (checklist part A)

1. **The goal, in the world.** A builder's `make builder-done` applies the work onto the clone's HEAD, asks the landing's first
   pass there, and commits only work that pass clears, each refusal named with its fixing command (US2).
2. **The constraints.** D3 steps 4 and 6, D4 (the hand-in mode, T06's), FR-002 (no coverage), `contracts/lane-cli.md`'s row,
   D15 (`land.rs` untouched: the wiring is in `hand_in.rs`), constitution XVI (the literal printed line).
3. **Where each comes from.** G: FR-002's request (spec.md); R: D3, D4, T06's and T07's sections; O: the tests above
   (2026-11-27).
4. **Do they describe the world here?** Yes: the tests run the landing's own fixture with a pool tree as `make builder-tree`
   leaves one, the hand-in found through the registry.
5. **The order.** After T06, T07 and T40; before T09's door, T10 and T11.
6. **The exits.** Green: the land and task crates' tests and `make builder-checks`; coverage is the gate's, at the landing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/land rust/gate/crates/task"` green: the land crate 214 passed
   (211 + 3), the task crate 148, 0 failed; lint and format clean (observed 2026-11-27, method: that command, its log's tail).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** none - a wiring of the existing mode, no defect fixed.

**Found and left?**
- The builder never meets its hand-in's refusals: `make builder-brief`'s block ("Do NOT stage, commit, land or push") and
  `builder-brief.md`'s AT A BUILDER'S END have the coordinating session run `make builder-done` after the builder has reported,
  so a conflict or a first-pass refusal at hand-in lands on the coordinator, not the builder with the context (US2's "A refusal a
  builder can answer is answered by the builder that has the context"; observed 2026-11-27, method: reading both).
  Not fixed here: it changes the builders' stop point and the brief's standing block, outside this task's wiring. Filed as T43; lands before T10.

**Performance work?** no - it moves the first pass's refusals from the landing to the hand-in (D4) but makes no step faster and
measures no time.

<!-- plan-archive: archived 2026-11-27 -->
### T43 (phase 1: the builder runs its own hand-in, US2; found by T08's builder)

- **Approach**: in pool tree `diagram-backlog-t269`, on T08 as landed there.
  - **The block** (`rust/gate/crates/task/src/builder_brief.rs` `block`): a `fix` or `closing-half` block gains one line before
    the FILE line - `HAND IN last, review CLEAR: make builder-done T=<task> F=<feature> MSG="<subject>" [GUARD="<why>"]`, a
    conflict resolved in the tree, its paths `git add`ed and the command rerun, a refusal answered and rerun or a claims one
    reported verbatim, the outcome and the done ref reported - and its last line reads `Commit only by make builder-done; never
    land or push; never rewrite history.` in place of `Do NOT stage, commit, land or push; never rewrite history.` Every other
    line of the old wording is kept, and the 2,000-character cap holds (the longest block 2,019 characters on the first wording,
    cut until the test passed; observed 2026-11-27, method: the test's count).
  - **Decision: the hand-in for a fix and a closing half only.** The hand-in's first pass asks each task's tick check
    (`hand_in.rs` step 6, `cheap.rs` `first_pass`), whose `approach_refusal` (`tick/refusal.rs` `refusal`) refuses a task whose
    Approach block is its stub - a build half's always is (its closing half writes it) and a measurement writes no plan section
    (observed 2026-11-27, method: reading those three files; not run). Their blocks keep `Do NOT stage, commit, land or push`, and
    the session hands them in, as before. Label: the algorithmically easier route, the gap filed (T44).
  - **The wrap-up band** (`rust/guard/src/guards/context_cap_hooks/band.rs` `MAKE`, through `make guard-edit`): `builder-done`
    added, so a builder past the 300k cap can still run its stop point's last step; a conflict there needs an edit the band
    refuses, so it goes to the handoff (the doc says so). The band's refusal text lists it (`context_cap_hooks/tests.rs`).
  - **The docs**: `scripts/container/builder-brief.md` - a new bullet, THE BUILDER HANDS IN ITSELF, with its why, the one hand
    `git add` a pool tree allows (a hand-in conflict's paths), the claims exit and the band; AT A BUILDER'S END now the session's
    steps where the builder has not handed in. `scripts/container/builder-report-format.md` - STATE carries the hand-in's outcome
    (`handed in: <ref> <commit>` | `refused:` | `conflict:`), COMMIT the next-dispatch line it printed. `builder_done.rs`'s step 6
    and `docs/efficiency-tooling.md`'s row (stale since T08: it still named `make carry` as printed) say who runs it.
  - **The guards, probed** (observed 2026-11-27, method: the real dispatcher `/diagram/scripts/hooks/l7r-guard.sh PreToolUse`
    fed a synthetic Bash event, cwd this pool tree, an `agent_id`, no transcript): `cd <tree> && export ... && make builder-done
    T=T43 F=461 MSG="..."`, the same with `GUARD="..."`, and `cd <tree> && git add <path>` - each exit 0, no output. The
    builder-brief guard judges only an Agent or Workflow dispatch, never a Bash call; the guard-file guard's shell route judges
    the files a command writes, and `make builder-done` names none (its own in-process copy of the list asks `GUARD=`); the
    repo-safety guard judges git at a command position, a force push, a rewrite or the mount, none of which `make builder-done`
    is. The one guard that refused it was the wrap-up band (above), past the cap only.
  - **Red first** (observed 2026-11-27, method: `make rust-test CRATE=... ONLY=...`): `builder_brief::tests` with the new
    assertions on the old code, 5 passed, 1 failed (`each_kind_s_block_opens_with_its_marker_and_stays_short`); after, 6 passed.
    `guards::context_cap_hooks` with `builder-done` asserted let through and listed, 27 passed, 2 failed
    (`each_stop_point_step_is_let_through`, `the_bands_answers_and_records`); after, 29 passed.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the builder's own hand-in | n/a - no map | n/a | none | n/a |

### T43 Approach (checklist part A)

1. **The goal, in the world.** A fix or closing-half builder ends by handing its own work in, so a conflict or a first-pass
   refusal meets the builder that has the context (US2), and the session carries and lands.
2. **The constraints.** US2, FR-002 (no coverage at hand-in), D3 and D4, T08's wiring; the block's 2,000-character cap
   (`agent-prefix-hooks`); the brief's other rules kept whole; the wrap-up band (451 T417).
3. **Where each comes from.** G: US2's words (spec.md); R: D3, D4, T08's section; O: the probes and tests above (2026-11-27).
4. **Do they describe the world here?** Yes: the probes ran the live dispatcher on this pool tree; the band's test drives its
   judge.
5. **The order.** After T08; before T10.
6. **The exits.** Green: the task and guard crates' tests and `make builder-checks`; coverage is the gate's, at the landing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/task rust/guard"` green (observed 2026-11-27, method: that
   command, its log's tail).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** the band refused a capped builder's `make builder-done`, its stop point's new last step: fixed here.

**Found and left?**
- A build half's or a measurement's hand-in is refused by its own first pass: the tick check's `approach_refusal` refuses a stub
  Approach block, which those kinds always have, so since T08 neither can hand in, whoever runs it (observed 2026-11-27, method:
  reading `hand_in.rs`, `cheap.rs` and `tick/refusal.rs`; not run). Not fixed here: it needs a hand-in mode of its own, a
  mechanism outside this task's one job. Filed as T44; lands before T10.

**Performance work?** no - it moves who meets a hand-in's refusals, and measures no time.


<!-- plan-archive: archived 2026-11-27 -->
### T44 (phase 1: a build half's and a measurement's hand-in passes its own first pass; found by T43's builder)

- **Approach**: in pool tree `diagram-backlog-t269`, on T43 as landed.
  - **What refused, measured** (observed 2026-11-27, method: `scripts/gates/l7r-gate.sh tick --land-check 461 "probe note" T44`
    on this task's own unfilled stub): TWO reasons, not the one the task line named - the tick's plan gate (`tick_gate_in`: "461's
    plan decisions have no current CLEAR review", the stub's two blocks unreviewed, since `status.rs`'s `written_only` keeps an
    unwritten stub owed at its own task's tick) and `approach_refusal` (part A item 12 unanswered). The other gates, asked the same
    way on the same stub: `scripts/gates/plan-gate.sh HEAD~3` with `L7R_LAND_TICKS=T44` exit 0, silent (its push form drops an
    unwritten stub); `l7r-gate push-checks <tree> --every` (the first pass's skips) exit 0.
  - **The mode** (`rust/gate/crates/task/src/tick/refusal.rs`): `Section { Owed, Later }` on the tick's `Ask`, `Owed` by default;
    at `Later` the plan gate's ask of the task and the Approach block's ask are put off, every other ask kept (the task line, the
    boxes, waits, the arbiter fix, the checkpoint, a task built inside another's - its host's CLEAR still asked - the wording, the
    closing check). `tick::checks` takes it; `l7r-gate tick --land-check` and `make tick`/`make land`'s tick ask `Owed`.
  - **Where the mode comes from**: `Pass::HandIn { base, section }` (`land/cheap.rs`), set by `land/hand_in.rs`'s `section_of` from
    `Found::kind` (`task/builder_done.rs`) - the last `brief` line of the pool's log for the tree and its holder since the take,
    whose `kind` `make builder-brief` writes; `entry_of` now reads the same lines (`briefs`). `build-half` and `measurement` give
    `Later`; `fix`, `closing-half` and a tree no brief names give `Owed`. `Pass::Landing` is always `Owed`.
  - **Decision: the kind from the pool's log, never an argument or the environment.** A `KIND=` on `make builder-done` would let a
    fix's builder skip its own review; `tick_env` falls through to the process's environment, so an exported mode would loosen
    `make land`. Label: the algorithmically easier route that cannot loosen the landing.
  - **Decision: a measurement's record stands in for its section** (`hand_in.rs` `record_refusal`): its hand-in is refused while the
    work staged against the base holds nothing under `dev/measurements/`, the fix printed. A file present, its content the
    reviewers' - the algorithmically easier stand-in. A build half gets none: its handoff lives in the git directory, not the work,
    and `make builder-brief` already notes a closing half briefed before it is written.
  - **The block** (`task/builder_brief.rs`): every kind carries the HAND IN line, worded after its stop point - `review CLEAR` (fix,
    closing half), `the handoff written` (build half), `the record written` (measurement) - with `your one commit`, and every
    block ends `Never land or push; never rewrite history.` (the hand-in line says what commits). To keep under the 2,000-character
    cap (`agent-prefix-hooks`; the build half with every option given measured 2,256 in the test on the first wording, observed
    2026-11-27, method: the test's count): the CHECKS line's coverage-repair exception is a fix's alone (a repair is briefed as a
    fix), "Report the outcome and the done ref" dropped (the report format's STATE carries it, T43), the LOAD line's "(451 T321)"
    dropped and the ORDER, build-half STOP POINT and coverage lines shortened - 1,982 after (the test's paths, a `ONLY=` run; the
    whole crate's run reads about 4 more, its directories' counters longer), the test passing.
  - **The docs**: `scripts/container/builder-brief.md`'s THE BUILDER HANDS IN ITSELF (the kinds, the two asks put off, the kind's
    source, the record, the cap) and AT A BUILDER'S END (the session hands in only a builder stopped short); `builder_done.rs`'s
    step 6 and `hand_in.rs`'s step 6. The Makefile's `builder-done` line is still true and is a guard file: left.
  - **Red first** (observed 2026-11-27, method: `make rust-test CRATE=rust/gate/crates/land ONLY="land::hand_in::tests"` with the new
    tests on the old code): 24 passed, 2 failed (`a_build_half_hands_in_with_its_section_still_to_come`,
    `a_measurement_hands_in_its_record_in_place_of_its_section`); the two that pin the strict side
    (`a_fix_a_closing_half_and_an_unbriefed_tree_still_owe_the_section_at_hand_in`,
    `a_build_half_s_tree_still_owes_its_section_at_the_landing`) passed on the old code, as they must. After: 27 passed, with
    `a_measurement_s_record_that_cannot_be_looked_for_is_a_reason` (its `git diff` given a `--`, so a bad base is a bad revision,
    never a path). `tick::tests::a_section_owed_later_puts_off_only_the_plan_gate_and_the_approach_ask` pins the mode at the tick's
    level, `builder_done::tests::the_kind_is_the_tree_s_last_brief_since_its_take` the kind's source. `make builder-checks
    CRATE="rust/gate/crates/task rust/gate/crates/land"`: task 150 passed, land 219, lint and format clean.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the hand-in's section mode | n/a - no map | n/a | none | n/a |

### T44 Approach (checklist part A)

1. **The goal, in the world.** Every kind of builder hands its own work in (US2): a build half with its section still to come, a
   measurement with its record in its place; the landing still owes every section.
2. **The constraints.** US2, FR-002 (no coverage at hand-in), D3 and D4 (the hand-in's first pass), T08's and T43's wiring; the
   block's 2,000-character cap; the tick at a landing unchanged.
3. **Where each comes from.** G: US2's words (spec.md); R: D3, D4, T43's section; O: the probes and tests above (2026-11-27).
4. **Do they describe the world here?** Yes: the probe ran the real tick check on this task's own stub; the tests run the real first
   pass end to end through the hand-in.
5. **The order.** After T43; before T10.
6. **The exits.** Green: the task and land crates' tests and `make builder-checks`; coverage is the gate's, at the landing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/task rust/gate/crates/land"` green (observed 2026-11-27, method:
   that command, its log's tail).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** the cap's room given first: the block's lines shortened, nothing a builder needs cut (above).
12. **Before any fix.** a build half's or a measurement's hand-in refused whoever runs it, since T08: fixed here.

**Found and left?** none.

**Performance work?** no - it lets two kinds of builder hand in themselves, and measures no time.


<!-- plan-archive: archived 2026-11-27 -->
### T13 (D1: the lane's tree, the worktree kept and its warm cache the lane's)

- **Approach**: the registry's lane holder is one word, `builder_pool::LANE` (`lane`), written as the tree's only task with no feature
  (`Tree::lane()`, `holder()` printing `lane`): never free, so no handout takes it; naming no feature, so no landing's freeing step
  (`landed`) reads it; and it is what the cache sweep already keeps (`evict.rs`, 451 T526: `-land` name, or `lane` as feature or
  task). THE BUILDERS' READING LEAVES IT OUT: `builder_pool::read` is now the builders' trees and `read_all` the registry whole, read
  by its one writer (`builder_tree.rs`, every read there) and by the sweep's kept trees (one word in `evict.rs`). Why not a lane
  tree every reader sees, as the advisor first put it: every count of builders' trees would count it - an `alone` queue entry waits
  while any tree is held (`builder_queue.rs`, `f.held`), the pool-idle rule's `held >= L7R_BUILDERS`, the sampler's and
  `task-time`'s held counts, the brief guard's pool - so each reader would need its own fix; left out by `read`, all of them are
  right by construction, and the one writer is the one place that must not drop it (`builder_pool::write` has no other caller,
  read 2026-11-27 by grep). In `builder_tree.rs`: the cap counts `builders(&trees)`, the lane's not (take, adopt, the cold tree's
  `N of cap`, `list`'s header, which adds `, and the lane's tree`); the word is reserved - a take, release, landing (exit 0, said)
  or adoption naming task `lane` is refused, and `holds` never matches a lane tree; `adopt` of the lane's path (`L7R_LANE_TREE`, a
  path or a name beside the clone, else `<clone>-land`) passes the `-land` filter, writes the lane holder, ignores the cap, and is
  refused with a `T=` or a second lane; `builder-tree lane` - the runner's call at a batch's start through `cli` (T14), no make
  target (T12 holds the Makefile) - fetches `origin main` and brings the registry's lane tree to `origin/main` by land-alone.sh step
  4's literal rule (`reset -q --hard`, `clean -fdq`, `checkout -q --detach`), logging a `lane` line; none adopted is refused with
  the `make builder-tree-adopt TREE=` to run, never made (D1 priced a new tree cold and declined it), and a tree gone from disk with
  the drop and the adoption.
- Red first (2026-11-27, `make rust-test CRATE=rust/gate/crates/task ONLY=builder_tree::tests::lane` on the old code): 0 passed, 2
  failed - the `-land` adoption refused as "not a builder's worktree", and `lane` the usage. Green: 3 of 3 lane tests (a third,
  the knob's, needs the new `Env` field), task 154 of 154 (the old adoption test now refuses `repo-review` where it refused
  `repo-land`, which is the lane's), guard shared 602 of 602 (the registry test's lane case), guard 628 of 628 (the sweep's lane
  case, red under `read`, green under `read_all`); `make builder-checks CRATE="rust/gate/crates/task rust/guard/shared rust/guard"`
  clean; the builder-pool, pool-idle and builder-brief suites 17, 33 and 32 passed. The stopped carry case: a cherry-pick left
  conflicted in the lane's tree is gone after `lane` (`CHERRY_PICK_HEAD` cleared by `reset --hard`), tested.

### T13 Approach (checklist part A)

1. **The goal, in the world.** `<clone>-land` is in the pool as the lane's tree: no builder is handed it, the pool's four builder
   slots are all builders', its 39 GB cache (measured 2026-11-27 (du), D1's table) is kept warm for the lane's gates, and each batch starts it at `origin/main`.
2. **The constraints.** D1 (the tree, the holder, the cap, the knob, step 4's rule kept), 451 T526's note on T13's line (write the
   `lane` holder at adoption), the pool's rules in `builder_tree.rs`'s header (membership is the registry; a rename chills a cache).
3. **Where each comes from.** R: plan.md D1, tasks.md T13's line; O: the registry's readers and its one writer, read 2026-11-27
   by grep; `evict.rs`'s lane rule, read the same day.
4. **Do they describe the world here?** Yes: `land-alone.sh` makes and resets `<clone>-land` (its `WT`, lines 550-554), and the
   sweep's kept-tree rule already names both marks.
5. **The order.** After T11; beside T12 (the runner's files and the Makefile untouched); before T14, whose runner calls `lane`.
6. **The exits.** Green: the lane tests and `make builder-checks` above. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: every registry reader found by one grep, each judged left-out-is-right.
8. **The budget.** One landing.
9. **Done, measured.** The tests above green; after the landing the session adopts the real tree once
   (`make builder-tree-adopt TREE=/diagram/.clones/diagram-backlog-land`) and `make builder-trees` lists it held by `lane`.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** n/a: new behavior, no defect fixed.

**Found and left?**
- A hand `git worktree remove` of the lane's tree or an `rm` of its cache is not refused: `builder_pool_hooks` reads `pools`,
  which leaves the lane out (it was outside the pool before this task too); its visible effect, a cold rebuild of its 39 GB cache (measured
   2026-11-27 (du), D1's table) at the lane's next gate. Not fixed here: a guard's case and suite are a job of their own past this brief's one. Filed as T45; lands before T22.
- The root Makefile's `builder-tree-adopt` help line and `docs/make-targets.html` name neither the lane's adoption nor `builder-tree
  lane`; a reader of `make help` adopting `-land` is not told it becomes the lane. Not fixed here: T12 holds the Makefile. Filed as
  T46; lands before T22.

**Performance work?** no

<!-- plan-archive: archived 2026-11-27 -->
### T12 (D2: phase 2's runner, the process the lane's later tasks run their batches in; lands after T11)

- **Approach**: `rust/gate/crates/lane/src/runner.rs` (new, with `runner/tests.rs`): `start` probes the lock, spawns `setsid
  <exe> lane --work <common>` from the common directory with stdio on /dev/null and every inherited fd past 2 marked CLOEXEC
  (`pages`' runner's measured reason), and waits `START_WAIT_S` for the RUNNER to hold `l7r-lane/lane.lock`, printing its pid; a
  held lock is a no-op naming the holder's pid (the pid read only while the lock is held, so a killed runner's stale pid names
  nothing). `stop` writes `l7r-lane/stop-request` keyed by the runner's pid and waits `STOP_WAIT_S`; `NOW=1` sends TERM to the
  runner's process group, KILL past the wait, and the stopper writes the `stop` line. `work` is the loop with every seam injected
  (clock, sleep, hand-ins, resume, step): its own stop request, a hand-in commit not seen before or a batch run resetting the idle
  clock, `LANE_IDLE_S` ending it with `stop why "idle"`, a failing step or resume with `stop why "error: <e>"`; at start it writes
  `start {pid, why}` and resumes the log's last open batch (data-model.md, "Recovery"). `work_cli` is the detached runner with the
  production seams (hand-ins as `make lane` reads them; `step` and `resume` stand-ins T14 fills). `lane.rs` gains the verbs
  `start`, `stop`, `stop --now`, `--work <common>` (`make lane-start`, `make lane-stop [NOW=1]`); the binary's `land` arm calls
  `on_hand_in`. The stall watchdog (`stall_watchdog_hooks/pass.rs`) learns the runner's exact argv. `dev/audits/lane-runner.md`
  covers the knobs.
- **Decision 1 - the lock is the truth, the pid secondary.** The starter never holds the lock across the spawn: it probes, spawns
  and waits for the runner to take it; a racing second runner loses `flock -n` and leaves with exit 0. Label: convention (the
  project's runner pattern, `make page-session`'s).
- **Decision 2 - the runner's `start` and `stop` lines name no batch.** T11's `state_of` reads a `stop` naming a batch as
  `stopped`, which Recovery skips; a `NOW=1` kill mid-batch must leave the batch resumable. Pinned in two tests (observed 2026-11-27, method: the build half's `runner::tests`, read in the tree). Label: the easier
  route (T11's mapping kept, nothing moved in `state_of`).
- **Decision 3 - a stop request is keyed by pid**, and one naming another pid is dropped by the next runner at its start (a request
  a killed runner never read must not stop its successor). Label: convention.
- **Decision 4 - the idle clock runs from the newest NEW hand-in (or a batch run), never from "nothing waiting".** Before T14 a
  waiting hand-in would otherwise keep the runner up for ever. Hand-ins present at the start count as the first arrival. Label:
  GUESS beside `LANE_IDLE_S` (D2's knob, 3600 s).
- **Decision 5 - recovery names the open batch and hands `resume` the batch's own reading** (`remaining`: its changes less its
  own ejections and what `origin/main` holds); bringing the tree to `origin/main` and running the rest is T14's seam. Until T14 the
  open batch is named on the start line (`why: "resume <batch>"`) and left open. Label: the easier route (D2, data-model.md's
  Recovery, split at T14's seam).
- **Decision 6 - a hand-in starts the runner only from phase 2's base, `HAND_IN_BASE=origin`.** D2 says "every hand-in,
  idempotently"; read by phase, because in phase 1 the coordinator lands by hand and, once T14 lands, a runner batching the same
  hand-ins would race it. `on_hand_in` (wired in the binary's `land` arm, `land_or_hand_in` in `rust/gate/src/lib.rs`, not in
  `builder_done.rs` or `hand_in.rs`: `task` cannot depend on `lane`) passes through any verb but `--hand-in`, a refused hand-in and
  any base but `origin`; the start's failure never changes the hand-in's exit. T22 flips the base, which switches this on with no
  further edit. Label: deliberate deviation from D2's literal "every hand-in", for phase 1 only (the plan's own phase split, D3's
  base by phase).
- **Decision 7 - the stall watchdog leaves unjudged only the session that waits on the lane.** The plan says only that the
  watchdog "learns its argv"; the use made of it (`stall_watchdog_hooks/pass.rs`, `lane_works`): a session is not judged a stall
  while BOTH hold - the clone's runner lives (`runs_lane`, the EXACT argv `<dir>/l7r-gate lane --work <common>`, canonicalized,
  `<clone>/.git` as the common directory); and a `l7r-gate lane wait` (`waits_on_lane`, exactly that argv) that THIS session
  started runs with its working directory in the clone - the wait descends from the session's registry pid by its parents' `stat`
  (`descends`, bounded at 64 steps, a GUESS well past any shell's nesting). Why: D9 has the coordinator end its turn on a
  backgrounded `make lane-wait` while a batch runs, and a stall nudge is a wake FR-005 does not list. Another session of the same
  clone, whose process the wait does not descend from, is judged as before (tested: a second session of the clone judged while the
  first waits; an entry with no pid, a chain reaching init, a missing parent and a cycle exempt nothing). The wait is T20's command,
  so until T20 the exemption holds for no session; after it, it lasts while the session's wait runs, not while the runner idles.
  The build half's form (the runner alone exempting every session claiming the clone) was ruled NOT LEGITIMATE at this section's
  first plan review, and a clone-wide wait with page sessions left out at its second (2026-11-27: nothing tied the wait to the
  session judged); narrowed here to the session's own wait. Label: the easier route (the page-session retry exemption's form,
  `in_retry_wait`, beside it).
- **Decision 8 - the timing knobs** `POLL_S` 5 s, `START_WAIT_S` 5 s, `STOP_WAIT_S` 10 s and `TAKE_S` 1 s: GUESS, each beside its
  constant and in `dev/audits/lane-runner.md`; `LANE_IDLE_S` and `LANE_POLL_S` read from the environment, a non-number refused
  (exit 2).
- **Decision 9 - the runner takes its lock with a bounded retry, `flock_within(.., TAKE_S)`, not one try.** `held()`'s probe takes
  the lock for an instant when it is free, so a start polling `holder()` could beat the runner's single try and leave no runner.
  Measured after (2026-11-27, a scratch repository, 200 `lane start` / `lane stop --now` cycles in a loop): 200 started, 0 runners
  left. Label: GUESS (`TAKE_S`).
- **For T22 - the base must flip in one place.** `land_or_hand_in` reads the raw environment (`std::env::var("HAND_IN_BASE")`)
  while the land crate's `hand_in.rs` treats unset as `clone`; they agree today (unset is phase 1 in both). If T22 flips the base by
  changing `hand_in.rs`'s DEFAULT rather than setting the variable, the land crate hands in on `origin/main` while `on_hand_in`
  still sees unset and never starts the runner. T22 therefore flips both together - one public reading of the knob in the land
  crate that `land_or_hand_in` asks too - and its test asserts a hand-in with `HAND_IN_BASE` unset starts the runner. Written on
  T22's line in tasks.md.
- **For T14 - a runner started by a hand-in inherits that call.** It runs `current_exe()`, the POOL TREE's build of `l7r-gate`
  (rebuilt or recycled under it with the tree), and keeps `make builder-done`'s environment for its life (`MSG`, `GUARD`, `T`, `F`,
  `L7R_GATE_TREE`, which `gate_tree()` reads); T14 is the first task to run `make land` from the runner, where `T` and `F` from the
  environment would reach make's variables and `L7R_GATE_TREE` would point the gate at the pool tree. T14 clears it: `start`'s
  spawn removes those variables, and the runner runs the binary of the lane tree's `scripts/gates/l7r-gate.sh` rather than the
  caller's. Dormant until then: `make lane-start` from a session is the only start before T22's base (Decision 6). Written on T14's
  line in tasks.md.
- Red first (2026-11-27): the lane crate's `runner::tests` against signature stubs, 0 passed, 11 failed; after, 13 of 13 (with the
  later stop-hard and real-lane tests), the lane crate 25 of 25, the binary 10 of 10. The watchdog's `pass::tests` with
  `lane_works` stubbed false, 16 passed, 1 failed; after, 17 of 17 (the guard crate 627 of 627). Its narrowed form (Decision 7)
  against a wait not tied to the session (`descends` bypassed), 16 passed, 1 failed, at the second session's judgment; after, 17
  of 17, the guard crate 629 of 629. The lane verb test
  (`lane::tests::the_runner_s_verbs_are_asked_of_the_clone_s_common_directory`) with T11's refusals put back (the four verbs
  unmatched), 0 passed, 1 failed. Not run red: the binary's `land` arm (`land_or_hand_in`), which only reads the variable and calls
  `on_hand_in`, tested whole by `a_hand_in_starts_the_runner_only_from_phase_two_s_base_and_only_when_it_succeeded`; the stall
  watchdog's hook suite gained no shell case (an exact four-word argv ending in `l7r-gate` needs a compiled stand-in), the Rust
  unit test covering the matcher over a fake `/proc`. Live (2026-11-27, a scratch repository, the tree's binary through
  `scripts/gates/l7r-gate.sh`): a start read through a pipe returned at once (pid = process group = session); a second start named
  it; `LANE_IDLE_S=3` stopped it `idle` within one poll; a soft stop and `NOW=1` each ended one with its line; an open batch line
  made the next start's line `why: "resume 461-1"`, the batch still `carrying` in `make lane`. Nothing was run against the real
  clone's lane.

### T12 Approach (checklist part A)

1. **The goal, in the world.** One runner a clone, started by `make lane-start` (and, from phase 2's base, by each hand-in),
   that outlives the turn that started it, ends itself when idle or asked, survives a kill by its log, and is never mistaken by
   the stall watchdog for a stalled session; T14 fills its batch step.
2. **The constraints.** D2 (the detached runner, its lock, its idle stop, `make lane-stop`), D3 (the base by phase), D8 (a JSON
   line a transition), D9 (the coordinator waits in the background), FR-005 (the wakes allowed), data-model.md ("Recovery", the
   `start` and `stop` events), contracts/lane-cli.md (the verbs), rust/gate/CLAUDE.md (a crate's wiring, every line covered by its
   own tests).
3. **Where each comes from.** R: plan.md D2, D3, D8, D9; data-model.md; contracts/lane-cli.md; spec FR-005. O: the 200-cycle
   start/stop loop and the live scratch-repository runs above (2026-11-27); `pages`' runner's measured fd leak (the CLOEXEC).
4. **Do they describe the world here?** Yes: the common directory is the one `make lane` reads (T11), the hand-ins are read as it
   reads them, and the live runs above wrote and read `l7r-lane/` in a scratch clone's common directory.
5. **The order.** After T11 (the crate and its log); before T14 (the batch step and resume), T20 (the wake-up, `make lane-wait`)
   and T22 (the base flipped to `origin`, which switches Decision 6 on).
6. **The exits.** Green: the lane crate's tests (a second start a no-op, the idle stop, a killed runner's batch resumed from its
   log), the watchdog's tests, `make builder-checks` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one runner, one lock; the start race found by the advisor was measured closed (Decision 9); the watchdog's exemption narrowed at review rounds 1 and 2 (Decision 7).
8. **The budget.** One landing.
9. **Done, measured.** The tests above green and the live start/stop/idle/resume runs above, 2026-11-27.
10. **Before moving a constant.** n/a: new knobs, each labeled GUESS beside its constant and audited.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** n/a: new code, no defect fixed.

**Found and left?**

- The stall watchdog's long-run warning (`LONG_RUN`, 1800 s, its GUESS knob in `pass.rs`) would still nudge the coordinator over
  its own backgrounded `make lane-wait` past 30 minutes, a wake FR-005 does not list, each one 540k-966k tokens (measured 2026-11-27 (the transcript's usage fields), D9; spec.md's night). Not fixed here: `make lane-wait` is
  T20's command and does not exist yet. Filed as T47; lands before T22 (with T20, whose `make lane-wait` it exempts, so no
  coordinator waits on the lane without it).

**Performance work?** no


<!-- plan-archive: T13 to T13 moved to plan-done.md, 2026-11-27 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-27 -->
### T09 (D14, the handout half: a closing half no longer waits for its build half's carry)

- **Approach**: built in pool tree `diagram-backlog-t271`, in the task crate only (`builder_tree.rs` keeps T13's edits whole: the
  call site in `take`, one `Env` field and its words).
  - **The handout builds on the commit** (`builder_done::build_on`, new): in `take`, after the hold is saved and the registry's
    turn given back (an apply can outlast a waiting command's 100 tenths), and before the pre-warm reads the tree, each of
    `to_carry`'s commits of the tasks (one a bundle, oldest first, the land's own reading) is applied onto the tree - just brought
    to the clone's HEAD - by T05's command door, `l7r-gate land --carry --no-commit "" <sha>` run IN the tree (`Env.apply`, the
    gate binary's words from `current_exe` as the sampler's are; `L7R_GATE_TREE` removed as the pre-warm removes it, since `land`
    reads its root from the working directory). Each applied commit writes a `builds-on` line to the pool's log (the tree, the
    holder, the commit), and the handout says `builder-tree: it builds on <ref> (<sha>, "<subject>"), not yet carried: applied onto
    the clone's HEAD uncommitted - the builder's done supersedes it`. Why a command and not in process: T05's section - `task`
    cannot build on `land`.
  - **The hand-in half: one ref.** `Found::unready` (so `make builder-done` and T07's hand-in alike) reads the hold's
    `builds-on` lines since its take (`built_on`, over the shared `since_held` that `briefs` now uses) and `waits` passes over a
    done commit so built on; `kept_in` then writes the hold's commit over that ref - one ref, its commit holding both halves on
    the handout's base. A done commit NOT built on by the tree's handout (a ref written by hand, a tree held some other way) is
    still refused, never written over (`a_done_commit_not_yet_carried_is_never_written_over`, unchanged). The `superseded` line
    of the lane's log, and the open-batch rule, are T14's (D14's other half).
  - **Decision: an apply that does not end verified refuses the handout** (exit 2, a conflict no rule resolves; exit 1, its end
    not verified; a program that does not start): the tree is put back clean at the clone's HEAD (`reset --hard`, `clean -fd`:
    the handout had brought it there with nothing held), the hold released, nothing logged as built on, and the refusal names the
    apply's own words and the carry to run first - today's wait. The record is silent on a handout's conflict; the algorithmically
    easier route is taken (the root CLAUDE.md's rule): a conflicted tree handed to a fresh builder, its pre-warm compiling markers,
    was the other. Label: the easier route.
  - **Decision: with no apply program known (`Env.apply` empty) the handout waits as before** (`handout_waits`, 451 T398's
    refusal kept): the live `Env` always has the binary, so this is the tests' fixture and a binary-less caller's backstop.
  - **Words that became false, restated**: `make builder-done`'s two NEXT lines (a closing half "is dispatched after the commit is
    carried" / "waits for this commit") now say its handout builds on the commit; `builder_done.rs`'s module doc step 1;
    `hand_in.rs`'s step 1; `rust/gate/CLAUDE.md`'s task row; `scripts/container/builder-brief.md`'s "THE ONE EXCEPTION to
    dispatch-first" paragraph.
  - **Red first** (observed 2026-11-27, method: `make rust-test CRATE=rust/gate/crates/task ONLY="builder_done::tests"`, the new
    test `a_closing_half_handed_out_before_its_build_half_s_carry_builds_on_it_and_its_done_leaves_one_ref` written with only the
    `Env.apply` field added): 15 passed, 1 failed - the handout refused with 451 T398's carry line. After: green, with
    `a_handout_whose_apply_does_not_end_verified_is_refused_with_the_tree_put_back_free` (exit 2, exit 1 and a missing program,
    each: refused, the tree clean at HEAD and free, no `builds-on` line) and `apply_words` asserted beside `sampler_words`; the
    old handout test kept as `with_no_apply_program_...`. The door's words are asserted exactly (the tree it ran in, `land --carry
    --no-commit "" <sha>`), so the stand-in stays tied to T05's sha-alone test
    (`a_commit_the_clone_holds_is_applied_by_its_sha_alone_and_its_done_ref_kept`, the land crate).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the handout's apply and the done's supersede | n/a - no map | n/a | none | n/a |

### T09 Approach (checklist part A)

1. **The goal, in the world.** A task's closing half is handed its tree while its build half's done commit still waits on its
   carry, the build half's work in the tree uncommitted, and its done leaves one done ref whose commit holds both halves.
2. **The constraints.** D14 (the handout half), D3's no-commit form reused through T05's command door, T07's hand-in reading
   `Found::unready`, D15 (no lane code here), T13's `builder_tree.rs` edits kept whole; no history rewritten.
3. **Where each comes from.** G: the GM's request behind FR-002 (spec.md); R: D14, T05's and T07's sections; O: the scratch-clone
   tests above (2026-11-27).
4. **Do they describe the world here?** Yes: the tests take a real pool tree, a linked worktree of the fixture's clone, as
   `make builder-tree` does (observed 2026-11-27, method: the crate's `world` fixture, as T07's).
5. **The order.** After T05 and T07; before T16 (a repair's handout applies its ejected commit the same way) and T14.
6. **The exits.** Green: the task and land crates' tests and `make builder-checks` as below; coverage is the gate's, at the landing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/task rust/gate/crates/land"` green, the task crate 156 passed
   (154 + 2) and the land crate 219, 0 failed (observed 2026-11-27, method: that command, its log's tail).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** n/a - not a defect fix: a new behavior D14 decides (a closing half's tree idle until a carry).

**Found and left?**
- The queue still reads a closing half as `waiting` on its own task's carry (`rust/guard/shared/src/builder_queue.rs`, `state()`,
  item 5; observed 2026-11-27, method: reading `state()`), so `make builder-next`, `make builder-done`'s next dispatch and the
  pool-idle guard never name the entry this handout now serves: the visible effect, a closing half not offered until the carry.
  Not fixed here: a guard crate's edit, outside this task's one job and crate. Filed as T48; lands before T16.

**Performance work?** no - its line carries no `[perf]` tag; it removes a wait in the builders' loop as D14 decides, measured by
phase 5, not by this task.

<!-- plan-archive: archived 2026-11-27 -->
### T48 (T09's found-and-left: the queue read a closing half as waiting on its own task's carry)

- **Approach**: built in pool tree `diagram-backlog-t271`, in the guard's shared crate only. `builder_queue::state()` loses its
  item-5 branch that returned `waiting` on "the carry of <task>'s done commit (make builder-trees)" for an entry whose OWN task's
  done ref still stands: since T09 `make builder-tree` applies that commit onto the handout uncommitted and the entry's
  `make builder-done` supersedes the ref, so the wait guarded nothing. A `waits=` task's carry still holds an entry (the
  `waits` closure's `uncarried` test, unchanged): only the entry's own task's handout builds on the commit. The `built` state's
  words ("the carry of <task>'s done commit owed") are kept - the build half's own entry still owes its carry, and
  `make builder-trees` still lists it. `make builder-next`, `make builder-done`'s next-dispatch line and the pool-idle Stop
  guard all read `shared::builder_queue` (`next`, `idle`), so the one branch removed changes all three; no gate or guard file
  edited. The module doc's item 5 restated.
  - **Red first** (observed 2026-11-27, method: `make rust-test CRATE=rust/guard/shared ONLY="builder_queue::tests"` on the old
    `state()` with the tests below written): 17 passed, 2 failed -
    `a_task_just_done_and_the_two_halves_of_one_task_are_never_ready_too_soon` (its closing half asserted READY while T1's
    done commit is uncarried; beside it a `waits=T1` entry asserted still `waiting` on T1) and the new
    `a_closing_half_before_its_build_half_s_carry_is_what_a_free_tree_is_idle_over` (a real clone with the done ref standing
    and one `done` line: `idle` says the free tree is idle over `make builder-brief T=T3 F=451 KIND=closing-half ENTRY=2`; it
    said `Quiet`). After: 19 passed.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the queue's state of a closing half before its carry | n/a - no map | n/a | none | n/a |

### T48 Approach (checklist part A)

1. **The goal, in the world.** A closing half whose build half is done but not yet carried is READY in `make queue`, offered by
   `make builder-next` and `make builder-done`, and held over by the pool-idle guard; an entry that `waits=` on that task still
   waits for its carry.
2. **The constraints.** D14 (T09's handout half: a closing half no longer waits for its build half's carry); the queue's
   overlap rule and `waits=` semantics unchanged; no history rewritten.
3. **Where each comes from.** G: the GM's request behind FR-002 (spec.md); R: D14 and T09's section; O: the tests above
   (2026-11-27).
4. **Do they describe the world here?** Yes: the idle test builds a real clone with a done ref under `refs/l7r/done/` and a
   pool log, as `facts` reads them (observed 2026-11-27, method: the crate's `world` fixture).
5. **The order.** After T09 (whose handout makes the wait needless); before T16.
6. **The exits.** Green: `make builder-checks CRATE="rust/guard/shared rust/guard"` and the pool-idle suite. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/guard/shared rust/guard"` green - shared 603 passed, guard 629, 0
   failed - and `tests/hooks/test-pool-idle-hooks.sh` 33 passed, 0 failed (observed 2026-11-27, method: those commands, their
   logs' tails).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A coordinator would see the closing half offered at once, where it was listed `waiting` until the
    carry and a free tree stood idle (the visible effect T09 named); no map changes.

**Found and left?** none.

**Performance work?** no - its line carries no `[perf]` tag; it removes a wait in the builders' loop as D14 decides.


<!-- plan-archive: archived 2026-11-27 -->
### T17 (D6 step 4: the red-gate tripwire stands down for the lane's own runs, and only for them; FR-008)

- **Approach**: `tree/src/state.rs`'s `write` now reads who runs the gate (`Run`: `L7R_LANE_BATCH` and the process id) and hands it
  to `record`, the old body; the second-red branch of `make done` calls `second_red_gate` unless `lane_run` holds. `lane_run` is
  true only when the variable is set AND the run's tree is the lane's tree - the pool registry's tree held by `builder_pool::LANE`
  (`<clone>-land`, or the one `L7R_LANE_TREE` named at its adoption, 461 T13), compared canonicalized, read from the git common
  directory by `checks::common_dir` (no git call) - AND either its batch is open in `l7r-lane/lane.jsonl` (`batch_open`: a `batch`
  line naming it with no `landed` or `stop` of it after, a torn line skipped - the lane's `Batch::open`, read here because the lane
  crate builds on this one through `task` and `claims`, so a dependency on it would be a cycle) or the runner holding
  `l7r-lane/lane.lock` started it (`runner_started`: the lock held - probed by `flock -n`, as the lane's `runner::held` - its pid
  the file's, and this process that pid or a descendant, walked up `/proc/<pid>/stat`). Every other run meets `second_red_gate`
  exactly as before, the variable set or not. THE GROUPING, labeled (the easier and stricter route where the plan is silent): D6
  reads "in the lane's tree AND its batch open, or started by the runner"; the tree is asked of the runner's branch too, which costs
  the lane nothing (its every attempt runs in its tree, D1) and keeps a by-hand run elsewhere that happens to descend from a runner
  (none can today) under the tripwire. The variable is required on every branch ("the variable alone stands nothing down" read as
  necessary, not sufficient).
- Red first (2026-11-27, `make rust-test CRATE=rust/gate/crates/tree ONLY="state::tests"`, the new tests against a stub `lane_run`
  returning false, today's behavior): 7 passed, 3 failed - the open-batch stand-down, the reopened batch, and the runner's run. The
  two fixtures the task names passed on the old code, as they must: a by-hand run outside the lane's tree carrying the variable
  (its batch open, and an id no log names) is stopped on its second red; a run in the lane's tree whose batch is not open (no such
  id, `landed`, `stop`, the variable unset) is stopped too; the runner's case is stopped with the lock free, held by a sibling's
  pid, or naming no pid, and when the runner's run is in another tree. Green: 10 of 10, the crate 64 of 64; `make builder-checks
  CRATE="rust/gate/crates/tree"` clean.

### T17 Approach (checklist part A)

1. **The goal, in the world.** A lane attempt's red `make done` in the lane's tree is left to the lane's tripwire by task (T18);
   every other second red - a by-hand `make land` in the clone with `L7R_LANE_BATCH` exported, or one in the lane's tree outside an
   open batch - still owes the round arbiter, so the variable is no unrecorded escape.
2. **The constraints.** D6 step 4 (the stand-down's three conditions), FR-008 (nothing escapes the gate unrecorded),
   `contracts/lane-cli.md`'s `L7R_LANE_BATCH` line, D1 (the lane's tree), T11's log and T12's lock.
3. **Where each comes from.** R: plan.md D6 step 4 and tasks.md T17's line; O: `lane/src/log.rs`'s `Batch::open` and
   `lane/src/runner.rs`'s `held`/`holder`, read 2026-11-27; the crate graph (`claims`, `plan`, `trials` depend on `tree`; `task`
   on them; `lane` on `task`), read the same day from the `Cargo.toml`s.
4. **Do they describe the world here?** Yes: the lane's log and lock live in the git common directory (`l7r-lane/`), and the
   registry holds the lane's tree under `lane` since T13.
5. **The order.** After T11 (the log) and T13 (the registry's holder); before T18, which builds the lane's own rule.
6. **The exits.** Green: the state tests and `make builder-checks` above. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one reader of the tripwire (`second_red_gate`, called from `write` alone), found by grep.
8. **The budget.** One landing.
9. **Done, measured.** The ten state tests green; in use, T14's runner sets `L7R_LANE_BATCH` and its attempts' second reds owe
   nothing here.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** n/a: new behavior, no defect fixed.

**Found and left?** none

**Performance work?** no


<!-- plan-archive: archived 2026-11-27 -->
### T45 (T13's found-and-left: the lane's tree and its warm cache unguarded against a hand removal)

- **Approach**: `shared::builder_pool` gains `pools_all` - every clone's registry read whole (`read_all`), the lane's tree in its
  place - beside `pools`, which stays the builders' reading (`read`); both walk the clones directory through one private `across`.
  `builder_pool_hooks::refusal` reads `pools_all` for what it protects, so a hand `git worktree remove`/`move` of `<clone>-land`,
  an `rm` of it, or an `rm` of `~/.cache/l7r-cargo-target/<clone>-land` (39 GB, measured 2026-11-27 (du), D1's table) is refused
  with the guard's existing REMOVE message (unchanged). The other readers of `pools` - `builder_brief_hooks` (the brief's tree must
  be the pool's for its task) and `workflow_hooks` (the same verdict for a Workflow's agent) - count builders' trees and keep `pools`
  (observed 2026-11-27, method: `grep -rn "pools(" rust`, three callers, the guard the only one that protects). Membership stays the
  registry: a `-land` tree no clone's registry names still passes, as before.
- Red first (2026-11-27, on the old code): `make rust-test CRATE=rust/guard ONLY=guards::builder_pool_hooks::tests` 5 passed, 1
  failed (`the_lane_s_tree_and_its_warm_cache_are_not_removed_by_hand`: the lane tree's `worktree remove` passed); the suite
  `tests/hooks/test-builder-pool-hooks.sh` 17 passed, 2 failed (a lane tree's removal and its cache's `rm`, both rc=0). Green: 6 of
  6 and 19 of 19; the shared registry test asserts `pools_all` returns the lane and the held tree where `pools` returns the held one.

### T45 Approach (checklist part A)

1. **The goal, in the world.** The lane's tree and its warm cache are kept as a builder's tree is: no hand removal, move or `rm`
   passes the guard without its escape, while every count of builders' trees still leaves the lane out.
2. **The constraints.** D1 (the lane's tree kept, its cache warm); T13's split of `read` (builders) and `read_all` (the registry
   whole); the guard's rule that membership is the registry, never a name's shape (451 T285).
3. **Where each comes from.** R: plan.md D1, tasks.md T45's line, T13's found-and-left item; O: the readers of `pools`, by grep
   2026-11-27.
4. **Do they describe the world here?** Yes: the red tests above show the lane's tree passed the guard; T13 writes it held by
   `lane` (`Tree::lane`).
5. **The order.** After T13 (the `lane` holder and `read_all`); before T22.
6. **The exits.** Green: the guard's unit tests and its suite above, `make builder-checks CRATE="rust/guard/shared rust/guard"`.
   Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one grep found the three callers of `pools` (observed 2026-11-27, method: `grep -rn "pools(" rust`), each judged.
8. **The budget.** One landing.
9. **Done, measured.** The lane test and the suite's two lane cases green; after the landing `git worktree remove` of the adopted
   `/diagram/.clones/diagram-backlog-land` is refused by the guard.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A cold rebuild of the lane's 39 GB cache (measured 2026-11-27 (du), D1's table) at its next gate after a hand
    removal, no longer possible without the escape, and no refusal message changed.

**Found and left?**
- The REMOVE message names `make builder-tree-drop TREE=<path>` as the way to remove a pool tree for real, but `drop_tree`
  (`rust/gate/crates/task/src/builder_tree.rs`) refuses any held tree with `make builder-tree-release T=lane first`, which T13
  refuses: a session retiring the lane's tree is sent to a dead end and left only the `BUILDER_TREE_OK` escape (observed 2026-11-27,
  method: read `drop_tree`'s held check). Not fixed here: a gate crate's command and its tests are a job past this brief's one.
  Filed as T49; lands before T22.

**Performance work?** no


<!-- plan-archive: archived 2026-11-28 -->
### T10 (phase 1's measurement on real work, US2 and SC-002: the hand-in in use since T43 landed)

- **Approach**: A measurement script, `dev/measurements/2026-11-27/461-t10-phase1/phase1.py`, reuses T02's `night-figures.py`
  for the landings, the pool replay and the load, so the after figures count as the night's did. Its record is that
  directory's `results.md`; nothing in the engine or the tooling changed.
  - **Windows.** 19:57:00Z (T08 and T43 landed, 19:56:47Z) to 23:03:20Z (before this task's take), 3.11 h, and 21:06:47Z (T44
    landed) to 23:03:20Z beside it (observed 2026-11-27, method: the event log's `make land` end rows and the pool log).
  - **Hand-ins.** 27 pool `done` rows, all `"handed_in": true`, all run by a builder and none by the coordinator, on 22 tasks or
    bundles; 21:06Z on, 22 on 18 (observed 2026-11-27, method: `phase1.py figures` over the kept extracts,
    `output-1957-2303.txt` and `output-2106-2303.txt`, each done row joined to the builder-done call that wrote it).
  - **Refused at hand-in.** Of 34 builder calls, 7 handed nothing in, on 7 of 23 tasks. 4 were conflicts and 3 first-pass
    refusals: a ledger row, a feature-close report, and a plan review owed. Each named its fixing command or its paths. 3 of 4
    conflicts were resolved by the builder that met them, the fourth by a fresh closing half from a handoff, and none by the
    coordinator. No hand-in ran a coverage step (observed 2026-11-27, method: the same outputs; the outcomes and reasons from
    the calls' own tool results in the subagent transcripts, found by call id, a second source the logs cannot give).
  - **What the logs cannot show.** The event log's foreground tool rows carry no exit code, and the pool log writes nothing on
    a refused or conflicted hand-in. So the logs show that a call handed nothing in, never why, and never a conflict resolved.
  - **Landings refused before a gate.** 0 of 7 attempts (5 landed, 2 gates red) over 19:57Z on, and 0 of 4 over 21:06Z on,
    against the night's 17 of 39. Trees held were 2.94 and 3.02 against 3.19, and the median load 9.4 and 10.3 against 14.1
    on 22 cores (observed 2026-11-27, method: `night-figures.py`'s `landings()` and replay through `phase1.py`, the night's
    from T02's record). The window is not LIKE the night, 3.11 h long with its load below 10.6, and seven attempts agree with
    US2's "well under" without establishing it: at an 11% rate, none in seven comes 44% of the time (observed 2026-11-27,
    method: 0.89^7, the likeness rule of `night-figures.py`).
  - **The one real hand-in.** This task's own, a measurement's under T44's rule. Its outcome is in the builder's report, since
    the record it commits cannot hold it.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: a measurement, no engine or tooling code | - | - | - | - |

### T10 Approach (checklist part A)

1. **The goal, in the world.** Phase 1's after figures (hand-ins, refusals at hand-in and their causes, conflicts a builder
   resolved, landings refused before a gate) recorded with their concurrency, re-derivable from kept extracts.
2. **The constraints.** US2 and SC-002; FR-010 (every figure beside its concurrency); T02's counting rule for landings.
3. **Where each comes from.** R: the spec's US2, SC-002 and FR-010; T02's record. O: this task's runs.
4. **Do they describe the world here?** Measured on the pool log, the event log, the sampler and the transcripts over the
   windows above (observed 2026-11-27, method: `phase1.py`; live and kept runs agree but for the transcript outcomes).
5. **The order.** After T08, T43 and T44 landed; before T31, which reads the like window.
6. **The exits.** Green: the record written and its counts re-derived from its outputs. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: the logs' gaps are named, and the transcripts fill them as a labeled second source.
8. **The budget.** One landing.
9. **Done, measured.** `results.md` with the outputs it cites, the figures re-derived by the commands it lists.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing: a measurement, no fix.

**Found and left?**
- The likeness test's trees held counts the lane's own worktree, adopted `lane` at 21:08:09Z and never released, as a held
  builder tree: 3.55 against 2.94 over 19:57Z on, and the sampler's `held` lists `lane` in 215 of 1,065 samples (observed
  2026-11-27, method: `phase1.py` with and without the lane tree, and each sample's `held` against the replay). T31's like
  window would read about one tree high. Not fixed here: a measurement changes no tooling. Filed as T59; lands before T31.
- A build half's hand-in is refused for the feature-close ask, which only its closing half can answer: 451 T537's build half at
  22:06:03Z (observed 2026-11-27, method: that call's tool result). T44 puts off a build half's plan asks by its kind, but not
  this one. Not fixed here: a measurement changes no tooling. Filed as T60; lands before T31.

**Performance work?** yes - a measurement of where the landings' and the hand-ins' time and refusals go (451 FR-013: a
measurement task counts).

<!-- plan-archive: archived 2026-11-28 -->
### T14 (D5, D6 step 1, D8, D14: phase 2's batch, the runner's step and resume that T12 left as stand-ins; lands after T12 and T13)

- **Approach**: `rust/gate/crates/lane/src/batch.rs` (new, with `batch/tests.rs`) forms the batch; `runner/run.rs` (new, with
  `run/tests.rs`) runs it as the step and resume T12's `work_cli` calls; `runner.rs`'s spawn strips the caller's environment and
  runs the lane tree's own wrapper (T12's "For T14"). Built in two halves (2026-11-27); the build half's handoff is
  `<clone git dir>/l7r-handoffs/T14-build.md`. `dev/audits/lane-batch-cap.md` covers `LANE_MAX`; the lane crate's row in
  `rust/gate/CLAUDE.md` names the modules.
- **Decision 1 - D5's formation, literally.** `form(&World, LANE_MAX)` takes the `waiting` hand-ins in hand-in order, starts at
  the oldest, and takes the run of its feature straight after it, cut at the first hand-in of another feature, at one D14 holds,
  or at `LANE_MAX` changes. D14's open-batch half: a hand-in is held while an open batch carries another hand-in of its feature
  sharing one of its tasks; where the OLDEST waiting hand-in is held, no batch forms (none jumps ahead of it). `next_id` is
  `<feature>-<n>`, n one past the feature's highest `batch` line. A batch reads its changes' full shas once, on its `batch` line, so
  a later hand-in moves no batch. Label: the literal order (D5); the cut at a held hand-in the easier route (D5's own label).
- **Decision 2 - `LANE_MAX` = 6.** GUESS knob, beside its constant and in `dev/audits/lane-batch-cap.md` (seed: the two-tier
  threshold's "about six tasks", `docs/process-decisions.md`; trial 458's verdict resets it). `LANE_WAIT_S` = 0 has no constant: the
  step forms as soon as no batch is open. Label: GUESS.
- **Decision 3 - the run's four steps** (`run_batch`): (1) the lane's tree brought to `origin/main` by T13's `builder_tree::cli(["lane"])`,
  and the changes `origin/main` already holds dropped (a resume after the push lands with no run); (2) each remaining change carried
  by `make carry COMMIT=<sha>` in the lane's tree, oldest first, one `carry` line - the lane carries the batch's OWN shas, since
  `make land`'s `carry_done` reads the done refs live; (3) `make land F=<feature> T="<tasks>" NOTE="<subjects; ...> - landed by the
  lane, batch <b>"` there, its stdout and stderr the attempt's own file `l7r-lane/attempts/<b>-<n>.log`, n continuing from the
  batch's `run` lines (D6 step 1, never overwritten), one `run` line and a `push` line where it pushed; (4) each done ref deleted
  only where it still names the batch's sha (`update-ref -d <ref> <sha>`: a later hand-in keeps its ref; the linked tree's carry
  keeps the refs, 451 T404), then the `landed` line and ONE `owed` line, `lane: batch <b> landed - <feature> <tasks> (<k>
  change(s), <r> run(s), <m> minutes)`, which T20 prints. A carry that stops, or a landing that ends red or refused, writes its line
  (a red one also ONE `owed` line naming the attempt file) and returns an error: the runner stops with `error: ...` and the batch
  stays OPEN, so nothing re-runs each poll and the next `make lane-start` resumes it as attempt n+1. A make that cannot start counts
  as exit -1 on the same path. Label: the easier route (D6 step 1's green path; T15, phase 3 and T19 replace the red, the carry's
  and the push's branches).
- **Decision 4 - a non-zero exit is read against `origin/main`.** GNU make ends 2 for any failed recipe, so the landing's own exit 3
  (pushed, other sessions' edits merged) reaches the runner as 2, never 3 (observed 2026-11-27, a scratch Makefile under GNU Make
  4.4.1: a recipe's `exit 3` printed `Error 3` and make ended 2). On any exit but 0 the runner fetches `origin main` in the
  lane's tree and asks `held_by(tree, "refs/remotes/origin/main", <the batch's shas>)`: every change there is a push (a `push` line
  with the observed code), and the batch goes on to step 4; otherwise it is the red branch. The push's own code is not separable from
  make land's today (T19's). Label: the easier route (main's content is the truth, as Recovery already asks it).
- **Decision 5 - the stripped environment.** `run::STRIPPED`, removed from both the runner's spawn (`spawn_command`) and each
  `make` the run starts: T12's five (`MSG`, `GUARD`, `T`, `F`, `L7R_GATE_TREE`) and make's own `MAKEFLAGS`, `MAKEOVERRIDES`,
  `MFLAGS`, `MAKELEVEL`, because a runner a hand-in started inherits `make builder-done T= F= MSG=`'s environment and a variable on
  that make's command line reaches a grandchild make through `MAKEFLAGS`. Observed 2026-11-27, method: a scratch Makefile under GNU
  Make 4.4.1 (`make -f outer.mk T=T14 F=461`, its recipe running `sh -c "$(MAKE) -f inner.mk show"`): the grandchild printed
  `T=[T14] F=[461]`, and `env -u MAKEFLAGS -u MAKEOVERRIDES -u MFLAGS -u MAKELEVEL` left its child an empty `MAKEFLAGS`. Label:
  convention (GNU make's own variable passing, observed).
- **Decision 6 - the lane tree's own wrapper.** `runner_exe(common, fallback)` returns the registry's lane tree's
  `scripts/gates/l7r-gate.sh` when the lane's tree and that file exist, else `fallback` (`current_exe()`: phase 1, a scratch
  repository); both `lane start` and `on_hand_in` use it. The wrapper `exec`s `<target>/tool/l7r-gate lane --work <common>`, so the
  stall watchdog's `runs_lane` still matches. Label: the easier route (T12's "For T14"). Its rebuild may outlast `START_WAIT_S`:
  filed as T51 (Found and left).
- **Decision 7 - `NOTE=` on make's command line.** The Makefile's `land: export LAND_NOTE = $(NOTE)` overwrites an inherited
  `LAND_NOTE`, so the run passes `NOTE=` as a make argument; it reaches the binary as `LAND_NOTE`, as contracts/lane-cli.md names
  it. `SPECIFY_FEATURE`, `SPECIFY_FEATURE_DIRECTORY` and `L7R_LANE_BATCH` go in the environment. Label: convention (the Makefile's
  own route for the variable).
- **Decision 8 - `L7R_LAND_ALONE=1` and `SYNC_BACKUP=off`, as `land-alone.sh` sets them** for its own landing in this same `-land`
  worktree (its line 572). Their non-test readers (found by grep, 2026-11-27): `land/alone.rs`'s `INNER` (the tree is not sent to
  land alone again - it is the landing); `core/build.rs`'s `LANDING` (a claims answer from a mixed build owed again, right for a
  clean lane tree); `sync-with-main.sh` line 564 (no backup push from a worktree that is no clone). Both kept. Label: convention
  (`land-alone.sh`'s own settings for the same tree).
- **The flake the build half saw.** `runner::tests::a_second_start_is_a_no_op_naming_the_first_s_pid_and_stop_now_ends_it` failed
  once in the build half's first `make builder-checks` (its last `stop NOW` found a runner). Measured 2026-11-27, `make rust-test
  CRATE=rust/gate/crates/lane ONLY="runner"` ten times in a row at load 16-27 on 22 cores: 2 red of 10 - that test once (its last
  `stop NOW` reading `stopped at once` for the runner killed before) and `the_work_command_holds_the_lock_..._leaves_quietly` once
  (`held` true after `work_cli` returned). The cause: a `flock` lock belongs to the open file description, so a close frees it only
  once every copy is closed, and the test binary's other threads fork `git`, `make` and `sh` all the while, each child holding a
  copy of every descriptor until its `exec` - so the probe's own lock (`held` takes it for an instant where it is free) and the ended
  runner's lock outlived their close. Fixed in `runner.rs`: `free` (the probe) and `release` (the runner's end) let the lock go by
  `flock -u` before the close, which frees it whatever copies exist; `held`'s doc no longer says it is let go as the file closes. The
  wrong outcome fixed: `make lane-stop` or `make lane-start` reading a runner that has ended (a stop naming a dead pid, a start
  saying `already runs`) where the caller is a threaded process. Red first in
  `runner::tests::a_probe_and_an_ended_runner_leave_no_lock_behind_a_copy_of_their_descriptor`, which keeps a `try_clone` of the
  descriptor alive across the probe and across the release: on the old code 0 passed, 1 failed (at the probe's assertion); with only
  the probe fixed, 0 passed, 1 failed (at the release's); after both, 1 of 1, and `ONLY="runner"` 23 of 23. After the fix,
  the same `ONLY="runner"` run thirty times in a row at load 22-52 on 22 cores: 30 green of 30 (0 red, against 2 of 10 before).
  Label: convention (`flock(1)`'s `-u`; the lock's ownership by the open file description is `flock(2)`'s).
- **Two things the build half changed beside its own modules.** T12's test
  `the_work_command_sees_a_real_hand_in_and_resumes_an_open_batch_of_the_log` now expects, with no lane's tree in the pool, the
  resume to fail: the runner exits 1 with `stop why "error: lane: batch 461-1: builder-tree lane: ..."` and the batch stays open
  (T12's stand-in resume had succeeded). `log::names` became `pub(crate)` for `batch.rs`.
- **Phase 1's base.** A phase-1 hand-in's base is the clone's HEAD, so carried onto `origin/main` it may conflict; by design until
  T22, since in phase 1 the runner starts only by `make lane-start` (T12's Decision 6), and a conflict ends the step on the carry's
  seam above.
- Red first (2026-11-27, the build half): `batch::tests` against stubs, 0 passed, 3 failed; after, 3 of 3. `runner::run::tests`
  against stubs, 0 passed, 6 failed; after, 6 of 6; the exit-3-as-2 test under the old `code == 0 || code == 3` rule, 6 passed, 1
  failed; after, 7 of 7. `runner::tests::the_runner_runs_the_lane_tree_s_own_wrapper_...` with `runner_exe` returning the fallback
  and no stripping, 0 passed, 1 failed; after, 1 of 1. The lane crate 36 of 36, the land crate 219 of 219. Not run red: nothing
  against a real lane tree or a real `make land` (the end-to-end test's `make land` is a stand-in recipe in the scratch clone's
  Makefile that ticks and pushes); T23 is the real batch.

### T14 Approach (checklist part A)

1. **The goal, in the world.** A runner that, with no batch open, forms D5's batch from the waiting hand-ins, lands it in the
   lane's own tree with one gate run, each attempt's output kept, the landed done refs deleted and one status line owed; a killed
   or red batch left open and resumed as the next attempt.
2. **The constraints.** D5 (the formation and `LANE_MAX`), D6 step 1 (the attempt files), D8 (a JSON line a transition, the done
   refs deleted after the push), D14 (shas read once; a later hand-in waits), FR-003 ("in order"), US3, data-model.md ("Recovery"),
   contracts/lane-cli.md (`LAND_NOTE`, `L7R_LANE_BATCH`), T12's "For T14".
3. **Where each comes from.** R: plan.md D5, D6, D8, D14; data-model.md; contracts/lane-cli.md; T12's plan section; the Makefile's
   `land` recipe; `land-alone.sh` line 572. O: the red-first counts above; GNU make's documented `MAKEFLAGS` and exit 2.
4. **Do they describe the world here?** Yes for the scratch world: the end-to-end test builds a clone, a bare `origin` and two pool
   trees, hands in two changes, and sees one batch, one push, both ticked, both done refs deleted, one `owed` line. Not yet for the
   real clone's lane tree: T23 measures that.
5. **The order.** After T12 (the runner) and T13 (the lane's tree); before T15 (the red's attribution), T19 (the push), T20 (the
   wake-up), T22 (the base flipped) and T23 (the real batch); T52 before T22.
6. **The exits.** Green: the lane crate's tests, the end-to-end batch among them, and `make builder-checks` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** Two: the exit-3-as-2 reading (Decision 4), found by reading make's exit rule after the first green, fixed
   red-first; and the lock's flake, 2 red in 10, traced to a descriptor copy and fixed red-first (above).
8. **The budget.** One landing.
9. **Done, measured.** The tests above green, 2026-11-27; the runner's tests' flake, 2 red of 10 before the lock fix, and the runs
   after it, above.
10. **Before moving a constant.** n/a: `LANE_MAX` is new, labeled GUESS and audited.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** One defect fixed: a probe or an ended runner leaving the lock held behind a copy of its descriptor, so a
   threaded caller read a runner that had ended (the flake above: 2 red runs in 10). The rest is new code.

**Found and left?**

- In the lane's tree `make land`'s `carry_done` reads the done refs live, so a task whose ref a later hand-in moved after the
  batch's `batch` line is carried again at the new sha on top: a hand-in lands inside a batch that never named it, against D14.
  Not fixed here: `make land`'s carry is the land crate's, and the stand-in `make land` of the end-to-end test carries nothing, so
  the fix needs its own red test there. Filed as T52; lands before T22.
- The runner's start waits `START_WAIT_S` for the lock while the lane tree's wrapper may first rebuild that tree's `l7r-gate`, so a
  start can report `holds no lock` while the runner comes up after the build. Not fixed here: the rebuild is unmeasured. Filed as
  T51; lands before T22.
- `make lane` shows an earlier hand-in of a task in an OPEN batch as `superseded`, not `in batch <b>`, once a later hand-in of the
  task exists (`log::state`, T11's order), though the batch's `batch` line names and lands the earlier sha (D14): the lane's view
  misstates what a batch carries (D8's states). Not fixed here: `log::state` is T11's reading and the batch's formation does not
  depend on it. Filed as T53; lands before T20.

**Performance work?** no


<!-- plan-archive: archived 2026-11-28 -->
### T15 (phase 2's red path: a red batch attributed from the gate's own record, its changes ejected as repair entries, the rest run again)

- **Approach**: `rust/gate/crates/lane/src/attribute.rs` (new, pure) reads a red attempt's units - its span's red `test`, `lint`, `cover-build`, `cover-run` and `build` Phase lines in the lane's tree, ONE UNIT A LINE over every crate it names; `HOOK TESTS FAILED:` lines and the first pass's `Every refusal:` rows of the attempt file - and maps each to the change whose delta touches it (D6 step 2). `repairs.rs` (new) is the one writer of `l7r-lane/repairs.jsonl`. `runner/run.rs`'s `run_batch` loops: a red attempt writes its `run` line's `red`, an `attribute` line, each entry BEFORE its `eject` lines, one `owed` line an entry, and runs the rest again on the tree brought to `origin/main` anew (D6 "By phase", D7). `wake::dead` (T20) narrowed: only the runner's own `"stopped": true` line tells a death. Measured 2026-11-27: the two readings the handoff left open, by reading the code and a test of each (below); every `Phase` line of the clone's `l7r-events/*.jsonl` counted by step and crate count (a Python count): 947 of 2,723 `cover-build` lines named 2 to 28 crates, every other step's line one.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **Several candidates in phase 2 are UNPLACED** - any red unit naming no change or more than one, or no unit read at all, ejects the batch as one entry (`why` `unplaced`). Label: the algorithmically easier route; D6 halves over candidates, phase 3's (T24 replaces `attribute()`).
2. **A crate is its directory; its dependents are not counted** (`dir/` matched with the slash). A change to `core` that reddens `lane`'s tests is unplaced; phase 3's halving places it. Label: D6's literal "a crate by its directory".
3. **A Phase line is one unit over all the crates it names**: the unit names every change under ANY of the line's crates, each of them read, however many - only its printed form is cut (`<dir> <dir> <dir> (+<k> more) <step>`, the first 3 shown, `NAMED` a GUESS knob of the owed line's length, no rule's). Label: deliberate deviation from the build half's unit a crate, a defect fixed here: a red `cover-build` is one compile of a family, so read a crate at a time it placed and ejected an innocent change under another crate of the family as `red`. Pinned by `attribute::tests::a_red_line_naming_several_crates_is_one_unit_over_all_of_them`.
4. **A suite maps** to a delta path whose file name is the guard file, `tests/hooks/test-<stem>.*`, and for a `*-hooks` stem `rust/guard/src/guards/<snake>*` and `rust/guard/shared/src/guards/<snake>*`. Label: D6's map; the shared crate the easier reading of "its guard's sources".
5. **A first-pass row maps** by a delta path its text contains, or by its leading task list (`T13, T14: ...`). Label: D6 "a row by its file"; the task head the first pass's own form.
6. **A non-zero exit not on `origin/main` is a red, except two that eject nothing.** Exit -1 (`make` could not start, or was killed): no failing change to name, and ejecting on no evidence would eject innocent ones. And a FIRST-PASS REFUSAL WITH A ROW NAMING NO CHANGE of the batch - a hold, a lock, an owed round of no task of it (`attribute::refusal`, `Refusal::Unnamed`): it blocks the whole batch and would refuse every repair too. Each stops the runner with the batch open, its `owed` line carrying `"stopped": true` (`lane: batch <b>: make land's first pass refused at attempt <n>, a row naming no change of the batch (<those rows>) - the runner stopped, the batch open, nothing ejected: <attempt>`), and the next `make lane-start` resumes it, as T14 did. Where such a row stands beside a row naming a change, the stop holds too: nothing lands while the hold stands, and the named change is ejected on the resume once it clears. A refusal whose every row names a change of the batch ejects what the rows name and runs the rest again: a row naming one change places it (`red`, Decision 5); a row naming several - `T13, T14: ...`, two hand-ins - ejects every change the rows name as ONE entry (`unplaced`, the rows its units), not the whole batch. Label: the GM's "ejects the failing change. The rest of the batch lands" read literally - a row naming a change names the failing one, a row naming none names no failing change; fixed on the plan review's rounds 1 (the build half ejected the whole batch for a refusal naming nothing, NOT LEGITIMATE) and 2 (round 1's stop also took a row naming two changes, NOT LEGITIMATE). Pinned red first by `runner::run::tests::a_first_pass_refusal_naming_no_change_ejects_nothing_and_one_naming_a_task_ejects_its_change` and `a_first_pass_row_naming_two_changes_ejects_both_and_the_rest_lands` (two changes of three ejected as one entry, the third lands; a named row beside a lock stops).
7. **A kill between filing an entry and its `eject` lines resumes as a new attempt.** The resume runs what the log has not ejected (`runner::remaining`); an entry of the same batch and the same set is filed once (`repairs::file` returns its id). Label: the algorithmically easier route (no repair of a half-written ejection). What it costs: the entry's `ejected` may list a change the resume then lands, or re-ejects under a second entry. So AN ENTRY IS A CHANGE'S REPAIR ONLY WHERE AN `eject` LINE NAMES IT - data-model.md, "A repair entry", states it for T16's queue (`log::repairs_open`, and the repair's changes the `eject` lines' `change`s). Priced: finishing the interrupted ejection at resume (the entry's unejected changes ejected before the next attempt) - a second writer of `eject` lines for a window of two appends; not taken. Pinned by `runner::run::tests::a_kill_between_a_repair_entry_and_its_eject_lines_resumes_what_the_log_has_not_ejected`. Chosen by the closing half, 2026-11-27, as the brief named it.
8. **T20's Decision 6 revisited: only the runner's own `"stopped": true` line tells a death** (`wake::STOPPED`), not any `owed` line of the open batch. WHY: T20 wrote the rule for T14's red stand-in, which owed one line and stopped; since T15 an ejection owes its line and the runner goes on, so a runner killed in the next attempt left an open batch no line said - the coordinator never woken. Red first: `wake::tests::an_ejection_s_line_tells_no_death_so_a_runner_killed_after_it_is_said` failed on T20's rule (the wait returned the sentinel line, no death line). T20's own test kept, its line now the real exit -1 form. A stopped carry writes no `owed` line, so the wait's death line says it, once.
9. **The attribution's record is found where the gate's writer files it** (the handoff's check 1): a check's `Phase` line carries no task and no feature (`rustc/phase.rs`, `append_row_with(root, None, ...)`), so `event_log_hooks/filed.rs`'s chain reaches the pool's holder - `builder_pool::read` drops the lane's tree - and then `feature_of`: `L7R_FEATURE_DIRECTORY` (stripped by the runner), then the runner's `SPECIFY_FEATURE`, which `make land` exports again as the same spec (`land.rs`). Pinned by `runner::run::tests::a_check_s_phase_line_in_the_lane_s_tree_is_filed_where_the_attribution_reads_it` (the real writer, a stale `feature.json` naming another feature). No lane-tree `Phase` line exists yet to observe - none in the clone's logs, observed 2026-11-27, method: the same Python count of every log's `Phase` lines by `clone` (the lane has run no real batch); T23's real batch measures it.
10. **One `owed` line a repair entry**, naming the entry, its units and the attempt file. Label: the algorithmically easier route, FR-005's wake for a red batch - each entry is a dispatch the coordinator owes (D7: a fresh builder by `make builder-next`); the `owed` lines of one attempt are written together, so one `make lane-wait` returns them as one wake.
11. **The suite and row readers read the attempt file** (the handoff's check 2): `long_runs.rs`'s `run_gate` and `loud` spawn `make done` and `make hooks-test` with inherited stdout and stderr, `make done` prints `HOOK TESTS FAILED:` in its foreground loop (the static phases' log is printed after), `LAND_RUN` has no pipe, and the runner points `make land`'s stdout and stderr at the attempt file. The `--src hooks` Phase lines stay the fallback, not built.

### T15 Approach (checklist part A)

1. **The goal, in the world.** A red batch in the lane costs the coordinator one line a repair: the change the gate's record names leaves the batch as a repair entry for a fresh builder, the rest lands without a human.
2. **The constraints.** FR-005 (one wake an event), D6 step 2 and "By phase", D7 (repairs by fresh builders), D14 (an ejected change's ref kept), data-model.md's repair entry and log lines.
3. **Where each comes from.** R: plan.md D6, D7, D14; data-model.md. O: the crate counts above, the code read for checks 1 and 2.
4. **Do they describe the world here?** The crate count and the two readings, each pinned by a test; the real lane tree's lines are T23's.
5. **The order.** After T14, T20, T53 (merged `log::state`: `in batch` before `superseded`, a `landed` line listing a change as ejected reads ejected, both tested in `log::tests`); before T16 (reads the entries by Decision 7's rule), T18, T19.
6. **The exits.** Green: the lane crate's tests and `make builder-checks` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The lane crate's tests all green, 69 of 69, measured 2026-11-27 (`make rust-test CRATE=rust/gate/crates/lane`); the red-first counts in the report.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Three wrong outcomes fixed: an innocent change ejected by a family `cover-build` red (Decision 3); a whole batch ejected for a first-pass refusal no change caused (Decision 6); a runner killed after an ejection never said to the coordinator (Decision 8). And one test reached again: `step` over an open batch returns `Ok(false)` and writes nothing, now with a hand-in waiting (red with the guard removed).

**Found and left?** none

**Performance work?** no


<!-- plan-archive: archived 2026-11-28 -->
### T16 (phase 2's repairs taken by fresh builders: a change the lane ejects is the next dispatch, briefed with the gate's output)

- **Approach**: `rust/guard/shared/src/builder_queue/repairs.rs` (new) reads the lane's three files by name - `l7r-lane/repairs.jsonl`, `l7r-lane/lane.jsonl` and the pool's log - since the guard cannot reach the lane crate (the lane builds on `l7r_shared`): `open` (an entry an `eject` line names, unanswered, not superseded), `offer` (READY, or passed over with why) and the knob `first` (`LANE_REPAIR_FIRST`). `builder_queue.rs` gains its `mod` line and one call in `idle`, so the pool-idle Stop block names the repair's command. The task crate: `builder_queue.rs`'s `repairs_said` is said first by `make builder-next`, `make queue` and `dispatch` (`make builder-done`'s step 1); `builder_brief.rs` takes `REPAIR=<id>` (the Makefile passes it), refuses one no open entry has or one not this brief's, logs it on the `brief` line and prints one block line naming the ejected commit and the attempt file; `builder_done.rs` copies it to the done line as `repair_of`. The handout and the supersede are T09's, reused: D14 keeps the ejected done ref, so `build_on` applies it onto the handout uncommitted and the repair's done moves the ref. This also closes 451 T308 (the two-tier split): the first tier the builder's (T06-T08), the full gate the lane's (T14), its "repaired by whoever is cheapest" replaced here by a fresh builder on a repair entry, its builder coverage by none.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **A repair is offered before every queue entry, a performance entry's included** (`LANE_REPAIR_FIRST` = 1, the plan's GUESS knob; `0` offers it only where no queue entry is picked). Label: D7's literal "read these entries before `queue.txt`'s" - a performance entry is a `queue.txt` entry. The open performance tasks NO line names stay first in `make builder-done`'s step 1 and the Stop block, since they are a line to write, not a dispatch. `make builder-next` says the repairs before them. Pinned by `builder_queue::tests::an_open_repair_entry_is_named_before_the_queue_s_next_entry` and `repairs::tests::a_free_tree_is_idle_over_an_open_repair_before_a_ready_queue_entry`, both ways of the knob.
2. **Open is read from the lane's lines, never the entry alone**: an entry is offered only once an `eject` line carries its id, its changes those lines' `change`s, its tasks their done lines' tasks (the entry's `tasks` where no done line names one). Label: data-model.md, "A repair entry", as T15's Decision 7 states it. Pinned by `repairs::tests::an_entry_is_open_once_ejected_its_changes_and_tasks_the_eject_lines` (r4 never ejected; r2's second sha landed on a resume).
3. **Closed by its answer or by a later hand-in of its task**: a `done` line naming it in `repair_of` (any done line: the builder briefed for it has ended), or a hand-in of its feature sharing a task, later than its last `eject` line (`superseded`). Label: data-model.md's "the earlier one's repair entry then read as closed (`superseded`)"; the done line's `repair_of` the data model's field. Pinned by `a_repair_is_closed_by_its_answer_or_a_later_hand_in_of_its_task` (an earlier hand-in, a done not handed in, another feature's task: none close it).
4. **Passed over, with a line: in flight, and a kind no brief takes.** A pool tree held for one of its tasks would be handed back to its holder, and a repair is a fresh builder's; `integrate` (T19) is no kind `make builder-brief` takes, so no command that refuses is offered. Label: the algorithmically easier route; T19 makes `integrate` briefable or keeps the line. Pinned by `in_flight_and_a_kind_no_brief_takes_are_passed_over`.
5. **`REPAIR=` passes the brief's mechanism refusal**: the task's line was briefed and built once, so the repair is one fix whatever its line names. And it is refused, before any tree is taken, where no open entry has the id (answered, superseded, never ejected) or where the entry's feature, tasks or kind are not the brief's - naming the command as filed. Label: the algorithmically easier route (US4: one fresh builder a repair).
6. **The handout's base is the clone's HEAD until T22**: the pool's take applies the ejected commit onto the handout's base, which is the clone's HEAD today; T22 moves the base to `origin/main` (D13). Label: D3's base by phase, read as T22's line says.
7. **The knob is read by the commands and handed in**: `run_with` and `dispatch_with` take it, so the task crate's tests run both ways (the shared crate's environment map is not compiled into the task crate's tests).
8. **A fresh builder, never one kept past its report** (451 T308): the queue never offers a repair in flight, and both the command's line and the brief's `REPAIR` line say FRESH. Label: the reviewer's rule, D7's table. Red first: the shared crate's `repairs` tests, 1 of 5 failed on the old `idle` (it offered the queue's T3 over the repair); the task crate's loop test, 0 of 1 passed with `builder_done.rs` at HEAD (no `repair_of` on the done line); the queue test does not compile against the old `builder_queue.rs` (no `run_with`, `dispatch_with`).

### T16 Approach (checklist part A)

1. **The goal, in the world.** An ejected change costs the coordinator one dispatch: `make builder-next` (and the Stop block, and `make builder-done`'s next line) names the repair's `make builder-brief ... REPAIR=`, whose block names the gate's output and the change, the tree holds the change uncommitted, and the repair's hand-in closes the entry.
2. **The constraints.** US4 ("The repair goes to a FRESH builder given the gate's output; no builder is kept past its report"), D7, D14, data-model.md's repair entry, 451 T308's two tiers.
3. **Where each comes from.** R: plan.md D7, D14; data-model.md; T15's Decision 7. O: the tests named above.
4. **Do they describe the world here?** No real repair entry exists yet (the lane has run no real batch, observed 2026-11-27: no `l7r-lane/repairs.jsonl` in the clone); the fixtures write the lane's own line shapes, `runner/run.rs`'s `eject` line and `repairs.rs`'s entry.
5. **The order.** After T15 (the writer) and T09 (the handout that builds on a done commit); before T22.
6. **The exits.** Green: the shared and task crates' tests and `make builder-checks` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/guard/shared rust/gate/crates/task rust/guard"` clean, 2026-11-27; the red-first counts in Decision 8.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fixed: a new route. An ejected change had no reader - the lane filed entries no command offered, so a repair waited on the coordinator remembering it.

**Found and left?**
- `make lane`'s status (`rust/gate/crates/lane/src/log.rs`, `repairs_open`) lists a repair superseded by a later hand-in as open, where the queue closes it (Decision 3): the status says a repair is owed that no command offers. Not fixed here: the lane crate is T15's and T18's, its reader one change away. Filed as T65; lands before T23.

**Performance work?** no


<!-- plan-archive: T17 to T17 moved to plan-done.md, 2026-11-27 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T18 (D6 step 4, D7's table: the lane's own red-gate tripwire, keyed by task, with the arbiter and its repair entry; T17's stand-down leaves the lane's runs to it)

- **Approach**: `rust/gate/crates/lane/src/tripwire.rs` (new, pure) reads a task's PINS - the `eject` lines of `lane.jsonl` with `why` `red`, `inferred` or `unplaced`, any batch, whose change is a hand-in of that feature's task (the pool log's `done` lines) - ONE A BATCH. `runner/run.rs`'s `eject` reads every group's trips before writing any line of the ejection: a group with no task pinned in another batch is filed as T15 filed it; a group with one is held, and once the others are filed `trip` writes each held change's `eject` line (`repair` null, `arbiter` the trigger, `attempt`), runs `make arbiter-ask SUBJECT=lane-<task> WHY=... FILES="<the pin before's attempt> <this attempt>"` in the lane's tree under `SPECIFY_FEATURE=<spec>` (its output kept as `<attempt>.arbiter.log`), writes the batch's `stop` line (`why` `arbiter`, `trigger`, `spec`, `tasks`, `held`, `attempts`) and stops the runner through `stopped()` - the coordinator's ONE owed line, naming the trigger and the bundle (the `MANIFEST.md` the ask printed), or, the ask refused, the command to run by hand. `step` first runs `file_ruled`: each such hold whose ruling the clone's `specs/<spec>/arbiter.jsonl` records is filed as ONE repair entry (`why` `arbiter`, `units` `<ruling>: <what>`, `attempt` the trigger), an `eject` line naming it a held change, and one owed line. `log::state` reads a held change `ejected -> the round arbiter <trigger>`, so it forms no batch while it waits. Red first, 2026-11-27, `make rust-test CRATE=rust/gate/crates/lane ONLY="runner::run::tests::tripwire"` on the old run.rs: 0 passed, 2 failed (the second pin's step returned `Ok`, a second repair filed). Green: the crate 80 of 80; `make builder-checks CRATE="rust/gate/crates/lane"` clean.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **Pins are counted by batch and keyed by (feature, task).** A task ejected twice in one batch - a kill between an entry and its `eject` lines, 461 T15 Decision 7 - is one pin; `T01` of 451 never pins `T01` of 461; a bundle's change pins each of its tasks; a change no hand-in names pins nothing. Label: D6's "each batch ejects a task at most once" and "keyed by TASK", the feature the easier and stricter reading. Pinned by `tripwire::tests::a_task_s_pins_are_its_pinning_ejections_one_a_batch_keyed_by_feature_and_task`.
2. **The held change's `eject` line is the hold.** A `stop` line of the batch closes it, so its other changes read `waiting` and land in the next batch; the held one's own `eject` line (no repair, the trigger it waits on) keeps it off every batch until the ruling's repair. Label: the easier route; the `stop` line's changes are `held`, not `changes`, so `log::mentions` never reads them as the last line naming the change. Pinned by the end-to-end test (a step with no ruling forms nothing; an innocent hand-in lands meanwhile).
3. **The ruling is read in the clone's `specs/<spec>/arbiter.jsonl`**, where `make arbiter-ruled` run in the clone writes it, uncommitted until the coordinator's push; not the lane's tree, which each batch resets to `origin/main`. Label: the easier route.
4. **The runner stops at the trip, and its next start files the ruling's repair** (`make lane-start`, which the owed line names, or a hand-in's own start). Label: the task's "the lane stops" read literally; no runner waits on a ruling the coordinator dispatches.
5. **A third pin asks under `lane-<task>-<n>`**, n the pin: `arbiter-ask` refuses a ruled trigger (one ruling a trigger, binding), so the second ruling needs a trigger of its own, and the first ruling, read under its own trigger, files nothing for the new hold. A bundle's tasks are joined `lane-<task>-<task>`. Label: the plan is silent; the easier route. Pinned by `runner::run::tests::tripwire::the_held_task_waits_on_its_ruling_whose_repair_is_filed_once_and_a_third_pin_asks_anew`.
6. **The ruling's `eject` line carries `of_batch`, not `batch`.** The batch ended at its `stop`; `log::state_of`, `tree/state.rs`'s `batch_open` and `builder_tree.rs`'s open check would read a later `eject` of it as the batch reopened. Label: the easier route over three readers' edits; data-model.md's `eject` row says it.
7. **An ask the arbiter refuses still stops the batch and holds the change**, its line naming `make arbiter-ask SUBJECT= FILES=` to run by hand; the hold waits on the same trigger. Label: the easier route (no retry). Pinned by `an_ask_the_arbiter_refuses_still_stops_the_batch_and_its_line_names_the_ask_to_run_by_hand`.
8. **The WHY avoids the pool-route words** (`route`, `regress`), which `arbiter bundle --check-ask` would refuse without a pool result (`sections::pool_unstated`), read 2026-11-27. Label: convention.

### T18 Approach (checklist part A)

1. **The goal, in the world.** A task the lane ejects red a second time - its repair red again, or one task ejected from two batches - stops the lane with no second repair and one line for the coordinator: dispatch the round arbiter on the bundle the lane asked for; once ruled, the lane files the ruling's work as one repair a fresh builder takes.
2. **The constraints.** D6 step 4 (the pin rule, the second pin, `make arbiter-ask SUBJECT=lane-<task>` with the two attempt files, one owed line), D7's table (the arbiter's row: the repair `why` `arbiter` filed once `make arbiter-ruled` records the ruling), FR-005, FR-008, data-model.md's batch and repair entry.
3. **Where each comes from.** R: plan.md D6, D7; tasks.md T18's line; data-model.md. O: `arbiter.rs`'s `ask_cli` and `home.rs` (the ask's feature, its "already ruled" refusal), `sections.rs`'s `pool_unstated`, and the three readers of a batch's `stop` line, read 2026-11-27.
4. **Do they describe the world here?** Yes: the owed triggers live in the git common directory the lane's tree shares (`arbiter-owed.json`), and the ruling in the clone's feature directory where the coordinator's round arbiter records it.
5. **The order.** After T15 (the red path, the repairs writer, `stopped()`) and T17 (the stand-down); before T22 (T17's plan review) and T24 (the halving's `inferred` pins).
6. **The exits.** Green: the lane crate's tests and `make builder-checks` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The lane crate 80 of 80, 2026-11-27 (`make builder-checks CRATE="rust/gate/crates/lane"`); the red-first counts above.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** n/a: new behavior. One test defect fixed on the way: the T15 tests' stand-in Phase line had no newline, so a second red attempt's line was glued to the first and neither parsed - the new tests write it with its newline (`red()`); the old tests write it once and are unchanged.

**Found and left?** none

**Performance work?** no


<!-- plan-archive: archived 2026-11-28 -->
### T19 (phase 2's failed push: a green batch whose push fails runs again once on the new `origin/main`, and a second failure is one `integrate` repair entry)

- **Approach**: `rust/gate/crates/lane/src/runner/run.rs`. `land()` now returns an `Attempt` - `Pushed`, `PushFailed` or `Red` - and tells a failed push by the landing's own line `land: the push failed (exit ` (`PUSH_FAILED`, `land.rs`'s warning, which reaches the attempt file as its stderr) in the attempt's output, with the set not on `origin/main` once fetched; such an attempt runs no attribution, writes its `run` line (`red` empty) and a `push` line with `"failed": true` (data-model.md's `push` row amended). `run_batch` counts the batch's failed pushes, a resumed batch's earlier ones from its `push` lines: the first runs the same set again on the tree brought to the new `origin/main` (`bring`, which fetches); the second calls `integrate()`, which files ONE repair entry (`kind` `integrate`, `why` `push`, `tasks` every change's, `ejected` every sha, `units` the push line, `attempt` the second attempt file) before its `eject` lines (`why` `push`), and the batch ends with its `landed` line and ONE `owed` line, the entry's, never `stopped`. To keep `land` and `run_batch` under clippy's `too_many_lines` cap (102 and 117 lines measured 2026-11-27, `make builder-checks`'s lint), `note_of`, `attempt_file` and `ended` (the landed line's wording, unchanged) moved out. Measured 2026-11-27: red first, the three new tests of `runner::run::tests` failed on the old code - each push failure was read as a red the record could not place and the whole set ejected as an `unplaced` `fix` entry (which PINS its tasks, data-model.md) - and 19 of 19 of the module pass after (`make rust-test CRATE=rust/gate/crates/lane ONLY="runner::run::tests"`); `make builder-checks CRATE="rust/gate/crates/lane"` clean.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **A failed push is told by the landing's own line in the attempt's output** (`land: the push failed (exit `), not by the `push` Phase line of the event log. Label: the algorithmically easier route, the reading T15's Decision 11 already takes for the suites and the first pass's rows (the runner points the landing's stdout and stderr at the attempt file); the `push` Phase line's code also covers a tick commit that failed (`land.rs`, "the tick's commit failed"), which is no push. A landing whose push failed without that line (the land crate's wording changed) reads as an unplaced red, as before T19.
2. **"Once" is once a batch**, counted over the batch's `push` lines with `"failed": true`, so a runner killed after the first failure files the entry at the resumed batch's next failure rather than retrying again. Label: the literal reading of the plan's "runs the batch again once; a second failure files"; pinned by `a_resumed_batch_whose_push_had_failed_once_files_the_integrate_entry_at_its_next_failure`.
3. **One `owed` line for the integrate case, written after the `landed` line**: the entry's line stands in for the batch's end line, so the coordinator is woken once, after the batch is closed. Label: the task line's "one `integrate` entry and one owed line" read literally (FR-005, one wake an event); T15's red path keeps its line an entry plus the end line.
4. **`units` holds the push's own line**, the attempt file its full output. Label: GUESS, a reading aid for the fresh builder; data-model.md names only `attempt` for a `push` entry.

### T19 Approach (checklist part A)

1. **The goal, in the world.** A green batch that cannot push - main moved under it, as a DIRECT push from the coordinator can make it - lands on the second try without anyone, and where it still cannot, the coordinator gets one line and dispatches a fresh builder; it never pushes, carries or resolves it.
2. **The constraints.** plan.md Risks, "Two writers of main"; D7's table (the `integrate` entry for a fresh builder); data-model.md's repair entry (`push`: `tasks` every change of the set, `attempt` the push's output) and its states (a push failed twice is not `stopped`); FR-005.
3. **Where each comes from.** R: plan.md D7, Risks; data-model.md. O: the red-first counts above; `land.rs`'s push-failed warning read.
4. **Do they describe the world here?** The stand-in landing of the end-to-end tests fails its push as `land.rs` says it, and the once case pushes another writer's commit to `origin/main` meanwhile, so only a tree brought to the new main pushes (its stand-in push is not forced). A real failed push in the lane is T23's to observe.
5. **The order.** After T15 (the repairs writer, `eject` lines, the owed-line rule); beside T18 (the tripwire, another tree), this task's edits kept to the push path.
6. **The exits.** Green: the lane crate's tests and `make builder-checks` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `runner::run::tests` 19 of 19, the crate's builder checks clean, 2026-11-27.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A wrong outcome fixed: a green batch whose push failed was ejected whole as an `unplaced` `fix` repair, pinning its tasks toward the round arbiter's second-pin stop for no red, and was never retried on the new main.

**Found and left?** none

**Performance work?** no

<!-- plan-archive: archived 2026-11-28 -->
### T20 (D9, FR-005: phase 2's coordinator wake-up, the lines T14's runner owes printed once; lands after T14)

- **Approach**: `rust/guard/shared/src/lane_wake.rs` (new, with `lane_wake/tests.rs`) is the read mark; `rust/gate/crates/lane/src/wake.rs`
  (new, with `wake/tests.rs`) is `l7r-gate lane wait`, the verb `["wait"]` in `lane.rs` and the Makefile's `lane-wait` (its help
  line names the knobs; `docs/make-targets.html` regenerated); the prompt hook `clone_sync_hooks.rs` `prompt()` prints the unread
  lines. `log.rs`'s `DIR`/`FILE` now point at `lane_wake`'s; `runner::knob` became `pub(crate)`. `dev/audits/lane-wake.md` covers
  `WAIT_POLL_S`, `DEAD_GRACE_S` and `LOCK_S`; the lane crate's row in `rust/gate/CLAUDE.md` names `wake.rs`. Built in two halves
  (2026-11-27); the build half's handoff is `<clone git dir>/l7r-handoffs/T20-build.md`.
- **Decision 1 - one mark reader, in `l7r_shared::lane_wake`.** `take_unread(common)` returns the `line` of every `owed` event past
  `l7r-lane/read-mark` (a byte offset into `lane.jsonl`) and moves the mark past the last COMPLETE line (a torn tail is read again
  once whole), under `read-mark.lock` by flock, let go by `flock -u` before the close (T14's reason: a forked child holds a copy of
  the descriptor), the mark written by a rename; a mark past the log's end or no number reads from 0; with no log nothing is taken
  and nothing created; a lock not got within `LOCK_S` takes nothing (the holder is showing the lines). `unread(common)` is a
  lock-free length-against-mark test, so a poll with nothing new spawns no flock. Both `make lane-wait` and the prompt hook call it,
  so one rule says what is unread. Why here: the guard depends only on `l7r_shared` (the checks' `guard_deps`), and a hook shelling
  out to the gate binary would pay a launcher start each prompt. Label: the easier route.
- **Decision 2 - whichever reader comes first moves the mark, the hook included.** A hook that printed without moving it would have
  each re-armed wait print at once what the prompt already showed: a wake FR-005 does not list. The read, the take and the move are
  serialized by the mark's lock, so a line is shown once, by the prompt or by the wait, never both. Label: the easier route of D9's
  "prints any unread lane lines, so a wake-up command killed early loses nothing".
- **Decision 3 - the runner-dead line is written by the wait.** A killed runner writes nothing, and a runner stopped on an error
  (T14's stopped carry or refused landing) writes `stop` but owes nothing, so a wait reading only `owed` lines would block for ever
  over a stranded batch. Rule (`wake::dead`): no runner holds the lane's lock, the log's LAST batch is open, and no `owed` line with
  `why: "runner"` since the last `start` line (said once a death); held `LANE_DEAD_GRACE_S` continuously (reset whenever the runner
  is seen or nothing is stranded), so a runner a hand-in is starting is not called dead. The wait then appends ONE `owed` line
  `{"batch", "why": "runner", "line"}` naming the batch, its changes, the runner's last stop (or `killed`) and `make lane-start`,
  and loops, so it prints that line through the mark like any other. Quiet with no open batch: an `idle` end, `make lane-stop` after
  a landing, and phase 1's waiting hand-ins with no runner (landed by hand). Label: the easier route (a stranded batch is the one
  case in which no other line will come).
- **Decision 4 - the prompt hook prints before `solo::alone`'s return.** `prompt()` extends its lines with
  `take_unread(<clone>/.git)` after the feature.json notice and before the only-session return, because a coordinator whose
  builders are subagents IS the only session, and the return would otherwise drop the lane's lines for exactly the session they
  are owed to. This changes the hook's rendering: an unread lane line now appears among its prompt lines. Label: the easier route.
- **Decision 5 - the wiring and the knobs.** The verb takes no flags, its knobs from the environment, because the stall watchdog's
  `waits_on_lane` (T12) matches exactly `<dir>/l7r-gate lane wait` (confirmed live below). `wait_cli` exits 0 with each line
  printed, 2 on a knob that is no number, 1 on a dead line it cannot write. `WAIT_POLL_S` 5 s (the runner's own `POLL_S`),
  `DEAD_GRACE_S` 30 s (past `START_WAIT_S` and a short rebuild, T51), `LOCK_S` 5 s: all GUESS, each beside its constant and in
  `dev/audits/lane-wake.md`. No ceiling (D9's `LANE_WAIT_MAX`: none). Label: GUESS for the numbers; convention (the watchdog's
  argv) for the flagless verb.
- **Decision 6 - one red run wakes once: the runner's own line for the batch tells the death.** With T14's red stand-in a red run
  writes its ONE `owed` line (`... - the runner stopped, the batch open; ...: <attempt file>`), THEN the runner stops with `error:`
  and leaves the batch open. Under Decision 3 alone the coordinator's re-armed wait would see no runner over that open batch and,
  `DEAD_GRACE_S` after the re-arm, write and print a runner-dead line for the same batch: a second wake for one red, one FR-005 does
  not list (540k-966k tokens a wake, measured 2026-11-27 (the transcript's usage fields), as D9 records). So `wake::dead` counts any
  `owed` line naming the open batch since the last `start` - a `why: "runner"` line or the runner's own - as having told it. Nothing
  is lost: that red line already says the runner stopped; a runner started again (a new `start`) and killed is a new death, said.
  The rule can go with T15, whose red path no longer stops the runner. Label: the easier route. The build half's handoff had
  accepted the double wake until T15; the plan review (round 3, 2026-11-27) ruled that NOT LEGITIMATE under FR-005, so it is fixed
  here.
- **Not here.** T47 (the watchdog's long-run exemption of `make lane-wait`, `pass.rs`) and T21 (the Stop rule that keeps the wait
  armed) are their own tasks. T21's "the lane holds a waiting hand-in or an open batch" reading is not exposed by this task: the
  guard cannot reach the lane crate, so T21 needs its own reading in `l7r_shared` (as `lane_wake` is).
- Red first (2026-11-27, the build half): `l7r_shared` `lane_wake::tests` against stubs (`unread` false, `take_unread` empty), 1
  passed, 4 failed; after, 5 of 5. The lane crate's `wake::tests` against a stub `wait` returning no lines, 0 passed, 6 failed;
  after, 6 of 6 (a seventh, the command sleeping on the real clock until a thread writes the line, added after for `wait_cli`'s real
  sleep, written green). Decision 6 (2026-11-27, the closing half): `wake::tests::a_red_run_s_own_line_tells_the_death_so_one_red_wakes_once`
  under the old `dead`, 6 passed, 1 failed; after, 7 of 7. The guard's `clone_sync_hooks::tests::an_unread_lane_line_is_printed_once_and_marked` without the hook's
  line, 0 passed, 1 failed (left "", right the line); after, 1 of 1, the module 33 of 33. `tests/hooks/test-clone-sync-hooks.sh`
  68 ok with its two new cases (an unread line printed on the prompt, then not again); not run red (the Rust test is the red one).
  Live (2026-11-27, a scratch repository whose Makefile calls this tree's `scripts/gates/l7r-gate.sh lane wait`):
  `/proc/<pid>/cmdline` read `.../tool/l7r-gate|lane|wait|`, an appended owed line ended it printing `lane: live line`, exit 0,
  `read-mark` 42 = the log's 42 bytes, observed 2026-11-27, method: that live run. Nothing run against the real clone's lane (it has no `l7r-lane/`).

### T20 Approach (checklist part A)

1. **The goal, in the world.** A coordinator that runs `make lane-wait` in the background is woken once for each line the lane owes
   it - a landed batch's status, a repair, an arbiter owed, a stranded batch's dead runner - and never twice for one line, whether
   the wait or its next prompt shows it first; a wait killed early loses nothing.
2. **The constraints.** D9 (one background command, the mark, no ceiling, the prompt hook's unread lines), FR-005 ("once per landed
   batch with a short status, and otherwise only for US5's cases"), D8 (the log a JSON line a transition), T12's `waits_on_lane`
   argv, T14's owed line and its red stand-in, data-model.md ("The log line").
3. **Where each comes from.** G: FR-005's words. R: plan.md D8, D9; data-model.md; T12's and T14's plan sections; the build half's
   handoff. O: the red-first counts and the live run above.
4. **Do they describe the world here?** Yes for a scratch repository: the live run's real `l7r-gate lane wait` was matched by its
   argv and ended by an appended line, the mark at the log's end. Not yet for the real clone's lane, which has no `l7r-lane/`:
   T23 runs the real batch.
5. **The order.** After T14 (the owed lines) and T53; with T47 (the watchdog exemption); before T15 (which may drop Decision 6's red-line rule), T21 (the Stop rule), T22 (the base
   flipped, with T56) and T23.
6. **The exits.** Green: the changed crates' tests and `make builder-checks` clean, the clone-sync suite green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** One: the runner dead has no writer (Decision 3), found by reading T14's stop path; and the double wake it
   left over a red, fixed red-first (Decision 6).
8. **The budget.** One landing.
9. **Done, measured.** The tests above green, 2026-11-27; the first tier green again at the closing half.
10. **Before moving a constant.** n/a: `WAIT_POLL_S`, `DEAD_GRACE_S` and `LOCK_S` are new, labeled GUESS and audited.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** New code; one wrong outcome of the build half fixed in it: a red run woke the coordinator twice (Decision 6).

**Found and left?**

- A WAITING hand-in that no runner serves (from phase 2's base, a runner start that failed past `START_WAIT_S`, T51's rebuild) is
  not called dead by `wake::dead`, which reads only an open batch, so the coordinator's wait - which T21's Stop rule keeps armed -
  blocks with nothing ever coming. Not fixed here: in phase 1 such hand-ins are landed by hand and must stay quiet, and the base
  flips in T22. Filed as T56; lands before T23 (with T22).

**Performance work?** no


<!-- plan-archive: archived 2026-11-28 -->
### T21 (D9, FR-005: the Stop rule that keeps the coordinator's `make lane-wait` armed; lands after T20)

- **Approach**: `rust/guard/src/guards/pool_idle_hooks.rs` gains a second rule beside the free-tree rule (`judge_lane`,
  `lane_refusal`, `Lane`), the lane's state read in `l7r_shared::lane_wake::holds` (`rust/guard/shared/src/lane_wake.rs`, its
  tests in `lane_wake/holds_tests.rs`), because the guard cannot reach the lane crate (T20's "Not here"). Tests:
  `pool_idle_hooks/tests.rs` (three new) and `tests/hooks/test-pool-idle-hooks.sh` (ten new cases).
- **Decision 1 - what the lane holds, read in `l7r_shared`, parallel to the lane crate's `log.rs`.** `holds(common)` says, in a few
  words, the lane's first open batch (a batch whose last state-moving line - `MOVES`, `state_of`'s events - is neither `landed` nor
  `stop`, its lines routed as `batches` routes them, so a batch resumed after a `stop` is open again), else its first waiting
  hand-in; none where the lane has no log. The waiting reading follows `log::state` with no batch open (in-batch cannot hold):
  the pool log's `handed_in` done lines, a commit's first, still the lane's (a done ref or a lane line names it), not landed by a
  `landed` line, not ejected (the last line naming it an `eject`, or a `landed` line listing it ejected), not superseded. "Landed"
  by `origin/main` (`held_by`) is not asked: a git walk a Stop hook would pay each turn; cost, a hand-in landed on `origin/main` by
  hand while its done ref still stands reads as waiting, which `make carry` (the ref deleted at its end) does not leave. Label: the
  easier route; the duplication is filed as T63 (one reading, `log.rs`'s pure readers moved to `l7r_shared` and re-exported).
- **Decision 2 - a waiting hand-in counts only while the runner lives.** A deliberate deviation from D9's literal "a waiting
  hand-in", for phase 1: until T22 flips `HAND_IN_BASE` no hand-in starts the runner (T12 Decision 6), the coordinator lands each by
  hand, and a wait over it could never wake (`wake::dead` is quiet there on purpose, T20 Decision 3) - so the rule would refuse
  every stop after a hand-in and arm a wait with nothing coming. The runner's lock (`lane.lock`, `RUNNER_LOCK`) is probed as
  `runner::held` probes it (`flock -n`, let go by `flock -u`). No second reading of the knob is made. From T22's base a waiting
  hand-in no runner serves (T56's case) holds no stop: Not fixed here: the base and its one reading are T22's. Filed as T64; lands
  with T22 and T56.
- **Decision 3 - "a `make lane-wait` of this clone runs": its `make` or the wait itself, any process of the clone.** A `/proc`
  process whose argv is `l7r-gate lane wait` (T12's `waits_on_lane`) or a `make` whose one target is `lane-wait` past its flags,
  a valued flag's value and `VAR=` words (`pass::lane_wait_make`, shared with T47), its working directory in the clone. The make
  counts from its start, while `l7r-gate.sh` may still build the binary (T54: 2 to 112 s, measured 2026-11-27 (T54's scratch-clone rebuilds)), so a stop in that gap is not refused.
  Any process of the clone, not only the session's own (as T12's `lane_works` asks): the plan's Scale is one session a clone,
  several sessions feature 459's, and a Stop hook has no registry pid to walk from. On the reviewer's note that T20's Decisions 2
  and 4 assume one session: not found in `plan-review.json` or the ledger; the same assumption is taken here, as D9's "of this
  clone" words it. `/proc` is `POOL_IDLE_PROC` in a suite. Label: the easier route.
- **Decision 4 - one block, and an escape of its own.** Where both rules hold, the free tree's block and the lane's are said in ONE
  Stop block (each refused stop is a wake, 540k-966k tokens, D9). `POOL_IDLE_OK` waives the tree rule only: a turn that keeps a
  tree free for the GM still owes its wait; the lane rule's escape is a line starting `LANE_WAIT_OK: <reason>`, checked first and
  recorded (rule `LANE_WAIT_OK`; a bare one `LANE_WAIT_OK-no-reason`; a held stop `lane-unwatched`). The block names the exact
  command, `make -C <clone> lane-wait`, with `run_in_background: true`. NEW GUARD MESSAGES: the lane block and the bare-escape block
  (the session runs their check). The escape parser is shared by both rules (`reason`). Label: convention (`POOL_IDLE_OK`'s form).
- Red first (2026-11-27): `l7r_shared` `lane_wake::holds_tests` against a stub `holds` returning none, 0 passed, 2 failed; after,
  `lane_wake` 7 of 7. The guard's `pool_idle_hooks::tests` against stub `judge_lane`/`lane_refusal` (quiet, none), 6 passed, 3
  failed; after, 9 of 9. `tests/hooks/test-pool-idle-hooks.sh` with `judge_lane` returning quiet at its top (the rule deleted), 37
  passed, 5 failed; restored, 42 of 42. `make builder-checks CRATE="rust/guard rust/guard/shared"`: 636 and 617 tests, lint and
  format clean, observed 2026-11-27, method: that run's log.

### T21 Approach (checklist part A)

1. **The goal, in the world.** A coordinator cannot end its turn while the lane holds work whose line will come and nothing would
   wake it; told the one command, it starts `make lane-wait` in the background and is woken once by the line. Phase 1's hand-ins,
   landed by hand, hold nothing.
2. **The constraints.** D9 (the Stop rule, its message the exact command with `run_in_background: true`, its suite case and quiet
   case, XVIII), FR-005 (no wake it does not list), D8 (the states computed from the logs), T12 Decision 6 (no runner before T22's
   base), T20's mark and Decision 3, the plan's Scale (one session a clone).
3. **Where each comes from.** G: FR-005's words. R: plan.md D8, D9; data-model.md; T12's and T20's sections. O: the red-first
   counts above.
4. **Do they describe the world here?** On fixtures: a scratch repository with done refs and the pool and lane logs, a fake
   `/proc`. Not on the real clone's lane, which has no `l7r-lane/`: T23 runs the real batch.
5. **The order.** After T20 (the wait it arms); with T47; before T22 (with T64 and T56) and T23.
6. **The exits.** Green: the changed crates' tests, `make builder-checks`, the pool-idle suite. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** One: the literal rule refuses every stop in phase 1 (Decision 2), found by reading T12 Decision 6 and
   `wake::dead`.
8. **The budget.** One landing.
9. **Done, measured.** The tests above green, 2026-11-27.
10. **Before moving a constant.** n/a: no constant moved; `RUNNER_LOCK` mirrors `runner::LOCK`.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** New rule: without it a coordinator ends its turn over an open batch with no wait armed and is woken by
   nothing until the GM prompts it.

**Found and left?**

- The lane's states read twice, in `log.rs` and `lane_wake` (Decision 1): a later change to either drifts the Stop rule.
  Not fixed here: the lane crate is outside this task's crates. Filed as T63; lands before T26.
- From T22's base a waiting hand-in no runner serves holds no stop (Decision 2). Not fixed here: the base's one reading is T22's.
  Filed as T64; lands before T23 (with T22 and T56).

**Performance work?** no

<!-- plan-archive: archived 2026-11-28 -->
### T32, T33 (bundle) (`make rust-test CRATE="<several>"` failed on one joined manifest path, found running T05's four-crate Verify line; `make task-time`'s cross-blocking row of a closed window grew after it ended, found reading phase 5's before and after)

- **Approach (T32)**: `rust/gate/crates/rustc/src/rustc.rs`'s `parse` splits each `--crate` value on white space, so `make rust-test CRATE="a b"` (whose recipe passes `--crate "$(CRATE)"`, one value) is each crate, as `make builder-checks`' `foreach` already passes them; a value naming no crate (`CRATE=" "`) is refused with the usage, where an empty list would have run every crate. Fixed at the parser, not the Makefile: it covers every caller that passes one joined value (`rust-test`, `test-times`), and a red test can live there. `ONLY=` across several crates was checked in `only.rs`: its words go to every crate's binaries, and a crate the filter misses is that crate's failure, as before.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions, T32** (each labeled):

1. **Split at the parser, not the recipe**: one fix for every `--crate` caller, tested in the crate. Label: the algorithmically easier route (the task line offers "split ... or refuse"; split is what `builder-checks` already does). A crate directory with a space in its name cannot be named; none exists under `rust/`, and cargo's package paths in this tree have none.
2. **A blank value refused**: `--crate " "` returns no parse (the usage), never "no crate named, so every crate". Label: the safe reading of an empty list.
3. **Red first**: `rustc::tests::the_arguments_are_parsed_and_each_failure_says_its_fix`, with `--crate " rust/a  rust/b " --crate rust/c` expected to be three crates and `--crate " "` refused, failed on the old code, 0 of 1 run (left `[" rust/a  rust/b ", "rust/c"]`), measured 2026-11-27 (`make rust-test CRATE=rust/gate/crates/rustc ONLY=the_arguments_are_parsed` in pool tree t270). The literal call of T05's line, `make rust-test CRATE="rust/gate/crates/land rust/gate/crates/task rust/gate/crates/tree rust/guard"`, exited 2 before ("manifest path `.../land rust/gate/crates/task rust/gate/crates/tree rust/guard/Cargo.toml` does not exist") and exits 0 after, "test clean on 4 crate(s)" (land 223, task 163, tree 64 passed, guard's kept green), measured 2026-11-28 (that call run in pool tree t270 before and after the fix, its `rust-checks:` lines).

- **Approach (T33)**: `rust/gate/crates/measure/src/measure/task_time/cross.rs`'s `gaps` gives each tree's last hold, where it was released, an open free span (to infinity), which `measure`'s cuts already clip at the window's end (`hi`: `UNTIL=`, else the last event read - the "or now"); a span before a later handout still ends at that handout. So a tree freed in the window counts to the window's end whether or not its next handout has been logged yet, and a closed window's figure no longer moves as later handouts reach `builder-pool.log`. The module doc and `said`'s paragraph restated (the old "a tree never handed out again is not counted" and "a tree handed out later is taken to have had work waiting" go; the upper bound now says a free tree is taken to have had work waiting).

**Decisions, T33** (each labeled):

4. **Counted to the window's end, not dropped**: of the task line's two rules (count an open span to the window's end, or not at all), the first, so a tree freed during a landing and not yet retaken counts during that landing. Label: the brief's reading ("a free span must end at the window's end (or now)"). Its cost: a tree freed and never handed out again (a retired or spare tree) now counts during every landing, bounded by the places left open (`L7R_BUILDERS` less the trees held); the record cannot tell a spare tree from one with work waiting, which was already the source's stated upper bound.
5. **A fixture figure moves, deliberately**: `cross_tests.rs`' tree `pc`, free from 03:00 with no handout after, now counts 03:00 to 04:00 of the landing, so the free-tree source moves 2.0 to 3.0 min and the row 2.5 to 3.5 min, measured 2026-11-28 (the fixture's report under the fix, matching a count by hand: two trees free 03:00-04:00 with two places open, the refusal's seconds beside them once). Its doc and both assertions say why.
6. **Red first**: `cross::tests::a_free_span_open_at_the_windows_end_counts_to_it_whatever_follows` (tree a freed at 30 inside a landing 20-80 of the window 0-100, read with and without a handout at 150 after the window) failed on the old code, 0 min read before the handout was logged against 50 after, 0 of 1 run, measured 2026-11-28 (`make rust-test CRATE=rust/gate/crates/measure ONLY=a_free_span_open_at_the_windows_end`). After: 311 of 311 of the measure crate's tests pass, measured 2026-11-28 (`make rust-test CRATE=rust/gate/crates/measure`).
7. **The night's window re-read**: `make task-time SINCE=2026-11-27T02:00:00Z UNTIL=2026-11-27T14:29:00Z` with the fix gives 53.7 min (164.5 tasks' side blocking), measured 2026-11-28 about 00:40Z (that run's report, its cross-blocking line and its tasks' side working row), equal to the old code's 17:55Z read: every tree freed in that window (t271, t270 and b1 included, b1 taken again 23:54Z) has been handed out since, so the old rule had caught up and the new one gives the same figure without waiting. T31 reads this figure.

### T32, T33 Approach (checklist part A)

1. **The goal, in the world.** T32: `make rust-test CRATE="<several>"` runs each crate named, as `make builder-checks CRATE=` does, so a Verify line naming several crates is one call. T33: a closed window's cross-blocking row reads the same whenever it is run, so phase 5's before and after (T31) compare like with like.
2. **The constraints.** T32: the task line; `only.rs`'s rule that a filter names its crate; the Makefile's `rust-test` recipe unchanged (a guard file; its `##` help still says `CRATE=<dir>`, the parser now taking several). T33: the free-tree and refused-handout sources of 451 T510 and their once-a-second rule, the task line's "one rule for both windows".
3. **Where each comes from.** O: the red runs (Decisions 3 and 6), the task line's two reads (32.3 then 53.7 min, observed 2026-11-27, method: both runs' headers, as the task line says) and the re-read (Decision 7). R: the task lines; `cross.rs`'s module doc.
4. **Do they describe the world here?** Yes: the four-crate call was run in this pool tree before and after; the night's window re-read on today's pool log.
5. **The order.** T32 before T05's Verify line is run again; T33 before T31. Independent of each other.
6. **The exits.** Green: `make builder-checks CRATE="rust/gate/crates/rustc rust/gate/crates/measure"` clean (rustc 161, measure 311 passed; lint and format clean, 2026-11-28) and the four-crate call clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The four-crate call exits 0, "test clean on 4 crate(s)"; T33's red test green and the night's window at 53.7 min, measured 2026-11-28 (Decision 7's run).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** T32: a builder following a several-crate Verify line got exit 2 and no test run; now the crates run. T33: a reader comparing two windows saw a difference made by when each was run (21.4 min of the night's 53.7, observed 2026-11-27, method: the task line's two reads), and now the figure is fixed when the window closes.

**Found and left?** None.

**Performance work?** Yes for T33, as a measurement of where time goes (451 FR-013): it corrects a figure of the task time breakdown; no engine speed, so no performance checklist. T32: no.


<!-- plan-archive: archived 2026-11-28 -->
### T46 (T13's found-and-left: the builder-tree help lines said nothing of the lane)

- **Approach**: three `##` help lines of the root Makefile (through `make guard-edit FILE=Makefile`, a guard file) restated to
  what the code does now, read 2026-11-27 in `rust/gate/crates/task/src/builder_tree.rs` and T13's, T49's and T50's sections:
  `builder-tree-adopt` - the lane's tree (`L7R_LANE_TREE`, else `<clone>-land`) joins as the lane's, held by the reserved holder
  `lane`, no handout takes it, the cap does not count it, a `T=` or a second lane refused; the runner's `l7r-gate builder-tree
  lane` (no make target) brings it to `origin/main` at each batch's start and makes it again at its path, its cache kept, when it
  is gone from disk (T13, T50); `builder-tree-drop` - takes the lane's tree too, refused while the lane's runner lives (`make
  lane-stop` first) or a batch of its log is open (`make lane-start` runs it to its landing or its stop) (T49); `builder-trees` -
  lists the lane's tree, held by `lane`, apart from the cap (T13, the list header's `, and the lane's tree`). `make docs`
  regenerated `docs/make-targets.html` (224 targets, 0 undocumented). No code changed. Red first: none applies - no test pins
  these help lines' words (grep of `tests/` and `rust/` for the three target names, 2026-11-27: only the builder-pool guard's
  REMOVE message and the crate's own stdout, both unchanged).

### T46 Approach (checklist part A)

1. **The goal, in the world.** A reader of `make help` or `docs/make-targets.html` adopting `<clone>-land` is told it becomes the
   lane's tree, how the lane brings it to `origin/main` and re-makes it, and how it is dropped.
2. **The constraints.** T13 (the lane holder, the cap, the reserved word, `builder-tree lane`), T49 (the lane's drop), T50 (the
   re-make), T12's hold on the Makefile (landed before this).
3. **Where each comes from.** R: tasks.md T46's line, T13's, T49's and T50's plan sections; O: `builder_tree.rs`, read 2026-11-27.
4. **Do they describe the world here?** Yes: each clause matches a message the crate's lane tests pin (`builder_tree/tests/lane.rs`).
5. **The order.** After T12, T13, T49 and T50; before T22.
6. **The exits.** Green: `make docs` writes the page with 0 undocumented. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: the three targets found by one grep of the Makefile.
8. **The budget.** One landing.
9. **Done, measured.** `make help` and `docs/make-targets.html` carry the lane's adoption, `builder-tree lane`, the re-make and the
   lane's drop.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A reader of the help lines is told the lane's rules; nothing else changes.

**Found and left?** none

**Performance work?** no

<!-- plan-archive: archived 2026-11-28 -->
### T49 (T45's found-and-left: the drop of the lane's tree was a dead end)

- **Approach**: `drop_tree` (`rust/gate/crates/task/src/builder_tree.rs`) takes the lane's tree itself: a tree held by
  `builder_pool::LANE` is asked `lane_busy` in place of the held refusal - refused while the lane's runner lives
  (`l7r-lane/lane.lock` held, probed by `flock -n` as the lane's `runner::held`; the refusal names `make lane-stop`) or while a
  batch of `l7r-lane/lane.jsonl` is open (the refusal names the batch and `make lane-start`, which runs it to its landing or its
  stop); otherwise removed as any free tree is - REASON owed, the worktree, its cache and its registry line gone, a `drop` line
  logged - and adoptable again. THE LOG'S READING mirrors the lane's own grouping, not T17's one-batch question (`lane/src/log.rs`,
  `batches` and `state_of`, read 2026-11-27): a batch's lines are those naming it after its `batch` line (a later `batch` line of
  the same id a new batch), `landed` or `stop` naming it ends it, `carry`/`eject`/`run`/`attribute`/`push` reopen it, and a line
  naming no batch - the runner's own `stop` (`runner.rs`, `{pid, why}`), whose batch is resumed at the next start - or a torn line
  changes nothing. Read here, as `tree`'s `state::lane_run` reads it (461 T17), because the lane crate builds on `task`; a third
  reader of the log beside the lane and T17 (kept private here rather than making `tree`'s helpers public, which asks a different
  question - one named batch - and would put a second crate in this task). Every builder tree's rules are as they were: the
  not-free branch and its message unchanged. No guard-rendered message changed: the builder-pool guard's REMOVE message (T45)
  already names `make builder-tree-drop TREE=<path>`, which now works for the lane's tree.
- Red first (2026-11-27, `make rust-test CRATE=rust/gate/crates/task ONLY="builder_tree::tests::lane"` on the old code): 3 passed,
  1 failed - `the_lane_s_tree_goes_by_the_drop_once_no_runner_lives_and_no_batch_is_open` answered `is held by lane - make
  builder-tree-release T=lane first`. Green: `builder_tree::tests` 13 of 13; `make builder-checks CRATE="rust/gate/crates/task"`
  clean, the crate 157 of 157. The test covers the REASON, the lock held (refused) and present but free (passes), a batch open
  beside a runner's batch-less `stop`, a batch-keyed `stop` and a torn line (refused, the tree and registry kept), a batch landed,
  reopened by a `run` and landed again (drops, tree and cache gone, the registry's `lane` line gone), and a re-adoption then a
  drop of the tree gone from disk.

### T49 Approach (checklist part A)

1. **The goal, in the world.** A session retiring `<clone>-land` runs `make builder-tree-drop TREE=<it> REASON=` once the lane is
   idle, and is told what to stop first while it is not, with no `BUILDER_TREE_OK` escape.
2. **The constraints.** D1 (the lane's tree and its holder), T13 (`lane` reserved: no release frees it), T45 (the REMOVE message
   names the drop), T17 (the log and lock read without depending on the lane crate), the brief: refused while the runner lives or a
   batch is open, every builder tree's rules kept.
3. **Where each comes from.** R: tasks.md T49's line, T45's found-and-left item; O: `drop_tree`'s held check, the lane's
   `log::batches`/`state_of` and `runner::held`/`stop`, read 2026-11-27.
4. **Do they describe the world here?** Yes: the red test shows the old drop refused the lane's tree with the release T13 refuses.
5. **The order.** After T13, T17 and T45; before T22.
6. **The exits.** Green: the lane test and `make builder-checks` above. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one caller of the held refusal (`drop_tree`), read.
8. **The budget.** One landing.
9. **Done, measured.** The lane drop test green; in use, `make builder-tree-drop TREE=/diagram/.clones/diagram-backlog-land
   REASON=...` with no runner and no open batch removes it.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A session retiring the lane's tree is no longer left only the guard's escape; nothing else a reader sees
    changes.

**Found and left?**
- The lane's tree gone from disk mid-batch is still a dead end: `builder-tree lane`'s gone-from-disk refusal names the drop, which
  is refused while the runner lives (it made the call) and, after `make lane-stop`, while its batch stays open (resumed at the next
  start, which calls `lane` again). Not fixed here: the task's words refuse the drop while a batch is open, and the route a gone
  tree needs is a decision of its own. Filed as T50; lands before T22.

**Performance work?** no


<!-- plan-archive: archived 2026-11-28 -->
### T50 (T49's found-and-left: the lane's tree gone from disk mid-batch was a dead end)

- **Approach**: the task line's first route, a re-made worktree at the registry's path. `lane_start`
  (`rust/gate/crates/task/src/builder_tree.rs`), finding the registry's lane tree gone from disk, runs `git worktree prune` (a
  hand `rm -rf` leaves git's record of the path, and the add would refuse it) and `git worktree add -q --detach <path> <the
  clone's HEAD>` from the clone, logs a `remake` line, says `was gone from disk: made again there, its build cache kept` on
  stderr, and falls through to the fetch, reset, clean and detach at `origin/main` as before. WHY THIS ROUTE, not the drop: the
  drop's route was the loop itself - refused while the runner lives (the runner made the call) and, after `make lane-stop`, while
  the batch stays open (resumed at the next start, which calls `lane` again); a `stop` of the open batch written from here, the
  brief's example, would put a second writer of `l7r-lane/lane.jsonl` in the `task` crate beside the lane's own (T14 is building
  the batch run there) and still leave drop-then-adopt, whose adoption needs a worktree at the path that only a hand `git worktree
  add` (refused, 451 T285) would make. The re-make loses nothing: `lane` already throws away whatever the tree held (step 4's
  `reset --hard`, `clean -fdq`, detach), a resumed batch carries onto it from `origin/main` as every batch does, and the build
  cache lives beside the tree by its name (`builder_pool::cache`, `<cache root>/<tree name>`, read 2026-11-27), so D1's reason for
  never making the lane's tree - a new tree starts cold - does not hold for one made again at the same path: its cache is warm
  where it survived. T13's "refused, never made" stands for a lane tree never adopted; only the gone-from-disk case changes.
  Where git cannot make it there (something stands at the path), the refusal names that and the `git worktree add` that says what,
  and no longer the drop: the next batch start makes it once the path is clear. No lane-crate edit; the drop (T49) is unchanged.
- Red first (2026-11-27, `make rust-test CRATE=rust/gate/crates/task ONLY="builder_tree::tests::lane"` on the old code): 4 passed,
  1 failed - `a_lane_tree_gone_from_disk_is_made_again_at_its_path_and_its_cache_kept` answered `is gone from disk - make
  builder-tree-drop ...`, code 2. Green: the same run 5 of 5; `make builder-checks CRATE="rust/gate/crates/task"` clean, the crate 158 of 158. The test: a
  batch open, the tree removed with no prune, `lane` re-makes it at `origin/main` with the cache's `debug/` kept, the registry's
  lane line kept and a `remake` line logged; then a file at the path, refused naming what is in the way and not the drop. The old
  gone-from-disk assertion of T13's adoption test moved into it.

### T50 Approach (checklist part A)

1. **The goal, in the world.** A lane whose tree vanished mid-batch carries on at its next batch start, warm where the cache
   survived, with no hand step and no escape.
2. **The constraints.** D1 (the lane's tree, its cache kept, step 4's rule), T13 (`lane` at a batch's start), T49 (the drop refused
   while the runner lives or a batch is open), 451 T285 (no hand `git worktree add`), the brief: lane-crate edits narrow (none made).
3. **Where each comes from.** R: tasks.md T50's line, T49's found-and-left item; O: `lane_start`, `drop_tree`, `make_cold` and
   `builder_pool::cache`, read 2026-11-27.
4. **Do they describe the world here?** Yes: the red test shows the old `lane` refused a gone tree with the drop T49 refuses.
5. **The order.** After T13 and T49; before T22.
6. **The exits.** Green: the lane tests and `make builder-checks` above. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one gone-from-disk branch for the lane's tree (`lane_start`), read; the builders' own (`take`'s note
   naming the drop) is a free tree's, which the drop takes, and is left as it is.
8. **The budget.** One landing.
9. **Done, measured.** The lane test green; in use, a `rm -rf` of `<clone>-land` mid-batch is followed by a `remake` line in the
   pool's log at the next batch start and the batch's landing.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A session whose lane tree vanished is no longer sent round the drop's refusals; nothing else a reader sees
    changes.

**Found and left?** none

**Performance work?** no

<!-- plan-archive: archived 2026-11-28 -->
### T51 (T14's start through the lane tree's launcher could say "holds no lock" of a runner still building; filed at T14's build half)

- **Approach**: `rust/gate/crates/lane/src/runner.rs`: `start` runs `prebuild(exe)` before the spawn - where `exe` is the launcher
  (file name `l7r-gate.sh`, `LAUNCHER`, which `runner_exe` returns for the lane's tree), it is run once in the foreground as
  `L7R_GATE_PRINT_FRESH=1 <exe>`, with the spawn's environment (`run::STRIPPED` removed) and without `L7R_GATE_STALE_OK` or
  `L7R_GATE_NO_BUILD` (either would make it build nothing), and waited for whole; a non-zero exit returns code 1 with cargo's stderr
  and spawns nothing; any other `exe` (the caller's binary, `runner_exe`'s fallback) builds nothing. The spawned launcher then finds
  the binary fresh and `exec`s at once, so `START_WAIT_S` (unchanged, a GUESS knob) covers the spawn to the lock alone - its doc comment and
  `dev/audits/lane-runner.md` say so. `start`'s signature and both callers (`lane.rs`, `on_hand_in`) are unchanged; the tests are a
  module of their own (`runner/start_tests.rs`), away from T14's closing half's edits of `runner/tests.rs`.
- **Measured** (method for each figure below: a `git clone --shared` of the lane tree at its commit efc35ccc4f in the scratchpad, a
  copy of the lane tree's `tool/` build cache as `L7R_GATE_TARGET`, `/usr/bin/time` over `L7R_GATE_PRINT_FRESH=1
  scripts/gates/l7r-gate.sh`, under a load average of 27 to 46 on 22 cores, measured 2026-11-27 (uptime)):
  - at its own commit with every source's time new, as a tree made again by T50 is, a whole-workspace rebuild of 101.75 s, measured 2026-11-27 (the scratch timing), not the same-commit cost.
  - Again at once, 0.05 s, measured 2026-11-27 (the scratch timing): fresh, no build.
  - efc35cc to e343e50, a day's move of 401 files under `rust/`, 112.08 s, measured 2026-11-27 (the scratch timing).
  - Across single landed commits, 15.02 s to 6174b208b5 (12 files), measured 2026-11-27 (the scratch timing).
  - 2.25 s to 950b1ccd56 (10 files) and 2.24 s to e343e5021e (2 files), measured 2026-11-27 (the scratch timing).
  - A touched file with no change 1.09 s, measured 2026-11-27 (the scratch timing).
  - A comment added to the core crate 4.92 s, measured 2026-11-27 (the scratch timing).
  - So every move past the smallest outlasts `START_WAIT_S`.
- **Decision 1 - prebuild, not a wait on the spawned child.** The brief offered both. Waiting while the detached child lives would
  need a new ceiling knob and would hide a failed build: the child's standard streams are `/dev/null` (T12's measured reason), so
  the start could say only "it exited 1". The prebuild's stderr reaches the caller with the command that rebuilds it alone, and
  the wait is the build's own end. Its cost: a source moved between the prebuild and the spawn (a reset in that instant) reopens
  the `START_WAIT_S` window, which only the runner resets, and it resets after it holds the lock. Label: the algorithmically easier route,
  the record silent (tooling, no research question).
- **Decision 2 - the start's callers wait out the build in the foreground.** `make lane-start` and, from T22's base, a hand-in's
  `on_hand_in` now block for the rebuild (up to the 112 s measured 2026-11-27, the scratch timing) where before they returned at `START_WAIT_S` with a false failure; for
  `make builder-done` that sits near a builder's 2-minute tool timeout. Dormant until T22 (Decision 6 of T12). Not fixed here: a
  background start or a prebuild at the lane tree's reset is a design choice for the hand-in path, outside the start path this
  brief scopes. Filed as T54; lands before T22.
- Red first, measured 2026-11-27 (make rust-test): `runner::start_tests` against the old `start`, 0 passed, 2 failed - the stale launcher's start returned
  "lane: started `.../gates/l7r-gate.sh lane --work ...`, but it holds no lock after 0.3 s" (the bug's own words; measured 2026-11-27 (make rust-test), a 0.6 s fake
  build against a 0.3 s wait), and the failing build's start returned 0 (the runner came up regardless). After, measured 2026-11-27 (make rust-test): 2 of 2, the lane
  crate 38 of 38, and `make builder-checks CRATE="rust/gate/crates/lane"` clean (test, lint, format).

### T51 Approach (checklist part A)

1. **The goal, in the world.** `make lane-start` (and a hand-in's start) says "started" of a runner that comes up after the lane
   tree's rebuild, and says why when that build fails, never "holds no lock" of a healthy runner.
2. **The constraints.** T12's start (the lock the truth, the runner detached with `/dev/null` streams, `START_WAIT_S`), T14's
   runner program (the lane tree's `scripts/gates/l7r-gate.sh`, `run::STRIPPED`), the launcher's `L7R_GATE_PRINT_FRESH`, the
   crate's own-tests coverage (rust/gate/CLAUDE.md), the brief's scope (the start path in runner.rs).
3. **Where each comes from.** R: plan.md T12 and T14, tasks.md T51, `scripts/gates/l7r-gate.sh`. O: the rebuild timings above
   (2026-11-27).
4. **Do they describe the world here?** Yes: the timings ran the lane tree's own commit and build cache through the real launcher;
   the tests drive `start` through `setsid` with a launcher stand-in that builds and takes the lock as the runner does.
5. **The order.** After T14's build half (the launcher as the runner's program); before T22 (the base flipped, which makes every
   hand-in start the runner); beside T14's closing half, whose edits are in `runner/tests.rs` and `run.rs`.
6. **The exits.** Green: the tests above and the lane crate whole. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one branch before the spawn.
8. **The budget.** One landing.
9. **Done, measured.** `runner::start_tests` 2 of 2 after 0 of 2 on the old code, the lane crate 38 of 38, measured 2026-11-27 (make rust-test).
10. **Before moving a constant.** n/a: `START_WAIT_S` keeps its value (a GUESS), its doc saying what it now covers.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No map changes: a lane start that reported a false failure (and a hand-in's start line saying so) now
    reports the runner it started, or the build's error.

**Found and left?**

- A hand-in's start (`on_hand_in`) now waits in `make builder-done`'s foreground for the lane tree's rebuild, up to the 112 s
  measured 2026-11-27 (the scratch timing), near a builder's 2-minute tool timeout (Decision 2). Not fixed here: the hand-in path's design (a background start, or
  a prebuild at the lane tree's reset) is outside this start-path fix and dormant until T22. Filed as T54; lands before T22.

**Performance work?** no
<!-- plan-archive: archived 2026-11-28 -->
### T52 (T14's build half, its decision 1: `make land`'s carry of the done refs read live carried a later hand-in into a lane batch)

- **Approach**: `carry_done` (`rust/gate/crates/land/src/land/carry_done.rs`) still reads the done refs live
  (`builder_done::to_carry`), but under `L7R_LANE_BATCH` (read through the landing's `Rooted`, so a test's own environment) it keeps
  only the commits whose sha starts with a change the batch's `batch` line in `l7r-lane/lane.jsonl` (the git common directory)
  names - the lane writes full shas, a short one matches too - and says the rest on one line, `land: lane batch <b>: left <n> done
  commit(s) its batch line does not name, for a later batch (461 T52, D14): <shas>`, their refs kept for the lane's next batch. The
  line is the LAST `batch` line naming the batch (a later `batch` line of the same id a new batch, as T49's reading and the lane's
  `log::batches` take it); a torn line is skipped, as the lane skips it. A `landed` line of the batch after it ends it: a by-hand
  `make land` with a done batch's id exported carries as before, never leaving its tasks' commits uncarried (round 2, the
  advisor's probe of "a landing outside the lane is unchanged"); a `stop` naming the batch ends nothing, since the lane resumes it
  - so T17's `"landed" | "stop"` rule is not copied, which would reopen the unbounded window on a resumed batch. Read in the land crate, not through the lane crate (which
  builds on `task`), as `tree`'s `state::batch_open` (461 T17) reads it - a fourth small reader of the log, kept private rather than
  making T17's helper public, which answers another question (open or not) and would put a second crate in this task. Of the
  brief's two fixes ("carries nothing" or "only the batch line's shas") the second: it holds D14 whether or not the lane carried
  first, and leaves `make land`'s carry the one that verifies a batch's commit is in HEAD. A batch no line names, or one a `landed` line
  ended (the variable exported by hand, no log), is no lane batch and carries as before; a landing outside the lane is unchanged (the variable unset,
  `batch_named` None before any read).
- Red first (2026-11-27, `make rust-test CRATE=rust/gate/crates/land ONLY="land::carry_done::tests"` on the old code): 5 passed,
  1 failed - `a_lane_batch_carries_only_the_commits_its_batch_line_names` carried both T1's named commit and T2's unnamed one
  (`notes/later.txt` in HEAD). Green: `land::carry_done::tests` 6 of 6; `make builder-checks CRATE="rust/gate/crates/land"` clean, the crate 221 of 221. The tests cover a short named sha carried beside an
  unnamed one left (its ref kept, the line said), a log holding another batch's line and a torn line, a batch whose every waiting
  commit is named (nothing said), and a batch no line names (both carried, nothing said). Round 2 (2026-11-27, the same
  command with the `landed` arm made a no-op): 5 passed, 1 failed - `a_batch_no_line_names_carries_as_before`'s landed batch
  carried only the named commit; after, 6 of 6, the batch line followed by a `stop` of it still filtering.

### T52 Approach (checklist part A)

1. **The goal, in the world.** A lane batch's landing lands exactly the hand-ins its `batch` line named; a task's later hand-in
   waits for the next batch with its done ref, whatever window a resumed batch spans.
2. **The constraints.** D14 (a batch takes its changes' shas when it forms; a later hand-in changes no open batch), D5 (the
   batch's changes), data-model.md's batch and log line, T17's rule (the log read in the land crate without the lane crate), the
   brief: a landing outside the lane unchanged; the land crate only (T14's closing half works in the lane crate).
3. **Where each comes from.** R: tasks.md T52's line, data-model.md ("A batch takes its changes' shas when it forms"), T14's
   build-half handoff decision 1; O: `carry_done` and `to_carry` read 2026-11-27, the red test.
4. **Do they describe the world here?** Yes: the red test shows the old landing carrying an unnamed done commit under the
   variable.
5. **The order.** After T14's build half; before T22 (as the task's line says).
6. **The exits.** Green: the carry_done tests and `make builder-checks CRATE="rust/gate/crates/land"`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: `carry_done` is `to_carry`'s one caller in the land crate; the lane's `runner/run.rs` sets
   `L7R_LANE_BATCH` and writes the `batch` line before `make land`, read 2026-11-27.
8. **The budget.** One landing.
9. **Done, measured.** The red test green; in use, the lane's first real batch (T23) with a later hand-in of a batched task left
   waiting, its `left` line in the attempt file.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A later hand-in landed under a batch that never named it, against D14: its gate run and NOTE are the
    batch's, and the lane's ref deletion keeps its ref, so the lane would carry it again as an empty pick in the next batch.

**Found and left?** none.

**Performance work?** no.


<!-- plan-archive: archived 2026-11-28 -->
### T53 (found by 461 T14's build half: `make lane` misstates an open batch's change as superseded)

- **Approach**: `rust/gate/crates/lane/src/log.rs`, `log::state`: `in batch <b>` - an open batch's `batch` line names the sha and
  no `eject` is the last log line naming it - is asked right after `landed` and before `superseded`; `superseded`, `ejected` and
  `waiting` follow in their old order. The batch's commit is the one the lane lands (T52 carries only what the batch line names,
  D14), so the batch's own change reads `in batch`, and the later hand-in of its task stays `waiting` (data-model.md's prose: "That
  later hand-in is `waiting` until the batch ends"). An ejected change of an open batch, or a stopped batch's, is not in the batch,
  so with a later hand-in it reads `superseded` as before (the data model's "superseding it if the batch ejected it"). Moving
  `in batch` ahead of `superseded` departs from data-model.md's numbered list, which its own paragraph on a batch contradicts: a
  deliberate deviation, labeled in the module doc. Callers: `make lane`'s listing (`lane.rs`, which now shows the batch's change)
  and `batch::form`'s `waiting` filter (unchanged: an in-batch or superseded hand-in was never batched).
- Red first (2026-11-27, `make rust-test CRATE=rust/gate/crates/lane ONLY="log::tests"` on the old code): 7 passed, 1 failed -
  `an_open_batch_s_change_is_in_batch_though_a_later_hand_in_of_its_task_exists`, `Superseded` against `InBatch("461-4")`. Green:
  `make builder-checks CRATE="rust/gate/crates/lane"` clean, the crate 50 of 50; the test also pins the later hand-in `waiting`,
  and the earlier `superseded` once its batch ejects it or stops.
- **Test only, the coordinator's addition**: the session's pre-gate coverage named `runner.rs`'s `on_lane(common)` (its
  `.map(|h| h.commit)`, line 504) reached by no test; a new module `runner/on_lane_tests.rs` writes a pool log `handed_in` line
  and a done ref in a scratch git common directory and asserts `on_lane` returns that commit, and not a hand-in no ref or lane
  line names (2026-11-27, `make rust-test CRATE=rust/gate/crates/lane ONLY=runner::on_lane_tests`: 1 of 1). Not red first: no
  code changed, a coverage gap.

### T53 Approach (checklist part A)

1. **The goal, in the world.** `make lane` shows the change an open batch is landing as `in batch <b>`, and a later hand-in of
   its task as `waiting`, so the coordinator reads what the batch carries.
2. **The constraints.** D8 (states computed), D14 (a batch takes its shas when it forms; a later hand-in moves no open batch),
   data-model.md ("A hand-in"'s order, "A batch"'s paragraph on the later hand-in), T11's order, T52's carry; the brief: log.rs
   and its tests only (T15 edits runner/run.rs elsewhere).
3. **Where each comes from.** R: tasks.md T53's line, data-model.md, plan sections T11 and T52; O: the red test.
4. **Do they describe the world here?** Yes: the red test reproduces the misstatement on the old code; `log::state`'s callers
   read 2026-11-27 (`lane.rs`, `batch.rs`), none relying on a batch's change reading `superseded`.
5. **The order.** After T11, T14's build half and T52; before T20.
6. **The exits.** Green: the log tests and `make builder-checks CRATE="rust/gate/crates/lane"`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: `log::state` and its callers in `lane.rs` and `batch.rs`, read 2026-11-27 (`grep -n log::state`).
8. **The budget.** One landing.
9. **Done, measured.** The red test green; in use, `make lane` over the first lane batch with a later hand-in of a batched task.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The coordinator reading `make lane` sees the batch's change as superseded and no change `in batch`,
    against what the batch lands (D8's states misstated).

**Found and left?** none.

**Performance work?** no.

<!-- plan-archive: archived 2026-11-28 -->
### T54 (T51's Decision 2: a hand-in's runner start waits in `make builder-done`'s foreground for the lane tree's rebuild; filed at T51)

- **Approach**: `rust/gate/crates/lane/src/runner/run.rs`: `run_batch`, right after `builder-tree lane` brings the lane's tree to
  `origin/main` and before the changes to carry are read, runs T51's `prebuild` on the tree's own `scripts/gates/l7r-gate.sh` where
  that file exists (the run tests' worlds have none), its result ignored. The hand-in path (`on_hand_in`, `start`) is unchanged.
- **When a start can find the lane tree stale** (read from the code, 2026-11-27): the launcher's staleness is `find -newer` over the
  sources (`scripts/gates/l7r-gate.sh`'s `stale`). Two writers move the lane tree's sources. The runner's `run_batch` resets it, then
  carries (`make carry`, whose launcher builds) and lands (`make land`, whose `LAND_RUN` builds again after the carries).
  `scripts/land-alone.sh`'s reset step resets the same tree (`<clone>-land`), and its landing step runs `make land` there, which builds. So after
  either writer the binary is fresh, and the 2.2-112 s T51 measured (measured 2026-11-27, T51's scratch timing) reaches a start only
  where a reset was followed by no `make`:
  1. a batch whose every change `origin/main` already holds (`todo` empty: a resumed batch whose push went out, the Recovery case),
     T50's re-made tree included - the whole move since the last build, up to the 112 s of a day's move and 102 s for a re-made tree, measured
     2026-11-27 (T51's scratch timing). CLOSED HERE.
  2. a runner killed between the reset and the build - the rest of that build. Accepted (below).
  3. a stopped carry - the carried files' rebuild, up to the 15.02 s T51 measured for a 12-file commit (measured 2026-11-27, T51's scratch timing), but where the conflict is in
     a file the gate builds from, a failed build and no runner at all (Found and left, T55).
- **Decision 1 - the build at the reset (route B), not a background start (route A).** Priced 2026-11-27, by reading:
  - Route A, the prebuild inside a detached child of the hand-in. It needs a new detached path in `start` and its tests. Its
    failure must reach the coordinator as an `owed` line (data-model.md's event; T20's `make lane-wait` prints only `owed` lines).
    The hand-in would lose its `started (pid N)` line, and T51 Decision 1's reason (a build failure the caller sees) would come back
    as a deferred line. It covers cases 1-3's waits, but not case 3's failure.
  - Route B: a call after the reset, in the lane crate. In the common batch (a carry follows) it adds no build: it makes, earlier, the
    build `make carry`'s launcher would make, and the carry's moved files are rebuilt by `make land` as before. It closes case 1,
    the only unbounded case on a live runner. Cases 2 and 3 are left.
  - Chosen: B, the cheaper. It is sound for the hand-in's wait: the residual waits are bounded by one carry's files or one killed
    build. No log line is written, so nothing is added to data-model.md's events.
  - Label: the algorithmically easier route, the record silent (tooling, no research question).
- **Decision 2 - a failed build at the reset stops no batch.** Where a carry follows, `make carry`'s own launcher fails on the same
  build and the carry's error (the `carry` line, the runner's `error:`) says so, as before. Where none follows, the next start's
  prebuild (T51) says why to its caller. Making it an error here would add a third route to the same report.
- **Accepted limitation (case 2)**: a runner killed between the reset and its build leaves the next start the rest of that build in
  the foreground, up to the 112 s above under the same load (measured 2026-11-27, T51's scratch timing). Its cost: one hand-in's wait, near the 2-minute tool timeout, after a
  `make lane-stop NOW=1` or a crash in that instant. Alternatives priced: route A covers it at the cost above. Chosen by: this
  builder, under T54's brief, which asks for the cheaper sound route.
- Red first, measured 2026-11-27 (`make rust-test CRATE=rust/gate/crates/lane ONLY="runner::run::tests"`): the new test
  `a_reset_with_nothing_to_carry_leaves_the_lane_tree_s_launcher_built_so_the_next_start_builds_nothing` against the old
  `run_batch`, 7 passed, 1 failed (`left: None`, `right: Some("built <origin sha>")`: no build after the reset). After, measured
  2026-11-27 (`make builder-checks CRATE="rust/gate/crates/lane"`): the lane crate 40 of 40, lint and format clean. The test commits
  a stand-in launcher (it builds where the tree's HEAD moved since its last build, its marks in the git common directory, out of
  the reset's `clean`) and moves `origin/main` past a landed batch. It then resumes a batch `origin/main` already holds: one build
  at the new HEAD, and T51's `prebuild` after it builds nothing. Then, with the build failing, a further batch still lands.

### T54 Approach (checklist part A)

1. **The goal, in the world.** A hand-in's runner start from T22's base finds the lane tree's `l7r-gate` built, so `make
   builder-done` does not wait out a rebuild near a builder's tool timeout.
2. **The constraints.** T51's start (its prebuild and its error words), T12's start and lock, T14's batch run (`run_batch`, steps
   1-4), T50's re-made tree, data-model.md's events (none added), the crate's own-tests coverage (rust/gate/CLAUDE.md).
3. **Where each comes from.** R: plan.md T51, T12, T14; tasks.md T54; `scripts/gates/l7r-gate.sh` (`stale`), `scripts/land-alone.sh`
   (its reset and landing steps). O: T51's rebuild timings (2026-11-27).
4. **Do they describe the world here?** The staleness cases are read from the code above. The timings are T51's, on the lane
   tree's own commit and build cache. The test drives `step` and `resume` against a real bare `origin` and the pool's lane tree.
5. **The order.** After T51 and T14; before T22, which makes every hand-in start the runner.
6. **The exits.** Green: the new test, and the lane crate whole. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one call after the reset.
8. **The budget.** One landing.
9. **Done, measured.** The new test red then green, the lane crate 40 of 40, measured 2026-11-27 (make rust-test, make builder-checks).
10. **Before moving a constant.** n/a: `START_WAIT_S` is unchanged.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No map changes. A hand-in after a batch that carried nothing now starts its runner at once, where it waited
    out the whole move since the last build.

**Found and left?**

- A stopped carry leaves its cherry-pick in progress in the lane's tree (`rust/gate/crates/land/src/land/carry.rs`: "the stop leaves
  the pick in progress"). Where the conflict is in a file the gate builds from, the next start's prebuild (T51) fails on the
  conflict markers and starts no runner. Only the runner's resume resets that tree, so from T22's base every hand-in says "could
  not be built" and the open batch is never resumed. Found by reading, not run. Not fixed here: it is the start's handling of an
  open batch's tree, outside the build-at-reset this brief prices, and route B does not reach it. Filed as T55; lands before T22.

**Performance work?** no - it removes a foreground wait that does not yet happen (dormant until T22's base), and it times nothing.


<!-- plan-archive: archived 2026-11-28 -->
### T55 (T54's Found and left: a stopped carry's conflict in the lane's tree fails every later start's build, and only the runner's resume resets that tree; filed at T54)

- **Approach**: `rust/gate/crates/lane/src/runner.rs`: `start`, after its lock check (no runner lives) and before T51's `prebuild`,
  asks `stopped_carry`: the registry's lane tree has `CHERRY_PICK_HEAD` (`git -C <tree> rev-parse -q --verify`, which a linked
  tree answers for itself) AND the lane's log's last batch is open with its last `carry` line's code not 0. Where both hold,
  `reset_stopped` makes the resume's own call, `builder-tree lane` (`l7r_gate_task::builder_tree::cli`, as `run_batch` calls it),
  which fetches and brings the tree to `origin/main` (`reset --hard`, `clean -fdq`, `checkout --detach`), and says so in a stdout line
  before the start's own. A reset that fails is the reply's stderr and the start goes on, so the build's own words follow it. The
  rest of `start` moves unchanged into `start_built`. `start`'s signature and its callers (`lane.rs`, `on_hand_in`) are unchanged;
  `run.rs` is not touched (T15's).
- **Decision 1 - the reset first, not the prebuild skipped.** Read 2026-11-27 in `scripts/gates/l7r-gate.sh`: the launcher builds
  where stale in both modes (the `elif stale` branch runs whether or not `L7R_GATE_PRINT_FRESH` is set), and it never falls back to
  the binary it has. So a skipped prebuild only moves the failed build into the detached child, whose streams are `/dev/null`, and the
  start says "holds no lock". Spawning with `L7R_GATE_STALE_OK` instead would leave that variable in the runner's environment, and
  through it in every `make carry` and `make land` the runner runs. `run::STRIPPED` (run.rs, T15's file) does not remove it. The
  reset is what the resume does at once anyway (`run_batch`'s first step), so it removes nothing the runner needs. Label: the
  algorithmically easier route, the record silent (tooling, no research question).
- **Decision 2 - both halves of the condition.** `state_of` reads any `carry` line as gating, so the code is asked of the line. The
  log half matters because `scripts/land-alone.sh` shares the lane's tree: a pick in progress there with no stopped carry open is
  not the lane's to discard, and is left alone (pinned by a test).
- **After the reset** the runner starts, resumes the batch and carries again. A conflict with `origin/main` still there stops the
  carry again, and the runner stops with the batch open as before. That repeat is T25's (phase 3: a carry conflict becomes a repair
  entry), not a deadlock: each start makes one more attempt and says why it stopped.
- Red first, measured 2026-11-27 (`make rust-test CRATE=rust/gate/crates/lane ONLY="runner::start_tests"`), the three new tests
  against the old `start`: 3 passed, 2 failed. The stopped carry's start returned the deadlock's own words, "lane: the runner's
  program could not be built (exit 1), so no runner started ... error: this file contains an unclosed delimiter". The failing reset
  said nothing of the reset. The test world is a real one: a bare `origin`, a clone, and the lane's tree in the pool's registry with
  a hand-in's `rust/x.rs` cherry-picked onto a moved `origin/main` and stopped in conflict. The lane's log holds `batch`, `carry` (code
  2) and the runner's `stop`. A stand-in launcher fails on conflict markers under `rust/` in both modes, as cargo would. After,
  measured 2026-11-27 (`make builder-checks CRATE="rust/gate/crates/lane"`): the lane crate 43 of 43 (40 before), lint and format
  clean.

### T55 Approach (checklist part A)

1. **The goal, in the world.** After a batch's carry stops in a file the gate builds from, the next `make lane-start` (or, from
   T22's base, a hand-in's start) starts a runner that resumes the open batch, where every start had failed to build.
2. **The constraints.** T51's start (its lock check first, its prebuild and its words), T54's build at the reset, T14's batch run and
   Recovery (the resume brings the tree to `origin/main`), T13's `builder-tree lane`, `land`'s carry ("the stop leaves the pick in
   progress"), `land-alone.sh`'s shared use of the tree, the crate's own-tests coverage (rust/gate/CLAUDE.md), the brief's scope (the
   start path in runner.rs; T15 edits run.rs).
3. **Where each comes from.** R: plan.md T51, T54, T14, T13; tasks.md T55; `scripts/gates/l7r-gate.sh` (`stale`, both modes),
   `rust/gate/crates/land/src/land/carry.rs`, `rust/gate/crates/task/src/builder_tree.rs` (`lane_start`). O: the red and green runs
   above (2026-11-27).
4. **Do they describe the world here?** Yes: the tests drive `start` through `runner_exe` and `setsid` against a real conflicted
   cherry-pick in a registered lane tree, a bare origin, and the real `builder-tree lane`.
5. **The order.** After T51 and T54; before T22, which makes every hand-in start the runner; beside T15 (run.rs, untouched here).
6. **The exits.** Green: the three new tests and the lane crate whole. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one check and one call before the build.
8. **The budget.** One landing.
9. **Done, measured.** `runner::start_tests`: 3 of 5 on the old code, 5 of 5 after; the lane crate 43 of 43, measured 2026-11-27 (make rust-test, make builder-checks).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No map changes. A start after a stopped carry now resets the lane's tree and starts the runner, where it
    failed on the conflict markers and no batch was ever resumed.

**Found and left?** none - the resumed batch stopping again on the same conflict is T25's planned work (phase 3), not a defect left here.

**Performance work?** no
<!-- plan-archive: archived 2026-11-28 -->
### T58 (T51's stale-launcher start test red 2 of 30 under load, "holds no lock after 0.3 s", measured 2026-11-27 (T15's build half, 3x10 at once), filed there)

- **Approach**: the defect is the TEST's own bound, not the runner's start; `rust/gate/crates/lane/src/runner/start_tests.rs` alone
  changes, `runner.rs` not at all. The tests' starts take `WAIT_S` (3.0 s, a GUESS knob of the test module with its measured why) in
  place of 0.3 s and the stopped-carry tests' 2.0 s (each a GUESS of T51's and T55's), and the fake launcher's build is 3.5 s, so the build still outlasts the start's
  wait, as the lane tree's rebuild outlasts `START_WAIT_S`, and in its runner mode it sleeps 0.5 s before the lock, a loaded
  machine's slow spawn pinned. A lock seen ends the wait at once, so the longer bound costs a green run nothing; the build costs
  the one test 3.5 s, measured 2026-11-27 (make rust-test).
- **Measured** (method for each figure: the lane test binary run whole-crate, ten at once, under `uptime`'s load on 22 cores, the
  start's wait timed by a scratch `eprintln!` in `start_built`, removed after, 2026-11-27):
  - Before, 0 red of 30 at load 15-47, then 2 red of 60 at load 31-86, measured 2026-11-27 (the lane binary 6x10): this test 1 ("holds no lock after 0.3 s", 0.623 s with no lock) and one other, below.
  - Spawn to lock over the 419 starts that came up: median 0.066 s, 99th percentile 0.471 s, longest 0.749 s, measured 2026-11-27 (the timed wait), and at `START_WAIT_S` (5.0 s) not one of 300 real starts failed, measured 2026-11-27 (the timed wait).
  - The runner's own take against the probe (a scratch test: `work_cli` run 20 times beside a thread calling `held()` every 20 ms, the binary 3x10 at once, load 17-35): 0 quiet leaves of 600 takes, measured 2026-11-27 (the scratch race test, removed after), so `TAKE_S` (1.0 s) is not lost to `free()`'s brief lock.
- **Decision 1 - fix the test, not the start; no wait read against the child's state.** The task line offered the child's state.
  The measurements above show no production start failing: `START_WAIT_S` holds 6.7 times the longest spawn to lock at load 86,
  and the runner's take never lost to the probe. A wait on the child would add a ceiling knob and was priced and declined by T51
  (Decision 1) for hiding a failed build; with no wrong outcome in the start (constitution XIV) the test's bound is the defect.
  Label: the algorithmically easier route, the record silent (tooling, no research question).
- Red first, measured 2026-11-27 (make rust-test): the fake's spawn slowed 0.5 s against the old 0.3 s bound, 10 of 10 red, "holds
  no lock after 0.3 s". After, measured 2026-11-27 (make rust-test): `runner::start_tests` 5 of 5; the start without its prebuild
  still red ("holds no lock after 3 s", measured 2026-11-27 (make rust-test)), so the test still tells T51's fix, and the lane binary 6x10 at once at load 19-61, 0 red of 60, measured 2026-11-27 (the lane binary 6x10).

### T58 Approach (checklist part A)

1. **The goal, in the world.** The lane crate's start tests are green at load, and stay red against a start that skips its build.
2. **The constraints.** T51's start (the prebuild, `START_WAIT_S`), T14's lock probe (`free`, `TAKE_S`), the brief's scope
   (runner.rs's start path and start_tests.rs; T15's closing half edits `runner/run.rs`), the crate's own-tests coverage.
3. **Where each comes from.** R: tasks.md T58, plan.md T51 and T14. O: the load runs above (2026-11-27).
4. **Do they describe the world here?** Yes: the runs used the crate's own test binary, whole, ten at once on the shared machine
   at the loads named.
5. **The order.** After T51 and T55 (their tests); before T23.
6. **The exits.** Green: the 6x10 run at load clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one constant and the fake's timings.
8. **The budget.** One landing.
9. **Done, measured.** 10 of 10 red before, 0 of 60 red after at load, measured 2026-11-27 (the lane binary 6x10).
10. **Before moving a constant.** `START_WAIT_S` unmoved; the tests' 0.3 s and 2.0 s were no claim's, now `WAIT_S` (a GUESS with its measured margin).
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No map changes: a red batch gate's false red from this test is gone; the start itself behaves as before.

**Found and left?**

- A start or a stop can name a dead runner's pid: `holder` reads the lock file while it is held, and a new runner holds the lock before `work_cli`'s `set_len(0)` and pid write, so the file still names the last killed runner; `runner::tests::a_runner_deaf_to_term_...` red 1 of 60 (pid 884049, the killed runner, against 887300), and a stop would signal that dead pid's group. Not fixed here: the race is in `work_cli` and `holder` and its test in `runner/tests.rs`, outside this brief's start path, and T15's closing half edits beside it. Filed as T62; lands before T23.

**Performance work?** no

<!-- plan-archive: archived 2026-11-28 -->
### T59 (phase 1: the likeness test counts the lane's tree as a builder's; found by T10's measurement)

- **Approach**: in pool tree `diagram-backlog-t271`, bundled with T60.
  - **Measured** (observed 2026-11-27, method: `night-figures.py`'s `concurrency` and `load_figures` over 19:57:00Z-23:03:20Z, the pool
    log from T10's kept extract and the live samples, a probe script in the scratchpad): trees held 3.55, the sampler's held mean 3.18 over
    1,065 samples, on the old script - the pool log's `adopt` of `/diagram/.clones/diagram-backlog-land` with detail `lane` (21:08:09Z, never
    released) replayed as a hold, and `len(held)` counting `lane`.
  - **The script** (`dev/measurements/2026-11-27/461-t01-night-tokens/night-figures.py`): `LANE = 'lane'`, the guard's
    `shared::builder_pool::LANE`; `held_spans` treats an `adopt` of `lane` as no hold and as the end of one (a tree adopted for the lane
    is no builder's from then), unless `lane=True` asks for it; `concurrency` passes that through; `sample_rows` counts `held` without
    `lane`. `phase1.py` (T10's) drops its own `-land` suffix filter and asks `concurrency(..., lane=True)` for its "with it" figure, so
    T10's outputs re-derive. After: trees held 2.94, the sampler's mean 2.98 (same method); T10's two kept figures runs, `phase1.py figures`
    over 19:57Z and 21:06:47Z with `--kept`, byte for byte their recorded outputs; T02's night, `figures` 04:30Z-14:29Z with `--kept`, its
    output and `ref-0430-1429.json` unchanged (no lane then); `like` over 19:57Z-23:03:20Z reads trees held 2.94 (observed 2026-11-27,
    method: those commands, diffed against the recorded files).
  - **The sampler** (`rust/gate/crates/measure/src/measure/sampler.rs`'s `sample`): already reads `shared::builder_pool::read`, which
    leaves the lane out since T13 (landed 20:52Z). The 215 samples naming `lane` (21:08:12Z to 21:43:55Z) came from pid 3387947, started
    09:44:04Z, before T13, which ran until its `L7R_SAMPLE_MAX_H` ended at 21:44:05Z; the sampler started 21:52:53Z lists no `lane`
    (observed 2026-11-27, method: `sampler.log` and each sample's `held` in `mem-samples.jsonl`). So no code change: the sampler test's
    fixture now holds a lane tree, and `a_sample_reads_the_cgroup_and_proc_and_leaves_out_what_its_file_does_not_give` pins `held`
    without it. Not red first: the code it pins was right from T13; the red is the script's, above.
  - **Decision: the lane told by its holder, not its path.** `lane` is the registry's reserved word (T13) and the pool log's adopt detail;
    the `-land` suffix is a naming habit. Label: the algorithmically easier route, one word shared with the guard.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: a measurement script and a test fixture | - | - | - | - |

### T59 Approach (checklist part A)

1. **The goal, in the world.** The likeness test's trees held, and its sampler cross-check, count builders' trees only, so T31's like window
   is judged against the night's 3.19 on the same footing.
2. **The constraints.** Plan D12 (the likeness test), FR-010 (every figure beside its concurrency), T13 (the lane's reserved holder), T10's
   record kept re-derivable.
3. **Where each comes from.** R: plan D12, T13's section; O: the runs above (2026-11-27).
4. **Do they describe the world here?** Yes: the live pool log, the live samples and T10's kept extracts.
5. **The order.** After T10; before T31, which reads the like window.
6. **The exits.** Green: 2.94 and 2.98 from the script, T10's outputs re-derived. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** The sampler's half was a stale process, not code: named above and filed.
8. **The budget.** One landing.
9. **Done, measured.** The probe's figures 2.94 and 2.98; `make builder-checks CRATE="rust/gate/crates/measure"` green (observed 2026-11-27,
   method: those commands).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** T31's like window would read about 0.6 tree high against the night's 3.19, its band 0.5 (GUESS, plan D12),
   enough to pass or fail a window wrongly (observed 2026-11-27, method: the probe above): fixed here.

**Found and left?**
- The memory sampler runs the code it started with for its whole `L7R_SAMPLE_MAX_H` (12 h), so a change to what it reads reaches its
  samples only at its next start: 215 samples listed `lane` after T13 had left it out (observed 2026-11-27, method: `sampler.log` against
  T13's landing). Not fixed here: a restart-on-rebuild is a mechanism of its own, past this fix's size. Filed as T61; lands before T31.

**Performance work?** yes - a measurement script of where the builders' concurrency goes (451 FR-013: a measurement task counts).


<!-- plan-archive: archived 2026-11-28 -->
### T60 (phase 1: a build half's hand-in refused for the feature-close ask; found by T10's measurement)

- **Approach**: in pool tree `diagram-backlog-t271`, bundled with T59.
  - **What refused, measured** (observed 2026-11-27, method: T10's record, `dev/measurements/2026-11-27/461-t10-phase1/output-1957-2303.txt`,
    the call's own tool result): 451 T537's build half at 22:06:03Z, "this tick would close the feature, and: 451 has no report.md ... review
    passes with no ledger row" - the closing check `tick::checks`' `close_owed` joins to the last task's refusal where the tasks asked are the
    feature's last open boxes (451 T307 part 2). Its closing half answered both and handed in on the same tree at 22:44:14Z.
  - **The change** (`rust/gate/crates/task/src/tick/refusal.rs`, `Section`; `tick.rs`, `checks`; `land/hand_in.rs`, `section_of`): T44's
    `Later` splits in two - `Closing`, a build half's hand-in, puts off the section's two asks and the close (`close_owed` not asked);
    `Later`, a measurement's, puts off the section's two asks alone, its close still asked. A fix's or a closing half's hand-in
    (`Owed`), `make tick`, `l7r-gate tick --land-check` and the landing (`Pass::Landing`, always `Owed`) ask everything. The first
    pass's own ledger-row row (`land/cheap.rs`, a pass with no row) is not the close's and stands at every kind.
  - **Decision: the close put off for a build half alone, not for a measurement.** The close's reasons (a report, the close's ledger
    rows, the implementation check) are the closing half's work, and a closing half always follows a build half; nothing follows a
    measurement, so its builder answers its feature's close at hand-in, as before (the plan review's round 1, BLOCKED on the
    measurement limb, SC-002: a hand-in submitted once it is ready to land). This narrows the task line's "a build half and a
    measurement" to the half the reason covers. Label: the algorithmically easier route that cannot loosen the landing.
  - **The docs**: `refusal.rs`'s `Section` doc, `checks`' doc, `hand_in.rs`'s step 6 and `section_of`, and `scripts/container/builder-brief.md`'s
    THE BUILDER HANDS IN ITSELF (the close put off with the two asks, the landing asking all three).
  - **Red first** (observed 2026-11-27, method: `make rust-test CRATE=rust/gate/crates/task ONLY="tick::tests"` and `CRATE=rust/gate/crates/land
    ONLY="land::hand_in::tests"` with the new assertions on the old code): task 13 passed, 1 failed
    (`the_last_tick_closes_only_past_the_closing_check_and_the_archive_is_recorded`, its new `Section::Later` assertion); land 27 passed, 1
    failed (`a_build_half_of_the_feature_s_last_task_hands_in_with_its_close_still_to_come`, at the hand-in: the landing's half of it, the
    close still asked of `Pass::Landing`, passed on the old code, as it must, and so do the fix's and the measurement's hand-ins still
    refused, added after round 1). After: `make builder-checks CRATE="rust/gate/crates/task rust/gate/crates/land"`: task 160 passed,
    land 223, lint and format clean (`rust/gate/crates/measure` 307 for T59).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the hand-in's close put off | n/a - no map | n/a | none | n/a |

### T60 Approach (checklist part A)

1. **The goal, in the world.** A build half hands its own work in when its task is the feature's last open box; the closing half, a
   measurement's own hand-in and the landing still owe the close.
2. **The constraints.** US2 (a refusal a builder can answer is answered by the builder that has the context), T44's mode and its rule that the
   landing asks everything, FR-002 (no coverage at hand-in).
3. **Where each comes from.** R: US2 (spec.md), T44's section; O: T10's record (2026-11-27).
4. **Do they describe the world here?** Yes: the refusal is the real call's, and the tests run the real first pass through the hand-in.
5. **The order.** After T44 and T10; before T31.
6. **The exits.** Green: the task and land crates' tests and `make builder-checks`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/task rust/gate/crates/land"` green (observed 2026-11-27, method:
   that command, its log's tail).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A build half of a feature's last task refused at hand-in for work only its closing half does, 38 minutes and a second
   builder's run (451 T537, observed 2026-11-27, method: T10's record): fixed here.

**Found and left?** none.

**Performance work?** yes - it makes the builders' loop faster (451 FR-013): a build half of a feature's last task hands in without
waiting on its closing half.


<!-- plan-archive: archived 2026-11-28 -->
### T61 (the memory sampler runs the code it started with for its whole `L7R_SAMPLE_MAX_H`; found by T59)

- **Approach**: in pool tree `diagram-backlog-t271`. The sampler (`rust/gate/crates/measure/src/measure/sampler.rs`) re-runs itself
  when a build replaces its binary.
  - **Measured** (observed 2026-11-27, method: `sampler.log` and `mem-samples.jsonl` of the clone `diagram-backlog`, T59's section):
    pid 3387947 started 09:44:04Z, before T13 landed (20:52Z), and listed `lane` as held in 215 samples, 21:08:12Z to 21:43:55Z,
    until its hours ended at 21:44:05Z. The sampler running now, pid 3445329 (started 21:52:53Z), already runs a replaced binary:
    its `/proc/<pid>/exe` reads `.../tool/l7r-gate (deleted)` (observed 2026-11-27, method: `ls -la` of that link) - cargo writes a
    new file at the path, so the running inode is unlinked, not overwritten.
  - **D1. Re-exec, not a binary id a sample. Label: design decision.** Before each sample `rebuilt` compares the device and inode
    of `<proc>/self/exe` (the kernel's link, followed to the running file even once unlinked) with the path the sampler was
    started from (`Env::exe`, `current_exe` at its start); where they differ it `exec`s the path as `measure sampler run --common
    <dir> --first <its first start>`. Why not an id in each sample for the readers to drop stale ones: that leaves a hole in the
    window (21:08:12Z to 21:43:55Z above, inside T31's like window, observed 2026-11-27, method: that sampler's log) and puts a filter in every reader (`sampler-report`,
    `night-figures.py`, `slot-coincide.py`). Two `stat`s a sample, no stored state, and no race where the binary is replaced twice
    around a re-run: the cheap stand-in for the brief's "content id".
  - **D2. The re-run is the same process. Label: design decision.** `exec` keeps the pid and its start time, so the pid file is
    left as it is and still names the sampler - no concurrent `start` sees none and starts a second; the hours count from
    `--first`, so a sampler re-run at every landing still ends at its `L7R_SAMPLE_MAX_H`; `sampler.log` says `pid N runs its
    rebuilt binary` with its interval and its first start, pinned by the test below.
  - **D3. A re-run that fails samples on. Label: design decision.** The check can fire while cargo is still writing (the path
    missing, or `ETXTBSY`): a path not there is no rebuild, and an `exec` that returns is ignored - the sample is taken in the old
    code and the re-run asked again at the next sample; no log line a failed try. Ending there would stop sampling silently until
    the next handout, worse than the defect.
  - **The claim, exactly**: a sample reads with the BUILT binary at the sampler's path within one interval - not with the source:
    `scripts/gates/l7r-gate.sh` builds only at its next call after a landing. Recorded in the module note and
    `dev/audits/memory-sampler.md` ("A rebuilt binary is run again").
  - **Red first** (observed 2026-11-27, method: the new `Env` fields `exe`, `first`, `exec` landed inert, then the tests, `make
    rust-test CRATE=rust/gate/crates/measure ONLY="measure::sampler"`, its `test result` line): 11 passed, 3 failed -
    `a_rebuilt_binary_is_run_again_from_its_first_start_and_a_run_that_fails_samples_on` (no re-run asked),
    `a_run_again_says_so_and_counts_its_hours_from_the_first_start` (359 samples where 2), and
    `the_door_takes_the_first_start_and_the_real_re_run_says_why_it_failed` (`--first` dropped: ended by the pid file, not its
    hours). The door test's first version hung on the old code (a live loop of twelve hours) and was given a thread that takes the
    pid file away after a second, so the old code ends red at its next sample.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| a rebuilt binary is re-run with the first start; a path not there is no rebuild; a failed re-run samples on | pinned by `a_rebuilt_binary_is_run_again_from_its_first_start_and_a_run_that_fails_samples_on` (measure) | n/a: tooling | none | n/a |
| a re-run logs itself and counts its hours from the first start, its pid file kept | pinned by `a_run_again_says_so_and_counts_its_hours_from_the_first_start` | n/a: tooling | none | n/a |
| the door reads `--first`; the real `exec` returns its error | pinned by `the_door_takes_the_first_start_and_the_real_re_run_says_why_it_failed` | n/a: tooling | none | n/a |

### T61 Approach (checklist part A)

1. **The goal, in the world.** A change to what the sampler reads reaches its samples within one interval of the binary's
   rebuild, so no window (T31's like window first) is read from code a landing replaced.
2. **The constraints.** T61's line in tasks.md; 451 T274's D3 (the pid file names the sampler), D13 (`L7R_SAMPLE_MAX_H` bounds a
   run), D5 (detached, no inherited descriptor); T59's section, which filed it.
3. **Where each comes from.** R: T59's and 451 T274's sections; O: the measurements above (2026-11-27).
4. **Do they describe the world here?** Yes: the live sampler's own log and its `exe` link, read 2026-11-27.
5. **The order.** After T59; before T31, which reads the like window.
6. **The exits.** Green: the three new tests and the crate's suite green in `make builder-checks CRATE="rust/gate/crates/measure"`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The red above turned green: `make builder-checks CRATE="rust/gate/crates/measure"` test, lint and format
   clean, the crate's 310 tests passed (observed 2026-11-27, method: its output; a first run's lint caught a binding named too
   like another, renamed). Live, after landing: the clone's sampler stopped and started once (it runs pre-fix code and
   cannot re-run itself), then its `sampler.log` shows `runs its rebuilt binary` after the next landing's build.
10. **Before moving a constant.** n/a: no constant moves.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a map defect: T31's like window, and any `make sampler-report` window after a landing, would read
   samples computed by code the landing replaced - 215 samples listing `lane` on 2026-11-27: fixed here.

**Found and left?** none.

**Performance work?** yes - the sampler measures where the builders' memory goes (451 FR-013: a measurement tool counts); not an
engine-speed task, so `docs/performance-checklist.md` does not apply.


<!-- plan-archive: archived 2026-11-28 -->
### T62 (T58's found-and-left: a lane start or stop could name a dead runner's pid, `runner::tests::a_runner_deaf_to_term_...` red 1 of 60 at load 31-86, measured 2026-11-27 (T58's lane binary 6x10))

- **Approach**: `rust/gate/crates/lane/src/runner.rs`'s `holder()` names the pid read from the lock file only where that process holds the lock itself (`holds`: one of `/proc/<pid>/fd` is the lock file by device and inode, and its `/proc/<pid>/fdinfo/<fd>` lists a `FLOCK` lock - the kernel lists a lock only on the open file holding it, observed 2026-11-27 (a shell holding `flock` on fd 9 beside a second open of the same file: the lock line on the first alone)); `stop` in the window, the lock held and no holder named, signals nothing and says so. Its tests in `runner/tests.rs`. With it, three lines the session's pre-gate coverage named (2026-11-27 about 23:40Z), tests only: `work_cli`'s real `sleep` (a new test, the idle a minute and a stop request ending it, since with the 0.05 s idle a slow first step outlasts the idle and the loop never sleeps), `wake/tests.rs`'s `n == 50` guard (one line, `assert!(n < 50)`, so the guard no right answer reaches runs no unrun line and a regression is still a red, not a hang on the fake clock), and `rustc/run.rs` line 205 - covered in `tested`'s instance of the generic `leak_checked`, but its instances for `side::run_built` and `cover::run_job` were never called with an entry inside `l7r-tmp/` (the lcov's `FNDA:0` on both, observed 2026-11-27 (the cover run's `lcov-rustc.info`)), so `tests/side.rs`'s and the cover world's leaks gain one there.
- **Decision 1 - the reader proves the pid, the writer's order unchanged.** The task offered writing the pid before the lock is seen held: a runner cannot write before it wins the lock without overwriting a live runner's pid when it loses, and the cited red went through the tests' shell stand-ins (`flock` then `echo $$`), which a `work_cli` reorder would not reach. So `holder()` refuses a pid not holding the lock - a dead pid, a zombie (descriptors closed) or a reused pid all hold none - rather than "a live child of" anything (the runner is in a session of its own, nobody's child). No retry knob: in the window `holder()` is `None`, which a start already polls through (`start_built`'s wait) and a stop already said before (the empty file after `set_len(0)`); a stop now says the lock is held and asks again. Label: the algorithmically easier route, the record silent (tooling, no research question).
- **Decision 2 - Linux `/proc` read for the proof.** The lane runs only in the Linux container; the stall watchdog already reads `/proc` for the runner. Label: convention (the watchdog's own reading).
- Red first, measured 2026-11-27 (make rust-test): `runner::tests::a_pid_is_named_only_where_its_process_holds_the_lock_itself` - the lock held in process, the file naming a dead pid (a reaped child's), then a live pid holding no lock, then this process's own - 0 passed, 1 failed on the old code (`holder` returned the dead pid); after, `runner` and `wake` 48 of 48. The lane test binary whole, 6x10 at once at load 10-53 on 22 cores: 0 red of 60, measured 2026-11-27 (the lane binary 6x10).

### T62 Approach (checklist part A)

1. **The goal, in the world.** A lane start or stop names, and a `NOW=1` stop signals, only the process that holds the runner's lock - never a killed runner's pid or whatever reused it.
2. **The constraints.** T12 Decision 1 (the lock is the truth, the pid secondary) and Decision 9 (`TAKE_S`); T58's start bound; the crate's own-tests coverage; the brief's three named lines.
3. **Where each comes from.** R: tasks.md T62, plan.md T12, T14, T58. O: T58's 6x10 red; the fdinfo observation and the lcov above (2026-11-27).
4. **Do they describe the world here?** Yes: the red test forces the window in the crate's own test binary on this machine; the fdinfo lock line was observed on this kernel.
5. **The order.** After T58; before T22 and T23.
6. **The exits.** Green: the red test green, the lane binary 6x10 at load clean, and the cover run over `lane` and `rustc` naming no line. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one reader and its proof.
8. **The budget.** One landing.
9. **Done, measured.** 0 passed, 1 failed before; green after; 0 red of 60 at load 10-53, measured 2026-11-27 (the lane binary 6x10).
10. **Before moving a constant.** n/a: no constant moved or added.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No map changes: a stop in the start's window says the lock is held and signals nothing, where it signalled the last runner's pid's group.

**Found and left?** none

**Performance work?** no


<!-- plan-archive: T59 to T10 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T60 to T10 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T61 to T59 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T65 (`make lane`'s status lists the repairs the queue's reader keeps open: found by T16)

- **Approach**: `rust/gate/crates/lane/src/log.rs`'s `repairs_open` becomes `repairs_open(common: &Path) -> Vec<String>`, the ids of `l7r_shared::builder_queue::repairs::open(common)` (T16's reader) - REUSED DIRECTLY: the lane crate already depends on `l7r_shared` (its `Cargo.toml`), so no route through `task` and no third copy of the rule. `lane.rs`'s `status` computes it from the clone's common directory and hands it to `report` as a third argument (`log::World` gains no field: `runner/run.rs` builds one, and T18 edits that file). The old in-memory reader (an `eject` line's id, answered by a hand-in's `repair_of`) is gone. Docs restated: `log.rs`'s and `lane.rs`'s, `rust/gate/CLAUDE.md`'s lane row, and the one line of `builder_queue/repairs.rs`'s module doc that said the lane read rule 2 alone. `runner/run.rs` untouched; one line of `runner/run/tests.rs` (its `repairs_open` call, now `&w.common`).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **One rule, the queue's**: the status lists exactly the entries `make builder-next` may offer (open: filed, ejected, unanswered, not superseded), before the offer's in-flight and kind filters - those say who may take a repair, not whether it is owed. Label: data-model.md, "A repair entry" (`superseded` read as closed), as T16's Decision 3 states it.
2. **The status now needs the entry, not the `eject` line alone**: an `eject` line naming an id no `repairs.jsonl` line holds is listed by no one. Label: the algorithmically easier route, and the writer's own order - the runner files the entry before its `eject` lines (`repairs.rs`'s module doc), so the case arises in no real log; the status test's fixture now files its entry through `repairs::file`.
3. **Red first**: `lane::tests::status_closes_a_repair_a_later_hand_in_of_its_task_superseded_as_the_queue_does` (entries and `eject` lines written by the lane's own `repairs::file` and `log::append`; r1 handed in again after its ejection, r2 only before it, r3 answered by `repair_of`) failed on the old code, 1 of 6 `lane::tests` (the status said `repairs open: r1, r2, r3`; expected `r2`), 2026-11-27. After: 75 of 75 of the lane crate's tests pass.

### T65 Approach (checklist part A)

1. **The goal, in the world.** `make lane`'s `repairs open` line names the repairs the queue still offers, so the coordinator is never told a repair is owed that no command hands out.
2. **The constraints.** data-model.md's repair entry; T16's Decision 3; plan D7; the brief's keep-out of `runner/run.rs` (T18).
3. **Where each comes from.** R: data-model.md, T16's section. O: the red test above.
4. **Do they describe the world here?** No real repair entry exists yet (the lane has run no real batch); the fixtures write the lane's own line shapes through its writers.
5. **The order.** After T15 and T16; before T23.
6. **The exits.** Green: the lane crate's tests and `make builder-checks CRATE="rust/gate/crates/lane rust/guard/shared"` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/lane rust/guard/shared"` clean, 2026-11-27 (lane: 75 passed).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The status said a superseded repair was open, which no command offered: the coordinator would chase a repair the queue had closed.

**Found and left?** none.

**Performance work?** no



<!-- plan-archive: archived 2026-11-28 -->
### T67 (T18's arbiter repair entry briefed as a red one: its `attempt` is the trigger, which the brief and the offer named as the gate's output)

- **Approach**: `rust/guard/shared/src/builder_queue/repairs.rs`'s `open` reads, for an entry of `why` `arbiter`, its ruling's row - the last row of the clone's `specs/<spec>/arbiter.jsonl` holding the entry's trigger (its `attempt`), as `checks::arbiter::rulings_of` reads it last-wins, named `specs/<spec>/arbiter.jsonl line <n>` - and the attempt files of the batch's `stop` line (`why` `arbiter`, that batch and trigger; T18's `trip` writes them space-joined), kept on `Repair` as `ruling`, `attempts` and `clone`. The new `Repair::read` is the one phrase both print sites use: `the gate's output <attempt>` for any other entry, unchanged, and for an arbiter's `the ruling of <trigger> and the red attempts, in <clone>: specs/<spec>/arbiter.jsonl line <n>, <attempt> <attempt>`. `rust/gate/crates/task`'s `builder_brief.rs` (`Read first: <read>`) and `builder_queue.rs`'s offer line (`make builder-next`, `make queue`, `make builder-done`'s step 1) print it. All read in `l7r_shared`; the lane crate and `lane_wake.rs` untouched. Red first, 2026-11-27, `make rust-test CRATE=rust/gate/crates/task ONLY="builder_done::tests::an_arbiter_repair_is_briefed_with_its_ruling_s_row_and_the_two_red_attempts builder_done::tests::a_repair_entry_is_dispatched_first"` on the old code: 1 passed, 1 failed (the offer read `CRATE="continue: fix the" ... the gate's output ask:lane-T01`). Green: those modules 36 of 36 and the shared `builder_queue::repairs` tests; `make builder-checks CRATE="rust/guard/shared rust/gate/crates/task rust/guard"`.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **The ruling is named as a row, not copied.** The brief names `specs/<spec>/arbiter.jsonl line <n>` under the clone (the entry's `units` already carry `<ruling>: <what>`, and the row holds more than a line of a block can); the line is the last row holding the trigger, as `rulings_of` reads it, and the file alone where no row holds it. Label: the algorithmically easier route. Pinned by `repairs::tests::an_arbiter_s_repair_reads_its_ruling_s_row_and_the_stop_line_s_attempts`.
2. **Named from the clone, the second attempt by its file name in the first's directory.** The ruling is uncommitted in the clone (T18 Decision 3), so no pool tree has it at a relative path; three whole paths put the brief's block at 2,039 characters in the T16 test's form of a real tree, over the prefix guard's 2,000 (measured 2026-11-27, the new task-crate test); the clone named once and the attempts' shared directory once bring it under. A path outside the clone, or an attempt in another directory, is named whole. Label: convention (the prefix guard's cap). Pinned by both new tests.
3. **An arbiter's repair names no crate.** Its units are the ruling's words, so `crates()` read `continue: fix the test` as the red unit `<dirs> test` and offered `CRATE="continue: fix the"`; `crates()` now reads no unit of a `why` `arbiter` entry. Label: a found defect, fixed here (the item below). Pinned by both new tests.
4. **The stop line is found by batch AND trigger.** The runner writes `stop` lines of its own (`pid`, `why` `idle`), and a third pin asks under `lane-<task>-<n>` (T18 Decision 5); a batch no such line names reads no attempts. Label: the stricter reading. Pinned by the shared test's other stop lines and its r2.

### T67 Approach (checklist part A)

1. **The goal, in the world.** The fresh builder `make builder-brief ... REPAIR=` briefs for an arbiter's repair is pointed at the ruling it must carry out and the two red gates that tripped it, and `make builder-next` names the same, never a trigger as a file.
2. **The constraints.** T67's line; T16 (US4: a fresh builder given what it needs whole; the block under 2,000 characters); T18 (Decisions 3 and 5, the `stop` line's fields); the brief's rule that the guard and the task crate read the lane's files from `l7r_shared`.
3. **Where each comes from.** R: tasks.md T67, plan.md T16 and T18. O: `runner/run.rs`'s `trip` and `file_ruled`, `checks::arbiter::rulings_of`, read 2026-11-27; the red and cap figures above.
4. **Do they describe the world here?** No real arbiter repair exists yet; the fixtures write T18's own line shapes (`trip`'s `stop` line, `file_ruled`'s entry and `of_batch` eject line).
5. **The order.** After T16 and T18 (their code in this tree's base); before T23.
6. **The exits.** Green: the changed modules' tests and `make builder-checks` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The new tests green with the block under 2,000 characters; `make builder-checks CRATE="rust/guard/shared rust/gate/crates/task rust/guard"` clean, 2026-11-27.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The coordinator's `make builder-next` and the repair builder's brief named `ask:lane-<task>` as "the gate's output" - a file that does not exist - with a CRATE of the ruling's words; now they name the ruling's row and the attempt files.

**Found and left?**
- `crates()` read an arbiter repair's ruling words as a red unit when they end in a step's word (`continue: fix the test` -> `CRATE="continue: fix the"`), so the offered command named a crate that does not exist. Fixed here (Decision 3).

**Performance work?** no

<!-- plan-archive: archived 2026-11-28 -->
### T69 (the plan review bundle carried nothing for 461 T65's "T16's Decision 3" and data-model.md's repair entry: found by T65's blocks review, 2026-11-27)

- **Approach**: a reader of the two citation forms that are no FR, SC or D id, new in `rust/gate/crates/plan/src/plan/bundle/cited/forms.rs` (`carried`, asked by `cited_text` after the ids), its test in `bundle/cited/tests.rs`. (a) A task's numbered decision, `T<n>'s Decision <k>` or `Decisions <k> and <m>`, with a feature number before it or none (this feature's), is read from that task's section of that feature's plans (`plans_of`, `task_sections`), in its `**Decisions**` list to the list's next heading, a `<k>. **...**` item - never the Approach checklist's same number - under `<!-- feature 461 T16, Decision 3 -->`. (b) A file of the feature named with a quoted heading or phrase, `data-model.md, "A repair entry"`, is that heading's section (a heading below the title holding the words, ignoring case, to the next heading of its level or higher), else the paragraph holding the words; named with `<word> entry`, `data-model.md's repair entry`, the heading holding `repair entry`. One text is carried once, whichever form named it. `request.md`'s quotes are skipped: they are the GM's words, which the bundle's own `request.md` carries. (c) Each not found is a NOT FOUND line saying why: no such feature directory, no such task section, a section listing no decision `<k>`, no such file in the feature's directory, no heading or paragraph with the words. The feature-directory lookup `foreign` did inline is now `dir_of`, shared by both. The forms, counted 2026-11-27 over every `specs/*/plan.md` and `plan-done.md` (`grep -oE`): `T<n>'s Decision(s) <k>` 10 times, all 461's; `data-model.md, "<words>"` 6 (461's: "A repair entry" 3, "Recovery" 3); `data-model.md's <word> entry` 5 ("repair entry"); `request.md, "<words>"` 29, every one a quote of the GM. Red first: `plan::bundle::cited::tests::a_task_s_numbered_decision_and_a_spec_file_s_entry_are_carried` failed on the old code, 1 of 3 `plan::bundle::cited::tests` (spec-cited.md carried no line for any of them), 2026-11-27; after, 249 of 249 of the plan crate's tests pass. On the real plan, `make decide F=461 T=T65` built a bundle (/tmp/l7r-check/plan-461-landing-lane-T65-33952447/spec-cited.md) carrying T16's Decision 3 and data-model.md's "A repair entry" section once, beside plan D7, 2026-11-27.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **A task's `Decision <k>` is its `**Decisions**` list's item `<k>`**, read to the list's next heading, so the Approach checklist's `3. **Where each comes from.**` is never taken for Decision 3; a section with no such list is a NOT FOUND line. Label: the form the sections the 10 citations name write (461's T12, T15, T16, T20, T51: `1. **...**` under `**Decisions**`), measured above.
2. **A file's entry is its heading's section first, then the quoted words' paragraph**: `data-model.md, "Recovery"` names a heading; a quote no heading holds names prose. Label: the algorithmically easier route (no reader of a file's quoted words existed); a heading is the larger unit, so a reviewer gets the whole entry.
3. **Only the feature's own directory's files**, and not `request.md`: a path with a directory (`docs/spec-kit-and-reviews.md`) is no entry of the feature's and is left as the blocks' words. Label: the algorithmically easier route; the forms measured are all 461's own `data-model.md`.
4. **A bare `Decision <k>` (69 in plans) is left**: it names the block's own section's list, which the block itself carries. Label: the algorithmically easier route.

### T69 Approach (checklist part A)

1. **The goal, in the world.** A plan reviewer reads, in `spec-cited.md`, the text of a task's numbered decision and of a spec file's entry a section names, or a NOT FOUND line saying why.
2. **The constraints.** T69's line in tasks.md; T68's section (`cited.rs`, `in_task`, the NOT FOUND lines); 451 T46's and T48's "never dropped without a word".
3. **Where each comes from.** O: T65's blocks review (/tmp/l7r-check/plan-461-landing-lane-blocks-T65-88fbf292/spec-cited.md, empty of both); the counts and the red test above.
4. **Do they describe the world here?** Yes: the rebuilt T65 bundle carries both, measured 2026-11-27 (`make decide F=461 T=T65`, its spec-cited.md read).
5. **The order.** After T68; before T31.
6. **The exits.** Green: `make builder-checks CRATE="rust/gate/crates/plan"` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The plan crate's 249 tests pass and `make builder-checks CRATE="rust/gate/crates/plan"` is clean (test, lint, format), 2026-11-27.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** T65's reviewer judged its Decision 1 without T16's Decision 3 or data-model.md's repair entry, both named as its label.

**Found and left?** none

**Performance work?** no

<!-- plan-archive: T32 to T05 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T11 (D2, D8, D15: phase 2's first task, the lane crate and its log, which T12-T22 build on)

- **Approach**: a new crate `rust/gate/crates/lane/` (`l7r_gate_lane`, on `core`, `task` and the guard's `shared`; `land` joins
  with the runner, T12, which runs `make land`): `lane.rs` the command line of `contracts/lane-cli.md`, of which T11 builds
  `status` (`make lane`, `l7r-gate lane status`), read only - no fetch, nothing created, an empty lane exit 0; `start`, `wait`,
  `stop` and `--work` are refused with the usage until T12 and the wake-up build them. `log.rs`: one JSON line a transition in
  `l7r-lane/lane.jsonl` of the git common directory, only data-model.md's ten events, each line one `write_all` with its newline,
  a torn or foreign line skipped on reading; and the COMPUTED states. A HAND-IN is a pool-log `done` line with `"handed_in": true`,
  one a commit (a bundle's tasks share one; the live log's `451 T528,T529` is one), enumerated from the pool log rather than the
  refs, because the refs alone cannot show `landed` (the lane deletes the ref after its push) or `superseded` (one ref a task),
  and kept while still the lane's: a done ref names its commit, or a lane-log line does. Its state is the first of data-model.md's
  order that holds; `landed` is `task`'s carried rule asked of `origin/main` - `builder_done::held_by(clone, rev, commits)`, a new
  public door over the same author's-time-and-subject reading `uncarried` asks of HEAD (one rule, `keys_since`, shared), so the
  rule is not written twice - or a `landed` line listing it, which still holds once the object is pruned. A BATCH's state comes
  from its own lines through one function, `state_of`, so T12 and T14 can move the mapping in one place. The binary's dispatch
  (`src/lib.rs`, a `here()` helper shared with `land`, `claim` and `make-docs` to keep `cli` under clippy's `too_many_lines` lint), the
  Makefile's `lane` target, `docs/make-targets.html` regenerated, and the crate's row in `rust/gate/CLAUDE.md`.
- **The data model's silences, each read the easier way** (labeled in `log.rs`'s doc beside the mapping): (1) `forming` has no
  event before the `batch` line (D5's cut takes no time at `LANE_WAIT_S` = 0), so a batch in the log is `carrying` from its
  `batch` line - a deliberate deviation from data-model.md's list, T14 adding the event if it adds a wait; (2) `stopped` is a
  `stop` line naming the batch (the arbiter owed, D6 step 4), and a killed runner writes no line, so its batch is resumed as
  Recovery says, not stopped; (3) the hand-in scratch refs mark a hand-in not yet made and add no state; (4) every batch line
  carries `batch` (data-model.md's `run` example does); (5) a commit is named whole or by a prefix of seven or more (a run's `set`
  holds short shas). "Repairs open" are the `eject` lines' `repair` ids no hand-in's `repair_of` answers; `repairs.jsonl`'s reader
  is D7's writer's task, not this one.
- Red first (2026-11-27, `make rust-test CRATE=rust/gate ONLY=tests::the_lane_is_a_subcommand` on the old dispatch): 0 passed, 1
  failed - `l7r-gate: no subcommand lane`, exit 2 against 0. Green: the lane crate 11 of 11, task 151 of 151 (the new
  `held_by_asks_the_carried_rule_of_any_rev`), the binary 10 of 10, `checks`' `guard_deps` 8 of 8; `make builder-checks
  CRATE="rust/gate/crates/lane rust/gate/crates/task rust/gate"` clean. Live (2026-11-27, `make lane` in this tree over the
  clone's real pool log): `0 hand-in(s) on the lane` - every phase-1 hand-in's ref was deleted by its carry, so none is listed as
  waiting - and no `l7r-lane/` created.

### T22 (D3's base by phase, D13, D8: phase 2's base switched on - the coordinator's commits out first, the base `origin/main`; lands after T14, T16, T18)

- **Approach**: three changes, one knob.
  - **THE ONE READING, for T56 and T64 to match** (T12's "For T22"): `l7r_shared::builder_pool::hand_in_base(value: Option<&str>)
    -> Result<Base, String>` (`rust/guard/shared/src/builder_pool.rs`, beside the pool's registry; the constant `HAND_IN_BASE`,
    the enum `Base { Clone, Origin }`). Unset, empty or `origin` is `Base::Origin` - THE DEFAULT is now phase 2's; `clone` is
    `Base::Clone`; any other word an `Err` naming both. The caller hands it its own environment's value, once a process: the land
    crate's public reading is `l7r_gate_land::land::hand_in_base()` (`hand_in.rs`'s `base()`, `std::env::var`), which the hand-in
    (`run` now takes the `Result`) and the binary's `land_or_hand_in` (`rust/gate/src/lib.rs`) both ask, so a hand-in with the
    knob unset lands on `origin/main` AND starts the runner; `on_hand_in` (`lane/src/runner.rs`) now takes `origin: bool` in place
    of the raw `Option<&str>`. The task crate's `Env::live()` (`builder_tree.rs`) reads it into `Env.origin` (a refused value read
    as origin, the stricter). T56 (the lane crate) and T64 (`l7r_shared::lane_wake`, the guard's: no gate crate is reachable from
    there) read the same function, `hand_in_base(crate::env::opt(HAND_IN_BASE).as_deref())` in the guard's form, and treat
    `Ok(Base::Origin)` as phase 2. Label: deliberate deviation from the task line's "the land crate's" reading - the function lives
    in `l7r_shared`, the land crate's public reading a call of it - because T64's Stop rule is in the guard, which can depend on no
    gate crate (`check guard-deps`), and the task crate, which D13 and D8 need, sits below land. An override in one command's
    environment reaches no hook: each process reads its own.
  - **D13** (`builder_tree.rs`, `unpushed`, asked in `take`'s `settled` after the "already holds it" answer and before the done-commit wait, moved there
    out of `take` for clippy's 100-line limit):
    where `env.origin`, `git rev-list --count origin/main..HEAD` in the clone; any count refuses the handout (exit 2, no tree
    held) naming `<clone>/scripts/sync-with-main.sh done`; an `origin/main` the clone cannot read refuses naming `git -C <clone>
    fetch origin`. No fetch: the prompt hook's `sync-in` fetches each turn, and a handout's fetch would be a network round a
    handout. Label: the easier route, the record silent.
  - **D8** (`builder_done.rs`, `listed`, behind `make builder-trees`): from phase 2's base "carried" is asked of `origin/main`
    (`uncarried_by`, `uncarried`'s rule of any revision), listed as waiting on the lane with `make lane` named and no `make carry`.
    Kept on the clone's HEAD, by reading: `to_carry` (the landing carries what ITS tree lacks - the lane's tree in phase 2), and the
    hand-in's and handout's waits and `kept_in`'s ref deletion, which ask what the clone holds; D13 keeps HEAD at `origin/main`
    from now on. Label: the easier route (the task line names `make builder-trees` only).
  - Words: `hand_in.rs`'s module doc and refusal, `dev/audits/hand-in-base.md`, the Makefile's `builder-done`, `builder-tree` and
    `builder-trees` help (`make docs` regenerated `docs/make-targets.html`), `rust/gate/CLAUDE.md`'s lane row, `builder_done.rs`'s
    WHAT IS CARRIED and `builder_tree.rs`'s take. The hand-in tests that are phase 1's now pass `clone` (23 calls and two direct
    `run`s, `CLONE`, observed 2026-11-27, method: the edit's replace count and the compiler's two errors); the pool's test `env()` keeps `origin: false` (their worlds' clones are ahead of `origin/main`).
  - Red first (observed 2026-11-27, method: `make rust-test` with `ONLY=` over the new tests on each mutated line, then restored):
    the task crate's two new tests with `unpushed` returning none and `listed` asking HEAD, 0 passed, 2 failed
    (`from_phase_two_s_base_a_handout_waits_until_the_clone_s_own_commits_are_pushed`,
    `from_phase_two_s_base_builder_trees_lists_what_waits_on_the_lane`); with the shared reader's unset put back to `clone`, the
    land crate's `land::hand_in::tests` 28 passed, 1 failed (`an_unset_knob_is_phase_two_s_base_origin_main`) and the lane's
    `a_hand_in_starts_the_runner_only_from_phase_two_s_base_and_only_when_it_succeeded` 0 passed, 1 failed (an unset knob started
    no runner). Green: the counts in item 9.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| phase 2's base: the knob's one reading, D13, D8 | n/a - no map | n/a | none | n/a |

### T22 Approach (checklist part A)

1. **The goal, in the world.** With nothing set, a builder's `make builder-done` applies onto `origin/main` and starts the lane's
   runner; a handout waits while the coordinator's own commits are unpushed, naming the push; `make builder-trees` lists what
   waits on the lane.
2. **The constraints.** D3 ("The base by phase"), D13, D8, D2 (every hand-in starts the runner), T12 Decision 6 and "For T22",
   T21 Decision 2 (no second reading of the knob), `check guard-deps`, the crates' own-tests coverage (rust/gate/CLAUDE.md).
3. **Where each comes from.** R: plan.md D3, D8, D13, the phases; tasks.md T22; T12's and T21's sections. O: the red and green runs
   (2026-11-27).
4. **Do they describe the world here?** On fixtures: the task crate's clone with a bare origin one commit behind, the land crate's
   origin clone, the lane's real start. Not on the real clone, which flips when this lands.
5. **The order.** After T14, T16, T18 (and T51, T54, T55, carried); with T56 and T64, which read the reader above; before T23.
6. **The exits.** Green: the new tests and the changed crates whole, `make builder-checks`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** One: the task line's reading in the land crate cannot serve the guard (T64) or the task crate (D13, D8);
   moved one crate down, said above.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/guard/shared rust/gate/crates/land rust/gate/crates/lane
   rust/gate/crates/task rust/gate"` green, 66 s (observed 2026-11-27, method: that run's log): tests, lint and format clean; the
   shared crate 623 passed, land 224, lane 83, task 164 (162 before, +2), the binary 10, 0 failed.
10. **Before moving a constant.** The knob's default moves `clone` to `origin`: D3's own phase 2 setting, its audit entry restated.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No map changes. Before: an unset knob handed in on the clone's HEAD and started no runner, and a handout
    over the coordinator's unpushed commits would build on work its hand-in's base lacks.

**Found and left?** none

**Performance work?** no


### T47 (D9, FR-005: the watchdog's long-run warning passes over the coordinator's own `make lane-wait`; lands with T20, before T22)

- **Approach**: `rust/guard/src/guards/stall_watchdog_hooks/pass.rs`: `long_run` takes `waits` and drops a `make lane-wait` from its
  candidates where it holds; `long_run_line` asks T12's `lane_works(p, clone, pid)` for it; `LongRun` keeps the make's argv (from
  its `cmdline`'s NUL-split words); `lane_wait_make(argv)` is the matcher, shared with T21's Stop rule. Tests in `pass/tests.rs`.
- **Decision 1 - exempt the one make, not the check.** Only a `make` whose one target is `lane-wait` (past its flags, a valued
  flag's value - `-C <clone>`, T21's command - and `VAR=` words) is passed over, and only while `lane_works` holds: the clone's
  runner live and the wait the session's own. A long `make static` beside the wait is still told (skipping the whole check while a
  wait runs would hide it for as long as a wait is armed, which in phase 2 is nearly always), and with the runner gone the wait is
  a long make like any other: then nothing will end it but a dead-runner line or the GM, and `LONG_RUN`'s 30 minutes (CONVENTION, a knob) is a fair moment to say so.
  Why: the wait runs as long as a batch by design (D9), and each warning past `LONG_RUN` (1800 s, CONVENTION, a knob) types a nudge into the session -
  a wake FR-005 does not list (540k-966k tokens a wake, measured 2026-11-27 (the transcript's usage fields), D9). Label: the easier route (T12's predicate reused).
- Red first (2026-11-27): `pass::tests::a_long_make_lane_wait_is_not_told_while_the_session_s_lane_works` on the old `long_run`,
  0 passed, 1 failed (the wait warned); after, the module's 23 of 23 with it and
  `a_make_lane_wait_is_its_one_target_past_flags_and_assignments`. `tests/hooks/test-stall-watchdog-hooks.sh` 29 of 29, unchanged
  (the Rust test is the red one). No guard message changed.

### T11 Approach (checklist part A)

1. **The goal, in the world.** `make lane` tells the coordinator, from any tree of the clone, what waits on the lane, the open
   batch and its state, the last landed batch and the repairs open, from records a crash cannot leave stale; the later phase-2
   tasks write the log this reads.
2. **The constraints.** D2 (the crate and its commands), D8 (states computed, never typed, a JSON line for each transition), D15 (where
   the code lives), data-model.md (the events, the hand-in's and the batch's states and their order), contracts/lane-cli.md
   (`make lane` prints, exit 0), rust/gate/CLAUDE.md (a crate's wiring, its testkit dev-dependencies, every line covered by its own tests).
3. **Where each comes from.** R: plan.md D2, D8, D15; data-model.md; contracts/lane-cli.md. O: the live pool log's `done` lines
   (`"handed_in": true`, `detail` `<feature> <tasks>`, a bundle one commit), read 2026-11-27.
4. **Do they describe the world here?** Yes: the done refs are `refs/l7r/done/<feature key>-<task>` and the pool log is
   `builder-pool.log` in the common directory (read from `builder_done.rs` and the live log, 2026-11-27); the live `make lane`
   lists none of the carried phase-1 hand-ins.
5. **The order.** After T08 (the hand-in writes `"handed_in": true`); before T12-T22, which build on this crate.
6. **The exits.** Green: the lane crate's tests over each state of data-model.md and `make builder-checks` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one pass over the data model's states, the gaps above labeled.
8. **The budget.** One landing.
9. **Done, measured.** The tests above green, `make lane` run live with no hand-in misread.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** n/a: new code, no defect fixed.

**Found and left?** none

**Performance work?** no

<!-- plan-archive: T12 to T11 moved to plan-done.md, 2026-11-27 (feature 375 FR-044) -->
<!-- plan-archive: T14 to T13 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T15 to T15 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T16 to T16 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T18 to T17 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T19 to T19 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T20 to T14 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T21 to T20 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
### T47 Approach (checklist part A)

1. **The goal, in the world.** The coordinator's backgrounded `make lane-wait` over a long batch types no watchdog nudge into its
   pane, while any other make that runs too long is still told.
2. **The constraints.** D9 (the wait, no ceiling), FR-005, T12's `lane_works` (narrowed at its plan review to the session's own
   wait and a live runner), the long-run warning's purpose (the GM 2026-11-09).
3. **Where each comes from.** G: FR-005's words, the GM's long-run words. R: plan.md D9; T12's and T20's sections. O: the red-first
   counts.
4. **Do they describe the world here?** On a fake `/proc`; the live argv of `make lane-wait` (`make lane-wait`, its child
   `l7r-gate lane wait`) read from the Makefile's recipe and T20's live run.
5. **The order.** With T20 and T21; before T22.
6. **The exits.** Green: the module's tests, `make builder-checks`, the stall-watchdog suite. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The tests above green, 2026-11-27.
10. **Before moving a constant.** n/a: `LONG_RUN` is unchanged.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A defect fixed before it is live: a long batch's wait would have been told as a stuck make, a wake FR-005
   does not list and a nudge that invites killing the wait.

**Found and left?** none

**Performance work?** no

<!-- plan-archive: T49 to T45 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T50 to T49 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T51 to T14 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T52 to T14 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T53 to T14 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T54 to T51 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T55 to T54 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T56 (D9, FR-005: from phase 2's base a waiting hand-in no runner serves is said once by `make lane-wait`; found at T20's closing half)

- **Approach**: `rust/gate/crates/lane/src/wake.rs` gains `unserved` (which waiting hand-ins the wait owes a line for), `unserved_line`
  (its words) and `waiting_on` (the hand-ins waiting, read as `make lane`'s `status` reads them); `Wait` gains the seam `waiting`,
  `Some` only from phase 2's base, which `wait_cli` reads as `l7r_shared::lane_wake::origin_base(HAND_IN_BASE)` (T64's one reading).
  The module doc says the phase-2 case. Tests: `wake/tests.rs`, three new. `dev/audits/hand-in-base.md`'s cost line names the new
  readers. `runner.rs` and `runner/run.rs` untouched (T18's).
- **Decision 1 - the base is read where T22 will read it, through one function.** T22 (handed in, not in this base) adds
  `l7r_shared::builder_pool::hand_in_base(Option<&str>) -> Result<Base, String>`: unset, empty or `origin` is phase 2, `clone`
  phase 1, any other word refused. This task's one function, `l7r_shared::lane_wake::origin_base(Option<&str>) -> bool`
  (`rust/guard/shared/src/lane_wake.rs`), takes the same value with that meaning (a refused word is not phase 2: its hand-in starts
  nothing), so the session points it at `matches!(hand_in_base(knob), Ok(Base::Origin))` when the three are carried together. In
  code, not a make default: the Stop hook and `make lane-wait` never see a `HAND_IN_BASE=` given on `make builder-done`'s command
  line. T56, T64 and T22 land in one landing, so the phase-2 reading never runs before T22's base. Label: convention (T22's
  meaning, the session's instruction of 2026-11-27).
- **Decision 2 - said once a hand-in, not once a death.** A start that fails past `START_WAIT_S` writes no `start` line (the runner
  writes it, `runner::work`), so T20's key - a `why: "runner"` line since the last `start` - would leave a second hand-in whose start
  failed too silent for ever. So the line lists the hand-ins' commits under `unserved` (a key `log::mentions` does not read, so the
  line moves no hand-in's state and keeps none on the lane), and a hand-in is told where a `why: "runner"` line since the last
  `start` lists it. A runner started since and gone again over it says it again: a new death. Label: the easier route.
- **Decision 3 - quiet while a batch is open, and over a `make lane-stop`.** An open batch with no runner is `dead`'s line, so
  `unserved` says nothing then (one stop, one wake). A hand-in handed in before a `make lane-stop` (or `NOW=1`) that is the runner's
  last stop since its start is quiet: the coordinator stopped the runner over it on purpose, a wake FR-005 does not list; one
  handed in after the stop started a runner of its own, and that start's failure is said. An `idle` end over a waiting hand-in is
  said: nothing else will come. Label: the easier route.
- **Decision 4 - the cheap reading first.** The wait polls every `WAIT_POLL_S` (5 s, a GUESS knob, T20) with no ceiling, and reads hand-ins only with
  no runner and from phase 2's base. `waiting_on` reads the pool's log first (no hand-in: no git), then the done refs and the lane's
  log, computes each state with `origin/main` not yet asked, and asks `held_by(origin/main)` only of those still waiting (a hand-in
  it holds has landed): at most one `git for-each-ref` and one `git log` a poll. Label: the easier route.
- Red first (2026-11-27): the lane crate's `wake::tests` against stubs (`unserved` and `waiting_on` empty, `unserved_line` blank),
  8 passed, 3 failed (`a_waiting_hand_in_no_runner_serves_is_said_once_from_phase_2_s_base`,
  `an_open_batch_or_a_make_lane_stop_over_the_hand_in_says_no_unserved_line`,
  `the_command_from_phase_2_s_base_says_a_real_hand_in_no_runner_serves`); after, 11 of 11. The first stub run HUNG (a wait that
  says nothing loops on the fake clock); the tests were rewritten to fail instead (a sleep past 50 asserts, a thread writes a late
  line), observed 2026-11-27, method: that run, killed after 24 minutes. `make builder-checks CRATE="rust/gate/crates/lane
  rust/guard/shared"`: 77 and 619 tests, lint and format clean, observed 2026-11-27, method: that run's log.

### T56 Approach (checklist part A)

1. **The goal, in the world.** From phase 2's base, a coordinator whose wait the Stop rule keeps armed over a hand-in no runner
   serves is woken once, told the runner is not running and `make lane-start`; phase 1's hand-ins wake no one.
2. **The constraints.** D9 (the runner dead, a US5 case), FR-005 (no wake it does not list), T20 Decisions 3 and 6 (said once, one
   stop one wake), T12 Decision 6 (a hand-in starts the runner from phase 2's base), T21 Decision 2 and T64 (the Stop rule).
3. **Where each comes from.** G: FR-005's words. R: plan.md D9; T12, T20, T21 sections; data-model.md ("The log line"). O: the
   red-first counts above.
4. **Do they describe the world here?** On fixtures: a scratch repository with a done ref and the pool's line, a real `wait_cli`
   with `HAND_IN_BASE` set both ways. Not on the real clone's lane: T23 runs the real batch.
5. **The order.** Lands with T22 and T64, in one landing; before T23.
6. **The exits.** Green: the lane crate's tests and `make builder-checks`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** One: a failed start writes no `start` line, so T20's death key would hide a second failure (Decision 2).
8. **The budget.** One landing.
9. **Done, measured.** The tests above green, 2026-11-27.
10. **Before moving a constant.** n/a: no constant moved; `DEAD_GRACE_S` and `WAIT_POLL_S` serve the new case as they stand.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Without it, from phase 2's base, a coordinator waits for ever over a hand-in whose runner start failed,
   woken by nothing until the GM prompts it.

**Found and left?** none

**Performance work?** no



<!-- plan-archive: T58 to T15 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T62 to T58 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T64 (D9: from phase 2's base the Stop rule counts a waiting hand-in no runner serves; filed by T21's Decision 2)

- **Approach**: `rust/guard/shared/src/lane_wake.rs`: `origin_base` (the phase-2 base, T56 Decision 1), `holds` reading
  `HAND_IN_BASE` through `crate::env::opt` and asking `holds_at(common, origin)`, which skips the runner's lock and the empty-log
  return from phase 2's base; the block comment restated. Tests: `lane_wake/holds_tests.rs`, two new, the phase-1 test now naming
  `HAND_IN_BASE=clone`. The guard crate (`pool_idle_hooks.rs`) and its message are unchanged: `holds`' words are the same.
- **Decision 1 - from phase 2's base a waiting hand-in holds the stop whether the runner lives or not.** T21 Decision 2's phase-1
  deviation ends at T22's base: there every hand-in starts the runner, so one no runner serves is a start that failed, and the
  wait this rule arms is the one T56 makes say it. A lane with no log holds too from phase 2's base: a start that failed may have
  left none. Label: D9's literal "a waiting hand-in", restored from phase 2's base, as T21 Decision 2 ruled it LEGITIMATE only with
  T64 landing no later than T22.
- **Decision 2 - no git where nothing was ever handed in.** From phase 2's base every coordinator Stop with no open batch reads the
  hand-ins; `holds_at` returns before `git for-each-ref` where the pool's log has no `handed_in` line. Label: the easier route.
- **Decision 3 - unset is phase 2, as T22 reads it.** So a test names the base both ways (`crate::env::set`), and the phase-1 test
  of T21 names `clone`. In the guard's own suites nothing changes: no case of `pool_idle_hooks/tests.rs` or
  `tests/hooks/test-pool-idle-hooks.sh` writes a hand-in (their lane cases are open batches). Label: the session's instruction.
- Red first (2026-11-27): `l7r_shared` `lane_wake::holds_tests` against a stub `holds_at` ignoring the base, 3 passed, 1 failed
  (`from_phase_2_s_base_a_waiting_hand_in_holds_with_no_runner_and_no_lane_log`); after, `lane_wake` 9 of 9. `make builder-checks`
  as T56's.

### T64 Approach (checklist part A)

1. **The goal, in the world.** From phase 2's base a coordinator cannot end its turn over a waiting hand-in with no `make
   lane-wait` running, whether a runner serves it or not; phase 1 unchanged until T22 lands.
2. **The constraints.** D9 (the Stop rule), T21 Decisions 1-2, T56 Decision 1 (the one reading of the base), FR-005.
3. **Where each comes from.** G: FR-005's words. R: plan.md D9; T21's section; the session's account of T22's `hand_in_base`. O:
   the red-first counts above.
4. **Do they describe the world here?** On fixtures: a scratch repository with a done ref and the pool's line, no lane log, then an
   idled-out runner's lines.
5. **The order.** Lands with T22 and T56, in one landing; before T23.
6. **The exits.** Green: the shared crate's tests, `make builder-checks`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The tests above green, 2026-11-27.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Without it, from phase 2's base, a hand-in whose runner start failed holds no stop, and nothing arms the
   wait that says the death.

**Found and left?** none

**Performance work?** no


<!-- plan-archive: T65 to T16 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T67 to T18 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T69 to T65 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->

<!-- plan-archive: archived 2026-11-28 -->
### T70 (`make plan-delta`'s `blocks.md` wrote a heading's double quotes escaped in its key comment, so T32,T33's reviewer, copying the key into `make plan-verdict BLOCKS=1`, was refused once: found by that review, 2026-11-28)

- **Approach**: `rust/gate/crates/plan/src/plan/bundle.rs`'s `build` writes each block's key comment in `blocks.md`, and each earlier block's in `earlier.md`, as plan.md holds the heading - `<!-- block "<heading>" sha256 <hex> -->` - where it was `ascii_json`'s JSON string (a `"` written `\"`, a non-ASCII letter `é`). The MANIFEST's `Record it` line keeps `ascii_json`: its key sits inside a JSON literal, where the escape is right. The comment has one other reader, the plan hold (`rust/guard/shared/src/checks/planhold.rs`, `BLOCK_KEY`), which read a quoted JSON string and unescaped it (`unescape_key`, a Python `unicode_escape` port that garbled a non-ASCII key): it now reads the key to the comment's fixed tail, ` sha256 <64 hex> -->` at the line's end, and takes it as written, `unescape_key` deleted - so a heading's `"` no longer ends the key and a non-ASCII heading is held under its own name. Red first: `plan::bundle::tests::a_block_s_key_comment_is_the_heading_as_plan_md_holds_it` failed on the old code, 1 of 31 `plan::bundle::tests` (the comment's key read `` ### T32 (`make rust-test CRATE=\"<several>\"` failed, café) ``), 2026-11-28; after, 31 of 31, and `checks::planhold`'s 13 of 13 with its fixture in the new form (a quote, a backslash and `é` held as written; a comment with no digest no key).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **The comment carries the heading raw, the hold reads it to the digest's tail**: no reader of the comment unescapes, so the key a reviewer copies is the key plan-verdict matches. Label: the task's line ("the comment should carry the heading as plan.md holds it"); a heading is one line, so `(.*)` to the line's fixed end is unambiguous.
2. **`earlier.md`'s comment takes the same form**: a reviewer may copy a key from either file. Label: design decision.
3. **A bundle built before this lands, with an escaped quoted key, takes no hold on that block** for the rest of its review (half an hour at most, `HOLD_MAX_S`): the hold fails open, refusing nothing. Label: accepted limitation, the session's (the builder's) choice; the alternative, a reader of both forms, priced at a second pattern and its tests for a window of minutes.

### T70 Approach (checklist part A)

1. **The goal, in the world.** A plan reviewer copies a block's key from `blocks.md` into the JSON `make plan-verdict BLOCKS=1` reads and is recorded at the first try, whatever the heading holds.
2. **The constraints.** T70's line in tasks.md; the plan hold's (feature 385 T85) reading of the same comment.
3. **Where each comes from.** O: T32,T33's blocks bundle (`/tmp/l7r-check/plan-461-landing-lane-blocks-T32-53dc889f/blocks.md`, its first comment's `CRATE=\"<several>\"`); the red test above.
4. **Do they describe the world here?** Yes: `grep -rn '<!-- block'` over `rust`, `scripts` and `.claude` (2026-11-28) found the writer, its tests and the hold's reader alone.
5. **The order.** After T32,T33's review; before T31.
6. **The exits.** Green: `make builder-checks CRATE="rust/gate/crates/plan rust/guard/shared"` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The red test passes, `checks::planhold` passes, and `make builder-checks CRATE="rust/gate/crates/plan rust/guard/shared"` is clean, measured 2026-11-28.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A reviewer's first record was refused (`plan.md has no block ...`) for a key copied as the bundle wrote it; the hold dropped a heading holding a quote or a non-ASCII letter.

**Found and left?**
- The brief's second job, a template placeholder quote (one opening with a left angle bracket) read as a citation by `rust/gate/crates/plan/src/plan/bundle/cited/forms.rs`'s `carried` and given a NOT FOUND line, observed 2026-11-27 by 461 T69. Not fixed here: the file is T69's, in its done commit 62e6b8e616 not yet carried into the clone, so this tree has none and building it here would hand T69's code in under T70. Filed as T71; lands before T31.

**Performance work?** no

<!-- plan-archive: archived 2026-11-28 -->
### T73 (a carry whose file's change is already on its base read NOT VERIFIED: met carrying 461 T21, 230b5c0c9d, 2026-11-27, and it stopped the lane's first real batch 462-1 at 1136054db4, 2026-11-28)

- **Approach**: `rust/gate/crates/land/src/land/carry.rs`'s `missing()` holds a non-spec path, past its three rules (moved since `before`, HEAD's blob the commit's, a rule resolved it), where HEAD - the working tree in the no-commit form - already holds the commit's CHANGE to it among other changes: `change_held` reads the commit's parent's, the commit's and HEAD's text, and `holds_change` counts their lines. The cause, observed 2026-11-28, method: a scratch clone (`git checkout af774303de; git cherry-pick 1136054db4`): `dev/review-ledger.md` is `merge=union` (`.gitattributes` line 9), HEAD held the commit's two rows with another row after them, so the pick merged the ledger to HEAD's own text and left it unstaged and untouched - not moved, its blob not the commit's, no rule - and the end said "HEAD does not hold the carried commit's dev/review-ledger.md" though it did.
- **Decision 1 - the change held by its lines counted, not by the patch reversed.** Every line the commit made more frequent than its parent had it is in HEAD's file at least as often as in the commit's, every line it made less frequent at most as often, and at least one line's count changed. Why not the brief's first suggestion, `git apply -R --check`: measured 2026-11-28, the reversed `dev/review-ledger.md` hunk of 1136054db4 failed (`patch does not apply`) against both af774303de and origin/main - its context ends at the file's end, and HEAD has rows after the added ones. Label: the easier route (the brief's second suggestion, made exact by counts).
- **Decision 2 - counts, not membership; a reorder held by no count.** Membership alone would hold a commit that adds only a common line (`}`, a blank) wherever HEAD has one; counted, HEAD must have as many as the commit's file. A commit that changes no count (lines only reordered) is held by none of this and falls to the three earlier rules. Label: the easier route.
- **Decision 3 - both forms.** `missing()` also ends the no-commit apply (`carry/apply.rs`, the hand-in onto origin/main), so `change_held` reads the working tree there, as `missing()`'s blob reading does. Label: convention (`missing()`'s own reading by form).
- A path HEAD truly lacks is still refused: the existing `the_end_refuses_a_carry_whose_files_head_does_not_hold` passes unchanged, and the new test refuses the fixture's Rust file beside the held ledger, and the ledger once HEAD's rows are taken out again.
- Red first (2026-11-28): `carry/tests/held.rs`'s two world tests on the old code, 0 passed, 2 failed - the carry `(1, "carry: NOT VERIFIED - ... HEAD does not hold the carried commit's dev/review-ledger.md")`, `missing()` the ledger and the fixture's Rust file where the Rust file alone was owed; after, 3 of 3 with the counting rule's own test (`a_change_is_held_by_its_lines_counted_never_by_a_reorder_or_a_common_line_alone`), `ONLY="land::carry"` 59 of 59, the land crate 227 of 227 at `make builder-checks`. Not run red: the counting rule's unit test (`holds_change` did not exist).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the carry's end | n/a: tooling, no map | n/a | none | n/a |

### T73 Approach (checklist part A)

1. **The goal, in the world.** A carry whose files HEAD holds - by its own pick or by another route - ends verified; one whose file HEAD lacks still ends NOT VERIFIED.
2. **The constraints.** 451 T292's verified end (never assumed); 461 D3's no-commit form ending the same way.
3. **Where each comes from.** O: the stop of batch 462-1 (2026-11-28) and the scratch reproduction above; O: the reverse-apply probe.
4. **Do they describe the world here?** Yes: the fixture reproduces the real pick's union merge (a scratch repository first, 2026-11-28: `merge=union`, the clone at a, b, x, y, w, the builder adding x, y - the pick left the ledger untouched).
5. **The order.** Before T23 (the lane's batches carry through this end).
6. **The exits.** Green: the red tests green and the land crate whole. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make rust-test CRATE=rust/gate/crates/land ONLY="land::carry::tests::held"`: 3 of 3; the batch 462-1's carry of 1136054db4 verified at its next run.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A carry that stops a landing (and the lane's batch) with HEAD holding its every change - a wrong outcome (constitution XIV), not a difference.

**Found and left?** none

**Performance work?** no
<!-- plan-archive: archived 2026-11-28 -->
### T72 (make lane-start could not start the runner while the lane's tree predated the lane crate: 'holds no lock' at the first phase-2 start (observed 2026-11-28T02:1xZ, method: the start's own stderr), the tree at diagram-backlog-land's efc35ccc4f)

- **Approach**: `rust/gate/crates/lane/src/runner.rs`'s start, before the build and the spawn, brings the lane's tree to `origin/main` where it is BEHIND there (`behind`: the registry's lane tree, fetched, its HEAD a strict ancestor of `refs/remotes/origin/main`, no tracked file changed or unmerged), by the same `builder_tree::cli(["lane"])` call T55's stopped-carry reset makes - one seam, `reset_stopped`, so a failed bring says its refusal once and the start goes on to the build's own words. The cause: the start runs the lane tree's own `scripts/gates/l7r-gate.sh lane --work` (T14's Decision 6), and only the batch step, after the runner is up, brought the tree to `origin/main`; a tree left since before the lane crate ran a launcher with no `lane` subcommand, which ended without the lock.
- **Decision 1 - the lane tree brought up, not the clone's launcher run.** The brief offered both. The lane tree's own launcher is kept (T14's Decision 6): the clone's sources may hold the coordinator's uncommitted work, origin/main's are what the lane lands on, and the stall watchdog's `runs_lane` argv is unchanged. Label: the easier route (T55's call reused).
- **Decision 2 - only a tree that is behind, clean.** `builder-tree lane` resets hard and cleans; the tree is shared with `land-alone.sh`, and T55's `a_pick_in_progress_with_no_stopped_carry_open_is_left_as_it_is...` pins a pick that is not the lane's left standing. So a tree at origin/main, off it (a landing alone's commits), with a changed or unmerged tracked file, or whose fetch fails is left as it is; untracked files are not asked (`--untracked-files=no`), the tree being nobody's once behind. Label: the easier route; the safety pinned by `a_lane_tree_off_origin_main_is_left_as_it_is` and T55's tests, unchanged.
- Red first, measured 2026-11-28 (make rust-test ONLY=, the old code beside the new tests): `runner::start_tests` on the old code with the two new tests, 6 passed, 1 failed - `a_lane_tree_behind_origin_main_is_brought_to_it_before_the_build_so_its_launcher_knows_the_lane`, its stderr the production's "lane: started `.../repo-land/scripts/gates/l7r-gate.sh lane --work ...`, but it holds no lock after 3 s"; the fixture's old launcher "builds" under `L7R_GATE_PRINT_FRESH` and, run as the runner, knows no `lane` and exits 2, as efc35ccc4f's did. After, 7 of 7, `ONLY="runner"` 56 of 56, the lane crate 90 of 90 at `make builder-checks`. Not run red: `a_lane_tree_off_origin_main_is_left_as_it_is` (it pins what the old code already did).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the lane's start | n/a: tooling, no map | n/a | none | n/a |

### T72 Approach (checklist part A)

1. **The goal, in the world.** `make lane-start` (and a hand-in's start) starts the runner from origin/main's launcher whatever commit the idle lane tree was left at.
2. **The constraints.** 461 D1 (the lane's tree, nobody's work in it), T14's Decision 6 (its own launcher), T55 (a pick not the lane's left alone).
3. **Where each comes from.** O: the first phase-2 start's failure (2026-11-28T02:1xZ), started once the tree was moved by hand to af774303de.
4. **Do they describe the world here?** Yes: the fixture's tree sits at an ancestor of origin/main whose launcher has no lane subcommand, as the real tree did.
5. **The order.** Before T23.
6. **The exits.** Green: the red test green, the lane crate whole. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make rust-test CRATE=rust/gate/crates/lane ONLY="runner::start_tests"`: 7 of 7.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A start that can never bring the runner up from a stale idle tree - a wrong outcome (constitution XIV).

**Found and left?** none

**Performance work?** no

<!-- plan-archive: T73 to T21 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T71 (the cited-forms reader wrote a NOT FOUND line for a template's placeholder quote, `data-model.md, "<words>"`: found by 461 T69, 2026-11-27)

- **Approach**: in `rust/gate/crates/plan/src/plan/bundle/cited/forms.rs`'s `carried`, a file entry's quote opening with `<` is skipped beside `request.md`'s, so it writes no entry and no NOT FOUND line; its test `plan::bundle::cited::tests::a_placeholder_quote_is_no_citation` in `bundle/cited/tests.rs` (a block naming `data-model.md, "<words>"` and `data-model.md, "Recovery"`: the second carried, nothing of the first). Counted 2026-11-27 over every `specs/*/plan.md`, `plan-done.md` and `.specify/templates/*.md` (`grep -ohE '[a-z][a-z-]*\.md, "<[^"]*"'`): one such quote of a file entry, `data-model.md, "<words>"`, T69's own section in 461's plan-done.md, where it names the form. Red first: the new test failed on the old code, 1 of 4 `plan::bundle::cited::tests` (spec-cited.md held `- **data-model.md, "<words>"**: NOT FOUND - specs/461-x/data-model.md holds no heading or paragraph with those words`), 2026-11-27; after, 4 of 4, and `make builder-checks CRATE="rust/gate/crates/plan"` clean (test, lint, format).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **A quote opening with `<` is a placeholder, not a citation**: the templates and the sections that name a form write it `"<words>"`, and no heading or paragraph of a spec file opens with `<`. Label: the algorithmically easier route (T71's line names the rule); a quote whose words open with `<` is none measured above but the placeholder.
2. **Only the quoted form**: `<word> entry` takes `[a-z]` first and so cannot be a placeholder, and a task decision's numbers are digits. Label: read from `FILE_ENTRY` and `TASK_DECISION`'s patterns.

### T71 Approach (checklist part A)

1. **The goal, in the world.** A plan reviewer reads in `spec-cited.md` no NOT FOUND line for a template's placeholder quote.
2. **The constraints.** T71's line in tasks.md; T69's section (the forms, `carried`, the NOT FOUND lines).
3. **Where each comes from.** O: T69's finding; the count and the red test above.
4. **Do they describe the world here?** Yes: the one placeholder quote in the plans is T69's own section, measured above.
5. **The order.** After T69; before T31.
6. **The exits.** Green: `make builder-checks CRATE="rust/gate/crates/plan"` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `plan::bundle::cited::tests` 4 of 4 pass and `make builder-checks CRATE="rust/gate/crates/plan"` is clean (test, lint, format), 2026-11-27.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A plan reviewer of a section naming the form read a NOT FOUND line for a citation no one made, a false alarm beside the real ones.

**Found and left?** none

**Performance work?** no

<!-- plan-archive: T72 to T72 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->

<!-- plan-archive: archived 2026-11-28 -->
### T74 (the carry stopped on plan.md where a landing's archive markers stood on the tail of a hand-in's stub: met by hand at 461 T69, T22, T56/T64 and T71, 2026-11-28, and it stopped the lane's batch 461-1 at T71's carry, e26824a7a8)

- **Approach**: in `rust/gate/crates/land/src/land/carry/sections.rs`, a landing's archive markers (`<!-- plan-archive: ... -->`, feature 375 FR-044) are the clone's, set aside when a section's words are judged: `chosen` judges a text both sides hold (each section's and the opening) by its words, so a section whose words only the builder changed takes the builder's words and the clone's TAIL (its blank lines and markers after its last line of words, `tail`/`joined`); a section the builder removed hands the clone's markers in it to the text before it; a section the clone archived and the builder left alone is dropped, and one the builder changed still stops, as before. Measured 2026-11-28 on the T71 case itself (base `e26824a7a8^`, the builder's side `e26824a7a8`, the clone's side `1f176fa5ea`, which is `d28a49d733^`'s plan.md byte for byte): the old rule stopped with `both sides changed the section ### T71 Approach (checklist part A)` - not on an archived section, but on T71's Approach stub, on whose tail the landing had written `T72 to T72`'s marker; the sections the clone archived (T64, T70) the builder had left alone, which the old rule already dropped. With the rule the merge differs from the session's hand resolution (`d28a49d733`) by two blank lines (`diff`: one before the filled stub's new heading, placed by the existing rule, one at the file's end). Red first: `land::carry::tests::spec::a_filled_stub_whose_section_the_landing_wrote_an_archive_marker_into_is_taken_with_the_clones_markers` (a three-sided fixture reduced from the T71 case) failed on the old code with that stop, 1 of 14 `carry::tests::spec`, 2026-11-28; after, `a_sections_archive_markers_are_the_clones_and_its_words_are_merged_apart_from_them` added (the mirror, a builder's own marker change, an archived section the builder changed still stopping, markers among words stopping, a removed section's markers handed on, the opening) and `make builder-checks CRATE="rust/gate/crates/land"` clean, 229 of 229 (test, lint, format).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **The markers are judged apart from the words, not the archived sections looked up**: the task line's sketch names a lookup (a marker's range, plan-done.md, the archive's parts), but measured on the T71 case the stop was the marker on the tail of the builder's stub, and the archived sections the builder left alone were already dropped by the existing "the clone removed it" arm; a lookup would leave that case red. The ranges are not intervals either (`T12 to T11`, `T56 to T20`: first and last heading in the plan's order). Label: the algorithmically easier route, measured above (goal over directions).
2. **The clone's markers win**: only a landing writes them, and a landing runs on the clone's side; a builder's own marker change is dropped for the clone's. Label: read from the archive step (`make plan-archive`, feature 375 FR-044).
3. **Markers among a section's words stop where the builder's words are taken**: older plans (374's) hold markers between `## Batch` headings inside a section, where no rule says which of the builder's lines they follow. Label: a stop, the record silent; counted 2026-11-28 over every `specs/*/plan.md` by an awk scan for a marker followed by words before the next `### T` heading: only 374's plan, which no carry touches.

### T74 Approach (checklist part A)

1. **The goal, in the world.** A lane batch carries a hand-in whose stub a landing put an archive marker on, with no stop and no hand resolution.
2. **The constraints.** T74's line in tasks.md; 451 T300 and T419's section rule (`sections.rs`'s module comment), every one of its stops kept.
3. **Where each comes from.** O: the T71 case's three sides, the red test and the diff against the hand resolution above.
4. **Do they describe the world here?** Yes: the fixture is reduced from the case that stopped batch 461-1, and the real three sides merge to within two blank lines of the session's resolution.
5. **The order.** After T71; before T23, which it blocks.
6. **The exits.** Green: `make builder-checks CRATE="rust/gate/crates/land"` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The red test passes, the T71 case merges, and `make builder-checks CRATE="rust/gate/crates/land"` is clean, 229 of 229, 2026-11-28.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A lane batch stopped on every hand-in whose stub a landing had written a marker into, and the session resolved it by hand (five times on 2026-11-28).

**Found and left?** none

**Performance work?** no
<!-- plan-archive: archived 2026-11-28 -->
### T63 (461 T21's found-and-left: the lane's states read twice, in the lane crate's `log.rs` and the Stop rule's `l7r_shared::lane_wake`)

- **Approach**: the lane's computed states move whole into a new `l7r_shared` module, `rust/guard/shared/src/lane_log.rs` (its tests
  `lane_log/tests.rs`, the six reader tests moved from `rust/gate/crates/lane/src/log/tests.rs` and one new): `lines_of`, `HandIn`,
  `hand_ins`, `on_lane`, `names` (now `pub`), `mentions`, `BatchState`, `Batch`, `state_of`, `batches`, `HandInState`, `World`,
  `state`, both `Display`s, and the new `waiting_unasked`. `log.rs` keeps the log's path, `EVENTS`, `append`, `read` and
  `repairs_open`, and re-exports the rest under their old names, so every `log::X` path of the crate stands. `lane_wake.rs` loses
  its copy (`MOVES`, `open_batches`, `names`, `listed`, `mentions`, `waiting`, `lines`): `holds_at` asks `lane_log::batches` for
  the open batch and `lane_log::waiting_unasked` for the waiting hand-in. `wake::waiting_on` asks `waiting_unasked` too, then
  `held_by`. `World` gains `all` (every hand-in of the pool's log): four constructions (`lane.rs`, `runner/run.rs`,
  `batch/tests.rs`, `waiting_unasked`). Docs: `log.rs`'s and `lane_wake.rs`'s, `rust/gate/CLAUDE.md`'s lane row,
  `rust/guard/CLAUDE.md`'s `shared/` list.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate and guard tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **One reading, in `l7r_shared`, re-exported by the lane crate.** The guard reaches no gate crate (`checks`' `guard_deps`), and
   the lane crate already depends on `l7r_shared` (T65), so the readers go down to it, not the Stop rule up. Nothing that cannot
   move was found: every moved function is pure but `lines_of`, a file read the two copies wrote twice. Label: the route T21's
   Decision 1 filed.
2. **The one disagreement: `superseded` is read over EVERY hand-in of the pool's log, the lane's or not** (`World::all`). The lane
   crate read the on-lane list alone; the Stop rule's copy read the whole pool log. Which is right was settled by every route
   that takes a done ref away: a carry's verified end (`land/carry.rs`), `make builder-done`'s cleanup of refs whose commit the
   clone holds (`builder_done.rs`, `kept_in`), the runner's landing (`runner/run.rs`), or a later hand-in of the task overwriting
   it - so a later hand-in off the lane has landed or been superseded itself, and the earlier one's work rode in it (D14's
   handout half); data-model.md's words are "a later hand-in of the same task exists", with no "on the lane". The lane crate's
   reading left an earlier hand-in, kept on the lane by a stopped batch's line, `waiting` after its successor was carried by hand -
   `batch::form` would have carried it again. Label: data-model.md's words; the Stop rule's reading kept, shown red first below.
3. **One assembly of "waiting, `origin/main` not asked"** (`lane_log::waiting_unasked`): the Stop rule asks no git walk a turn,
   and `wake::waiting_on` asks `held_by` of its result alone, as before. Label: the easier route.
4. **`holds_at`'s "no hand-in ever" test reads the parsed hand-ins**, not any line with `"handed_in": true`: a malformed done
   line no longer spawns the `for-each-ref`; no verdict changes (it was never a hand-in). Label: the easier route.
5. **The runner's lock stays where it is**: `lane_wake::RUNNER_LOCK` and `runner_lives` beside `runner::LOCK` and `runner::held`
   probe one file the same way, a lock rather than a state reading, outside this task's states. Label: the easier route; no
   wrong outcome, so not filed.

- Red first (2026-11-27): the lane crate's `wake::tests::a_later_hand_in_off_the_lane_still_supersedes_an_earlier_one_on_it`, on
  the old code 0 passed, 1 failed (its second assertion: `waiting_on` named the earlier hand-in); after, it passes. The Stop
  rule's side already pinned the reading kept (`lane_wake::holds_tests`, `a_waiting_hand_in_is_held_only_while_the_runner_lives`,
  its last case) and passes unchanged over the one reader. After: `l7r_shared` `lane_log` and `lane_wake` 16 of 16;
  `make builder-checks CRATE="rust/guard/shared rust/gate/crates/lane rust/guard"`: 633, 83 and
  636 tests, lint and format clean; `tests/hooks/test-pool-idle-hooks.sh` 42 of 42, observed 2026-11-27, method: those runs' logs.

### T63 Approach (checklist part A)

1. **The goal, in the world.** The Stop rule and the lane say the same state of every hand-in and batch, from one function, so a
   change to either state moves the Stop rule with it.
2. **The constraints.** D8 (the states computed from the logs), D9 (the Stop rule), data-model.md's "A hand-in" and "A batch",
   T21's Decisions 1-2, T53's order, T56/T64's `origin_base`, the guard's `guard_deps` (no gate crate under the guard).
3. **Where each comes from.** G: FR-005's words through D9. R: plan.md D8, D9, D14; data-model.md; T21's, T56's, T65's sections.
   O: the red-first count above.
4. **Do they describe the world here?** On fixtures: a scratch repository with done refs, the pool's log and the lane's log. Not
   on the real clone's lane, which has run no real batch (T23 runs it).
5. **The order.** After T21, T56, T64, T65; before T26.
6. **The exits.** Green: the changed crates' tests, `make builder-checks`, the pool-idle suite. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** One: the copies' supersede rule differed (Decision 2), found by reading `waiting`'s `ins[i + 1..]`
   against `state`'s `w.hand_ins`.
8. **The budget.** One landing.
9. **Done, measured.** The tests above green, 2026-11-27.
10. **Before moving a constant.** n/a: no constant moved.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The lane's `make lane` and `make lane-wait` named, and its runner would have batched, a hand-in whose
   successor was already carried by hand; the move itself changes no other verdict.

**Found and left?** none

**Performance work?** no

<!-- plan-archive: T64 to T21 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T70 to T33 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T71 to T69 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->

<!-- plan-archive: T74 to T71 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T26 (D5's knobs beside their rules, the batch's size and runs for trial 458, and D14's end of an open batch; phase 3)

- **Approach**: each knob found where it lives (2026-11-28, method: `grep -rn` for each name over `rust/`, `scripts/`, the Makefile,
  `dev/audits/` and `docs/`) and the two ends of an open batch tested red-first. The knobs: `LANE_MAX` = 6 (GUESS) beside its rule in
  `batch.rs` and `dev/audits/lane-batch-cap.md` (T14); `LANE_IDLE_S` beside its rule in `runner.rs` and `dev/audits/lane-runner.md`
  (T12); `LANE_REPAIR_FIRST` = 1 (GUESS) beside its rule, `l7r_shared::builder_queue::repairs::KNOB` (T16); `HAND_IN_BASE` beside its
  one reading, `l7r_shared::builder_pool::HAND_IN_BASE`, and `dev/audits/hand-in-base.md` (T22). Added here: `LANE_WAIT_S` = 0 (GUESS,
  no constant - the step forms at once) written beside `LANE_MAX` in `batch.rs` with its label, the priced alternative and what a wait
  would add, and `covers: LANE_WAIT_S` in `dev/audits/lane-batch-cap.md`; the same comment names where each other knob lives.
  `LANE_RETRY` = 0 (D6 step 5) is the halving's, recorded beside its rule by T24 in `halve.rs` (T24's line names it; that file is
  T24's builder's). The batch's size and runs for trial 458: each batch's `batch` line lists its changes and its `landed` line carries
  `runs`, `landed` and `ejected` (`runner/run.rs`, T14) - the size read from the lists, so no field is added to `run.rs` (T24's file);
  the comment beside `LANE_MAX` says where the trial reads them. 451 T415's box already reads "taken over by 461 T26".
- **Decision 1 - D14's ejected end: a hand-in made while the batch was open supersedes the ejected one's repair.** The landed end
  and the hand-in states already held (T14, T52, T53): a later hand-in of a task an open batch carries is held, then forms the next
  batch (on top of a landed one; superseding an ejected one, `log::state` `superseded`). But the repair entry's close
  (`l7r_shared::builder_queue::repairs::open`, rule 3, which `log::repairs_open` and `make builder-next` read) asked for a hand-in
  later than the last `eject` line, so the later hand-in D14 names - made while the batch ran, before its eject - left the entry
  open, offered to a fresh builder beside the work that replaced it. Now later than the ejected changes' own hand-ins (their done
  lines; the last `eject` where none names them), the changes themselves excluded. A hand-in of the task made before the change's
  own could not have been batched with it waiting (`log::state` reads the earlier `superseded`), so this is the case D14 means.
  Label: the literal reading (D14, data-model.md's "the earlier one's repair entry then read as closed (`superseded`)").
- Red first (2026-11-28): `batch::tests::an_open_batch_s_end_lands_a_later_hand_in_of_its_task_on_top_or_has_it_supersede_the_ejected`
  - the open batch holding the later hand-in, the landed end forming it next, the ejected end reading the earlier `superseded` and
  forming the later, and the repair entry closed by a hand-in at 03:02 before the 03:05 eject: on the old rule `ONLY="batch"` 30
  passed, 1 failed (at the repair's close, every assertion before it green); after, `ONLY="batch log"` 37 of 37. The shared crate's
  `a_repair_is_closed_by_its_answer_or_a_later_hand_in_of_its_task` pinned the old rule (a hand-in before the eject closing nothing);
  its fixture now says D14's: a hand-in before the change's own closes nothing, one during the batch (03:00:03, before the 03:00:06
  eject) closes it; `ONLY="builder_queue"` 25 of 25.

### T26 Approach (checklist part A)

1. **The goal, in the world.** Every batch knob of D5 readable beside the rule it sets, with its label; trial 458 able to read each
   batch's size and runs from the lane's log; a later hand-in of an open batch's task landing on top of a landed one, or replacing an
   ejected one with its repair entry closed, so no fresh builder redoes work already handed in.
2. **The constraints.** D5, D6 step 5, D14, data-model.md ("A repair entry", superseded), FR-004, the task line.
3. **Where each comes from.** R: plan.md D5, D14; T14's archived section; data-model.md. O: the grep of each knob, 2026-11-28; the
   red-first counts.
4. **Do they describe the world here?** Yes, in the lane crate's scratch common directory: the hand-ins, the lane's lines and the
   pool's done lines as the runner and the hand-in write them.
5. **The order.** After T14, T16, T22; beside T24 (halve.rs and run.rs untouched); before T29.
6. **The exits.** Green: the tests above and `make builder-checks`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** One: the shared crate's test pinned the eject-time rule, written by T16 before D14's open-batch end was
   built; restated to D14.
8. **The budget.** One landing.
9. **Done, measured.** The red-first counts above, 2026-11-28.
10. **Before moving a constant.** n/a: no value moved, `LANE_WAIT_S` recorded at 0.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The wrong outcome: an ejected change's repair entry stayed open when the task's next hand-in arrived while
   the batch ran, so `make builder-next` offered a fresh builder a repair of work already replaced.

**Found and left?** none - `LANE_RETRY` is T24's to record beside its rule in `halve.rs` (its own line says so), not a defect left.

**Performance work?** no


<!-- plan-archive: archived 2026-11-28 -->
### T76 (batch 462-2's first pass, refused on one task's refusal over five lines, read as five rows, four naming no change: the runner stopped three times with the batch open, observed 2026-11-28, method: the attempt file and lane.jsonl read)

- **Approach**: the cause measured first, then fixed at both ends of the text. Measured 2026-11-28, method: the attempt file
  `l7r-lane/attempts/462-2-1.log` and the batch's `run` and `owed` lines of `l7r-lane/lane.jsonl` read whole. The first pass printed
  ONE refusal of T278 - `T278: tick: refused - `, then the tick's two reasons `(1)` and `(2)`, the plan gate's block list and its
  escape line - every line two spaces in, because the tick's own text indents its reasons `\n  ` (`task/src/tick/refusal.rs`'s fold,
  `plan/src/plan.rs`'s plan-gate text) and `land.rs` joined the rows by `\n  `. `attribute.rs`'s reader took a row a line, so the
  run's `red` held five rows (observed 2026-11-28, method: the `run` line's `red` read); the first names T278 (`T278: ...`), the other four - `(1) tick: refused - 462-efficiency-backlog's plan
  decisions ...`, `2 block(s) of plan.md changed ... ### T278 (...)`, `A case that is genuinely exempt: ...`, `(2) T278's Approach
  block ...` - named no change, so `refusal` said `Unnamed` and the runner stopped (461 T15's no-change rule) at attempts 1, 2 and 3.
  The task's line asked for a row naming T<n> to be placed on that task's change; measured against the log, that alone leaves rows
  (1) and the escape line unnamed, so the batch still stops: the fix is the row's boundary.
- **Decision 1 - a row's own further lines are indented deeper.** `land.rs`'s new `rows` joins the first pass's refusals as before,
  `\n  ` between rows, and indents each row's own newlines four spaces further (`\n    `), in both `Every refusal:` messages (the
  unfinished carry-over's and the first pass's). A reader of the terminal sees each refusal's lines under its first line. Label: the
  easier route (the producer marks what only it knows; `lane` does not depend on `land`, so the indent is a convention named in both
  files' docs).
- **Decision 2 - the reader joins them.** `attribute.rs`'s `reds` reads a line of the block indented more than `ROW_INDENT` (two
  spaces) as a continuation of the row above it, joined by a space; a row's unit is its whole text cut to `ROW_CUT`. So batch 462-2's
  refusal is ONE row, `T278: tick: refused - (1) ...`, which `touches` places by its opening `T278:` - the first pass's own form for a
  task's refusal - and `refusal` reads `Named([T278's change])`: ejected as a repair. Label: the easier route.
- **Decision 3 - no general mention rule.** A row that names `T<n>` only in its body is NOT placed on that task: the hold's row reads
  `held by <task> - and T278 cannot land beside it (451 T101): ...`, which names a task of the batch and is no change's fault (461
  T15's round 1: a hold stops the batch, ejecting nothing); a mention rule would eject T278 under a hold. With Decision 1, every line
  naming T278 in batch 462-2's refusal is inside the row that opens `T278:`, so nothing the incident needs is lost. Label: the easier
  route, the task line's literal rule priced and not taken for the hold it misreads.
- Red first, measured 2026-11-28 (`make rust-test`): `attribute::tests::a_row_s_continuation_lines_are_that_row_so_a_task_s_refusal_over_several_lines_names_its_change`
  over batch 462-2's refusal as land prints it now, then with a hold after it (still `Unnamed`, the hold alone named), then the old
  two-space attempt file (five rows, four unnamed - what the runner read): on the old reader `ONLY="attribute"` 6 passed, 1 failed (5
  rows read where 1 was wanted); after, 7 of 7. `land::tests::every_cheap_refusal_is_said_together_and_nothing_runs_long` given a hold
  of two lines, measured 2026-11-28 (`make rust-test`): on the old `land.rs` 0 passed, 1 failed; after, 1 of 1 and `ONLY="land::tests"` 24 of 24. `make builder-checks` over
  lane (92 of 92), land (227 of 227) and the shared crate (626 of 626), lint and format clean.

### T76 Approach (checklist part A)

1. **The goal, in the world.** A first pass that refuses a batch's task on a refusal of several lines ejects that task's change as
   a repair; one refusing on a hold, a lock or an owed round still stops the runner with the batch open.
2. **The constraints.** D6 step 2 (a row maps to the change it names), 461 T15's rule (a row naming no change stops, nothing
   ejected), the task's line.
3. **Where each comes from.** R: plan.md D6; T15's plan section; the task line. O: the attempt file and lane.jsonl lines of batch
   462-2, read 2026-11-28; the tick's and the plan gate's text in `tick/refusal.rs` and `plan.rs`; `cheap.rs`'s row order.
4. **Do they describe the world here?** Yes: the test's fixture is the attempt file's text, re-indented as land now prints it.
5. **The order.** Independent of T24 (halve.rs, run.rs untouched); before T29.
6. **The exits.** Green: the tests above and `make builder-checks`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** One: the task line's rule, measured against the log, did not clear the incident (rows (1) and the escape
   line name no task) - the row's boundary was the defect.
8. **The budget.** One landing.
9. **Done, measured.** The red-first counts above, 2026-11-28.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The wrong outcome: a batch whose first pass refused one task stopped the runner three times with the batch
   open, a task's repair never filed, until the coordinator intervened (batch 462-2, attempts 1-3).

**Found and left?** none - the producer's indent (`land.rs`, outside the brief's fence of attribute.rs and batch.rs, but no file of
T24's) fixed here, since the reader alone could not tell a row from its lines.

**Performance work?** no


<!-- plan-archive: archived 2026-11-28 -->
### T27 (phase 4: the gate-write guard over two trees, the clone free while the lane's tree gates - plan D10, FR-001)

- **Approach**: the fixture D10 names, over the clone and the lane's tree built as the lane has it - a worktree of the clone beside
  it (`git worktree add --detach`, its `.git` a file), its gate `make --no-print-directory done NO_CUTOFF=1` standing in it, as
  `rust/gate/crates/land/src/land/long_runs.rs`'s `run_gate` spawns it from the landing the lane runs there - in
  `rust/guard/src/guards/gate_write_hooks/tests.rs` (`the_clone_writes_while_the_lane_trees_gate_runs`) and section 5 of
  `tests/hooks/test-gate-write-hooks.sh`. Let through from the clone: a commit (`git add -A && git commit`, `git -C <clone>
  commit`), an Edit of a clone file, a `make task-add` (bare and after a `cd` into the clone). Held: a commit or an add aimed into
  the lane's tree (`git -C <lane> commit`, `cd <lane> && git add -A`), an Edit of a lane file, and a `make task-add` aimed there
  (`make -C <lane>`, `cd <lane> &&`), and one in the lane's tree itself. The commits and Edits are pins (they passed on the old
  code); the task-add aimed into the lane's tree was LET THROUGH - the guard held no make but `record-checked`, `tick` and `accept`,
  yet `task-add` writes the feature's `tasks.md` and `plan.md`, which the gate's tree check sees (measured 2026-11-27 in this tree:
  `l7r-gate.sh preflight --tree-check <snap> --would-write specs/461-landing-lane/tasks.md`, and `plan.md`, exit 1 for both, a
  `dev/measurements/` path exit 0), so it would void the lane's gate. Fixed: `task-add` joins `MAKE_WRITE` in
  `rust/guard/src/guards/gate_write_hooks.rs`, held as the others only where the walk places it in a gated tree. Red-first,
  measured 2026-11-27 (`make rust-test ONLY=` and the suite, on the old code): the unit test failed at `make -C <lane> task-add` (0
  passed, 1 failed), the suite 45 passed, 2 failed (the aimed task-add and its message). After, measured 2026-11-27 (the same runs):
  the module's 21 tests pass, the suite 47 passed, 0 failed.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the two-tree fixture | the unit test and the suite's section 5 | n/a: no map | none | n/a |
| task-add held | `MAKE_WRITE` with `task-add`, pinned by both | n/a | none | n/a |

### T27 Approach (checklist part A)

1. **The goal, in the world.** While the lane's tree gates, the coordinator writes, commits and files tasks in the clone unrefused, and nothing it aims into the lane's tree voids that gate.
2. **The constraints.** FR-001 ("the gate-write guard holds only writes to the tree being gated"), D10 (the fixture), 451 T307 part 1, T406, T430 (a write held by the tree it lands in), 451 T79 (no false refusal of `make task-add` where no gate runs).
3. **Where each comes from.** G: FR-001 as the spec words it; R: plan D10; O: the tree-check measurement above and the red runs.
4. **Do they describe the world here?** Yes: the lane's tree is the clone's sibling worktree (`git worktree list`: `<clone>-land`), and `run_gate`'s argv and cwd are what the fixture's fake gate copies; `gated()` finds it by the `make --no-print-directory done` in its command line.
5. **The order.** After T26 (its task line); lands with T75 in one hand-in.
6. **The exits.** Green: the unit test, the suite and `make builder-checks` green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `bash tests/hooks/test-gate-write-hooks.sh` with no failure and `make rust-test CRATE=rust/guard` green.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** What breaks today: a `make task-add` aimed into the lane's tree while its gate runs writes `tasks.md` and `plan.md` there and voids the gate (a full rerun); after it is held with the gate-write refusal. In the clone, and anywhere no gate runs, it still passes.

**Found and left?**
- Other make targets that write a tracked file of their tree (`task-withdraw`, `queue-add`, `gm-reviewed`) are let through aimed into a gated tree, as `task-add` was; observed 2026-11-27, method: reading `MAKE_WRITE` against the Makefile's targets that write `specs/`. Not fixed here: each needs its writes measured against the tree check first (`make append` is let through on purpose, 405 T41), and no session aims them into the lane's tree today. Filed as T80; lands before T29.

**Performance work?** no


<!-- plan-archive: archived 2026-11-28 -->
### T38 (T34's builder, 2026-11-27: the first pass's in-process claims calls never see the hand-in base; T40 built here)

- **Approach**: built in pool tree `diagram-backlog-t271` on main's 13ca98165b. The in-process claims calls take the base as an argument,
  and at a hand-in the owed-with-no-flight refusal is scoped to the builder's own claims.
  - **The door** (`land` `cheap.rs` `Land::claims`): every in-process claims call (the rekey, the carry, the known drifts, the report)
    goes through it. It now passes `--delta-base=<base>`: the hand-in base at hand-in, an empty value at a landing.
  - **The flag** (`claims` `claims.rs` `split_top`): a new top-level `--delta-base=`, `=` form only, so an empty value counts as a
    value. Given, it runs the command inside `l7r_gate_core::delta_base::with`.
  - **The reader** (`core` `delta_base.rs`): `with` exists in every build now, not only in test builds. A base given on the thread
    wins over the process's `L7R_DELTA_BASE`, and an empty one given reads as no base. So a stray export never narrows an in-process
    call at a landing. `with` restores the outer base after it. A test build still reads no process variable.
  - **The sites that did not read the base**, now reading `delta_base::named` through `carry::delta_paths` (the working tree
    against the base, plus untracked files; else the merge base, as before):
    - `carry.rs` `touches_engine`, which picks the carry's target. From the merge base, another task's staged engine code sent a
      builder's carries into its own feature rather than 405.
    - `report.rs` `delta_form_problems`.
  - **The task line's pointer, made precise**: report.rs 91 is `delta_form_problems`. The claims gate's child process calls it, not
    the in-process `report`. That `report()` reads no base, and `open_claims_refusal` already scopes it by `delta_names()`, which
    reads the hand-in base. At hand-in, `origin/main...HEAD` named every staged batch's files and none of the builder's uncommitted
    ones, so a form problem the builder wrote passed and another task's refused (observed 2026-11-27, method: reading `gate_cmd` and
    the fixture below). Fixed here.
  - **T40, the owed claims at hand-in** (new `claims/hand_in.rs`, called by `carry.rs` `classified`): applies spec-fidelity's MODE 1
    ruling of 2026-11-27 (LEGITIMATE, three bounds). It applies only where `delta_base::named` gives a base, never on `mb`'s merge-base
    fallback. Each owed (key, why) is compared with the base tree that `classified` already extracts (its rows by `index::rows_of`).
    - A claim counts as the landing's only if the base holds a row under the same key that matches the row now on everything an owed
      reason reads: code, normalized claim text, research fingerprint (cited pages, followed), the unit's constant reads, its
      siblings and its index row. For a DRAWN reason, the Mode A engine must match too.
    - Anything else is the builder's, including a claim with no base row (added or moved). This is bound 1. Where in doubt, it refuses.
    - The landing's claims go to the pre-existing warnings as `owed below the hand-in base, the landing's to ask (461 T40; <why>): <key>`.
      The line never contains `owed (`, which `claims_wait::claims_cure` and the first pass's `lane_s` read as the builder's to cure.
    - `owed()` itself, `owed_keys` (`ports::Before`), introduced findings, form problems and carries are unchanged (bound 3). A
      landing gives an empty base, so it asks every owed claim. A base that names no commit gives None, so nothing is scoped (bound 2).
    - A scoped pass is never stored for the landing to skip on: `push-gate pass claims` stores none while a judged path is
      uncommitted, and at a phase-1 hand-in every path the gate judges is (observed 2026-11-27, method: reading `cohort`
      `push.rs` `record_pass`).
  - T40's work was built here - the hand-in's owed-with-no-flight refusal scoped to the claims the builder's delta touches, adds or moves (`claims/hand_in.rs`, `carry.rs` `classified`); T38 landed without T40, which is decided in its own section (a pin of bound 1, field by field).
  - **Red first** (observed 2026-11-27, method: `make rust-test CRATE=<crate> ONLY=<module>` with each line below broken in turn and
    restored, by `t38-mutate.py` in the scratchpad):

    | line broken | crate, ONLY | passed, failed | red |
    |---|---|---|---|
    | `classified` not scoping at a hand-in | claims, `claims::hand_in` | 2, 1 | at_a_hand_in_only_the_claims_its_work_touches_are_refused_owed |
    | the flag parsed but not given | claims, same | 2, 1 | the same |
    | `touches_engine` reading the merge base only | claims, same | 2, 1 | at_a_hand_in_the_engine_and_the_form_problems_are_the_work_s |
    | `delta_form_problems` reading `origin/main...HEAD` | claims, same | 2, 1 | the same |
    | `Land::claims` giving an empty base at hand-in | land, `land::cheap::tests::hand_in` | 6, 1 | the_checks_that_read_their_own_delta_are_handed_the_hand_in_base |
    | `with` not restoring the outer base | core, `delta_base` | 0, 1 | a_named_commit_is_the_base_and_anything_else_is_none |

    - The fixtures commit another task's staged batch above `origin/main` (`Thing.m`'s code changed, so its claim is owed), make that
      commit the base, and leave the work uncommitted (`reach`'s code changed).
    - At hand-in only `reach` is refused owed, and `Thing.m` is said as the landing's. With no base, an empty one or `no-such-rev`,
      both are refused.
    - Two assertions also hold on the old code, which refused everything, so they were not run red: bound 1's test (the work touches
      `Thing.m` again and adds `helper`'s claim, and all three are refused) and the landing leg.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the hand-in base given to the in-process claims calls, and the owed claims scoped to the work at hand-in | n/a - no map | n/a | none | n/a |

### T40 (T34's builder, 2026-11-27: the claims gate's owed-with-no-flight refusal reads no base at hand-in; spec-fidelity's MODE 1 ruling, three bounds)

- **Approach**: in pool tree `diagram-backlog-t269` on main's 674dae31f3.
  - **Built in T38, already landed** (4e068dafa8, ticked in 3ad56a644d): `claims/hand_in.rs` `split` and `kept`, called by
    `carry.rs` `classified` only where `delta_base::named` gives a base; the landing's claims said as `owed below the hand-in base,
    the landing's to ask (461 T40; <why>)`, never as `owed (`. T38's section named it built there, but T38 landed without T40, so
    T40's box stayed open. Nothing of the mechanism is rebuilt here. Its line in T38's section is restated as a pointer, since this
    section now decides T40 on its own (the tick's refusal of a filled section built inside another names that route).
  - **`scripts/gates/claims-gate.sh` unchanged** (observed 2026-11-27, method: reading it, `core` `delta_base.rs` and `land`
    `cheap.rs`): the script runs `l7r-gate claims --root "$ROOT" gate`, a child that reads `L7R_DELTA_BASE` from its environment
    (`delta_base::named`, outside a test build), which `gate_refusals` hands it - the hand-in base at hand-in, empty at a landing.
  - **What was left: bound 1 was pinned for the code alone.** A mutation sweep over `kept` (observed 2026-11-27, method: each conjunct deleted in turn, then
    restored, by `t40-mutate.sh` in the scratchpad; `make rust-test CRATE=rust/gate/crates/claims ONLY="claims::hand_in"`): the code
    conjunct, the engine conjunct and the no-base-row arm each turned a T38 test red, but deleting the claim-text, research, constant
    reads, siblings or index-row conjunct left all 4 tests green - a hand-in whose work rewrote an owed claim's text or moved its cited
    page would have excused it as the landing's with nothing failing. Bound 1 names the claim text and the cited research page.
  - **The pin** (`claims/hand_in/tests.rs`,
    `a_claim_the_work_moves_in_any_one_thing_an_owed_reason_reads_is_the_builder_s`): one base row and its index row; a row now that
    differs in exactly one of code, claim text, research, constant reads, the unit's other claims, or its index row is split the
    builder's; the identical row the landing's. After: every one of the 8 mutants red (code 3 failed; claim, research, reads,
    siblings, index 1 failed each, the new test; engine 1; no-base row 1), restored 5 passed, 0 failed.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| bound 1 pinned field by field at hand-in | n/a - no map | n/a | none | n/a |

### T40 Approach (checklist part A)

1. **The goal, in the world.** At a hand-in, an owed claim the builder's work touches in anything an owed reason reads refuses; one
   only other staged work left owed is said as the landing's; a landing asks every owed claim.
2. **The constraints.** spec-fidelity's MODE 1 ruling of 2026-11-27 and its three bounds (the task line), FR-002, FR-008, D3, D4.
3. **Where each comes from.** G: FR-002's request (spec.md); R: the ruling's bounds, T34's and T38's sections; O: the mutation sweep.
4. **Do they describe the world here?** Yes: T38's end-to-end fixtures stand as a hand-in tree of the first phase does; the new test drives
   `split` itself, the one place the first bound is decided.
5. **The order.** After T38 (landed), before T08 (landed, built on T38's code).
6. **The exits.** Green: the claims crate's tests and `make builder-checks`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The sweep above, every mutant red; `make builder-checks CRATE="rust/gate/crates/claims rust/gate/crates/measure"` green: tests, lint and format clean on both, the claims crate 211 passed, 0 failed (observed 2026-11-27, method: that command, its log).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** none - a test only; the mechanism already holds every bound, now each conjunct pinned.

**Found and left?** none.

**Performance work?** no.

<!-- plan-archive: T41 to T37 moved to plan-done.md, 2026-11-27 (feature 375 FR-044) -->
<!-- plan-archive: T42 to T34 moved to plan-done.md, 2026-11-27 (feature 375 FR-044) -->

<!-- plan-archive: T43 to T08 moved to plan-done.md, 2026-11-27 (feature 375 FR-044) -->
<!-- plan-archive: T44 to T43 moved to plan-done.md, 2026-11-27 (feature 375 FR-044) -->
<!-- plan-archive: T45 to T13 moved to plan-done.md, 2026-11-27 (feature 375 FR-044) -->
<!-- plan-archive: T46 to T13 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T11 to T22 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T56 to T20 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
### T38 Approach (checklist part A)

1. **The goal, in the world.** At hand-in the claims checks judge the builder's own work. The in-process carry, the known drifts and
   the form problems read the hand-in base, and an owed claim refuses only where the work touches, adds or moves it.
2. **The constraints.** FR-002 (a builder's tree meets the refusals the builder can cure), FR-008 (a landing asks every owed claim),
   D3, D4, T34's reader, and spec-fidelity's MODE 1 ruling of 2026-11-27 with its three bounds. Constitution XIII: with no base given,
   every call reads as before.
3. **Where each comes from.** G: the GM's request behind FR-002 (spec.md). R: the ruling's bounds (T40's line), T34's section. O: the
   red-first table.
4. **Do they describe the world here?** Yes: each fixture stands as a phase-1 hand-in tree does, with a staged commit above origin/main
   as the base and the work uncommitted on it.
5. **The order.** After T34, before T08, which wires the hand-in mode into `hand_in.rs`.
6. **The exits.** Green: the tests and `make builder-checks` of core, claims and land. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The red-first table above. `make builder-checks CRATE="rust/gate/crates/core rust/gate/crates/claims
   rust/gate/crates/land"` green, 2026-11-27 (core 86, claims 206, land 192 tests). Core is checked because `delta_base.rs` changed.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Only a hand-in that names a base changes. It refuses fewer owed claims (other staged work's) and its own form
   problems in place of other tasks'. With no base, or an empty one as at every landing and push, nothing changes.

**Found and left?** none. The push table's other delta-scoped rows are T37's.

**Performance work?** no. The scoping costs one `rows_of` over the base tree, and only at a hand-in with something owed. It was not
timed: the base tree was already extracted, and the fixtures' gate calls stay inside the crate's test time.


<!-- plan-archive: archived 2026-11-28 -->
### T84 (the round arbiter's ruling of red-gate@2026-11-28T03:47:58Z, tripped by 461 T74/T63's landing, was filed in 462's arbiter.jsonl and charged 462 T22 a part B)

- **Approach**: the cause, read 2026-11-28 from the code and the clone's files: the tripwire (`tree`'s `state::second_red_gate`) wrote an owed row naming no feature; `arbiter`'s `home::resolve` found no feature in the trigger's words or row and fell to the active one, which in the round-arbiter subagent's own shell (no `SPECIFY_FEATURE` export) is the clone's `.specify/feature.json` - `specs/462-efficiency-backlog`; and the part B charge (`plan`'s `approach::ruled`, through `flight`) reads only `.specify/feature.json` and its active task, so it charged 462 T22. Three edits, one mechanism: `make land` tells its gate the landing (`L7R_GATE_FEATURE`, `L7R_GATE_TASKS` on `long_runs::run_gate`'s `make done`); the tripwire writes them into the row as `home` and `tasks` (the feature only where `specs/<it>` is a directory; else `SPECIFY_FEATURE`, the shell's export, for a by-hand gate); `home::resolve` reads `home` after the row's `feature`, the ruling row keeps `tasks`, and `plan::approach_ruled_for` charges part B in that feature to those tasks still open and not built inside another's - nothing where all have landed - never the pointer's active task. A row naming no tasks is charged as before.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| tripwire row | `state::tests::a_second_red_gate_names_the_landing_it_tripped` (red: 8 compile errors, no `feature`/`tasks` on `Run`) | n/a | none | none |
| land tells the gate | `land::tests::the_gate_is_told_the_landing_it_runs_for` (red: the gate saw `"|"`, wanted `"449-x|T1"`) | n/a | none | none |
| ruling filed and part B | `arbiter::tests::home::a_red_gate_ruling_is_filed_under_the_landing_that_tripped_it` (red: "recorded in 999-x's arbiter.jsonl", the pointer's feature), `plan::approach::tests::a_red_gate_ruling_for_a_landing_owes_its_open_tasks_alone` | n/a | none | none |

### T84 Approach (checklist part A)

1. **The goal, in the world.** A red gate's ruling lands in the arbiter log of the feature whose landing tripped it, and its part B is owed by that landing's open tasks, so no unrelated waiting task is held at its tick.
2. **The constraints.** T84's line ("file a red-gate ruling under the feature of the landing that tripped it"); 451 T179 (a trigger's feature resolved once, bundle and ruling alike - the bundle's `home::resolve` fallback reads the same row); 451 T472 (one part B section for the batch); a red gate still holds every gate of its tree (`shared::checks::arbiter`'s `mine` scopes rows by `feature`, so the landing is written as `home`, never `feature`).
3. **Where each comes from.** O: `specs/462-efficiency-backlog/arbiter.jsonl`'s row for the trigger; the clone's `.git/approach-owed.json` row `{462-efficiency-backlog, T22, part B, 2026-11-28T03:51:25Z}`; the clone's `.specify/feature.json` naming 462; `land.rs` exporting `SPECIFY_FEATURE` only at the ticks, after the gate phase.
4. **Do they describe the world here?** Yes: the arbiter test reproduces the misfiling on the old code ("recorded in 999-x's", the pointer's feature) with the landing's row in hand.
5. **The order.** Tripwire and land first (the row must name the landing), then the arbiter's resolve and part B.
6. **The exits.** Green: the four tests pass on the four crates and `make builder-checks` is clean (measured 2026-11-28, `make builder-checks`). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/tree rust/gate/crates/land rust/gate/crates/arbiter rust/gate/crates/plan"`: test, lint and format clean on 4 crates (2026-11-28).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** `arbiter.rs` passed the 1,000-line bar (1,020, measured 2026-11-28, `wc -l`): its verbs' command lines moved whole to `arbiter/commands.rs` (735 and 294 lines, measured 2026-11-28, `wc -l`), indexed in `rust/gate/CLAUDE.md`.
12. **Before any fix.** A session would see a red gate's ruling in the wrong feature's log and an unrelated task refused at its tick for a part B it never tripped (462 T22).

**Found and left?**
- The misfiled ruling itself is left where it was committed (55c7bd6da6), and 462 T22's owing stays in the clone's `.git/approach-owed.json`: no command withdraws an owing a misfiled ruling charged, and 462's plan is not edited by hand. Not fixed here: a new command, its own builder. Filed as T87; lands before 462 T22 (whose tick that owing holds).

**Performance work?** no.


<!-- plan-archive: archived 2026-11-28 -->
### T81 (US6, FR-011, SC-007: the GM 2026-11-28, "our scheduler probably needs some tool-based enforcement of these kinds of prioritizations"; the case: 462 disk tasks handed builders while 461's phase 3 tasks stood ready)

- **Approach**: part 1 of US6 - the policy's record and its one reader, no handout path rewired (T82 does that). The record
  `dev/builder-policy.txt` (new): one line each, `#` comments, every line carrying `note=<the GM's words, dated>`; lines `class
  perf|bugfix|none`, `<key> all`, `<key> floor <n>` (n >= 1), `<key> share`. The committed record is `class perf` (the GM
  2026-11-20) and `class bugfix` (the GM 2026-11-28) and no feature line - the default; the GM's word sets any `all` or `floor`.
  The reader `rust/guard/shared/src/builder_queue/policy.rs` (new; tests `policy/tests.rs`): `parse` (each bad line named
  `dev/builder-policy.txt line <n>: <why>: <line>`), `read` (absent or malformed: the default ranks, `why` says so), `bugfix`
  (the `[bugfix]` tag among the bracketed tags after the id, read as `set_down_hooks`' `PERF_TAG` reads `[perf]`), `rank` (pure,
  best first, each `Ranked` with its `why` for T82's refusal and T83's replay), `gather` (the boards' free READY entries, the
  lane's ready repairs, the unlisted tasks) and `ranked(clone, prefer)`, THE ONE READER - pool, every queue's board, done refs,
  repairs (`repairs::offer(..).ready`), T313's unlisted performance tasks (`builder_queue::unlisted`), the active features' open
  bugfixes (`set_down_hooks::open_bugfix`, new), the Makefile's targets,
  the record. `builder_queue::Next` gains `free` (every READY entry overlapping nothing in flight, in queue order); `next`,
  `offer`, `idle` and `repairs::first` are unchanged. `make task-add BUGFIX=1` (Makefile, its help line and
  docs/make-targets.html; `task_add.rs --bugfix`) prefixes the title `[bugfix] ` unless the tag stands. `rust/guard/CLAUDE.md`'s
  `shared/` row names `builder_queue::policy`; the record is in `rust/guard/shared/Cargo.toml`'s `reads`, so its edit re-runs the
  test that it parses.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: guard and gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **The rank, the first difference deciding**: (1) the class, in the record's order of class lines (none after every class);
   (2) the feature's form: a floor not met 0, `all` 1, `share` 2, a floor met 3; (3) the caller's own feature (`prefer`);
   (4) the feature key's name order; (5) within a feature, its repair, then its queue's lines in order, then its unlisted tasks
   in `tasks.md`'s order. Label: FR-011's words for (1), (3)-(5); (2) by Decision 2.
2. **A floor not yet met ranks ABOVE `all`.** The GM's "always gets 1 builder so that it is able to move forward" is a
   guarantee an `all` feature would starve if it ranked below; the record is silent where both forms stand at once. Met, the
   floor's feature takes only an uncontended tree ("only fills the available builders if there is no contention"). Label: a
   decision where the GM's words are silent, the guarantee read as the stronger; a knob only by reordering one `match`.
3. **The classes outrank every form**: "priority over everything else regardless of what feature they are attached to"
   (2026-11-28). Label: the GM's words.
4. **The record refuses a line with no `note=`**: FR-011, "one record the GM's words set" and "a change the GM directs changes
   the record, never an escape". A malformed record ranks as the default and says every bad line, never an order nobody wrote.
   Label: FR-011's words; the default-on-error the easier route.
5. **A record with no class line keeps the default's two** (perf, then bugfix), so a line giving one feature `all` never
   silently drops performance-first (451 FR-013); `class none`, alone among class lines, ranks no class. Label: the easier route,
   holding the standing rule.
6. **`LANE_REPAIR_FIRST` is not read**: FR-011 says no words of the GM's set it. By FR-011 a repair ranks by its own task's class
   and feature, below the classes. A repair is classed by its own tasks' boxes and ranks first within its feature, as that
   feature's oldest built work. T82 retires the knob when it rewires `idle` and the gate. Label: FR-011's words; first-within the
   easier route.
7. **`#! order=queue` (462 T549) needs no reading**: T549's done commit 1136054db4 was ejected by the lane (repair r1,
   `unplaced`, 2026-11-28T02:54Z) and is not in this tree; a queue's own order is step 5 for every queue, always below the
   classes (FR-011). The header line in 462's queue parses as a comment. Label: FR-011's words. The ejected rule is T91's.
8. **UNLISTED WORK is named with its `make queue-add`**: on 2026-11-28 461's phase 3 tasks had no queue lines (461's queue.txt
   lists T09-T13 only; the pool log's 461 takes T63-T84 name tasks with no line), so a reader of queue entries alone could not
   name the case's own pick. The reader names as `Source::Unlisted` every open box of an `all` feature or a floor-not-met
   feature that no queue line names, no held tree holds and no done ref keeps, its command `make queue-add F= T= KIND=fix|build-half`
   (the kind by `builder_brief::mechanism`); and, of ANY active feature, its unlisted CLASS tasks - T313's performance ones and
   the open `[bugfix]` ones (`set_down_hooks::open_bugfix`, the walk `open_performance` takes, the two now one `open_where`), each
   ranked in its class: the GM gave both classes one priority "regardless of what feature they are attached to", and a bugfix
   filed by `make task-add BUGFIX=1` starts with no queue line. A queue
   that cannot be parsed hides its feature's tasks from the unlisted walk, as `listed_in` does. Label: the easier route that
   names the case's pick, and the GM's words for the classes; FR-011 is silent on unqueued work. Round 1 of the review blocked on
   leaving the unlisted bugfix of a `share` feature unnamed; it is named now.
9. **One ordering change from today**: within the performance class a listed performance entry ranks before an unlisted
   performance task of the same feature (the Stop block names the unlisted one first today). Label: the easier route, one
   ranking with step 5; no pick crosses a class or a feature.

- Red first (2026-11-27, the build half): the policy tests against a stub of today's `offer` (every form `share`, no bugfix
  class): 6 passed, 3 failed (`the_2026_11_28_case_a_feature_given_every_builder_is_picked_over_the_caller_s_queue`,
  `the_one_reader_ranks_the_clone_s_work_by_its_record`, `a_floor_not_met_names_its_unlisted_tasks_and_a_mechanism_is_listed_build_half`);
  after, 11 of 11. `task_add`'s `bugfix_1_tags_the_box_the_policy_reads_as_a_process_bugfix` was written with the code, not run
  red. The closing half's `bugfix` fix (Found and left, below) adds five cases to
  `the_bugfix_tag_is_read_among_the_tags_after_the_id_and_never_from_the_title`; the first fails on the build half's split
  (observed 2026-11-27, method: reading the old `split` against the case). The unlisted bugfix walk (Decision 8) moved
  `the_one_reader_ranks_the_clone_s_work_by_its_record`'s record-absent and unreadable-queue expectations and added its set-down
  case; not run red.

### T81 Approach (checklist part A)

1. **The goal, in the world.** A free builder goes to the work the GM's stated priorities rank first, computed by one function
   from one record, so the session need not remember the rule (US6).
2. **The constraints.** FR-011 (the three forms, the two classes and their membership, the rules it replaces, the refusal and
   its escape - the last two T82's), SC-007, 451 FR-013 (performance's membership), constitution XIV (a bugfix is a defect's fix).
3. **Where each comes from.** G: the GM 2026-11-28 (request.md's last section), 2026-11-20 (performance first). R: spec.md US6,
   FR-011, SC-007. O: the pool log of 2026-11-28 (461's phase 3 takes naming tasks with no queue line); the red-first counts.
4. **Do they describe the world here?** On fixtures: a scratch clone with 461 and 462 queues, a pool registry, a done ref, a
   lane repair and the record, measured 2026-11-27 (the policy tests' fixtures, `world` in `policy/tests.rs`). The real 2026-11-28 log is replayed by T83.
5. **The order.** After T16 (repairs), T313's `unlisted`; before T82 (the handout paths onto `ranked`), T83 (the replay); T91
   and T94 before T82.
6. **The exits.** Green: the first tier over the crates reading `builder_queue` (four, observed 2026-11-27, method: the brief's CHECKS line). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** One: the case's pick had no queue line at all (Decision 8), found by reading 461's queue against the
   pool log.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks` green over `rust/guard/shared rust/guard rust/gate/crates/task rust/gate/crates/lane`; the
   batch gate's coverage is the lane's (FR-004, FR-008), not this exit's.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The builders' handout: once T82 wires it, a free tree goes to the feature the record gives `all` or a
   floor, and to performance and bugfix work of any feature first, where today the caller's own queue or name order decides.

**Found and left?**
- `bugfix` split the tags on single spaces, so a bracketed tag holding a space before `[bugfix]` (`[waits: T80] [bugfix] ...`,
  which `PERF_TAG` reads whole) ended the scan and the task lost its class. Fixed here: the tags read as `PERF_TAG` reads them,
  pinned by five new cases; observed 2026-11-27, method: reading `bugfix` beside `set_down_hooks`' `PERF_TAG`.
- The reader names an unlisted task that cannot start: `unlisted_of` skips no task that waits (`(waits: ...)`, `after T<n>` open,
  another's `lands before`) or that a GM-question ruling holds or parks, where `next_performance_in` skips all four - once the
  handout paths read `ranked`, an `all` feature's pick could be such a task. Not fixed here: `waits` is `set_down_hooks`'
  private reading over its landings log, a share of its own, and no path reads `ranked` until T82. Filed as T94; lands before T82.
- 462 T549's ejected `#! order=queue` rule (repair r1) is still offered as READY work. Not fixed here: it is the lane's repair
  of another feature's change, the session's to withdraw or rebuild. Filed as T91; lands before T82.

**Performance work?** no - it ranks the builders' work; it makes nothing faster.


<!-- plan-archive: archived 2026-11-28 -->
### T93 (T76's done commit predated T63's `all` field on World, so its carried test did not compile)

- **Approach**: one line, already on main as 33dde3d59d ("461 T93: T76's open-batch test builds World with T63's `all` field (the carry's join)"), made by the session at the bootstrap landing of 2026-11-28: `rust/gate/crates/lane/src/batch/tests.rs`'s open-batch test builds `l7r_shared::lane_log::World` with `all: &all`, the field HEAD's `World` requires since T63; T76/T26's done commit (refs/l7r/done/461-T76, 1a729b9a7a) was written before T63 and built the literal without it, so the lane crate's tests failed to compile once it was carried. Checked 2026-11-28: 33dde3d59d is an ancestor of this tree's HEAD (`git merge-base --is-ancestor`), its stat one insertion in that file, and the literal holds `all: &all` at line 150. No decision beyond the join; this section records it so the box ticks.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T93 Approach (checklist part A)

1. **The goal, in the world.** The lane crate's tests compile and pass with T76's test carried beside T63's World.
2. **The constraints.** T63's `World` (its required `all` field); T76's test unchanged otherwise.
3. **Where each comes from.** O: the compile failure at the carry, 2026-11-28; O: 33dde3d59d.
4. **Do they describe the world here?** Yes: the commit is on main and in this tree's history.
5. **The order.** After T63 and T76; landed at the bootstrap landing of 2026-11-28.
6. **The exits.** Green: the lane crate's tests compile and pass at HEAD. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing (already made).
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/lane"` green at this tree's HEAD, which holds 33dde3d59d.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A wrong outcome: the batch gate red on a compile failure.

**Found and left?** none.

**Performance work?** no.

<!-- plan-archive: archived 2026-11-28 -->
### T86 (batch 462-3's coverage red ejected its whole batch unplaced, where the gate's output named files one change alone touched)

- **Approach**: `rust/gate/crates/lane/src/attribute.rs`'s `reds` reads, from the attempt's output, each cover-step line `<path> - lines no test reaches: <lines>` (written by `rustc.rs`'s `cover_ran`) as one unit a file, `<file> cover-run`, the path taken from the lane tree's root (its raw or canonical form; a path outside it kept whole), and `touches` names every change whose delta holds that exact path; `attribute`'s verdict is unchanged (one change a unit, else unplaced and halved, 461 T24). What was found, measured 2026-11-28 from the clone's `.git/l7r-lane/lane.jsonl` and `l7r-events/*.jsonl`: the task line's reading ("attribute.rs read the cover-run lines by crate") is not what happened - batch 462-3's `run` line is `"red":[]` and its `attribute` line `"how":"none"`, because both crates' `cover-run` Phase lines in the attempt's span (`rust/gate/crates/plan` 04:14:36Z, `rust/guard/shared` 04:14:44Z) are `code` 0: a coverage gap is the cover step's verdict printed to the output, not a red Phase line, so the record held no unit at all and the six changes were ejected `unplaced` as repair r3. The four files (`rust/gate/crates/plan/src/plan/split.rs`, `split/tests.rs`, `rust/guard/shared/src/speckit/archive/report.rs`, `report/tests.rs`) are touched by 1505e57eeb (462 T545/T555) alone of the six, observed 2026-11-28, method: `git show --name-only` on each sha of the `batch` line; two changes touch `rust/gate/crates/plan` and two `rust/guard/shared`, so a crate-level reading would still have been unplaced. Red-first, measured 2026-11-28 (`make rust-test CRATE=rust/gate/crates/lane ONLY="attribute::tests"`): the test `a_line_no_test_reaches_names_the_change_that_touches_its_file` (in `attribute/tests.rs`, the log's four lines verbatim under `/diagram/.clones/diagram-backlog-land`, the two `code` 0 Phase lines, the six changes' files) read 0 units of 4 on the old code (7 of 8 attribute tests passing, it failing); on the new, 4 units, all placed on change 1. Its other cases: a file two changes touch, or none, stays unplaced for the halving; a file unit beside a red `lint` line places each on its own change; a path outside the tree names only that whole path. The unit form is written in the module doc, `data-model.md`'s `units` paragraph and `rust/gate/CLAUDE.md`'s lane row.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T86 Approach (checklist part A)

1. **The goal, in the world.** A batch whose gate goes red only on lines no test reaches ejects the one change whose delta holds those files and lands the rest, instead of ejecting the batch.
2. **The constraints.** 461 plan D6 step 2 (a red placed by the gate's own record), data-model.md's `units` form, T24's halving for what the record cannot place.
3. **Where each comes from.** O: `l7r-lane/lane.jsonl`'s 462-3 lines and the event log's `cover-run` Phase lines, 2026-11-28; O: `l7r-lane/attempts/462-3-1.log` lines 174-181; R: `rustc.rs`'s `cover_ran`, the line's writer.
4. **Do they describe the world here?** Yes: the test is built from that attempt's own lines and changes, and read 0 units before the fix, 4 placed after, measured 2026-11-28 (`make rust-test CRATE=rust/gate/crates/lane ONLY="attribute::tests"` on the old code and the new).
5. **The order.** After T24 and T76 (on main, read at this base); before 461 T23.
6. **The exits.** Green: the lane crate's tests and coverage green with the new test. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The red-first test passes: batch 462-3's output places its four units on 1505e57eeb alone.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A wrong outcome: five innocent changes were ejected and needed repairs for one change's coverage gap.

**Found and left?** none.

**Performance work?** no: a defect of the lane's attribution (innocent changes ejected), not a speed task.

<!-- plan-archive: archived 2026-11-28 -->
### T24 (D6 step 3 and 5, its table; US4, FR-004: phase 3's halving in place of phase 2's whole-batch ejection - the real batch 462-1, 2026-11-28, ejected all three of T550, T301 and T549 as `unplaced`)

- **Approach**: `rust/gate/crates/lane/src/halve.rs` (new, pure, over the changes' indices) answers which set a red batch runs next and what each result means; `runner/run.rs`'s `run_batch` keeps ONE loop - a `Run` (the changes left, those landed, the halving under way) whose `next_set` asks the halving (its ejections made on the way, through `file_groups`, the tripwire's check included) or else takes every change left, each set then carried, gated and pushed by the existing `carry`, `land`, `Pushed` and `PushFailed` arms. A first red the record cannot place (`Verdict::Unplaced`: no unit read, a unit naming no change, or a unit - a Phase line or a first-pass row - naming several) writes its `attribute` line (`how` `none`, every change that ran) and starts the halving; a red inside the halving is recorded, not read again. The ejection code (`integrate`, `eject`, `file_groups`, `trip`) moved to `runner/run/eject.rs`: `run.rs` reached 1,001 lines, measured 2026-11-27 (`wc -l`, the file-scale bar's check). Measured 2026-11-27: red first, `make rust-test CRATE=rust/gate/crates/lane ONLY="runner::run::tests::halving runner::run::tests::a_red_the_record_cannot_place"` on the old code: 0 passed, 4 failed (each batch ejected whole as `unplaced` after one run: `["T01 T02 T03 T04"]`); after, the crate 99 of 99 and `make builder-checks CRATE="rust/gate/crates/lane"` clean. The runs counted by the end-to-end tests (after the batch's first red run, against ceil(log2 n) + 1): n = 4, bad B: 3 ([A B] red, [A], [C D]; B `inferred`); bad D: 2; bad C: 3 (C `red`, [D]); n = 6, bad C: 4 ([A B C] red, [A], [B], [D E F]; C `inferred`); bad F: 3 - D6's table row by row. The pure test drives every single bad change of n = 1 to 8 within the bound.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **The first half is the first `len / 2`** of a set (`[A B C]` runs `[A]`, then `[B]`). Label: D6's table, literal (its 4-run row for n = 6, bad C).
2. **A second half whose first half ran green inside a red parent is red without a run** and is halved in turn; one whose first half ran red is untested and runs. Label: D6's table, literal.
3. **The rest runs as one**: untested sets standing together at the front run as one set (after a `red` ejection, the ejected change's untested sibling and the untested other half). Label: D6 step 2's "it is ejected and the rest runs again"; WHY: without it n = 4 with A bad took 4 runs and n = 6 with B bad took 5, past US4's bound, observed 2026-11-27, method: the rules traced by hand without the merge (the bound held since by `halve::tests::every_single_bad_change_of_n_1_to_8_is_found_within_the_bound`).
4. **The inferred single is ejected only once everything else has landed or been ejected** (`why` `inferred`, its repair's `attempt` the red run its inference rests on, so the tripwire's ask names that file). Two such singles (two bad changes; the plan says "the one left") are each ejected `inferred`, in hand-in order, at the end. Label: D6's "the one left after every other change landed green"; the two-singles case the easier route.
5. **A one-change batch red the record cannot place is ejected `red` with no further run**: its first run was its own. Label: data-model.md's pin rule ("ejected after its own one-change red run is `red`").
6. **The halving runs over every change that ran, not D6 step 2's candidates alone** (a red unit naming several changes is still `Unplaced`). Label: the algorithmically easier route, correct and at most a run or so slower; a lone candidate run red beside riders is no one-change run, so the narrowing needs a rider pin rule first. Not fixed here: the narrowing is a new rule needing its own pin reading. Filed as T78; lands before T27.
7. **A first-pass refusal is read as any red unit** (round 1's objection 7a and 7c). A row naming several changes (`T13, T14: ...`) is `Unplaced` and HALVED over every change that ran, as Decision 6 halves - each halved set's run takes the first pass again, so a named change refused wherever it runs is ejected `red` after its own one-change run and the innocent ones land; T15 Decision 6's one `unplaced` entry over the named changes (a phase-2 ruling, made before any halving) is retired, and the narrowing to the named changes joins T78. A row naming ONE change is placed (`red`), D6's one-candidate path. A row naming NO change of the batch (a hold, a lock, an owed round of no task of it) still stops the runner with the batch open, nothing ejected, as T15's plan review round 1 ruled: it is no change's fault, and a halving would meet the same refusal in every half and eject every change one by one, the innocent ejection that ruling refused; the next `make lane-start` resumes the batch once the hold clears. Label: D6 step 2 read literally for the first two, the T15 ruling kept for the third with its reason. Pinned by `runner::run::tests::a_first_pass_row_naming_two_changes_is_halved_each_ejected_alone_and_the_rest_lands` (T01 and T02 each refused wherever it runs: both ejected `red`, two entries, T03 landed, measured 2026-11-27 (`make builder-checks`, the crate 99 of 99)) and, unchanged, `a_first_pass_refusal_naming_no_change_ejects_nothing_and_one_naming_a_task_ejects_its_change`.
8. **`LANE_RETRY` = 0 is handed into the halving** (`Halving::new(.., retry)`): a red set runs again that many times before it is read red; tested at 1 (a flake then lands whole) and at 0 (the flake costs an innocent change's `inferred` ejection, the cost D6 step 5 accepts). Label: GUESS knob, D6 step 5.
9. **A halving's green set whose push fails** runs again once (the halving asks the same set again, its result not recorded); a second failure is the batch's `integrate` entry over that set, as T19 ruled, and the changes the halving had not yet run stay unlanded and unejected - `waiting` for the next batch (`log::state`). Label: the easier route.
10. **A runner killed mid-halving resumes what is left as one attempt** (`runner::remaining`), so the halving starts again from that red. Label: the easier route; no halving state is kept in the log.
11. **No `attribute` line inside a halving**: each set's own `run` line names its red units; the halving's ejections are their own repair entries, `units` the red run's units. Label: the easier route; data-model.md's `attribute` row ("a red is read") is the first red's.

### T25 (phase 3: a carry conflict becomes a repair entry - the lane stopped twice on carry conflicts on 2026-11-28, batch 461-1 at 461 T71 and batch 462-1 at T549's ledger, each needing the coordinator by hand; REBUILT 2026-11-28 on T24's halving, the first build 54f0c0b43f having conflicted with T24's rewrite of run.rs)

- **Approach**: `rust/gate/crates/lane/src/runner/run.rs` and `run/eject.rs`. `carry()` now returns the changes it carried. Where one change's `make carry COMMIT=` stops with unmerged paths (`git diff --name-only --diff-filter=U` in the lane's tree), the tree is put back where that carry found it - `git cherry-pick --abort`, then `git reset -q --hard <the HEAD read before that carry>` - BEFORE any line is written, and `conflicted()` (new, in `eject.rs` beside the other ejections) files the change as ONE repair entry (kind `integrate`, `why` `conflict`, `units` the conflicting files, `ejected` its sha, `attempt` the carry's own stdout and stderr kept as `l7r-lane/attempts/<batch>-carry-<sha10>.log`), then its `eject` line (`why` `conflict`) and one `owed` line (`lane: batch <b>'s carry of <sha> stopped in conflict - <feature> <tasks> ejected as repair <r> (integrate, conflict: <files>) - make builder-next hands it to a fresh builder; the rest of the batch goes on: <file>`); the next change is carried. A change's carry that fails with NO unmerged path is ejected the same way, `why` `carry`, `units` the carry's own `carry:` and `land:` lines (Decision 4, round 2); only a carry on the lane's own tree - exit -1, or the carry's `carry: refused - nothing carried` (`CARRY_REFUSED`) - still stops the runner. The set's one `carry` line follows, code 0, its `conflict` every ejected change's files. In `run_batch` (T24's `Run` loop) the attempt's `todo` is rebound to the carried survivors, so `land`, the red's `eject`, the halving's `record` and a failed push's `integrate` never see an ejected change; where a carry ejected any, the new `Run::conflicted` drops those changes from `left` and ENDS a halving under way (Decision 8); where nothing was carried the loop goes on to the next set before `runs += 1`, so a set whose every carry conflicts runs no landing. `spec_of` (moved out of `land`, unchanged) names the entry's feature. Docs made true in the same change: run.rs's and eject.rs's module docs, `repairs.rs`'s `kind`, data-model.md's `conflict` and `carry` rows, rust/gate/CLAUDE.md's lane row. Measured 2026-11-28 (`make rust-test CRATE=rust/gate/crates/lane ONLY="runner::run::tests"`): red first, 6 of 32 failed on the old code - five by behavior (the newer-main conflict, the all-conflict batch, the same-batch conflict, the conflict inside a halving and a carry failing with no conflicting path each stopped the runner with the batch open: `step` returned `Err`), one by its error's wording only (a carry refused on the lane's own tree, now said so); after, 32 of 32. The tests moved to `run/tests/conflict.rs` (tests.rs was at 902 lines, measured 2026-11-28 (`wc -l`)), the stand-in `make carry` given a `carry-fails-<sha>` file, a `carry-refused` file and a `clash-<sha>` count (that commit's carries after that many stop in conflict) in `tests.rs`'s `CARRY_LINES`.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **Kind `integrate`, `why` `conflict`, `units` the conflicting files, pinning nothing.** Label: D7's table and data-model.md's `conflict` row, a labeled departure from D7's Decision paragraph, which gives every ejected change kind `fix`: a carry's repair is a rebase onto the new `origin/main`, not a fix of the change's code, the same kind T19 gave a set whose push failed twice; `tripwire::PINS` already leaves `conflict` out, pinned by `a_change_conflicting_with_an_earlier_one_of_its_batch_is_ejected_and_the_earlier_lands` (`tripwire::pins` empty after the ejection).
2. **The tree put back to the HEAD read before the carry, not by `cherry-pick --abort` alone, and before any line.** The real `make carry` resolves some paths by rule before it stops, so `--abort` alone is not trusted; and the reset comes first so a runner killed mid-ejection leaves no conflict markers - T55's start-time reset fires only after a `carry` line with a code not 0, which this path never writes. Label: the algorithmically easier route (one reset, no new state for T55's check to read).
3. **The set's `carry` line keeps code 0, its `conflict` the ejected changes' files.** Code not 0 still means a stop with the batch open (T55's `stopped_carry`, the batch states). Label: the easier route; data-model.md's `carry` row amended to say both.
4. **A carry that stops with NO unmerged path ejects its change, `why` `carry`, unless the stop is the lane's own tree's** (round 2, the plan review's 4b: each `make carry COMMIT=` carries one named change, so a carry that ran and failed is evidence on it, and a stop re-stops every later start on it). The lane's own, kept as a stop with the batch open and nothing ejected: exit -1 (a `make` that could not start or was killed) and the carry's `carry: refused - nothing carried; <tree> holds unfinished work`, which `land/carry.rs` prints before it picks anything (read 2026-11-28, method: every `Ok(2)` and `stopped` exit of `carry()` in `rust/gate/crates/land/src/land/carry.rs` - the refusal of unfinished work the one exit made before the change is touched; the others, a commit not located, a pick that refused to start, a continue that failed and an end not verified, are taken as the change's). Label: T15's Decision 6 rule read for the carry (a stop only where no change is named); the `why` `carry` is new beside `conflict` (data-model.md amended), pins nothing (`tripwire::PINS`), and no reader keys on `why` (`builder_queue`, `lane_log`, read 2026-11-28 by `grep`). Pinned by `a_carry_of_one_change_that_fails_with_no_conflicting_path_ejects_it_and_the_other_lands` and `a_carry_refused_on_the_lane_s_own_tree_leaves_the_batch_open`.
5. **The carry's output kept as `attempts/<batch>-carry-<sha10>.log`, the entry's `attempt`.** The `eject` line carries no `attempt` (only the tripwire's hold line does; `tripwire::pins` reads it there first). A resume that conflicts on the same change again overwrites that file, where gate attempts are never overwritten: acceptable, the same carry's output. Label: GUESS, a reading aid for the fresh builder; data-model.md names `attempt` as an attempt file.
6. **A conflict with an earlier change of the same batch is ejected the same way** (the later change, the earlier landing): the owed line says `stopped in conflict`, not `with origin/main`, since the lane's tree then holds both. Label: the task line's rule read for every carry stop that names a change (Decision 4); pinned by `a_change_conflicting_with_an_earlier_one_of_its_batch_is_ejected_and_the_earlier_lands`.
7. **One `owed` line a conflict entry, the batch's end line after.** Label: T15's Decision 10 (one line a repair entry), the same wake rule.
8. **A conflict inside a halving's set ENDS the halving; the batch's rest runs as one** (new in the rebuild: T24's halving landed after the first build). The halving asked for a set that no longer runs as asked; recording the survivors' result as the set's would misread it (a green survivor would mark the sibling red by inference), and recording nothing loops for ever - `Halving::advance` answers an unrecorded `Run` unchanged, and its set's ejected change is no longer carried. So `Run::conflicted` sets `halving` to none: the survivors carried in this attempt land or go red as a plain attempt (a red unplaced starts a fresh halving over them, a placed one ejects), and the changes left run as one after. Costs at most the halving's lost knowledge, a few runs, on a rare event (a halving's subset conflicts only where `origin/main` moved mid-batch or a change was built on another of its batch). Label: the algorithmically easier route, the plan silent; the alternative priced - dropping the ejected index from the halving's sets and recording on the survivors - needs a new `Halving` API and re-proving US4's bound (`halve::tests`' every-bad-subset sweep). Pinned by `a_conflict_in_a_halving_s_set_ends_the_halving_and_the_rest_runs_as_one` (three changes, T03 red unplaced, T02's carry conflicting from its second carry: T01 pushed by the halving, T02 ejected `conflict`, T03 run alone and ejected `red`, the lane's tree clean).

### T24 Approach (checklist part A)

1. **The goal, in the world.** A batch whose red the gate's record cannot place lands its good changes and ejects only the bad one, within ceil(log2 n) + 1 further runs, instead of ejecting the whole batch as 462-1 did.
2. **The constraints.** D6 steps 3 to 5 and its table; US4; FR-004; FR-008 (nothing pushes ungated: every landed set was gated as it lands); T18's pin rules (a red half of two or more pins nobody); T19's push-failure path.
3. **Where each comes from.** R: plan.md D6, data-model.md, tasks.md T24's line. O: the red-first counts and the run counts above.
4. **Do they describe the world here?** The stand-in landing of the end-to-end tests is red exactly when its set holds the bad task, by a Phase line naming a crate no change touches (the record cannot place it), measured 2026-11-27 (`make rust-test`, the halving's end-to-end tests); a real batch's halving is the lane's use once it lands.
5. **The order.** After T18 and T23; before T25, T26 and T29.
6. **The exits.** Green: the lane crate's tests and `make builder-checks` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The lane crate 99 of 99, 2026-11-27 (`make builder-checks CRATE="rust/gate/crates/lane"`); the red-first counts above.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A wrong outcome fixed: a red the record cannot place ejected every change of the batch (462-1's three), so good changes waited on repairs they did not need. The test `a_red_the_record_cannot_place_ejects_the_whole_batch_as_one_repair_entry_and_forms_no_batch_again` pinned that phase-2 outcome and is rewritten as `a_red_the_record_cannot_place_is_halved_and_each_change_red_alone_is_ejected_after_its_own_run`.

**Found and left?**
- D6 step 2's narrowing to the candidates (Decisions 6 and 7): the halving runs over the whole set, at most a run or so more where a unit (a Phase line or a first-pass row) names several changes. Not fixed here: a new rule, its rider pin reading unwritten. Filed as T78; lands before T27.

**Performance work?** no

### T68 (the plan review bundle read "451 T274's D3 (...), D13 (...), D5 (...)" in 461 T61's section as 451's plan-level D3 and dropped D13 and D5: found by T61's blocks review, 2026-11-27)

- **Approach**: the plan review bundle's citation reader, moved out of `rust/gate/crates/plan/src/plan/bundle.rs` (1,028 lines with this work, past the file-scale bar, measured 2026-11-27 (`scripts/gates/l7r-gate.sh check file-scale .`)) into `bundle/cited.rs`, its test into `bundle/cited/tests.rs`; four changes. (a) A decision a run names after a task's possessive, `<feature> T<n>'s D<k>`, or `T<n>'s D<k>` with no number (this feature's task), is read from that task's section of that feature's plans (plan.md, then plan-done.md and its archive parts, `plans_of`), the new `in_task`, under `<!-- feature 451 T274 -->`; a task with no section, or a section without the id, is a NOT FOUND line saying which, never the feature's plan-level decision of that name. A requirement a task names stays the spec's ("444 T20's FR-043"). A clause after the run naming the run's own feature cuts nothing from it ("451 T274's D3, D13 and D5 from 451's plan-done.md"). `section.rs` no longer drops a task's possessive in a labeled section (451 T467 dropped it, there being no reader of a task's section then). (b) A run's id may carry a parenthetical gloss naming no id, `D3 (the pid file names the sampler), D13 (...)`, so the run goes on past it. (c) `DECISION` reads a heading decision, `### D7 - title` - 48 plans write decisions so, 461's every one (measured 2026-11-27, `grep -cE "^#{2,4} D[0-9]+" specs/*/plan.md`) - and a block's own decisions are read in a section's indented form too (`  - **D1. ...`, `SECTION_DECISION`), in the block and in its task's whole section in plan.md, so a section's bare D1 is its own and not the plan's, an Approach block's too. (d) A bare id found nowhere is a NOT FOUND line, where it was dropped without a word. Red first: `plan::bundle::tests::a_decision_named_with_another_feature_s_task_is_that_task_s` failed on the old code, 1 of 31 `plan::bundle::tests` (the bundle carried 451's `THEIRS PLAN THREE` and nothing for D13, D5, D7 or D9), 2026-11-27; after, 247 of 247 of the plan crate's tests pass, the one pinned header changed (`433 T01's D3b` now `<!-- feature 433 T01 -->`). On the real plan, `make decide F=461 T=T61` built a bundle carrying 451 T274's D3, D13 and D5 from 451's plan-done.md, 2026-11-27. Round 1 of the review BLOCKED on decision 2 (the unnumbered form left as it was); it is now read by decision 1's rule, pinned by `plan::bundle::cited::tests::a_task_s_run_keeps_its_clause_and_an_unnumbered_task_is_this_feature_s`, and two pins of 451 T467 moved with it (an unlabeled section's `T31's D3` and `T31's D11` now NOT FOUND for T31's section, no longer the plan's).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **A task's decision is its section's, whatever the feature**: `461 T61's D2` is read from 461's T61 section too, not 461's plan-level D2. Label: the brief's rule ("a decision named after `<feature> T<n>'s` is that feature's plan's"), read as the task's section of it, since 451's plan-level D3 was the wrong text the review found.
2. **An unnumbered `T<n>'s D<k>` is this feature's task's**, read by decision 1's rule in a labeled and an unlabeled section alike, a NOT FOUND line where the section or the id is missing. Label: decision 1's rule; the review's round 1.
3. **A gloss holding an id ends the run**: `D3 (see D7), D5` is read as before, so an id inside a gloss is never taken as the qualified feature's. Label: design decision.

### T75 (the lane's batch 462-2 stopped at 462 T278's tick: a measurement hands in with its stub section, which the landing refuses)

- **Approach**: a measurement writes its plan section and has it reviewed before it hands in, and its hand-in asks the section as a
  fix's does - one rule for every kind's landing. Chosen over the tick taking the record in place of a section, which would need the
  landing to learn a task's kind after its tree is released, waive the plan gate's and the Approach block's asks every other task
  owes, and tick a task whose decisions no review read. `rust/gate/crates/task/src/builder_brief.rs`: the measurement's STOP POINT
  orders the record, the levers filed, then the plan section (the record's figures its Approach), `make decide` and the plan review;
  its HAND IN line waits on "the record written and review CLEAR". `rust/gate/crates/land/src/land/hand_in.rs`: `section_of` returns
  `Owed` for a measurement (it was `Later`, the asks put off), the record still asked beside it, its refusal restated ("beside its
  plan section"); `Section::Later` in `rust/gate/crates/task/src/tick/refusal.rs` is set by nothing after that and is removed, its
  doc comments and the ones in `tick.rs` and `land/cheap.rs` restated; `scripts/container/builder-brief.md`'s THE FOUR KINDS and
  hand-in paragraphs say so, with the why. What a section costs: over the review ledger's 2,017 plan-review (MODE 4) rows a pass's
  median is 123 s and its 90th percentile 266 s, spent in the reviewer's context, measured 2026-11-27 (a grep of
  `dev/review-ledger.md`'s MODE 4 rows and their time column, sorted); 461 T10's measurement builder took one round, 72 s, CLEAR,
  measured 2026-11-27 (its row in `dev/review-ledger.md`). Red-first, measured 2026-11-27 (`make rust-test ONLY=` on the old code):
  the brief's block test 0 passed 1 failed (`rust/gate/crates/task`), the hand-in's two tests 0 passed 2 failed
  (`rust/gate/crates/land`: a measurement's stub section was not refused at hand-in).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the brief's text | `each_kind_s_block_opens_with_its_marker_and_stays_short` pins the new STOP POINT and HAND IN lines and the 2,000-character cap | n/a: no map | none | n/a |
| the hand-in | `a_fix_a_closing_half_a_measurement_and_an_unbriefed_tree_still_owe_the_section_at_hand_in`, `a_measurement_hands_in_its_record_beside_its_section` | n/a | none | n/a |

### T90 (a build half's hand-in formed a batch and stopped the lane: 462 T321's build half 06520f6b3f formed batch 462-4 alone, its tick refused the plan section its closing half writes, the refusal named no change, and the runner stopped with every later batch behind it, 2026-11-28, `.git/l7r-lane/attempts/462-4-1.log` to `-3.log`)

- **Approach**: `rust/guard/shared/src/lane_log.rs` (the lane's computed states, 461 T63, which `lane`'s `log.rs` re-exports and `batch.rs`'s `form` and the Stop rule read) marks each hand-in `build_half` and gives such a hand-in, where it is neither landed, in an open batch, superseded nor ejected, the state `OnClosingHalf` ("waiting on its closing half") in place of `waiting`. `form` batches only `waiting` hand-ins, so a build half forms no batch and is no oldest hand-in for a later one to be cut behind; its closing half's hand-in, a later hand-in of its task, supersedes it (D14's handout half, T09: the closing half's commit holds both halves' work) and is batched as any other.
- **Decision 1 - a build half told by its brief's `kind`, read from the pool's log.** `kinds()` walks the pool's log once: a tree's `brief` line with a `kind` is kept per tree and holder (`detail`), dropped at the tree's next `take`, `make` or `adopt`; a `done` line takes the kind kept for its tree and holder. This is the reading `task`'s `builder_done::kind_of` makes for the hand-in's milder mode (461 T44). Why it and not the other two clues the brief named: the done line carries no kind (adding one would leave 462 T321's and 461 T36's build halves, already on the log, unmarked, and the lane would still batch them), and a handoff named in the commit is the builder's own words, where the brief's kind is written by `make builder-brief` and never by the builder (T44's reason). Observed 2026-11-28, method: the clone's `builder-pool.log`, lines 1010-1011 and 1086-1087 - both live build halves have a `brief` line with `"kind": "build-half"` before their done line, and 462 T321's closing half (line 1095) `closing-half`. Label: the easier route (no writer changes, no migration).
- **Decision 2 - its place in the order: last, before `waiting`.** `landed`, `in batch`, `superseded` and `ejected` are still asked first: a batch formed before T90 still carries what its `batch` line names (T53's rule), an ejected build half still waits on its repair, and a superseded one rides inside its closing half's commit. Only what would have read `waiting` reads `waiting on its closing half`. Label: the easier route.
- **Decision 3 - a new state, not a filter in `form`.** In `l7r_shared::lane_log` so `make lane` shows it by name (`lane.rs` lists every state but landed and superseded) and the Stop rule's `waiting_unasked` no longer counts it - the lane has nothing to do for it until its closing half hands in. Label: the easier route (one rule in one place, T63's reason).
- The `HandIn` struct gains one field; the five test literals (observed 2026-11-28, method: `grep -rn "HandIn {" rust`) (lane_log, lane's batch, tripwire and wake tests) name it `false`; 461 T76/T26's and T24/T25's done commits construct no `HandIn` literal and touch none of these hunks (`git show refs/l7r/done/461-T76` etc., read 2026-11-28): the new batch test sits after the `formed` helper, away from T76's append at the file's end.
- Red first (2026-11-28): `batch::tests::a_build_half_s_hand_in_waits_on_its_closing_half_and_forms_no_batch`, 461 T36's build half's shape as the pool's log wrote it, on the old code - 3 passed, 1 failed: `left: ["c736496d82221e0a6d0452b5998882dc04f42c7f"]`, `right: ["dddddddddd4444444444444444444444444444444"]` (the build half formed the batch alone, 462-4's shape). After: `ONLY="batch::tests"` 4 of 4, `ONLY="lane_log::tests"` 8 of 8 with the new `a_build_half_s_hand_in_waits_on_its_closing_half` (the kind's reading per tree, holder and hold; the state's order; the closing half superseding; the Stop rule's waiting). Not run red: the lane_log test (the variant did not exist).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the lane's hand-in state | n/a: tooling, no map | n/a | none | n/a |

### T25 Approach (checklist part A)

1. **The goal, in the world.** A hand-in whose carry conflicts with a newer `origin/main` costs the coordinator one line - a repair entry for a fresh builder - and the rest of the batch lands without him; the lane never stops on a change's carry, in conflict or not, in a plain attempt or in a halving - only on its own tree's.
2. **The constraints.** D7's table (a carry conflict: one `integrate` entry, `why` `conflict`, for a fresh builder, the batch's other changes going on), data-model.md's repair entry and `carry` row, T15's ejection order (entry before `eject`), T55's start-time reset, T19's `integrate` entry, T24's halving (D6 step 3, US4), FR-005 (one wake an event).
3. **Where each comes from.** R: plan.md D7, D6; data-model.md; tasks.md T25. O: the red and green runs above; the coordinator's two hand-resolved stops of 2026-11-28 (the brief).
4. **Do they describe the world here?** Yes: the tests run the real `run_batch` on a scratch world - a bare origin moved by another commit of the same file after the hand-in, a stand-in `make carry` that is a bare `git cherry-pick` left in conflict (or made to conflict at a chosen carry by a `clash-<sha>` count, to fail by a `carry-fails-<sha>` file, or to refuse the tree as the real one does by a `carry-refused` file), the lane's tree in the pool's registry. A real conflict in the lane is T23's to observe.
5. **The order.** After T15, T19, T55 and T24 (landed 2026-11-28; this rebuild sits on its `Run` struct); beside T77/T79 (resume and the state readers, untouched: `runner::remaining` already drops every `eject` line's change, `why` `conflict` too).
6. **The exits.** Green: the lane crate's tests and `make builder-checks` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `runner::run::tests` 32 of 32 and the lane crate's builder checks clean, 2026-11-28.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A wrong outcome fixed: a carry conflict stopped the runner with the batch open, every later start re-stopping on it (T55's note), so a batch's innocent changes waited on the coordinator's hand.

**Found and left?**

- The queue offers an `integrate` entry as `no kind make builder-brief takes yet: brief its builder by hand` (`rust/guard/shared/src/builder_queue/repairs.rs`), as it does T19's push entries, so each conflict repair costs the coordinator a hand brief where D7 hands it to a fresh builder. Not fixed here: another crate and command (the queue and `make builder-brief`), the first build filed it as T85, which never reached main. Filed as T95; lands before T29.

**Performance work?** no


### T28 (451 T405, taken over: the gate's tree check voided a gate for the clone's writes it never read; option (C), plan D10)

- **Approach**: in pool tree `diagram-backlog-t269` on main's 674dae31f3. A test only: option (C) holds by construction once every
  landing is gated in the lane's tree (D11; the lane runs `make land` with the lane's tree as its working directory, `lane` `run.rs`).
  - **Where it is** (`rust/gate/crates/measure/src/preflight/tests.rs`, `the_clone_s_writes_never_void_the_lane_tree_s_gate`; the
    task line's `measure/src/measure/preflight*` is `measure/src/preflight/`): a clone with a linked worktree added `--detach`, as
    `builder-tree lane` adds the lane's; the gate's tree snapshot taken in the lane tree (`--tree-snap`, as `make done` starts) and the
    green-gate stamp's `diagram` key read there. Then the clone's writes T405 measured: `make task-add`'s plan stub appended
    (`specs/<f>/plan.md`, uncommitted), a measurement record committed (`dev/measurements/...`, the clone's HEAD moved), the fetch
    log appended (`research/source-attempts.jsonl`), and an engine file edited (`l7r/diagram/a.py`, for the stamp). The lane's
    `--tree-check` stays 0 and silent, and its stamp key unchanged. The same writes in the lane tree: `GATE NOT GREEN` naming each of
    the four paths, and the key moved - the void T405 measured where the gate runs in the tree being written, so options (A) (a moved
    path outside every stamp area unseen) and (B) (the landing committing the append-only logs first) are not built: nothing but the
    landing writes in the lane's tree (D10).
  - **Red first: the behavior already holds, so a pin and its evidence** (observed 2026-11-27, method: `make rust-test
    CRATE=rust/gate/crates/measure ONLY="preflight::tests"`): the clone's writes aimed at the gated tree instead (the phase-1 route,
    a landing gated in the clone it writes in) - 19 passed, 1 failed, this test, at its first assertion: exit 1 naming
    `dev/measurements/2026-11-27/x/results.md`, `l7r/diagram/a.py`, `research/source-attempts.jsonl` and `specs/461-x/plan.md`;
    restored, 20 passed, 0 failed.
  - Not touched: `rust/guard`'s gate-write guard (T27's, D10's fixture over two trees) and `make land`'s one route (T29).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the lane tree's gate pinned unvoided by the clone's writes | n/a - no map | n/a | none | n/a |

### T28 Approach (checklist part A)

1. **The goal, in the world.** The coordinator writes freely in its clone - a filed task, a measurement record, a fetch - while the
   lane gates a batch, and no such write costs the batch its green gate.
2. **The constraints.** FR-001, D10 (option (C) only), D11, 451 T405's priced options; constitution XIII (the tree check itself
   unchanged: a write in the gated tree still voids it).
3. **Where each comes from.** G: FR-001's request (spec.md); R: D10, 451 T405's box and T307's priced table; O: the test above.
4. **Do they describe the world here?** Yes: a linked worktree added `--detach` off the clone shares its object store and refs and
   has its own HEAD and index, as the lane's tree does.
5. **The order.** After T26 (the task line); beside T27, before T29.
6. **The exits.** Green: the measure crate's tests and `make builder-checks`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The red-first above; `make builder-checks CRATE="rust/gate/crates/claims rust/gate/crates/measure"` green: tests, lint and format clean on both, the claims crate 211 passed, 0 failed (observed 2026-11-27, method: that command, its log).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** none - a pin; the tree check and the stamp unchanged.

**Found and left?** none.

**Performance work?** no.


### T29 (plan D11 phase 4: the one route - `make land` refused outside the lane's tree, its escape recorded; FR-001, FR-003, FR-008)

- **Approach**: a new module `rust/gate/crates/land/src/land/route.rs` (D15: the land crate) asked in `land.rs`'s `main` - the dispatch arm `make land` and `make land-batch` reach through `LAND_RUN`, after its usage, NOTE and spec checks and before `Land::landing`, so a refusal writes the landing's `end` line (`refused(2)`) and nothing of the landing runs (no carry, no first pass). The rule (`route::rule`): the tree is the lane's when the pool's registry (`l7r_shared::builder_pool::read_all` of the root's common git directory) holds an entry held by `lane` whose canonical path is the root's - the same reading as `tree/src/state.rs`'s `lane_run`. Neither `L7R_LANE_BATCH` nor `L7R_LAND_ALONE` lets a landing through: both are plain exports, so either would be an unrecorded escape (pinned by a test). Elsewhere, `LAND_HERE_OK="<reason>"` is read first, held to the reason floor (`escape::enough`), and recorded either way to the guard log as `land-here` (`escaped`/`land-here-ok`, `blocked`/`LAND_HERE_OK-no-reason`); with none, the landing is refused, recorded `blocked`/`outside-the-lane`, its message naming the lane's tree (or `make builder-tree-adopt TREE=<clone>-land` where none is adopted), `make builder-done T=<task> F=<feature>`, `make lane-start` and the escape's whole command. The Makefile's `land` and `land-batch` help and `docs/guards.md` carry the rule. The callers, observed 2026-11-28, method: a `grep` for `make land`, `l7r-gate land` and `gate.sh land` over the Makefile, `scripts/`, `rust/` and `tests/hooks/`: the lane's runner runs `make land` in the lane's tree (`lane/src/runner/run.rs` step 3) - passes; `scripts/land-alone.sh` step 6 runs it in `${LAND_ALONE_TREE:-<clone>-land}`, which is the registry's lane entry (`/diagram/.clones/diagram-backlog-land`, read from `builder-pool.json` 2026-11-28) - passes, so land-alone keeps working until T30; `scripts/sync-with-main.sh` and `land-tooling.sh` run no `make land` (one message names it: T98); `tests/hooks/test-disk-floor.sh` stops at the floor before `LAND_RUN`. The lane's runner tests run a fake Makefile, untouched.

| case | before | after |
|---|---|---|
| `make land` in the clone | lands (route test: `Ok(0)`, ticked) | refused, exit 2, its `end` written, no stub called |
| in the lane's tree | lands | lands, nothing recorded |
| `LAND_HERE_OK` with a reason | - | lands as before (a dirty clone still alone), `escaped` recorded once (the inner land-alone run is in the lane's tree, so it records nothing) |
| `LAND_HERE_OK=x` | - | refused, `blocked` recorded |
| an unclean lane tree | refused by the first pass, naming each change (`writers.rs`, 451 T242) | the same |

### T29 Approach (checklist part A)

1. **The goal, in the world.** Every landing is the lane's: the coordinator's `make land` in its clone stops with the route named, and the one recorded exception is a landing by hand when the lane itself cannot land.
2. **The constraints.** FR-001 (no gate in the coordinator's tree), FR-003 (the lane runs the existing `make land` in its own worktree), FR-008 (nothing of the checks dropped: the refusal comes before them, the escape runs them all); D10, D11 (phase 4), D15; the brief's "keep land-alone working until T30".
3. **Where each comes from.** G: the GM's lane (FR-003, the spec's words); R: plan D11's phase-4 decision; O: the registry and caller reads of 2026-11-28 above.
4. **Do they describe the world here?** Yes: the lane's tree is in the registry under `lane` and is the tree land-alone uses, measured 2026-11-28 (a read of the clone's `builder-pool.json` beside `land-alone.sh`'s `WT=`); the lane's runner has landed batches there, measured 2026-11-28 (the brief's account of the 05:2xZ bootstrap).
5. **The order.** After T26 (phase 3 in use, the lane carrying landings); before T30, which retires land-alone.
6. **The exits.** Green: the land crate's tests, the route's red-first tests green and each check deleted seen red. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none - a tooling rule, no research question.
8. **The budget.** One landing.
9. **Done, measured.** `make rust-test CRATE=rust/gate/crates/land`: 235 passed; red first, the route's main test `Ok(0)` (landed outside the lane) on the old dispatch; each of the five checks (the lane match, the escape read, the reason floor, the escape's record, main's return on refusal) deleted in turn turns a route test red (1 or 2 failed each), measured 2026-11-28.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** A session that runs `make land` in its clone is refused with the route instead of gating and pushing from the clone; the lane's landings are unchanged.

The task line's second refusal, "`make land` refuses an unclean tree, naming each file", read against the brief's "keep land-alone working until then": in the lane's tree (and land-alone's, both `L7R_LAND_ALONE`) an unclean tree is already refused by the first pass, naming each change (`writers.rs`, 451 T242; pinned by `writers/tests.rs`'s `the_first_pass_names_the_changes_and_an_open_handoff_naming_the_clone`). In the clone a dirty tree is land-alone's own trigger (`alone_owed`), so refusing it there now would retire land-alone a task early; the clone's unclean refusal arrives with T30's removal of `alone.rs`, when a dirty clone under `LAND_HERE_OK` meets the same writers' refusal. Label: the easier route, the brief's order kept; the coordinating session told.

**Found and left?**
- The notices that still send the coordinator to `make land` in its clone - the batch-landing order notice at `make decide` (`static_runs_hooks/order.rs`), the holding box's lines (`shared/src/speckit.rs`), `sync-with-main.sh`'s push message, `builder-brief.md`'s phase-1 step: a session that follows one is now refused. Not fixed here: guard messages in another crate, beyond this task's one job. Filed as T98; lands before T30.

**Performance work?** no

### T68 Approach (checklist part A)

1. **The goal, in the world.** A plan reviewer reads, in `spec-cited.md`, the text of every decision a section names, from the place its name points at, and a NOT FOUND line for any it cannot find.
2. **The constraints.** T68's line in tasks.md; the brief's rule for `<feature> T<n>'s`; 451 T46's and T48's "never dropped without a word"; 451 T438's and T467's labeled-section rules.
3. **Where each comes from.** O: T61's blocks review (the bundle /tmp/l7r-check/plan-461-landing-lane-blocks-T61-fd4d36b2/spec-cited.md) and T65's empty one (/tmp/l7r-check/plan-461-landing-lane-blocks-T65-88fbf292/spec-cited.md); the red test above.
4. **Do they describe the world here?** Yes: the rebuilt T61 bundle carries 451 T274's D3, D13 and D5, measured 2026-11-27 (`make decide F=461 T=T61`, its spec-cited.md read); 461's plan writes its decisions as headings, which no bundle had carried.
5. **The order.** After T61's review; before T31.
6. **The exits.** Green: `make builder-checks CRATE="rust/gate/crates/plan"` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The plan crate's 247 tests pass and `make builder-checks CRATE="rust/gate/crates/plan"` is clean, measured 2026-11-27 (that run's own lines).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A reviewer judged T61's D2 against 451's plan-level D3 "A background run's end" in place of T274's "The sampler names itself", and never saw D13 or D5; T65's reviewer saw no D7.

**Found and left?**
- 461 T65's bundle was empty for three citations: plan D7 (a heading decision, fixed here), "T16's Decision 3" and data-model.md's repair entry, forms that are no FR, SC or D id; observed 2026-11-27, method: T65's blocks read against its spec-cited.md. Not fixed here: a reader of other forms and of other spec files is another mechanism. Filed as T69; lands before T31.

**Performance work?** no

<!-- plan-archive: T63 to T21 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->

### T75 Approach (checklist part A)

1. **The goal, in the world.** A measurement's hand-in reaches the lane with a section its tick passes, so no batch stops at a measurement's tick and no closing half is sent to write one.
2. **The constraints.** FR-002 (the hand-in runs the landing's first pass), US2 ("A refusal a builder can answer is answered by the builder that has the context"), 461 T44 (the record asked of a measurement), the brief's 2,000-character cap.
3. **Where each comes from.** G: US2's words; R: `scripts/container/builder-brief.md` ("the landing asks all three whatever the kind"); O: 462 T278's stop (tasks.md T75's line), the ledger's figures above.
4. **Do they describe the world here?** Yes: the stop was observed on the lane's batch 462-2, and the red tests show a measurement's stub section passing the hand-in on the old code.
5. **The order.** Lands with T27 (one hand-in); a measurement briefed after it is told to write its section.
6. **The exits.** Green: the tests named above pass and `make builder-checks` over task, land and guard is green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: `grep Section::Later` over `rust/` found the hand-in's one setter and the tick's tests.
8. **The budget.** One landing.
9. **Done, measured.** The tests above green; the measurement block's length stays under 2,000 characters in its test.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** What breaks today: the lane's batch stops at a measurement's tick (462 T278, 2026-11-28) and a closing half is spent on its section; after it the stub is refused at the hand-in, where the measurement's builder answers it.

**Found and left?** none

**Performance work?** no


<!-- plan-archive: T76 to T76 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
### T90 Approach (checklist part A)

1. **The goal, in the world.** A build half's hand-in waits on the lane, in no batch, and holds no later batch behind it; its closing half's hand-in supersedes it and lands both halves in one batch.
2. **The constraints.** 461 D5 (the batch of `waiting` hand-ins), D14 (a later hand-in of a task supersedes; the closing half builds on the build half's commit, T09), T44 (the kind read from the brief, never from the builder), T63 (the states in one place).
3. **Where each comes from.** O: batch 462-4's attempts and the lane's log (2026-11-28); O: the pool's log lines above; R: `builder_done.rs`'s `kind_of`.
4. **Do they describe the world here?** Yes, measured 2026-11-28 (the clone's `builder-pool.log` read for 461 T36's take, brief and done lines): the red test is that build half's own shape, its sha the live one.
5. **The order.** Before T23 (the lane runs every landing); after T63.
6. **The exits.** Green: the red test green and the crates whole at `make builder-checks`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make rust-test CRATE=rust/gate/crates/lane ONLY="batch::tests"`: 4 of 4; `make lane` lists 461 T36's build half `waiting on its closing half` once landed.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A build half batched alone stops the lane with every later batch behind it - a wrong outcome (constitution XIV), not a difference.

**Found and left?**
- 461 T76/T26's done commit (1a729b9a7a) predates T63: its new batch test builds `World` without `all`, so the lane crate's tests fail to compile once it is carried and the batch gate goes red. Not fixed here: the test is in T76's commit, not on HEAD, and editing it here would conflict with its carry. Filed as T93; lands before T23.

**Performance work?** no

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


<!-- plan-archive: T93 to T63 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T23 (phase 2's measurement on real work: the lane's first batches, 2026-11-28T02:00Z to 06:20Z; D1, D9, D11)

- **Approach**: nothing changes. Read-only scripts under `dev/measurements/2026-11-28/461-t23-lane-first-batches/` read the lane's log (its snapshot `lane.jsonl`), every `make land` Phase line, the sampler, the main session's transcript and origin/main's ticks; their outputs are beside them and are read in `results.md`. Concurrency (FR-010): W0 20:00Z-02:02Z trees held 3.46, load1 median 14.4; W1 02:02Z-05:49Z 2.87, 19.2; W2 05:49Z-06:20Z 3.46, 31.6, on 22 cores, measured 2026-11-28 (t23-conc.py). None is a like window, W2 being 31 minutes long, measured 2026-11-28 (t23-conc.py). (1) Of 8 batches only 461-3 (T81, T93/T86) landed by the lane, in 1 green run of 28.5 min with its own push, measured 2026-11-28 (t23-batches.py). 462-1 and 462-3 ejected every change `unplaced` (r1, r3); 462-2 and 462-4 ejected T278 and T321 after each had landed by hand (r2, r4); 461-1 and 461-2 were landed by hand and read back, measured 2026-11-28 (t23-batches.py). The coordinator landed 8 times by hand, 21 tasks, each for a lane defect since fixed, and the runner needed 22 starts, 21 of them resumes, measured 2026-11-28 (ticks.out and t23-batches.py). (2) In W2 1 batch of 2 changes and 3 tasks landed without a hand, its hand-ins waiting 73.6 and 39.3 min to the push, measured 2026-11-28 (lane.jsonl and make lane); 462-5 took one change of a queue alternating features (D5). (3) The coordinator's model calls on landing per landed task were W0 2.1 (102 of 408 calls, 48 tasks by hand), W1 8.6 (146 of 330, 17 by hand) and W2 3.0 (9 of 23, 3 by the lane: 6 wakes and r3's re-hand-ins by hand), measured 2026-11-28 (t23-coord.py). (4) Still the lane's to do by itself: T96, T95, T77/T79 (in the lane), T78, then phase 4. D1: b1 ran no gate; the lane tree's first gate took 15.9 min and compiled 302 cover-build crates against 11 to 42 for every later gate in either tree, measured 2026-11-28 (t23-gates.py); the later lane gates took 13.2 and 23.1 min at load 30 against the clone's 4.1 to 15.1 min at load 6 to 23, measured 2026-11-28 (t23-gates.py); D1 stands, the cache warm after one gate. D9: 32 waits all completed on a lane line, the longest 27.4 min and 27.1 past its turn, measured 2026-11-28 (t23-wait.py): no limit found, so `LANE_WAIT_MAX` is not priced. D11: gates built in the clone until 05:48:13Z and its target directory holds the `l7r-gate` that `make lane-wait` runs, measured 2026-11-28 (t23-gates.py and ps), so it is kept and T29 reopens it. The task line's verify, `make task-time` showing the lane tree's Phase lines, fails: T100.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the read | n/a: nothing changed | n/a | n/a | n/a |

### T23 Approach (checklist part A)

1. **The goal, in the world.** The record says, with figures and the concurrency they were taken under, what the lane did with its first real batches, what it cost the coordinator, and D1, D9 and D11's answers, so phase 3's follow-ups and T31 start from measured figures.
2. **The constraints.** US3, US4, SC-002, SC-003; FR-005 (one wake a landed batch); FR-010 (each figure with its concurrency); D1, D5, D9, D11; the brief's four things.
3. **Where each comes from.** O: the lane's `lane.jsonl` and `repairs.jsonl`, the event log's Phase lines, the sampler, the session's transcript, the tick commits (each script's output beside it). G: the plan's phase 2 measurement line.
4. **Do they describe the world here?** Yes, they are this clone's own logs over the window. The figures are re-derived by re-running the scripts over the snapshot (`batches.out`) or over the live files up to the window's end (the others).
5. **The order.** After T22 put phase 2 live and T24/T25 put phase 3 on main; before T31 (the like-window measurement) and phase 4 (T29, which D11 hands to).
6. **The exits.** Green: the record's figures re-derived from its outputs. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one read of each source.
8. **The budget.** One landing.
9. **Done, measured.** `python3 -I dev/measurements/2026-11-28/461-t23-lane-first-batches/t23-batches.py dev/measurements/2026-11-28/461-t23-lane-first-batches/lane.jsonl | diff - dev/measurements/2026-11-28/461-t23-lane-first-batches/batches.out` is empty, and each table of `results.md` matches its output file.
10. **Before moving a constant.** n/a: `LANE_WAIT_MAX` stays unpriced (D9, no limit found up to 27.4 min, measured 2026-11-28 (t23-wait.py)), and `LANE_MAX` and D5's one-feature rule are unmoved (T101 prices the latter).
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing: no code changes; not a defect.

**Found and left?**
- The lane's `landed` line reports the minutes since the last resume (462-4: 0.1 against 12.9 run minutes, measured 2026-11-28 (t23-batches.py)), so FR-005's status line under-reports a resumed batch's time. Not fixed here: a measurement changes no source. Filed as T99; lands before T31.
- `make task-time` books none of a lane batch's gate (no line names the lane's tree; 461-3's 28.5-minute run shows as 20.9 working minutes, and the Unbooked line holds 3878 phases tied to no run), so the landings' side reads short. Not fixed here: a measurement changes no source. Filed as T100; lands before T31.
- One feature a batch (D5) splits an interleaved queue into batches of one (462-5), a throughput lever with no wrong outcome. Not fixed here: a lever to price, not a defect. Filed as T101; lands before T31.

**Performance work?** yes: a measurement of where the landing's time goes (451 FR-013: the landings, measured), no engine-speed change.

<!-- plan-archive: T24 to T90 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T78 (D6 step 2's narrowing, left by T24 Decisions 6 and 7: a red unit naming several changes was halved over every change that ran, correct but up to a run or so slower)

- **Approach**: `rust/gate/crates/lane/src/attribute.rs`'s `attribute` gives a third verdict, `Verdict::Candidates` - every red unit names a change and some unit several: the changes any unit names, in order; a unit naming none (or no unit read) stays `Unplaced`. `halve.rs` gains `Halving::narrowed(candidates, riders, n, retry)` (`new` is `narrowed` with no riders, its rules unchanged): the halving runs over the candidates alone, and each `Next::Run` it answers carries the riders too, in hand-in order, until a run is recorded green, which lands them. `runner/run.rs`'s `Run::red` alone changed: on `Candidates` its `attribute` line says `how` `candidates` and names those changes, and it starts `Halving::narrowed`; everything else of the step and of `run_batch`'s landed check is untouched (461 T77/T79's ground). Red first, measured 2026-11-28 (`make rust-test CRATE=rust/gate/crates/lane ONLY="runner::run::tests::halving::a_red_naming_two_of_five"` on the old code): 0 passed, 1 failed - a red under `lib/two`, which T02 and T04 of five touch, T04 bad, ran `["T01 T02 T03 T04 T05", "T01 T02", "T03", "T04", "T05"]` (four runs after the first) and ejected T04 `red`; after, `["T01 T02 T03 T04 T05", "T01 T02 T03 T05"]` (one run after the first) and T04 ejected `inferred`. Green: `make builder-checks CRATE="rust/gate/crates/lane"` 109 of 109 and clean; `scripts/gates/l7r-gate.sh rust cover --crate rust/gate/crates/lane` clean, no line named, 2026-11-28. Every test of T24's halving passes unchanged (halve/tests.rs with its every-subset test of n = 1 to 6, the end-to-end n = 4 and n = 6 rows, the tripwire's halving test, and the first-pass row naming two changes, which now takes 4 runs where it took 5, T03 riding, measured 2026-11-28 (`make builder-checks`, the lane crate)). Three attribute assertions flip on purpose, `Unplaced` to `Candidates([0, 1])`: a several-crate `cover-build` unit over two changes, two changes under one crate, a file two changes touch.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **The pin rule beside riders: a red of a set holding riders is its candidates' alone.** A lone candidate run red beside riders is ejected `red` and pinned (`tripwire.rs`'s doc), though the run was not its own; a rider never gets an `eject` line from the halving, so it is never pinned by one. Label: D6 step 2's "the halving runs over those candidates only" read literally - the riders are presumed innocent of the red, since no unit named them, as the one-candidate path already trusts the record. Pinned by `runner::run::tests::halving::a_lone_candidate_red_beside_riders_is_ejected_red_and_no_rider_is_pinned` (T02 bad: 3 runs, T02 `red`, one repair, no `stop`, measured 2026-11-28 (`make rust-test`, the end-to-end test)) and `halve::tests::a_lone_candidate_red_beside_its_riders_is_ejected_red_and_they_ride_on`.
2. **The riders ride with every set the halving runs until one is green**, not only the first half's first run: a red run lands nothing, so they are still unlanded and ride the next. Label: D6's "the others riding with the first half" read as the riders landing with the first green half; WHY: a rider kept off the later runs would wait for the halving's end and cost a run of its own. Pinned by `halve::tests::a_narrowed_halving_ejects_exactly_its_bad_candidates_and_lands_each_rider_once` (every candidate set of n = 1 to 6, every non-empty set of bad candidates: exactly those ejected, each rider in exactly one green run where any ran).
3. **A rider red after all is an accepted cost.** Each candidate run beside it is ejected, and once the halving is done the riders left run again as the rest and are read afresh, so the loop ends and the rider is found. What it costs: those candidates' ejection and their repairs (an innocent ejection); the alternative priced, a candidate's lone red re-run without riders before its ejection, costs a run on every true red. Label: the easier route, D6 step 2 literal; who chose: this task, the plan silent. Pinned by `runner::run::tests::halving::a_red_rider_costs_its_candidates_their_ejection_and_is_read_afresh_after` (T01 a rider red under `lib/two`: T02 and T04 ejected, then T01, T03 and T05 landed).
4. **A unit naming one change beside a unit naming several joins the candidates** rather than being ejected first. Label: the algorithmically easier route (one red read one way); the halving finds that change in its turn. Pinned in `attribute::tests::a_red_no_unit_or_no_single_change_places_is_unplaced` (`Candidates([0, 1, 2])`).
5. **The `attribute` line's `how` gains `candidates`** (`data-model.md`'s row); no reader of `how` exists beside its two writers (searched 2026-11-28, `grep '"how"'` over `rust/`). Label: the easier route.

This supersedes T24 Decision 6 and the narrowing half of its Decision 7 (each stays as written in T24's section, its history).

### T78 Approach (checklist part A)

1. **The goal, in the world.** A red batch whose gate names a unit several of its changes touch lands the changes no unit named on its next run, and halves only over the named ones.
2. **The constraints.** D6 step 2 ("Several: the halving runs over those candidates only, the others riding with the first half"), D6 steps 3 and 4 (the halving, the pin rule), US4's bound, FR-004; T24's halving tests kept passing; T18's tripwire.
3. **Where each comes from.** R: plan.md D6 steps 2 to 4; tasks.md T78's line; data-model.md's `attribute` row. O: the red-first counts above.
4. **Do they describe the world here?** Yes: the stand-in landing's red is a Phase line naming `lib/two`, which only T02's and T04's deltas touch, so the record names two of five exactly as a real crate unit would (`attribute::touches`), measured 2026-11-28 (`make rust-test`, the end-to-end tests).
5. **The order.** After T24 and T86 (on main at this base); before T27.
6. **The exits.** Green: the lane crate's tests and `make builder-checks` clean, coverage clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The red-first test passes (one run after the first where there were four); the crate 109 of 109, coverage clean, 2026-11-28.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A slower outcome, not a wrong one: the changes no unit named waited through a halving over every change (up to a run or so more each) before landing; now they land on the next run.

**Found and left?** none

**Performance work?** no: D6 step 2's rule built as written (not filed as a `[perf]` task), though its effect is fewer runs (the red-first case: 1 run after the first red against 4, measured 2026-11-28 (`make rust-test`, red first)).

<!-- plan-archive: archived 2026-11-28 -->
### T36 (phase 4: `make verify`'s review tree read its attribution out of land-alone's text - `scripts/gates/review-tree.sh` step 2 took the PYLIB of `scripts/land-alone.sh` and ran its `split`, so T30's retirement of land-alone's step 3 would make every `make verify` die "scripts/land-alone.sh holds no PYLIB"; found by 461 T03's grep, `dev/measurements/2026-11-27/461-t03-land-alone-callers/output.txt`)

- **Approach**: a new gate verb, `l7r-gate own-split <root> <events dir> <feature> <tasks>` (`rust/gate/crates/task/src/own_split.rs`, tests `own_split/tests.rs`), prints the lines the Python printed - `own\t<path>`, `unnamed\t<path>`, `other\t<task>: <paths>` - so `review-tree.sh` reads them unchanged (its lines after the call untouched); step 2 now calls `"$GATE" own-split`, its header and its die message say so (the message names the gate's build, not land-alone). It reuses `closing_split::claims` and `dirty_of` (the event-log attribution ported in 451 T311), so the rule keeps one copy: `closing_split::cli`'s git and event-log reading was factored into `read_clone` and `now()`, closing-split's behavior unchanged. Wired into `rust/gate/src/lib.rs`'s verb list and `rust/gate/crates/task/src/lib.rs`'s dispatch; `rust/gate/CLAUDE.md`'s task row given one clause. The split is still needed, though less: measured 2026-11-28 (the build half, method: every `/diagram/.clones/diagram-backlog/.git/review-trees/*.json`), the last 8 review commits held 0, 27, 27, 4, 21, 19, 15 and 0 files over HEAD, all from 2026-11-23 to 11-25 (the shared-clone era), none since pool trees; in phase 2 a builder's work reaches the clone as a hand-in commit, so what is left to split is the session's own uncommitted edits and anything a builder left. Red first (the build half, 2026-11-28): `tests/hooks/test-review-tree.sh`, its fixture no longer copying land-alone.sh and given four new cases (a no-task file stays out, a sectioned file stays out, the own count 2, the left-out count 2), 5 passed and 26 failed on the old script, each dying "scripts/land-alone.sh holds no PYLIB" - T30's failure reproduced; after, 31 of 31. The suite's stub gate forwards `own-split` to the real `scripts/gates/l7r-gate.sh`, so the attribution under test is the real one.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **A verb of its own, not `closing-split` as it is.** `closing-split`'s caller files are "dirty minus others", which takes in a file no task's line names; review-tree's rule keeps those out (a generator's write: the review tree redraws the maps itself) unless `FILES=` names it. Label: the algorithmically easier route that keeps review-tree's rule, the plan silent; the attribution itself shared, not copied.
2. **A claim is the bundle's where its event log is named `<F>` or `<F>-*` and its task is one of the bundle's** (`T=a,b` or space-separated), as the Python matched; `closing-split` takes the first matching log's stem instead. Label: parity with the rule replaced.
3. **A SECTIONED file is no one's** (`plan.md`, `tasks.md`, `plan-review.json` under the feature's `specs/` directory, matched for `F=461` and `F=461-landing-lane` alike): it holds every task's sections, so the review commit keeps HEAD's copy, as before. Label: parity; the short-`F` match is a fix over the Python's literal `specs/<F>/`, caught by the unit test `the_bundle_s_own_files_are_named_apart_from_another_task_s_and_no_task_s` on the build's first version.
4. **The put-back rule (`leaves_change`, 451 T202) is not ported.** It read each Edit's strings from the transcripts, a landing's need. What it costs: a file the bundle edited and reverted while another task's change is still in it goes into the review commit whole, so the reviewer sees the other task's change; nothing of the bundle's is lost. In a pool tree no other task edits, and no review commit since pool trees came in has met one. Alternatives priced: porting the transcript reader (a second transcript parser in the task crate, for a case not met). Label: the algorithmically easier route, the builder's choice, accepted with its cost; filed as T92 (below).

### T36 Approach (checklist part A)

1. **The goal, in the world.** `make verify T=<tasks>` builds its review commit from HEAD plus the bundle's own uncommitted files with no read of land-alone, so T30 can retire land-alone's step 3 without breaking it.
2. **The constraints.** The task line (move the split or give review-tree its own rule, before T30); review-tree.sh's own rule (a file no task names stays out; `FILES=` adds); one copy of the attribution (451 T311's port); constitution XIII (no known regression: the 31-case suite and closing-split's 79).
3. **Where each comes from.** R: tasks.md T36, T30; `scripts/gates/review-tree.sh`'s header. O: 461 T03's caller grep; the red and green runs above; the review-trees records measured above.
4. **Do they describe the world here?** Yes: the suite runs the real `review-tree.sh` against stub gate tools with the real `own-split`, on a scratch clone holding no land-alone.sh - the task line's "make review-tree over a scratch bundle after the PYLIB leaves land-alone.sh". No real `make verify` over a bundle was run (none has run since pool trees).
5. **The order.** Before T30 (which removes the PYLIB); after 451 T311 (the claims it reuses).
6. **The exits.** Green: the measurement in 9. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** 2026-11-28 in the closing half's tree: `bash tests/hooks/test-review-tree.sh` 31 passed, 0 failed; `bash tests/hooks/test-closing-checks.sh` 79 passed, 0 failed; `make builder-checks CRATE="rust/gate/crates/task rust/gate"` clean (167 and 10 tests); `l7r-gate.sh rust cover` over both crates clean. `make hooks-test` whole is the batch gate's (second tier).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A wrong outcome prevented: after T30, every `make verify` would die before building its review commit, so no bundle could be reviewed on a commit.

**Found and left?**

- A review commit takes whole a file the bundle edited and reverted while another task's change remains, so the reviewer sees that task's change (Decision 4). Not fixed here: no case met it (the review commits measured above, none since pool trees), and the fix is a transcript reader for a case pool trees rule out. Filed as T92; lands before T29.

**Performance work?** no


<!-- plan-archive: T38 to T40 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T25 to T68 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T87 (no command withdrew the part B owing the misfiled ruling of red-gate@2026-11-28T03:47:58Z charged 462 T22; T84's found-and-left)

- **Approach**: `l7r-gate plan approach withdraw <feature> <task> <trigger>` (`approach.rs`'s `withdraw`, behind `make approach-withdraw F= T= TRIGGER= WHY=`) removes the one row of the clone's common `.git/approach-owed.json` matching feature, task and trigger (as `owe_all`'s `same` matches), its reason `APPROACH_WHY` held to `escape::enough` and recorded by the tool as `DEFER_FORM_OK` is - the guard log's `escaped` row under rule `approach-withdraw` and a `dev/bypass-log/` record (`defer::record_as`, `record`'s rule made a parameter) - a thin reason logged `blocked`. It refuses a trigger no round arbiter's ruling owes (not `hour:` or `red-gate@`: a cohort's or a re-decision's owing is answered by its section), no matching row, and a ruling that still STANDS for the task (`stands`): a row of the feature's `arbiter.jsonl` for the trigger whose `tasks` (461 T84's landing's tasks) name it, or an hour ruling of that feature (`hour:<feature>@`). Its limit: a red gate's ruling naming no tasks - every one filed before T84, this one among them - cannot be told to stand for any one task, since the pointer's active task was charged, so only the recorded reason vouches for it. Used on the real row from this tree, measured 2026-11-28 (`make approach-withdraw`'s output and a Python diff of the file copied before it): `withdrawn: 462-efficiency-backlog T22 part B owed by red-gate@2026-11-28T03:47:58Z`, the file 318 rows before and 317 after with only that row gone, `l7r-gate plan approach owed 462 T22` then answering nothing (exit 0), its record `dev/bypass-log/2026-11/20261128T061512Z-66e3f5.json`; 462's `arbiter.jsonl` and plan untouched.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| withdraw verb | `plan::approach::tests::a_misfiled_ruling_s_owing_is_withdrawn_and_a_standing_one_is_refused` (red: 17 passed, 1 failed - the usage reply, code 2, where the refusal's 1 was wanted) | n/a | none | none |

### T87 Approach (checklist part A)

1. **The goal, in the world.** An owing a misfiled ruling charged to an unrelated task is dropped by a recorded command, so that task's tick is not held for a part B it never tripped (462 T22), and an owing whose ruling stands cannot be dropped that way.
2. **The constraints.** T87's line (a withdraw verb, a make target, its reason recorded); T84 (a ruling's `tasks`, the landing it tripped); the escapes' form (`escape::enough`, two words and eight characters; recorded by the tool, no `$(LOGESCAPE)` line, as `DEFER_FORM_OK` and `task-withdraw` are); feature 385 D9 (an owing is answered by a stamped part B).
3. **Where each comes from.** O: the clone's `.git/approach-owed.json` row `{462-efficiency-backlog, T22, red-gate@2026-11-28T03:47:58Z, B, 2026-11-28T03:51:25Z}`; `specs/462-efficiency-backlog/arbiter.jsonl`'s ruling row, which names no `tasks` or `home`; T84's plan section.
4. **Do they describe the world here?** Yes: the test's fixture shapes the real ruling (no `tasks`), which withdraws, beside one naming its task, which is refused; and the real row was withdrawn (318 to 317 rows, measured 2026-11-28).
5. **The order.** The verb and its test, then its use on the real row, before the hand-in releases the tree.
6. **The exits.** Green: the test passes, `make builder-checks CRATE="rust/gate/crates/plan"` clean and the crate's coverage names no line. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/plan"`: 253 passed, lint and format clean; `scripts/gates/l7r-gate.sh rust cover --crate rust/gate/crates/plan`: cover clean (2026-11-28).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A session would see 462 T22 refused at its tick for a part B owed by 461's red gate.

**Found and left?** none.

**Performance work?** no.




<!-- plan-archive: archived 2026-11-28 -->
### T104 (US6, FR-011, part 2b: T82's build half's handoff, NOT DONE item 3 - "the rules it replaces ... `set_down_hooks`' `next_performance`", none left as a second rule beside the policy)

- **Approach**: `rust/guard/shared/src/guards/set_down_hooks.rs`: `next_performance` and `next_performance_in` are deleted; in their
  place `Pick`, `policy_pick(git_dir, prefer)` - the first work of `policy::ranked` over the clone `git_dir.parent()` (the git common
  directory's parent, so a pool tree reads its clone) whose `class` is set and that can start (`startable`) - and
  `policy_departure(git_dir, prefer, asked, plan)`, that pick where the work asked for ranks below it on the rank's steps 1-2 (T82's
  `departs` test, the asked work ranked by `policy::rank` against `builder_pool::read(git_dir)`), none where the pick shares a task with
  it. The Stop's start-the-next (`verdict`) names `policy_pick`, with its why and `make task-start F=<key> T=<tasks>`, else the
  feature's own first box that can start, as before. `rust/gate/crates/task/src/task_start.rs` `perf_first` asks `policy_departure`
  for a single start and `task_start/bundle.rs` for the bundle's members in one call; the escape is `SCHED_OK="<reason>"` (FR-011's one
  name), `PERF_LATER_OK` read as its older name; the Makefile's `task-start` exports `SCHED_OK` and its help line says the policy
  (docs/make-targets.html regenerated). T82 and T94 are on the lane, not in this base: built on `ranked` alone, touching neither
  `policy.rs` nor T82's two `set_down_hooks.rs` hunks, so the two carry as one design; T111 joins them (below).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: guard and gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **Only a CLASS pick departs at a start**, its test T82's steps 1-2: a start is no handout - the free builder was sent by a brief
   that `make builder-brief` already held to the form's test - and the one rule a start held, performance first, is the class's.
   Label: FR-011's "every handout path"; the easier route, as T82's handoff planned ("refuse a start where `departs` names a CLASS pick").
2. **The escape is `SCHED_OK`, `PERF_LATER_OK` its older name**: FR-011 names one escape for a departure and a bugfix is no
   performance work; the old name kept so no session's habit or document (T106's) breaks. Label: FR-011's words; the easier route.
3. **A bundle is asked by EACH MEMBER**: any member below the pick departs, unless the bundle holds the pick (451 T141's ask, kept:
   T01 of no class bundled with T03, performance work, is still refused while T02 is the pick), so no task passes the class rule by
   being bundled with a class task. Round 1 of the review blocked the bundle asked as one piece (a member's class the bundle's).
   Label: the GM's "priority over everything else" (2026-11-28) and 451 FR-013; T82's brief asks a bundle as one piece, the
   question named for the session (T82 is outside this section).
4. **`startable` skips an unlisted class task that waits, a ruling holds (its feature or itself) or a parked stage's**, the reading
   `next_performance` made and T94 moves into `policy::unlisted_of`; a queue entry or repair is taken as its queue's state says.
   Once T94 lands it is always true, and T111 removes it. Label: the easier route that keeps 451 T102's two wait tests on this base.
5. **A held feature's own work is no pick, preferred or not** (`next_performance` found it when preferred): a hold holds new
   work, and its start is refused by its plan hold first. Label: T94's Decision 3, from its section in the done commit
   `refs/l7r/done/461-T94` (not in this base): "The held-feature skip has no `prefer` exception, unlike `next_performance_in`".
6. **A read error is said, never passed**: `open_performance` is asked first, because `ranked` reads a file it cannot read as
   none (the files it reads: the start and set-down logs, a tasks.md, a plan.md). A read error there refuses the start naming the
   file (`task-start: refused - the scheduling policy's pick cannot be read (<e>): ...`, guard-log rule `policy-unread`;
   `SCHED_OK` still passes it), and the Stop says `the scheduling policy's pick could not be read: <path>: <error>; ` before the
   feature's own next box. `rows` names its file; a wait's read error still counts as no wait (T94 D1). Round 1 of the review
   blocked the error passed silently. Label: the GM's "so that you don't need to remember".
7. **Work a tree holds is no pick**: a start beside a performance task a builder holds is no departure (451 T313's queue test
   restated). Label: FR-011, the policy ranks the work a free builder could take.

- Red first (2026-11-28): `the_stop_names_the_scheduling_policy_s_class_pick_a_bugfix_too` 0 passed, 1 failed on the old Stop (it
  named T02, the first box); `a_start_below_the_scheduling_policy_s_class_pick_is_refused_naming_it` 0 passed, 1 failed on the old
  start (code 0 where 2 was owed); green after. Not run red: `the_stop_s_pick_is_a_start_the_policy_takes_and_a_classless_start_departs_from_it`
  (new API) and `the_policy_pick_reads_a_feature_s_landings_once_for_every_wait` (written when the coverage named `waits`' cached
  read) and `the_policy_pick_s_read_errors_are_errors_the_stop_says` (renamed from `the_performance_reader_s_read_errors_are_errors`).
  Restated for the new words: six set-down tests, three task-start tests, two bundle tests, one queue test, and
  `tests/hooks/test-set-down-hooks.sh` section 4b (46 of 46).
- Changed messages: the Stop's `start the next (<t> <title>[ of <feature>] - the scheduling policy's pick, <why>: make task-start
  F=<key> T=<t>)` (was `- performance work first, FR-013: make task-start F=<feature number> T=<t>`); task-start's refusal
  `task-start: refused - <feature> <tasks> ranks below the scheduling policy's pick, <key> <t> (<t> <title>): <why> (FR-011,
  dev/builder-policy.txt). Start it first: make task-start F=<key> T=<t> - or, where the pick cannot be worked yet for a reason the
  tool cannot see, SCHED_OK="<why, two words or more>" make task-start F=<n> T=<tasks>` (was `... is not performance work, and ...
  is ...: performance work goes first ... PERF_LATER_OK="<reason>" ...`); `task-start: <SCHED_OK|PERF_LATER_OK> needs a REASON, not
  just a value - two words and eight characters; say why the scheduling policy's pick cannot be worked yet`; the read-error refusal `task-start: refused - the scheduling
  policy's pick cannot be read (<e>): mend the file and start again - or, where the start cannot wait, SCHED_OK="<why, two words
  or more>" make task-start F=<n> T=<tasks>` (new); the Stop's `the scheduling policy's pick could not be read: <path>: <error>; `
  prefix (new). Guard-log rules: `not-policy-first` (was `not-performance-first`), `sched-ok` (was `perf-later-ok`),
  `<var>-no-reason`, `policy-unread` (new).

### T104 Approach (checklist part A)

1. **The goal, in the world.** The Stop's "start the next" and `make task-start` name and hold to the policy's pick, so a process bugfix goes first as performance work does, by one reader (US6).
2. **The constraints.** FR-011 (the rules it replaces, `next_performance` among them; the departure's escape), T81's rank, T82's `departs` test (steps 1-2), T94's startability reading, 451 FR-013 and T102 (a waiting task skipped).
3. **Where each comes from.** G: the GM 2026-11-28 (request.md's last section), 2026-11-20. R: spec.md US6, FR-011; T82's handoff (NOT DONE item 3); T81, T82 and T94's sections. O: the red-first counts above.
4. **Do they describe the world here?** On fixtures (`world` in the set-down tests, `repo` in the gate's), 2026-11-28, and the live clone's ranking 78.5 and 71.5 ms, measured 2026-11-28 (T82's build half, a scratch timing test in a debug build), which the Stop and a start now pay once each.
5. **The order.** After T82 and T94 (lands after T82, its box); before T111 (the join) and T83 (the replay).
6. **The exits.** Green: `make builder-checks CRATE="rust/guard/shared rust/gate/crates/task rust/guard"` and the set-down suite. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks` green over the three crates (653, 167 and 638 passed), `tests/hooks/test-set-down-hooks.sh` 46 of 46 and the coverage of `rust/guard/shared` and `rust/gate/crates/task` clean, 2026-11-28.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The Stop names an open `[bugfix]` task first, and `make task-start` refuses a start below it, where both named and held to performance work alone by a rule of their own.

**Found and left?**
- `startable` and `policy_departure`'s own rank of the asked work duplicate T94's skip and T82's `asked`/`departs` once those carry. Not fixed here: neither is in this base, and adding the same names here would merge clean and fail to compile. Filed as T111; lands before T83.
- `tests/hooks/test-set-down-hooks.sh` section 14's "a prompt while it waited" case failed 1 of 3 runs under load (a 0.5 s sleep against a 2 s idle wait), observed 2026-11-28, method: three runs of the suite in this tree at load 23 to 32; a red suite on correct code. Not fixed here: a timing case of 451 T183's, beside this task's one changed line of the suite. Filed as T112; lands before T83.

**Performance work?** no - it moves two readers onto the scheduling policy; it makes nothing faster.


<!-- plan-archive: archived 2026-11-28 -->
### T113 (a hand landing exited 2 after 39 s, the lane tree's guard build stamped failed, while batch 461-6 carried in the same tree, observed 2026-11-28 ~13:30Z, method: the session's landing output and the lane's log, and the runner stopped by hand three times overnight for the same, observed 2026-11-28, method: the session's own make lane-stop NOW=1 calls)

- **Approach**: one lock over the lane's tree, taken by every writer of it: the runner's batch step, its resume, a start's reset and build, and `scripts/land-alone.sh`. It REUSES `land-alone.lock` of the git common directory, the lock the script took since 451 T88 (one landing alone at a time), and not the runner's `l7r-lane/lane.lock`: the runner holds that for its whole life, its idle hour (`LANE_IDLE_S`) included, and `make lane-start` and `make lane-stop` read it as "a runner lives", so a hand landing waiting on it would wait on an idle runner. The new module `rust/gate/crates/lane/src/tree_lock.rs` takes it (`take` tried, `wait` blocking on one `flock -x`, never a poll), names the holder in the file's text for a waiter to say, and lets go by `flock -u` on drop; a test pins the script to the same file. Measured for the knob, 2026-11-28, read from the clone's `l7r-lane/lane.jsonl`: the 13 batches with a `landed` line took 19.9 min at the median, 45.2 min at the 90th percentile and 290.5 min at the most (each line's `minutes`), and its 27 `run` lines took 7.6 min at the median, measured 2026-11-28 (the same read).

| writer of the lane's tree | before | now |
|---|---|---|
| the batch step (`run::step`: `bring`, the carry, `make land`) | nothing between it and a hand landing | the lock TRIED first; held by another, the step is put off to the next poll (`Ok(false)`): no batch formed, no `batch` line left open, the tree not brought; held, it names `the lane's batch <id> (runner pid <n>)` |
| the resume of an open batch (`run::resume`) | nothing | the lock WAITED for: the batch is open, and the step passes an open batch by, so only the resume runs it |
| a start's reset (`reset_stopped`) and build (`prebuild`), in the starter's process | nothing | under the lock, tried; held by a hand landing, both are left to the runner (which brings the tree itself once it holds the lock) and the start says so, naming the holder; the spawn goes on |
| `land-alone.sh` step 1 | `flock -n`: refused at once by another landing alone, and nothing against the runner | `flock -n`, else waits up to `LAND_ALONE_WAIT_S` saying on what, then refused naming the holder (exit 6, `REFUSED_FIRST`, so the clone's landing writes its `end` and exits 2); the file opened without truncating (`exec 9<>`), its own words written once held |
| the landing inside the script (step 6) and what it leaves running | inherited fd 9: a detached child (the fresh block's cohort) kept the lock past the script | `9>&-` on step 6: the lock is the script's alone and ends with it |

### T113 Approach (checklist part A)

1. **The goal, in the world.** A hand landing and a lane batch never write the lane's tree at once: whichever comes second waits for the first, and a hand landing that waits past its bound is refused naming the batch, nothing landed.
2. **The constraints.** FR-003 (the lane runs in its own worktree), FR-008 (no check dropped: both landings still run the whole `make land`), D1 (the lane's tree is `<clone>-land`, the tree land-alone already used), T29 (`route.rs`: a landing outside the lane is the recorded escape `LAND_HERE_OK`, for the lane's own failure).
3. **Where each comes from.** O: the observation of 2026-11-28 ~13:30Z (T113's line); O: the batch durations above; R: the spec and plan say nothing of a hand landing beside a batch in flight (FR-001 to FR-011 and D1/D11 name the tree and the escape, not its sharing), so the choice is the session's, made by the easier route the brief allowed: BOTH halves - a bounded wait, then a refusal naming the batch.
4. **Do they describe the world here?** The collision is the lane's tree shared by two writers with nothing between them: read in `land-alone.sh` (step 4 resets the tree `--hard` and cleans it) and `runner/run.rs` (`bring` resets it, the carry picks onto it, `make land` gates it); and `runner.rs`'s `start`, which resets and builds it in the starter's process.
5. **The order.** After T29 (the route) and T55/T72 (the start's reset); before the lane runs unattended beside hand landings again.
6. **The exits.** Green: the nine new tests red on the old code and green on the new (measured 2026-11-28 (make rust-test ONLY= on each crate, before and after the change)), the two crates' first-tier checks green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: the lock's takers are the four writers read above; `make land` in the lane's tree by hand (no script) is the route's own landing and takes no lock - it is the batch's own `make land` too, which must not wait on its parent.
8. **The budget.** One landing.
9. **Done, measured.** `make rust-test CRATE=rust/gate/crates/lane ONLY=tree_lock` (the module's six and the run's four) and `ONLY=runner::start_tests`, and `make rust-test CRATE=rust/gate/crates/land ONLY=land::alone::tests::tree_lock` (three), green.
10. **Before moving a constant.** `LAND_ALONE_WAIT_S`, new: a GUESS knob of 1800 s, past the median batch (19.9 min) and short of the 90th percentile (45.2 min), recorded beside it in the script; no claim moves.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A reader of the lane sees no hand landing ejected or exited 2 for a batch carried under it, and no batch carry or build failing for a hand landing's reset: the defect is a wrong outcome (a failed landing and a stamped-failed build), not a difference.

**Decisions.**

- D1: the lock reused is `land-alone.lock`, not `lane.lock` (why: the Approach). GUESS? No - read from the code.
- D2: the runner's step TRIES the lock and is put off while it is held, rather than blocking: its loop must still reach the stop request (`make lane-stop` waits `STOP_WAIT_S`, a GUESS knob of 10 s) and the idle clock. The resume WAITS, since an open batch is run by the resume alone.
- D3: a hand landing WAITS, bounded, then is refused naming the holder - both halves of the task's line, as the spec and plan are silent (Approach 3); `LAND_ALONE_WAIT_S` a GUESS knob (Approach 10). The refusal names `make lane` and the knob.
- D4: a start whose tree is held leaves the reset and the build to the runner and still spawns it: a reset under a hand landing destroys its tree (step 4's tree reset again), where a start that spawns nothing would leave the hand-ins waiting for the next start.
- D5: the script's fd 9 is closed for step 6 (`9>&-`): the lock is held by the script's shell for its whole run and by nothing it starts.

**Found and left?**

- A start whose tree is held still spawns the runner through the lane tree's launcher, which builds the lane's `l7r-gate` where stale, in that tree, while the hand landing runs there; the start can then say "holds no lock after 5 s" (`START_WAIT_S`, a GUESS knob) of a runner that comes up after its build. Not fixed here: the launcher's build is every `make` of the tree's, the hand landing's own included, and moving the runner's build under the lock is a change to the launcher, not this lock. Filed as T115; lands before T30.
- While the runner waits on a hand landing, nothing on the lane's log or in `make lane` says so: a hand-in shows `waiting` with no word of why. Not fixed here: it needs a new lane-log event (data-model.md's table). Filed as T116; lands before T30.

**Performance work?** no.


<!-- plan-archive: archived 2026-11-28 -->
### T95 (an `integrate` repair entry - T19's failed push, T25's carry conflict or failure - was passed over as "no kind make builder-brief takes yet: brief its builder by hand", so each cost the coordinator a hand brief; filed from T25's found-and-left, 2026-11-28)

- **Approach**: `rust/guard/shared/src/builder_queue/repairs.rs`: `Repair::brief_kind` - `fix` for kind `integrate` (`INTEGRATE`), the kind itself otherwise - is what `command()` prints and what `offer` asks of `KINDS`, so `make builder-next`, `make queue` and `make builder-done`'s step 1 offer an integrate entry READY as `make builder-brief T=<tasks> F=<n> KIND=fix REPAIR=<r>`; `crates()` names no crate from its units (conflicting files, a carry's stop lines, a push line - one ending in `build` or `test` was read as crate directories); `read()` names its push's output (`why` `push`) or its carry's log, with a conflict's files, the first `NAMED` (5) and `(+k more, in the log)`. `rust/gate/crates/task/src/builder_brief.rs`: `repair_of` matches the brief's kind against `brief_kind`; the block's REPAIR line (`repair_line`) names the entry's shas, `integrate: carry in conflict` / `carry failed` / `push failed twice`, and "resolve what stands unmerged, `git add` it, make it green", then the read; its handout asks `take ... conflict-kept`. `builder_tree.rs` threads that word to `build_on` (`builder_done.rs`), which, where the LAST change's apply stops with paths unmerged, leaves them in the tree for the builder, logs its `builds-on` line as for a clean apply and says `IN CONFLICT - left unmerged for the builder: <paths>`; any other handout over a conflict is refused as before. The builder resolves, `git add`s and hands in; its done answers the entry (`repair_of`). Measured 2026-11-28: red first, `make rust-test CRATE=rust/guard/shared ONLY="builder_queue::repairs"` with a `brief_kind` that returned the entry's own kind, 2 of 7 failed (the offer passing r3 over, the reading); the task crate's `an_integrate_repair_is_briefed_as_a_fix_its_conflict_left_in_the_tree` and the queue's `an_open_repair_entry_is_named_before_the_queue_s_next_entry` red among T96's 5 of 35; after, all green. The block with the conflict's line, measured in that test with the lane's real attempt path under the clone's `.git`, stays under the prefix guard's 2,000 characters (2,025 with the first, longer wording).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **Briefed as `KIND=fix`, `integrate` added to no `KINDS`.** `KINDS` is read by the brief guard's marker, the queue's parser and the hand-in's section asks; an integrate builder's work is a fix's (bring the change onto main, make it green, its section and review). Label: the algorithmically easier route, the record silent on an integrate builder's kind.
2. **The conflict left in the tree for an integrate repair's handout.** Its builder's job is the conflict; refusing the handout over it (today's rule for every handout, T09) would offer a command that refuses, which the module forbids. Only the last change's conflict is kept, so nothing is stacked over unmerged paths (git picks nothing over them): every `conflict` and `carry` entry has one change (T25), so each is handed out whole; a `push` entry of several changes whose EARLIER change conflicts on the handout is still refused - a narrowing, filed as T102 below. Label: the easier route; D3 step 3's resolve-and-`git add` for a hand-in's conflict, read for a handout's.
5. **The shas the REPAIR line names are the entry's `changes`** - its `eject` lines' changes (`repairs::open`, 461 T15's rule), never the entry's `ejected` alone. Label: T15's Decision 7, kept.
3. **The clone's HEAD as the base, not `origin/main`.** Every handout starts there; phase 2 refuses a handout while the clone holds commits `origin/main` lacks (D13), so the two agree when it is given; where the clone is behind and the change applies clean there, the hand-in's own apply onto `origin/main` meets the conflict and leaves it for the same builder (D3 step 3). Label: the easier route.
4. **Five conflicting files named, the rest in the log.** Label: GUESS knob (`NAMED`): the block's 2,000-character cap.

### T95 Approach (checklist part A)

1. **The goal, in the world.** A failed push's or a stopped carry's repair entry is handed to a fresh builder by the command `make builder-next` prints, its brief naming the change, its tasks, its conflicting files and its log, the conflict standing in its tree to resolve.
2. **The constraints.** 461 D7 (each repair to a fresh builder with its attempt file), T16 (the repair offered first), T19 and T25 (the integrate entries), T09 (a handout builds on done commits), the prefix guard's 2,000 characters.
3. **Where each comes from.** R: plan.md D7; data-model.md, "A repair entry"; tasks.md T95; T25's found-and-left. O: `l7r-lane/repairs.jsonl`'s r4 (462 T321, `integrate`, `conflict`, one file), read 2026-11-28.
4. **Do they describe the world here?** Yes: the task test files r4's shape - an integrate `conflict` entry whose change no longer applies to a moved clone - and runs `make builder-next`, `make builder-brief` and `make builder-done` on it.
5. **The order.** After T16, T19, T25; with T96 (one builder: a push entry is a several-change entry); before T29.
6. **The exits.** Green: the crates' tests and `make builder-checks` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The red-first counts above turned green, 2026-11-28.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A wrong outcome fixed: every integrate repair needed a hand brief, against D7's fresh builder by command.

**Found and left?**

- A `push` integrate entry of several changes whose earlier change conflicts with the clone's HEAD on the handout is refused, the tree put back, so its brief still costs the coordinator a hand brief (D7: "it applies them onto current origin/main ..., resolves what stopped the push, and hands in once"). Not fixed here: it needs the handout to stop at the first conflict and hand the builder the changes not yet applied, each logged `builds-on` so one done supersedes every ref - a new step of the brief's and the hand-in's, past this builder's three jobs; the plan review's round 1 ruled the narrowing (2026-11-28). Filed as T102; lands before T29.
- Two files passed the 1,000-line bar with this change (`builder_done/tests.rs` 1,143 lines, `builder_tree.rs` 1,012, measured 2026-11-28 (`make quick`'s file-scale check, run by `make task-add`)): fixed here, split - the repair tests to `builder_done/tests/repairs.rs` (the parent 851 lines after, the new file 305, measured 2026-11-28 (`wc -l`)), `Env` and its program words to `builder_tree/env.rs` (933 and 91, measured the same way).

**Performance work?** no


<!-- plan-archive: archived 2026-11-28 -->
### T96 (a repair ejecting several changes could not be handed out: `make builder-brief REPAIR=r3`, six changes of 462 batch 462-3, 2026-11-28, applied the first and refused the second for its staged paths; a plain bundle `T="T550 T301"` the same)

- **Approach**: the refusal was the no-commit door's, not the loop's: `build_on` (`rust/gate/crates/task/src/builder_done.rs`) already applied each of `to_carry`'s commits in turn, oldest first, but `carry/apply.rs`'s `apply` opens on `unfinished::refusals`, whose "N staged path(s) stand uncommitted" refusal is exactly what the first apply leaves. Probed 2026-11-28 (method: `git cherry-pick -n` twice in a scratch repository): a `-n` pick picks against the index, so a second stacks over the first's staged paths cleanly, and a conflict between them stands unmerged as in any pick. So: `l7r-gate land --carry --no-commit --stacked "" <sha>` (`carry.rs`'s command line; the flag is the no-commit form's alone, the usage says so) passes over the staged-paths refusal and nothing else - a pick in progress and a path unmerged are refused stacked as unstacked; `apply(root, sha, stacked)` takes it, the hand-in (`hand_in.rs`) asking it unstacked, its base clean. `build_on` asks every commit after the first `--stacked`. The builder hands the changes in as ONE commit: `make builder-done T=<every task of the entry>` commits the tree once (the brief's HAND IN line already names the bundle), and each `builds-on` line's ref is superseded by it - the brief's REPAIR line now says "in order, one over the other, handed in as ONE commit" where it names several. The plain bundle of two tasks each with a done commit runs the same `build_on`, so it is fixed by the same change. Measured 2026-11-28: red first, `make rust-test CRATE=rust/gate/crates/land ONLY="land::carry::tests::no_commit"` 1 of 10 failed (the new stacked test: the flag unknown, the second apply refused); `make rust-test CRATE=rust/gate/crates/task ONLY="builder_done builder_queue"` with the four source files at HEAD, 5 of 35 failed - T96's `a_repair_of_two_changes_is_handed_out_stacked_and_handed_in_as_one_commit` (its stand-in door refuses staged paths without `--stacked`, as the real one does) and the two cold-handout tests below, beside T95's two; after, all green.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **The carry's own stacking (`--stacked`), not a scratch commit between applies.** Label: the algorithmically easier route, the task line offering both. A scratch commit per apply would need `git reset --soft` back to the handout's base to leave the work uncommitted for the hand-in (which applies only its scratch commit's delta over HEAD), and a soft reset dies on unmerged entries, so a conflict mid-stack could not be left; the flag is one filter in `apply` and keeps HEAD at the base throughout.
2. **A flag, not dropping the refusal.** A hand `make carry` over someone's staged work still refuses as before; only a caller that stacked the paths itself says so. Label: the easier route, the record silent.
3. **The order of the changes is `to_carry`'s, oldest first by author time** - the carry's order (451 T397), not the `eject` lines' order. Label: the easier route: one order for every apply of done commits.
4. **A conflict between two stacked changes is refused as any handout's** (the tree put back, the carry named), except T95's kept conflict, which is the last change's alone. Label: the easier route.

### T96 Approach (checklist part A)

1. **The goal, in the world.** `make builder-next`'s repair command for an entry of several changes hands its fresh builder a tree with every change applied, and the builder's one hand-in answers the entry; a bundle whose tasks each have a done commit is handed out the same way.
2. **The constraints.** 461 D7 (a repair to a fresh builder), D14 (a later hand-in supersedes the done ref), T05's no-commit form and its verified end, T09's handout building on done commits.
3. **Where each comes from.** R: plan.md D7, D14; tasks.md T96. O: the refusal of 2026-11-28 quoted in the task line; the scratch-repository probe above.
4. **Do they describe the world here?** Yes: the land test runs the real `apply` and command line on a scratch clone; the task test runs `make builder-brief`'s and `make builder-done`'s own code with a stand-in door holding the real one's contract (staged paths refused unless `--stacked`).
5. **The order.** After T16 and T09; beside T95 (one builder); before T29.
6. **The exits.** Green: the crates' tests and `make builder-checks` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The red-first counts above turned green, 2026-11-28.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A wrong outcome fixed: a repair of several changes, and a bundle of two done tasks, could not be handed out at all, so each cost the coordinator a hand carry.

**Found and left?**

- A COLD handout (no pool tree free, a new one made by `make_cold`) never built on its tasks' done commits: only the warm path called `build_on`, so a repair's or a closing half's builder handed a new tree started without the work its brief said stood applied. Fixed here (`builder_tree.rs`'s `take` asks `build_on` after `make_cold`, releasing the tree on a refusal), pinned by `a_cold_handout_builds_on_its_task_s_done_commit_as_a_warm_one_does` and `a_cold_handout_whose_apply_does_not_end_verified_is_refused_and_released`; observed 2026-11-28, method: every caller of `build_on` and every path of `take` that hands a tree out, read.

**Performance work?** no

<!-- plan-archive: T95 to T95 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T109 (batch 461-5's r7 and r8: a first-pass hold ejected T36 and T87 as reds; carries the round arbiter's tooling fix ask:lane-T301)

- **Approach**: the lane read a landing refusal as a change's red. Three shapes, measured 2026-11-28 from `.git/l7r-lane/lane.jsonl` and the attempt files: (a) a first-pass HOLD (`held by T107 ... - and T36 cannot land beside it`, 461-5-3.log) placed on T36 by the path `rust/gate/CLAUDE.md` its text names and ejected `red` as r7, and again inside a halving as r8 (461-5-6.log, T87), though it ends when T107 lands; (b) a first-pass row naming its task (`T560: tick: refused - the round arbiter's tooling fix is open`, 462-10-2.log) ejected `red` as r15, a pin; (c) `land: refused before the ticks` after a green gate (461-5-7.log, `red: []`; 462-9) read as unplaced and halved, ejecting T95/T96 `inferred` (T117) and pinning T301 (`ask:lane-T301`). The fix, in `rust/gate/crates/lane`: `attribute::refusal` reads a hold row by the tasks of its ` - and <tasks> cannot land beside it` clause (`land/ready.rs`'s `hold` names every task of the landing), never by a path, as `Refusal::Held` - its changes leave the set, neither landed nor ejected, a halving under way ends, the rest runs again, and once the batch ends (ended, so the holding task's own hand-in is not stuck behind an open batch) the runner stops with one `owed` line naming the waiters and the row's `make land` commands, rather than form them again every poll; a row naming changes (`Refusal::Named`, now with each change's rows whole) routes each as a repair entry `why` `refusal` with the rows for their commands, which `tripwire::PINS` does not hold, so no pin and no trip, and is never halved; a `land: refused before the ticks` line (`run::TICKS`) stops the runner with the batch open, nothing ejected or halved. The ruling's second half: cargo's `thread '<test>' panicked at <path>:` line is a `<file> test` unit (`rust/` + its path); where a change's delta holds that file it stands in for its crate's `test` unit, so the culprit is placed, not halved over the crate's members (461-4-1.log's bundle test); one no change holds is dropped and the crate's unit stands. A row naming no change, a hold naming none of the batch's tasks among them, still stops the batch open (T15). T117's remaining part (a ledger refusal written or recarried and the batch rerun by the lane itself) is left to T117, filed in a hand-in not yet on main: the runner now stops with the batch open and the refusal's own `make ledger-owed` command in its line. Red-first: the three hold.rs tests failed 3 of 3 on the old code (each `step` returned Ok, the batch ended with its ejections), then the refusal and failing-test tests 2 of 2 (`why` `red`; `Candidates([0, 1])`); green after, the T24 two-change test and T15's task-row test restated (`refusal`, the row whole).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| hold a wait, refusal routed, ticks stop, test placed | `runner::run::tests::hold` (its tests), `attribute::tests::a_failing_test_names_the_change_that_holds_its_file_over_its_crate_s_others` | n/a (lane crate only) | none | none |

### T109 Approach (checklist part A)

1. **The goal, in the world.** A landing refusal that is bookkeeping - a hold, a first-pass row, a refusal before the ticks - never ejects a change as a red or pins its task; a hold's changes wait for its task to land; a failing test is placed on the change that holds it.
2. **The constraints.** FR-004 and D6 step 2 (a red placed by the record, else halved), D7 (repairs), 461 T18 (the pin: `red`, `inferred`, `unplaced`), T15's plan review (a row naming no change stops the batch open), the round arbiter's ruling on `ask:lane-T301`.
3. **Where each comes from.** O: lane.jsonl lines 185-206 and 243-252 (batches 461-5, 461-7, 462-10), attempts 461-5-3..7, 461-7-2, 462-10-2, 461-4-1; R: specs/462-efficiency-backlog/arbiter.jsonl `ask:lane-T301`; G: none beyond the ruling.
4. **Do they describe the world here?** Yes: the incident rows are the fixtures, cut, in hold.rs and attribute/tests.rs.
5. **The order.** After T15, T24, T76, T78, T86; before T117's remaining part.
6. **The exits.** Green: the lane crate's tests and the builder checks. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The four hold.rs tests and the failing-test attribute test green; `make builder-checks CRATE="rust/gate/crates/lane rust/gate/crates/land"` green.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The lane's owed lines: a held or refused change no longer reads `ejected -> repair` with a pin toward the arbiter, a green-gate refusal no longer halves the batch, and a test red names its culprit rather than every change of its crate.

**Found and left?**
- A held change is the oldest waiting hand-in, so `batch::form` forms nothing of another feature behind it until its hold ends (the holding task's hand-in, which forms beside it where it follows it in the same feature): observed 2026-11-28, method: `batch::form`'s rule read (the oldest waiting first, cut at another feature). Not fixed here: changing the batch order is D5's rule, outside this defect. Filed as T123; lands before T110.

**Performance work?** no


<!-- plan-archive: archived 2026-11-28 -->
### T110 (a handed-in task's started mark held the lane: 461 T107's mark in diagram-backlog-t269, started 11:42Z 2026-11-28, stood after its builder-done released the tree, and batch 461-5 ejected T36 (r7) and T87 (r8) 'held by T107' until the session ran `make task-unstart T=T107` at 12:23Z)

- **Approach**: `make builder-done`'s keeping step (`Found::kept_in`, `rust/gate/crates/task/src/builder_done.rs`), which both the plain done and the hand-in (`land/hand_in.rs`, step 8) end in, now ENDS THE TASKS' STARTS IN THEIR TREE after the release: the new `l7r_shared::speckit::marks::end_in(common, tree, feature, tasks)` removes the marks of those tasks of that feature that the pool tree wrote (both mark layouts; a bundle's one mark with its first task; the feature named by number or by directory, as `marks::remove` names it), leaves every other tree's, task's and feature's, and prints one line when it ended any. CHOSEN: the first of the brief's two options, but WITHOUT an `unstart` row - the form the landing's own sweep (`marks::remove`) already takes. Why not an `unstart` row: `marks::live_starts` erases with it every earlier start of the task in that tree, and the start log is read as "was it started" by the landing's ready-beside rule (`land/ready.rs`, `not_ready`: a task with no live start is refused "never started" beside another started task - so the lane's later landing of a handed-in task beside a started one would trade this hold for that refusal), by the time breakdown's first start (`live_starts`' own doc names that cost), and `event_log_hooks/filed.rs`' `pool_task` doc already records "its undo at release would erase the builder's own earlier starts" as the reason a release writes no start row. Why not the readers taking a handed-in task's mark as no hold: the mark would still name the tree's task to `marks::of_tree` (decide, the review-round guard) for the tree's next builder, and every reader of the marks would have to learn the pool's done refs. The holds read the marks alone (`speckit::holding_for` over `marks::all`), so removing the mark ends the hold; the log keeps a start no mark answers, which holds nothing. `marks.rs`' module doc restated to say so. The phase-sources hold (`phase-sources.json`, which `make task-unstart` lifts) is left: it guards the stage's old code until the work LANDS, and the hand-in has not landed it. Out of scope, T109's: how the lane reads a first-pass HOLD row.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| end the tree's marks at hand-in | `builder_done::tests::a_hand_in_ends_its_tasks_marks_in_its_tree_and_nothing_else` (red on the old code: the b1 T01 mark left) and `speckit::marks::tests::a_hand_in_ends_its_tree_s_marks_of_its_tasks_alone` | n/a, tooling | none | `make task-unstart` in the tree, as the session did |

### T110 Approach (checklist part A)

1. **The goal, in the world.** A task handed in from a pool tree holds no landing and names no tree's work: its start ends in that tree the moment its work is the lane's (or `make land`'s).
2. **The constraints.** 461 US2/D3 (the hand-in, `Found::kept`); 451 T369 (one mark a task a tree: another tree's mark stays); 451 T359 (the start log's filter); 451 T101 (ready-beside reads the start log); T109 owns the lane's reading of a hold.
3. **Where each comes from.** O: the lane's batch 461-5 attempts (`.git/l7r-lane/attempts/461-5-3.log`), T107's mark and the 12:23Z unstart, as T110's line records them; R: `marks.rs`, `land/ready.rs`, `event_log_hooks/filed.rs` docs.
4. **Do they describe the world here?** Yes: the red test reproduces it - a mark written by the pool tree, `holding_with` from that tree listing T01 before the hand-in; on the old code the mark stood after `make builder-done` (assertion at the marks left: `b1 9001-x T01` still listed).
5. **The order.** Independent of T109; lands in any order with it.
6. **The exits.** Green: both new tests pass and the crates' builder-checks are green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** After a hand-in, `holding_with` from the tree no longer lists the handed-in task, another task's mark there still holds, and `task-starts.jsonl` is byte-for-byte unchanged (the new test).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The finding it breaks: a handed-in task's stale mark held the lane's batch and ejected two changes as reds.

**Found and left?** none - the 451 T104 mark of 2026-11-26 that T110's line names stood in the clone, not a pool tree, and T104 is ticked (`archive/tasks-done/002-T89-T160.md`); a ticked task's mark holds nothing (every hold asks for an open box), so it is no defect and is not filed.

**Performance work?** no

<!-- plan-archive: archived 2026-11-28 -->
### T122 (batch 461-7 stopped at attempts 2 and 3 and batch 462-10 at attempt 1, 2026-11-28, on the coordinator's own check passes with no ledger row)

- **Approach**: under the lane a `ledger-owed --refuse` counts only the passes tied to the batch's own tasks (`Side::Own`), leaves another open task's as before, and leaves the rest - the session's own - to the session's own push, said on a note line. One rule in `reviews`' `ledger_passes` (`left/lane.rs`, `left::split_lane`, `landing_of`), so all three asks change together: `land`'s first pass and its ask after the claims wait (`cheap.rs` `ledger_refusal`, in process through `Env::of_process`) and the push's `ledger-owed --refuse` row (`cohort`'s `push.rs`, a subprocess of `sync-with-main.sh done`, which inherits the lane's variables). At the push, which names no landing, the batch's feature and tasks come from `SPECIFY_FEATURE` (the runner's) and `L7R_LAND_TICKS` (the landing's). A run is the lane's only where `L7R_LANE_BATCH` is set, the ledger's repository is the registry's lane tree, and that batch is open in `l7r-lane/lane.jsonl` - the tripwire's stand-down reading (`tree`'s `state.rs` `lane_run`). Measured 2026-11-28 (replay: the clone's pass log, the ledger as it stood before each hand-written row - `6d0bf905af^` and `7a6a643eb4` - and `--refuse --landing --tasks` as the first pass asks): 461-7 (T36 T87) was refused on 5 passes - its two own plan reviews (Own, the landing's own write takes them), an escalation-check and two spec-fidelity-verify rounds (each Unowned: no task named, no pool tree held); 462-10 (462 T560) on 1, the round-2 verify (Unowned). Each would be left under the rule.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the lane's refusal counts only its batch's own tasks' passes | `left/lane/tests.rs`: 1 failed, 2 passed on the old code; 3 passed after | new | none (no engine code) | none |

### T122 Approach (checklist part A)

1. **The goal, in the world.** A lane batch stops only on passes its own tasks owe; the coordinator's own passes never stop a batch, and are still refused at the coordinator's own push.
2. **The constraints.** The task line (the lane's first pass judges only the batch's tasks' passes, the session's left to its own push); the brief (a hand landing unchanged; stay out of `rust/gate/crates/lane`); 451 T147, T157, T305 (who owes a pass); 451 T413 (no ledger refusal after the gate).
3. **Where each comes from.** G: none beyond the task line. O: the replay above and the attempt logs `.git/l7r-lane/attempts/461-7-2.log`, `-3.log`, `462-10-1.log`.
4. **Do they describe the world here?** Yes: the replay reproduced each refusal and read each offending pass's side.
5. **The order.** After 451 T305 (pool holds); beside T109 (how the lane classifies a first-pass refusal), which this does not touch.
6. **The exits.** Green: the lane tests (`left/lane/tests.rs`) and the crates' first tier green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make rust-test CRATE=rust/gate/crates/reviews ONLY=reviews::ledger_passes::left::lane`: 3 passed (1 failed on the old code); `make builder-checks` green on land, reviews, measure and pages.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** A lane batch is no longer stopped (its runner halted, the session interrupted to write rows) on passes none of its tasks owes; the session's push still refuses them.

**Decisions.**
- D1: the rule lives in `reviews`, not `land`: narrowing only `cheap.rs`'s ask would move the refusal past the gate to the push's row (451 T413's failure, a gate run lost), and the push's row is a fixed table row in `cohort`. Chosen over a `--lane` flag passed by `land` and `cohort`, which would need both crates and still miss the push's inherited environment.
- D2: the variable alone does not make a run the lane's (an unrecorded escape otherwise); the lane's tree and the open batch are asked as the tripwire's stand-down asks them.
- D3: under the lane an Unowned pass (no task readable) is left, never refused: the batch cannot write it, and the session's push - not the lane's - refuses it as before. A pass of a batch task already ticked at the push reads Unowned too and goes the same way.
- D4: `Env` gains a `lane` field (`Lane`, `of_process`), so the two struct literals outside `reviews` (`pages`' `runner/work.rs`, a page session's write, and `measure`'s `feature_report` tests) name it - its default, no lane.

**Found and left?** none

**Performance work?** no

<!-- plan-archive: archived 2026-11-28 -->
### T125 (the round arbiter's tooling fix on `ask:lane-T82-T94`: batch 461-10's attempt 2 was red in one hook case of 119, l7r-guard.sh's load-timed `slow: one build tried`, and the lane ejected 461 T82/T94 for it at a second pin, observed 2026-11-28, method: `l7r-lane/attempts/461-10-2.log`, the lane's log and the ruling in `arbiter.jsonl`)

- **Approach**: a new module, `rust/gate/crates/lane/src/runner/run/flaky.rs`, called from ONE point of `run.rs` - `run_batch`'s `Attempt::Red` arm, before `Run::red` places, halves or ejects anything. Where the red attempt's gate was red in `hooks-test` and nothing else (Decision D1) and the attempt's units name a suite, the lane runs `make hooks-test` in its tree, under the tree lock the batch step already holds (`step` takes it before `run_batch`), its output kept as `l7r-lane/attempts/<batch>-<n>-hooks.log`. How a suite is run alone, read 2026-11-28 in the Makefile's `hooks-test` recipe and `tests/hooks/hookrun.sh`: a job is stamped at its content key only when green, and a stamped suite is skipped, so a second `make hooks-test` on the same tree runs the failed suites and nothing else of the gate beside them; driving `hookrun.sh` by hand would need the recipe's keys and exports. The cost this answers, read 2026-11-28 from `l7r-lane/lane.jsonl`: batch 461-10's attempt 2 ended at 28.1 batch minutes (7.2 of them the attempt's own, its `run` lines' difference), then an ejection at a second pin and one arbiter round, for a case that also failed twice that day on trees without the change (14:10:51Z and 15:07:41Z, the kept logs under `l7r-hooks-failed/`).

| the re-run's end | before | now |
|---|---|---|
| every failed suite green alone | the red placed or halved, a change ejected | one `flaky` line (`n`, `suites`, `logs` - the kept logs the gate's `HOOK TESTS FAILED` lines name - `rerun`, `tree`, `again` true); the SAME SET runs again whole as the next attempt, as after a first failed push; nothing placed, halved, ejected or pinned |
| some suite green alone, another red again | every suite's change a candidate | a `flaky` line of those that passed (`again` false); the red's units and verdict read again from the re-run's output, so only the suites still red name a change; then FR-004 as before |
| every suite red again, a re-run naming no suite, or one that could not be written | - | the red goes on as it was, FR-004's |
| a gate red in another phase too, or a hooks red naming no suite (nothing to run again) | - | no re-run; the red goes on as it was |
| the set run again for a flaky suite and red in `hooks-test` once more on the same content of the tree | - | no second re-run on that content; the red goes on as it was (Decision D3) |

### T125 Approach (checklist part A)

1. **The goal, in the world.** A batch whose gate is red only for a hook suite that passes when run alone lands in that batch, one more gate later, with the suite filed on the lane's log with its kept log; no change is ejected, pinned or sent to the arbiter for it.
2. **The constraints.** FR-004 (a red batch: attribute, place, eject or halve - unchanged for every red this does not answer); FR-008 (no check dropped: the push still rests on a whole green `make land`); D6 (the attempt files, never overwritten), D8 (the log, an event a transition); the arbiter's ruling (no list of known-flaky suites; the eject path's shape settled before editing `run.rs`).
3. **Where each comes from.** O: the ruling on `ask:lane-T82-T94` (`arbiter.jsonl`, 2026-11-28) and the attempt file it read; O: the Makefile's `done` and `hooks-test` recipes, read 2026-11-28; R: plan D6 step 5, "No retry of a flake (`LANE_RETRY` = 0, GUESS knob ...): a flake costs one halving step", which the arbiter's ruling sets aside for this one red (Decision D7); the spec and plan say nothing of where a flaky suite's row lives, so that choice (the lane's log, a new `flaky` event) is this task's.
4. **Do they describe the world here?** Yes: `461-10-2.log` holds `HOOK TESTS FAILED: l7r-guard.sh (whole log kept: ...)` and `GATE FAILED: hooks-test`, its `run` line's `red` is `["hooks l7r-guard.sh"]`, and the test's fixture is that output cut (read 2026-11-28).
5. **The order.** After T109 (on main). T77/T79's repair (`refs/l7r/done/461-T77`) and T101 edit `run.rs` too and are not on main: this touches one match arm, one doc line and one `mod` line there so their carries meet it cleanly. Before any further 461 landing.
6. **The exits.** Green: the ten new tests green on the new code, the first eight written run on the old code with six red (measured 2026-11-28, `make rust-test CRATE=rust/gate/crates/lane ONLY=runner::run::tests::flaky` before and after the change), the crate's first-tier checks green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make rust-test CRATE=rust/gate/crates/lane ONLY=runner::run::tests::flaky`: 10 passed, measured 2026-11-28 (that command, and `make builder-checks CRATE=rust/gate/crates/lane`: 136 passed).
10. **Before moving a constant.** No constant is added or moved: `halve::LANE_RETRY` stays 0. What moves is D6 step 5's rule, for one red (Decision D7).
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A reader of the lane sees a batch land where it was ejected, and a `flaky` line where a repair entry, a pin and an arbiter's ask stood: a wrong outcome (a change ejected for a test's wall-clock wait), not a difference.

**Decisions.**

- D1: "only red is hooks-test" is read from `make done`'s own words, not from the units: its last `GATE FAILED:` line naming `hooks-test` alone (a red `static`, `format` or `seeds` writes no unit, so units alone would read "static and a flaky suite" as hooks-only), or, where the output holds no such line, its stale-stamp path's line (`make done: ...but the hooks stamp is stale ... running make hooks-test first`): on that path the gate was already verified and only the suites ran, so a red there that names a suite is red in the suites alone and has its re-run too (read 2026-11-28 in the Makefile's `done` recipe).
- D2: a suite green alone makes the ATTEMPT RUN AGAIN WHOLE; it does not turn the red gate's record green. What the push requires, read 2026-11-28 in the Makefile's `done` recipe and the attempt's first line (`land: the green-gate stamp does not cover this content - make done`): a green `make done` over the content, which writes the gate's state (`green-local`) and stamps; the red attempt wrote `failed-gate`. Writing that record by hand for one kind of red is the weakening the brief names, so nothing here writes it: the next attempt's own `make land` is the gate the push rests on, and any other red in it is read as a red. Its cost is small because the second gate reuses each crate's last green result and the hooks stamp the re-run wrote, both keyed by content: batch 462-11's second run over its same one change took 2.0 minutes after a first of 9.0, observed 2026-11-28, method: the difference of its two `run` lines' minutes in `l7r-lane/lane.jsonl`, one observation, a guide and no bar.
- D3: EVERY hooks-only red has its one re-run, and the loop ends by CONTENT, with no count a batch: a set runs again for a flaky suite once on one content of the lane's tree (the `flaky` line's `tree`, its `HEAD^{tree}`, read back from the batch's lines so a resumed batch counts its earlier one). The suites that passed alone are stamped at that content (D2), so the gate run again over it skips them and cannot be red in them; were it red in `hooks-test` all the same on a tree a `flaky` line of the batch already names, the red is read as a red. A later hooks-only red of the batch on other content - a halving's half, the rest after an ejection, the set carried onto a moved `origin/main` - has its own re-run, so no hooks-only red on new content reaches FR-004 without it. `run_batch`'s loop ends as before: a re-run of the same set needs a tree content the batch has not yet run again on, and every other red ejects a change or narrows a halving.
- D4: the row lives on the lane's log as a new event, `flaky` (`log.rs`'s `EVENTS` and data-model.md's table gain it), not in `repairs.jsonl`: a repair entry is handed to a builder and pins its task, and a flaky suite is no change's. It writes no `owed` line: a wake FR-005 does not list (T127 surfaces it).
- D5: where some suites pass alone and others stay red, the red is narrowed to the re-run's units (label: the easier route - `attribute::reds` and `attribute::attribute` over the re-run's output, no new reading); where the re-run names no suite (the guard did not build, a message check), the first reading stands.
- D6: a re-run that cannot be written or started goes on as the red it was, never an error that stops the runner: the red is real until a green re-run says otherwise.

- D7: plan D6 step 5 ("No retry of a flake") is SUPERSEDED FOR THIS ONE RED by the round arbiter's ruling on `ask:lane-T82-T94`: a gate red only in hook suites that pass alone is run again. `halve::LANE_RETRY` stays 0 and keeps its meaning - a halving reads every red set it is told of red at once - because this re-run happens in the runner before the halving hears of the red (`halve.rs`'s doc says so beside the knob); every other red, a hook suite red again alone among them, is still read red at once.

**Found and left?**

- The `flaky` line is read by nobody: `make lane` and the batch's `owed` line do not show it, so a suite filed flaky stays unfixed until someone reads `l7r-lane/lane.jsonl`; and `state_of` (`rust/guard/shared/src/lane_log.rs`) leaves the batch reading `halving` between the `flaky` line and the next `carry` line, seconds later. Not fixed here: it is the status command's and the shared crate's, two more crates than this fix, which every 461 landing waits on. Filed as T127; lands before T30.

**Performance work?** no - a `[bugfix]`, the round arbiter's; the gate and round it saves are in the Approach.

<!-- plan-archive: archived 2026-11-28 -->
### T82 (US6, FR-011, SC-007, part 2: every handout path reads part 1's policy and a departure is refused; the GM 2026-11-28, "our scheduler probably needs some tool-based enforcement of these kinds of prioritizations so that you don't need to remember to do the correct thing in the future")

- **Approach**: THE BUILD HALF (handoff `.git/l7r-handoffs/T82-build.md`, done commit 1136a5f3be, 2026-11-28):
  `policy::Ranking` gains `boards` and `held`; `policy::asked` reads the classes of the work a brief asks for from its boxes and
  `policy::departs` returns the pick where that work ranks below it on step 1 (class) or 2 (form); `builder_queue::idle` became
  `idle_past(clone, builders, skip)` over `ranked`, its cheap exits first; `pool_idle_hooks` takes `SCHED_OK: <the pick's name>
  <ground>` (no ground held, every ground recorded `escaped`) and names the next ranked work in the pick's place; `repairs::KNOB` and
  `repairs::first` deleted (`LANE_REPAIR_FIRST` retired, T81 D6). THE CLOSING HALF: `policy::handout` (new) splits a ranking into
  the unlisted work above the first listed work and that listed work - unless an unlisted task above it outranks it by class or form -
  and `idle_past` and the gate share it; the gate's `rust/gate/crates/task/src/builder_queue.rs` `dispatch` (`make builder-done`'s
  step 1) and `run` (`make builder-next`, `make queue`) read `ranked` through one `said` (`Said`, `Pick`), and the `dispatch_with`
  and `run_with` seams, `unlisted_said`, `repairs_said`, `next_said`, the stopgap `true` and `shared::builder_queue::offer` with its
  test are deleted; `rust/gate/crates/task/src/builder_brief.rs` `departure`, before the tree is taken, refuses a departure naming
  the pick, why and its command (its `make queue-add` where the pick has no line), `SCHED_OK="<ground>"` (`Env.sched`) passing it,
  said on stderr, written `sched_ok` on the brief's line of the pool's log and recorded by the Makefile's `LOGESCAPE` (its export
  and help text; `make builder-next`'s help line; docs/make-targets.html regenerated); `rust/guard/CLAUDE.md`'s `shared/` and
  `pool_idle_hooks` rows. Measured: `ranked()` 78.5 and 71.5 ms on the live clone (a debug test build at load 33.6 on 22 cores,
  2026-11-28 01:42Z, a scratch timing test removed after the run), so each command reads it once and the Stop guard keeps its cheap
  exits ahead of it. SCOPE: the set-down Stop hook's start-the-next (`set_down_hooks::next_performance_in`) and `make task-start`
  single and bundle, which this task's box names, are split off as T104 (filed 2026-11-28, lands after T82): they still read
  `next_performance` here, and `PERF_LATER_OK` stays their escape until T104.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: guard and gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **Only steps 1 and 2 depart** (the class, the feature's form); the caller's feature, the name order and a queue's own order are
   tie-breaks. Label: FR-011's words set only classes and forms; were step 4 counted, the committed record, with no feature line,
   would refuse every brief but the lowest-numbered feature's.
2. **`SCHED_OK` at the Stop names the pick it passes over** (`SCHED_OK: 461 T83 <ground>`, a name matched whole) and the next ranked
   work is named in its place, or the Stop is quiet when none is left. Label: FR-011's "the pick cannot be worked yet for a reason
   the tool cannot see"; the easier route.
3. **Listed work that an unlisted task above it outranks by class or form is named by no handout path** (`handout`): its brief is a
   departure the brief refuses, so the step is the line owed, and `make builder-next` says the held-back READY entry. Label: the
   easier route that keeps every command a handout path prints one the brief takes (pinned by the brief test's last part).
4. **A re-brief of tasks a held tree already holds is no departure**: it spends no free builder. Label: a decision where FR-011 is
   silent; its refusal is about where free builders go.
5. **A `REPAIR=` brief is asked with its own tasks**, which `repair_of` already holds to the brief's, so a repair pick briefed is the
   pick itself. Label: the easier route.
6. **`F=` on `make builder-next` and `make queue` prefers, never restricts**: the pick is the whole clone's, `F=` its step 3 and the
   queue listed. Label: FR-011, "every handout path reads the one policy"; the per-queue pick was a rule of its own.
7. **A ready repair after the pick is no longer listed** (only the repairs passed over, with why): it is ranked work like any other.
   Label: the easier route.

- Red first: the build half's `the_2026_11_28_case_the_stop_guard_names_461_s_phase_3_work_before_462_s_disk_tasks` 0 passed, 1
  failed on the old `idle`; the closing half's `builder_brief::tests::a_brief_that_departs_from_the_policy_is_refused_with_the_policy_s_pick`
  0 passed, 1 failed on the brief without the refusal (code 0 where 2 was owed), 2026-11-28; green after. The gate tests that pinned
  the old words were restated (four in `builder_queue/tests.rs`, four in `builder_done/tests.rs`), the knob's
  `an_open_repair_entry_is_named_before_the_queue_s_next_entry` rewritten as `an_open_repair_entry_is_named_where_the_policy_ranks_it_first`,
  and T81 D9 seen in `the_next_dispatch_prefers_performance_work_of_any_queue` (9002's listed T05 named before its unlisted T06).
- Repair r12 (batch 461-6, its cover step red on `rust/guard/src/guards/pool_idle_hooks.rs` lines 185, 186, 199 - `decide`'s SCHED_OK ground record and its `Said::NoGround` arm, reached only through `judge` before): `the_guard_records_a_sched_ok_ground_and_holds_one_with_none` runs the guard over a grounded `SCHED_OK` (passed, recorded) and a groundless one (blocked); no behavior changed, 2026-11-28.

### T82 Approach (checklist part A)

1. **The goal, in the world.** A free builder goes where the GM's stated priorities rank first, whichever command hands it out, and a brief that would send it elsewhere is refused with the pick, so the session need not remember the rule (US6).
2. **The constraints.** FR-011 (every handout path asks the one reader; the refusal names the policy's pick; the escape `SCHED_OK` with its ground recorded), SC-007, T81's decisions (the rank), 451 FR-013 (performance's membership).
3. **Where each comes from.** G: the GM 2026-11-28 (request.md's last section). R: spec.md US6, FR-011, SC-007; T81's section. O: the red-first counts and `ranked`'s timing above.
4. **Do they describe the world here?** On fixtures (the gate's `world` and the policy tests' `case`), 2026-11-28; the live clone's ranking timed by the build half. The real 2026-11-28 log is replayed by T83.
5. **The order.** After T81, T91 and T94; before T104 (set-down and task-start onto the policy) and T83 (the replay).
6. **The exits.** Green: the first tier over the four crates that read `builder_queue` (observed 2026-11-28, method: the brief's CHECKS line) and the pool-idle suite. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** One: a READY entry below an unlisted class task would have been named with a brief the refusal turns away (Decision 3), found by asking each printed command of the brief.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/guard/shared rust/gate/crates/task rust/guard rust/gate/crates/lane"` green and the pool-idle suite 42 of 42, 2026-11-28.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** `make builder-next`, `make builder-done`'s next dispatch, `make queue` and the Stop block name the policy's pick where they named each queue's own (2026-11-28: 462's disk tasks while 461's phase 3 stood ready), and `make builder-brief` refuses a brief that departs from it.

**Found and left?**
- `policy::Source::Repair(String)` orders a feature's repairs by their ids as text, so `r10` is handed out before `r2`, filed after it.
  Not fixed here: it is the rank's step 5, part 1's (T81), and no clone has ten repairs yet. Filed as T105; lands before T83.
- The prose of rust/gate/CLAUDE.md's task row, scripts/container/builder-brief.md, docs/guards.md's pool-idle row and
  docs/process-decisions.md still says the handout names "performance work first" and no `SCHED_OK`. Not fixed here: four
  documents beyond this task's rows, each read by its own sessions. Filed as T106; lands before T83.

**Performance work?** no - it ranks the builders' work and refuses a departure; it makes nothing faster.


<!-- plan-archive: archived 2026-11-28 -->
### T94 (461 T81's Found and left: the reader named an unlisted task that cannot start, so once T82 wired the handout paths onto `policy::ranked` an `all` or floor feature's pick could be a task that must wait; lands before T82)

- **Approach**: `rust/guard/shared/src/guards/set_down_hooks.rs`: `Lands` is `pub`, and `waits_on(root, feature, boxes, (id, title), lands)`
  is the private `waits` exposed - a `(waits: ...)` tag, an `after T<n>` still open, another box's `lands before`, an open GM-review
  question naming the task. `rust/guard/shared/src/builder_queue/policy.rs` `unlisted_of`: a feature `holds::held` holds names no
  unlisted task, and a task `holds::named` holds, `parked::held_task` parks or `waits_on` says waits is skipped - asked after the cheap
  quiet, forward and class test, so a box that is no candidate pays nothing, with one `Lands` a ranking. Built in T82's build half
  (done commit 1136a5f3be, 2026-11-28).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: guard and gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **A wait's read error names the task** (`unwrap_or(false)`): the idle check's bias, a pick the session sees and never one hidden;
   both arms pinned (an invalid-UTF-8 `gm-review.jsonl` names T88). Label: the easier route, as `next_performance_in` reads it.
2. **The skip applies to class tasks too**: an unlisted `[perf]` or `[bugfix]` task that waits is not named. This narrows 451 T313's
   round 3, which named waiting performance tasks so their `waits=` line got written: the task line already says it waits, and naming
   it as the policy's pick would hand out work that cannot start. Label: the record is silent; the algorithmically easier route.
3. **The held-feature skip has no `prefer` exception**, unlike `next_performance_in`, and `holds::named` is skipped always: `ranked`
   ranks the work a free builder could take, and a hold holds new work. Label: the easier route.

- Red first (2026-11-28, the build half): `an_unlisted_task_that_cannot_start_is_never_the_pick` 11 passed, 1 failed on the old reader
  (it named T84, T85, T87, T88, T89, T90); 12 of 12 after.

### T94 Approach (checklist part A)

1. **The goal, in the world.** The policy's pick is work a free builder can start now: never a task that waits, nor one a ruling holds or parks.
2. **The constraints.** FR-011 (the one reader), T81 D8 (the unlisted walk), the set-down hook's own reading of a wait (one reading, shared).
3. **Where each comes from.** R: spec.md FR-011; T81's plan section's Found and left. O: the red-first count above.
4. **Do they describe the world here?** On the policy tests' fixtures (`world` in `policy/tests.rs`), measured 2026-11-28; the live clone's ranking read in T82's build half.
5. **The order.** After T81; before T82, whose handout paths read `ranked`.
6. **The exits.** Green: the first tier over the four crates that read `builder_queue` (observed 2026-11-28, method: the brief's CHECKS line). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/guard/shared rust/gate/crates/task rust/guard rust/gate/crates/lane"` green, 2026-11-28.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A free builder is never handed a task whose line says it waits, or one a GM ruling holds.

**Found and left?** none.

**Performance work?** no - it narrows the policy's candidates; it makes nothing faster.


<!-- plan-archive: T104 to T104 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T77 (an open batch kept a change a later hand-in superseded: 462 T278's closing half handed in cf6a3887ee over batch 462-2, stopped open holding 0075e5fa37, and the resumes at 03:12, 03:13 and 03:14Z, 2026-11-28, ran 0075e5fa37 again - `.git/l7r-lane/lane.jsonl` lines 37-49)

- **Approach**: `run::resume` (`rust/gate/crates/lane/src/runner/run.rs`) drops from the resumed batch each remaining change a later hand-in of its feature sharing a task supersedes - `l7r_shared::lane_log::superseded`, the predicate `state()`'s `superseded` already asked, factored out so the resume and the state read one rule - and hands the rest to `run_batch`; a batch left with none ends with its `landed` line, nothing landed (T24's `Run` starts with no `left`, so `next_set` names no set), and the next step forms the next batch, whose waiting hand-in is the newer one. `state()`'s order (`in batch` before `superseded`, 461 T53's labeled deviation) is unchanged: while a batch runs, a later hand-in still waits for it (D14); only a resume, the runner having stopped or died, drops it. No new log line: the dropped change reads `superseded` from the pool's log as before, and the `landed` line lists it neither as landed nor as ejected. A build half (461 T90) its closing half superseded is dropped the same way: the closing half's hand-in carries both halves (D14's one ref). REBUILT 2026-11-28 on T24's `Run` (the first build, 54c2711219, conflicted with it); the decisions are the first build's, unchanged. Red first: `runner::run::tests::landed::a_resumed_batch_drops_a_change_a_later_hand_in_superseded_and_the_next_batch_takes_the_newer` (the 462-2 shape: one change, the batch stopped open by a first-pass row naming no change, the same task handed in again, the batch resumed) failed on today's main - the resume landed the first change, `landed` `[one]` - measured 2026-11-28 by `make rust-test CRATE=rust/gate/crates/lane ONLY=runner::run::tests::landed` with the tests alone applied (3 of 3 new `landed` tests red, this one for T77); after, all 3 pass and `make builder-checks CRATE="rust/gate/crates/lane rust/guard/shared rust/gate/crates/task"` clean (test, lint, format).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **Dropped at the resume, not at every attempt**: the task line names the resume, the one place the incident ran; a batch whose runner lives runs its own changes (D14, the `batch` line read once). Label: the literal route, the record silent on a live batch.
2. **No line for the drop**: the hand-in's state is computed (D8), `superseded` from the pool's log, so a line would record what the log already says. Label: the algorithmically easier route.
3. **Restated claims**: the lane_log module doc's `in batch` paragraph and run.rs's module doc ("a later hand-in moves no batch") now say a resumed batch drops a superseded change. Label: a claim restated to match the code (constitution XIV), data-model.md's Recovery silent on supersession, so unchanged.

### T77 Approach (checklist part A)

1. **The goal, in the world.** A batch the runner stopped open clears by the hand-in that answers it: the resume drops the superseded change and the next batch lands the newer one.
2. **The constraints.** T77's line in tasks.md; D14 (a running batch's changes fixed at its `batch` line), D8 (states computed), 461 T53's `in batch` before `superseded`, kept.
3. **Where each comes from.** O: batch 462-2's lines 32-49 of `.git/l7r-lane/lane.jsonl` (2026-11-28) and the red test reduced from them.
4. **Do they describe the world here?** Yes: the test is the 462-2 shape - one change, stopped open by a row naming no change, its task handed in again, then resumed.
5. **The order.** After T63 (the states in `lane_log`) and T24 (the halving's `Run`, on main); before T23, which it blocks. The edit here is `resume`'s filter alone; `state()` asks the factored predicate.
6. **The exits.** Green: `make builder-checks CRATE="rust/gate/crates/lane rust/guard/shared rust/gate/crates/task"` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The red test passes and the three crates' first tier is clean (test, lint, format), 2026-11-28.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A stopped batch never cleared by the fix that answered it: 462-2 ran its superseded change three more times (2026-11-28).

**Found and left?** none

**Performance work?** no


<!-- plan-archive: archived 2026-11-28 -->
### T79 (a batch's change whose task origin/main already ticks was ejected as a red: attempt 4 of batch 462-2 refused `T278 is already ticked` - T278 landed by hand from its closing half cf6a3887ee - and the lane filed repair r2 for 0075e5fa37, `.git/l7r-lane/attempts/462-2-4.log`, 2026-11-28T03:15Z; batch 462-4 stuck on the same case, 462 T321's build half in an open batch with T321 ticked)

- **Approach**: a hand-in whose every task `origin/main` ticks is read as LANDED, its commit carried or not: `log::landed_on` (`rust/gate/crates/lane/src/log.rs`) is `builder_done::held_by` plus those hand-ins, the ticks read by `l7r_shared::speckit::tasks::all_text_at` (new: tasks.md and the archived tasks, parts too, at a rev, by `git ls-tree` and `git show`, the one tasks reader `joined`/`archive::text`/`archived` over them) once a feature; every `World::on_main` the lane builds asks it (`run::step`, `wake::waiting_on`, `lane.rs`'s status), and `run_batch`'s drop of what the tree's HEAD (`origin/main`) holds asks it of HEAD for each set it runs - T24's halving sets too - so such a change is never carried or run, goes to the `Run`'s `landed` and the batch's `landed` line, and has its done ref deleted as a landed change's is; a hand-in `run::step` reads landed with no batch has its done ref deleted there too, so the Stop rule (`lane_wake::holds`, which asks no rev) never holds a waiting hand-in no batch will take. The repair entries (`l7r_shared::builder_queue::repairs::open`) gain rule 4, LANDED: an entry whose every task `origin/main` ticks closes - asked last, after T76's SUPERSEDED (a hand-in later than the ejected changes' own), of the entries rules 1-3 leave open, so a Stop with no open entry runs no git, and never of an arbiter's entry (`why` `arbiter`), whose ruling may ask a repair of the process that no tick answers. REBUILT 2026-11-28 on T24's `Run` and T76's rule 3 (the first build, 54c2711219, conflicted with both); the decisions are the first build's, unchanged. Red first, measured 2026-11-28 with the tests alone applied to today's main: `runner::run::tests::landed::a_resumed_change_whose_tasks_origin_main_ticks_is_read_as_landed_with_no_run_and_no_repair` (the old code carried, ran, attributed and ejected it: events `carry, run, attribute, eject, owed, landed, owed`) and `a_waiting_hand_in_whose_tasks_origin_main_ticks_forms_no_batch` (the old code formed a batch, `Ok(true)`) failed, 2 of the 3 new `landed` tests; `builder_queue::repairs::tests::a_repair_whose_tasks_origin_main_all_ticks_is_closed` failed on the old `repairs.rs` (open `r1..r5`, expected `r2, r3, r5`), 1 of 7 `builder_queue::repairs`; decision 8's `runner::run::tests::landed::a_halving_s_set_whose_tasks_were_ticked_mid_batch_is_dropped_and_its_sibling_runs` (a two-change batch red where the record places nothing, T01 ticked on `origin/main` during the first attempt) hung on the code without `Halving::landed` - killed by `timeout 150`, 2026-11-28 - and `halve::tests::a_set_landed_before_its_run_is_dropped_and_its_sibling_runs` pins the rule on indices; after, all pass and `make builder-checks` over the three crates clean (test, lint, format). The live case read 2026-11-28 from the tree: `origin/main` holds one `specs/462*` directory, its tasks.md ticks `- [x] T321 ` as `archived` reads it, and batch 462-4's one change 06520f6b3f is 462 T321's hand-in (its carry stopping on `under_load.rs` since 05:04Z), so the resume reads it landed with no carry.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: gate tooling, no map drawn | - | - | none | - |

**Decisions** (each labeled):

1. **Fed through `on_main`, `state()` unchanged**: `lane_log` does no git (the Stop rule asks it every turn); the callers widen what they hand it, the doc of `World::on_main` and the module saying so. Label: the algorithmically easier route.
2. **Every task of a bundle ticked, or not landed**: one task still open keeps the change on the lane (pinned in the step test). Label: a convention, the record silent.
3. **A ticked task's hand-in is read as landed even where its commit never reached `origin/main`**: the first pass refuses such a task (`already ticked`) whatever its code, so it can never land through the lane; its work, where any, landed under the commit that ticked it (462 T278's closing half). Cost: a hand-in of a task ticked by hand without its code is dropped - listed as landed on its batch's `landed` line where a batch held it, else shown `landed` by `make lane`. Label: a deliberate deviation from data-model.md's `landed` (its commit held), labeled at `log::landed_on`.
4. **The step deletes the done ref of a hand-in it reads landed**: `lane_wake::holds` asks no rev, so a hand-in landed by its ticks (or held by `origin/main`) whose done ref stood read as waiting to the Stop rule with no batch ever to take it - a hold with no end (confirmed by reading `holds_at`: it returns the first waiting hand-in in phase 2). The step now deletes that ref, as a batch's step 4 deletes a landed change's, and the Stop rule holds nothing (both pinned: the step test and the resume test). Label: a defect fixed (constitution XIV), the same deletion the landing makes.
5. **Rule 4 is never asked of an arbiter's entry**: its ruling may ask a repair of the process, not the task's code; pinned (`r5` in the repairs test). Label: the record (D7's `why` `arbiter`).
6. **Rule 4 reads `origin/main` as the clone last fetched it**: no fetch in a reader the Stop guard asks. Label: the algorithmically easier route, as `make lane` reads it.
7. **The HEAD check asked of each set, not once a batch**: T24's `run_batch` brings the tree to `origin/main` before every set (a halving's included), so a task ticked between sets is read landed at the next. Label: the algorithmically easier route, the check sitting where T24 put `held_by`.
8. **A halving's set wholly landed before its run is dropped, its sibling run** (found building decision 7, fixed here): `run_batch` skipped such a set without telling the halving, which answers an unrecorded set again (`halve.rs`'s `advance`), so the batch looped on `bring` forever - a defect `held_by` already had where `origin/main` came to hold a halving's set, made likelier by the ticks. `Halving::landed` now drops the set with no result and turns a waiting sibling `Unknown`, so it runs on the main it lands on, never inferred red from a run that never was. Label: a defect fixed (constitution XIV); `Unknown` over `Inferred` is D6's own reading of an untested half.
9. **The riders of a narrowed halving land with the set that landed** (repair r11, 2026-11-28, integrating onto 461 T78's riders, which landed after decision 8 was built): `Halving::landed` clears the riders, as a green run does - they rode with the dropped set, so `origin/main` holds them. Left set, they rode with every later set: `halve::tests::a_narrowed_set_landed_before_its_run_takes_its_riders_with_it` failed on the code without it (the sibling's run asked `[0, 2, 3]`, expected `[3]`). That decision 8's loop cannot come back on T78's and T109's code is pinned by `halve::tests::every_script_of_landed_green_and_red_answers_ends_the_halving` - every candidate set of 1 to 5 changes, each run answered landed, green or red by each of 729 scripts, done within 4 n + 2 steps (a bound read off the sweep, no claim's figure) with no change of a landed or green set asked for again; it failed on the code without the clearing (a landed rider asked for again) - and by reading `run_batch`'s loop arm by arm on today's `run.rs`: a set wholly landed tells the halving or empties `left`; a lost carry, a hold (T109) and a named refusal (T109) each end the halving and take changes from `left`; a red records or ejects; a green records; a failed push breaks at its second; an unnamed refusal is an error out of the loop. Label: a defect fixed (constitution XIV), the same reading as a green run's.
10. **A change is on its batch's `landed` line once** (repair r11, found reading the loop for decision 9): `run_batch` added a change read landed to the `Run`'s `landed` at every set holding it, and a halving asks again for a change read landed beside a sibling whose run was red (the set, red, is halved, and the landed change's half asked alone). It now adds a change once. Red first, 2026-11-28: `runner::run::tests::landed::a_change_read_landed_beside_a_red_sibling_is_on_the_landed_line_once` (four changes red where the record places nothing, T01 ticked during the first attempt) read `landed` as the one sha twice on the code without it; with decision 9's two, `make rust-test CRATE=rust/gate/crates/lane ONLY="halve::tests runner::run::tests::landed"` gave 14 passed, 3 failed with the tests alone, and all 17 pass after. Label: a defect fixed (constitution XIV).

### T79 Approach (checklist part A)

1. **The goal, in the world.** A change whose tasks are already ticked on `origin/main` is read as landed - never run, never ejected - and a repair entry whose tasks all landed is offered to no builder.
2. **The constraints.** T79's line in tasks.md; D7 (repair entries), D8 (states computed), the Stop rule's cost in `lane_wake.rs`, kept; 461 T76's supersession rule in `repairs.rs` untouched - rule 4 is placed after it.
3. **Where each comes from.** O: attempt 4 of batch 462-2 (`.git/l7r-lane/attempts/462-2-4.log`, `repairs.jsonl`'s r2, 2026-11-28) and the red tests reduced from it.
4. **Do they describe the world here?** Yes: the resume test is the shape of 462-2's fourth attempt (and of 462-4's: a change whose task another commit ticked) - the change's task ticked on `origin/main` by another commit; the repairs test reads tasks.md and an archived part at `origin/main`, not the clone's HEAD.
5. **The order.** After T63, T24, T76 and T77 (the same resume); before T23, which it blocks.
6. **The exits.** Green: `make builder-checks CRATE="rust/gate/crates/lane rust/guard/shared rust/gate/crates/task"` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The three red tests pass and the three crates' first tier is clean (test, lint, format), 2026-11-28.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Repair r2 was an open entry with nothing to repair, offered first to every free builder (2026-11-28T03:15Z), and its batch spent an attempt on a refusal; batch 462-4 stood stuck on the same case.

**Found and left?** none

**Performance work?** no


<!-- plan-archive: T81 to T81 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->

<!-- plan-archive: T82 to T82 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T124 (461 T122's own hand-in refused, 2026-11-28 about 15:30Z, on the coordinating session's escalation-check with no ledger row)

- **Approach**: a `ledger-owed --refuse` that is a hand-in's counts only the passes tied to the tasks handed in (`Side::Own`), leaves another open task's as before, and leaves the rest - the session's own - to the session's own push, said on a note line: T122's rule for a lane batch, extended. One rule in `reviews`' `ledger_passes` (`left/hand_in.rs`, `left::hand_in`, asked by `kept_of` in `ledger_passes.rs`, which reuses `left::split_lane`); `land` changes in a doc comment only, its ask (`cheap.rs` `ledger_refusal`, in process, the root the builder's tree) unchanged. A run is a hand-in's where it names its landing (`--landing --tasks`) and the ledger's repository is a builder's tree the pool's registry holds (canonical path, the lane's tree left out) for that feature's number and every task named; no variable is read. Measured 2026-11-28 (replay in this pool tree, held for 461 T124: the clone's pass log, the ledger as it stood at `0fe28d816c^` - before the session's hand-written rows - and `--refuse --landing 461-landing-lane --tasks <task>` as the first pass asks): asked as T124, exit 0, 3 passes left to the session's push (the two escalation-checks, and T122's plan review, its task since ticked); asked as T122, a task this tree is not held for, exit 1 on the same 3 - the refusal as it was.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| a hand-in's refusal counts only its own tasks' passes | `left/hand_in/tests.rs`: 1 failed, 1 passed on the old code; 3 passed after | new | none (no engine code) | none |

### T124 Approach (checklist part A)

1. **The goal, in the world.** A builder's hand-in stops only on passes its own tasks owe; the coordinating session's own passes never stop a hand-in, and are still refused at the session's own push.
2. **The constraints.** The task line (only the handed-in task's passes refuse, the session's left to its own push); the brief (a hand landing in the session's clone unchanged; the variable alone counts for nothing - the tree must be the registry's for that task); T122's decisions D1 to D3; 451 T147, T157, T305 (who owes a pass).
3. **Where each comes from.** G: none beyond the task line. O: the replay above, and the session's report of T122's refused hand-in in the task line.
4. **Do they describe the world here?** Yes: the replay reproduced the refusal on the session's passes and read it lifted for the tree's own task alone.
5. **The order.** After T122 (the lane's rule, whose split it reuses) and 451 T305 (pool holds).
6. **The exits.** Green: the hand-in tests (`left/hand_in/tests.rs`) and the first tier of `reviews` and `land` green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** Measured 2026-11-28 (the commands' own result lines): `make rust-test CRATE=rust/gate/crates/reviews ONLY=reviews::ledger_passes::left::hand_in`: 3 passed (1 failed, 1 passed on the old code, the third test's functions not yet written); `make builder-checks` green on reviews (226 tests) and land (239).
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** A builder is no longer refused at `make builder-done` (its turn spent, the session interrupted to write rows, the hand-in rerun) on passes none of its tasks owes; the session's push still refuses them.

**Decisions.**
- D1: the rule lives in `reviews` beside T122's, not in `land`: one reading of whose a pass is (451 T231), and `land`'s ask is unchanged. Chosen over a `--hand-in` flag passed by `cheap.rs`, which would thread the pass's mode into `ledger_refusal` and be a second thing a run could claim.
- D2: no variable and no flag marks a hand-in; the registry does. The ask must name its landing, and the ledger's repository must be a tree the registry holds for that feature's number and every task named. So the property T122 pinned holds by construction: nothing a caller sets changes the refusal, and a tree held for another task, another feature, nobody or the lane refuses as before (each pinned).
- D3: the push is unchanged from every tree. It names no landing, so it is no hand-in: a `make land` run by hand inside a pool tree would have its first pass narrowed and still be refused on every pass at its push, so the rule opens no escape there.
- D4: the tasks named are a SUBSET of the tree's hold, not its equal: a bundle's tree (`T=a,b`) handing in one of its tasks is that task's hand-in; the bundle's other task's passes are left to it as another open task's already. A landing naming a task the tree does not hold is not a hand-in (pinned).
- D5: an Unowned pass is left, never refused, as under the lane (T122 D3): the builder cannot write it, and the session's push refuses it. A plan review of a task ticked since reads Unowned and goes the same way (the replay's third pass).
- D6: `Env` is unchanged (T122's D4 gave it the lane's field, touching `pages` and `measure`): the registry is read from the ledger's repository, so no crate outside `reviews` changes but `land`'s comment.

**Found and left?** none

**Performance work?** no


<!-- plan-archive: T125 to T125 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T107 (the GM's ask of 2026-11-28, after the lane sat idle from about 3am, quoted in T107's brief: batch 461-4's gate ran the lane crate's coverage test binary for 4 h 51 min, measured 2026-11-28 (the lane's `run` line, 06:42Z to 11:33Z), the lane's log silent and `make lane-wait` asleep)

- **Approach**: two halves. (1) A TEST RUN'S CEILING. `rust/gate/crates/rustc/src/rustc/alive.rs`: `Bound` takes `CEILING`, 15 minutes, a GUESS knob moved by `L7R_RUST_CEILING_MS` (why beside it, and in `dev/audits/test-run-ceiling.md`); its watch thread, after the record at `AFTER`, waits to the ceiling and there writes a second record, reads the run's process tree from `/proc` (`tree`), names each thread but a process's first (`running`: libtest names a test's thread after the test, cut to 15 characters by the kernel, observed 2026-11-27, method: 451 T463's records) and each process by its command line, and sends every pid of the tree `SIGKILL` (left.rs's `kill`, now `pub(super)`). `Watch::ended` returns `Caught { record, ceiling }`; `run.rs`'s `run_seen` makes a run with a ceiling line red (code 1) and puts that line LAST on its stderr, where the coverage run's shown tail (`tail`, 4,000 characters, a CONVENTION of `rustc.rs`) keeps it. The coverage run's test binary (`cover.rs`'s `run_one`, which ran through `run_in` UNWATCHED - the incident's path) now runs through `run_seen` with a `Bound`, so it is recorded past `AFTER` and killed at the ceiling as a built binary and a `cargo test` are. The ceiling's value: the slowest green crate test run took 757 s (`rust/guard/shared`, 2026-11-27T05:35Z, `make rust-test`) and the slowest green cover-run 160 s (`rust/gate/crates/land`, 2026-11-25), measured 2026-11-28 (jq over the clone's `l7r-events/*.jsonl` `test` and `cover-run` Phase lines, t1 less t0, code 0). Since 2026-11-27T18Z the slowest were 109 s and 66 s, measured 2026-11-28 (the same read). The two test runs of 24 and 25 minutes in that window (measure at 23:34Z, lane at 00:03Z) were hangs killed by hand, measured 2026-11-28 (their Phase lines' exit 143, their alive records' threads in `pipe_read`). A Phase line spans a crate's every binary, so one program is shorter still; the GUESS of 15 minutes is 1.2x the slowest honest crate, measured 2026-11-28 (757 s above). (2) THE COORDINATOR TOLD OF A STALLED BATCH. `rust/gate/crates/lane/src/wake.rs`: with the runner alive, each poll reads the lane's log, 56,221 bytes measured 2026-11-28 (`wc -c`), against the 5 s period (`WAIT_POLL_S`, a GUESS knob). `stalled` finds the open batch whose last line that is not `owed` is `STALL_S` old, a GUESS knob of 45 minutes moved by `LANE_STALL_S`, with no `stalled` line since. Its why: the lane's honest attempts ran 0.3 to 28.5 minutes, measured 2026-11-28 (the 15 `run` lines of `l7r-lane/lane.jsonl`, 02Z to 11Z), and the 16th, batch 461-4's, 290.5 minutes. The wait writes one `owed` line itself (`"why": "stalled"`, the batch, its silence, its state and its newest `attempts/<batch>-*.log`, `stalled_line`) and returns it - said once a silence, a re-armed wait quiet until the batch writes again. No new `Wait` seam but `stall_s`; the line carries `batch` and `why` only, keys `dead`, `unserved` and `mentions` do not read as theirs. The hangs of batch 461-4 themselves (`batch::tests` in `pipe_read`, `runner::run::tests` in `do_poll`) are in T77/T79's change, ejected as repair r5, which `make builder-next` hands out. Red first on the old code: `make rust-test CRATE=rust/gate/crates/rustc ONLY=rustc::tests::ceiling` 2 failed of 2, measured 2026-11-28 (each stand-in ran to 20.9 s, past the 15 s the tests allow, code 0); `make rust-test CRATE=rust/gate/crates/lane ONLY=wake::tests::a_batch_gating` 1 failed of 1, measured 2026-11-28 (the wait returned only its sentinel). Green: `make builder-checks CRATE="rust/gate/crates/rustc rust/gate/crates/lane"` 173 and 105 passed, lint and format clean, and `scripts/gates/l7r-gate.sh rust cover` over both named no line, measured 2026-11-28.
  - Deviation, labeled (the easier route): the task line's "the run's process group killed" is done as the process TREE read from `/proc` and killed. The run shares the gate's process group, which `make land-stop`'s TERM to every held group reaches (`land/stop.rs`); a group of its own would leave a stopped landing's test binary running. What escaped the tree first (reparented) is the leak pin's (`left.rs`), which kills what holds the run's `TMPDIR`. Cost: a process that left both the tree and the run's `TMPDIR` lives on, as before this task.
  - Deviation, labeled (the easier route): the stall is said by `make lane-wait`, not the stall watchdog: the wait is the coordinator's armed wake (the Stop rule keeps it armed over an open batch), the watchdog reads a session's processes, not the lane's log.
  - The repair of 2026-11-28 (the lane ejected the hand-in at a carry conflict; main had moved under it): a RESUMED batch's silence counts from its runner's last `start` line where that is later than the batch's last line, and a stall said before that start is not this one's (`wake.rs`'s `stalled`). A batch a stopped or killed runner left open - 461 T109 stops the runner so at a refusal before the ticks after a green gate - is resumed by a runner that writes no line of the batch until its carries end (`runner/run.rs`'s `resume`, read 2026-11-28), so a batch that lay stopped past `STALL_S` read as stalled at the resume's first tick and its line told the coordinator to end a healthy run. Red first 1 of 1 (`a_resumed_batch_counts_its_silence_from_the_runners_start`), measured 2026-11-28; the lane's states (`lane_log.rs`'s `state_of`) are unchanged since the hand-in, observed 2026-11-28, method: `git diff` of the file from the hand-in's parent to main, empty.
  - The red names threads as the kernel cuts them, not full test names: a full name would need the binary's `--list` run again at the kill (an instrumented binary writes a profile where it runs). The record beside it holds every thread's state and wait channel.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| a test run past its ceiling killed and red, the coverage run's binary watched (`rustc/alive.rs`, `run.rs`, `cover.rs`, `left.rs`), red first 2 of 2, measured 2026-11-28 | n/a: tooling, no map drawn | n/a: tooling | none | n/a |
| a live runner's batch silent past `STALL_S` said once by `make lane-wait` (`lane/wake.rs`), red first 1 of 1, measured 2026-11-28 | n/a: tooling, no map drawn | n/a: tooling | none | n/a |

### T107 Approach (checklist part A)

1. **The goal, in the world.** A test that never ends is ended at the ceiling (`CEILING`, a GUESS knob) and its run is red, naming what still ran; a lane batch that goes silent past `STALL_S` (a GUESS knob) with its runner alive wakes the coordinator once, naming the batch and its attempt file. Neither waits for the GM to notice.
2. **The constraints.** T107's line and its brief (a GUESS knob recorded with its reason and in `dev/audits/`, long enough for tonight's slowest honest runs; `make lane-wait` or the watchdog says the stall once); 461 FR-005 (the wait's wakes; this one added at the GM's ask); the two tiers (first-tier checks, the brief's coverage run); constitution X clause 13 (each changed file under the 1,000-line bar).
3. **Where each comes from.** G: the GM's ask of 2026-11-28, quoted in T107's brief. O: the Phase-line spans and the lane's `run` minutes (the Approach); the alive record of T77's tree at 06:59Z (`l7r-events/alive/1795849220-rust-gate-crates-lane-1390460.txt`: `batch::tests::a` in `pipe_read`, `runner::run::te` in `do_poll`).
4. **Do they describe the world here?** Yes, observed 2026-11-28, method: the tests read - they drive the real paths, `answer` over a built binary and `uncovered_each` over the coverage run, each with a stand-in that would pass slowly, and the real `wait` over a lane log with an attempt file.
5. **The order.** After 451 T463 (the record this extends); before T108 (the found hang, which the ceiling makes red) and T35. It was to block 461 T23, which landed on 2026-11-28 while this change was ejected and repaired.
6. **The exits.** Green: the red-first tests pass, both crates' tests, lint, format and coverage clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: the incident's alive record named the threads; the path with no watch (`cover.rs`) was read, not searched for.
8. **The budget.** One landing.
9. **Done, measured.** The red-first tests fail 2 of 2 and 1 of 1 on the old code and pass on the new; `make builder-checks` 173 and 105 passed, lint and format clean, coverage clean, measured 2026-11-28.
10. **Before moving a constant.** n/a: `CEILING` and `STALL_S` are new GUESS knobs, each with its why beside it.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A hung test run was a gate that never ended and a lane that never said so (batch 461-4, the Approach's figure); now it is a red at `CEILING` and a wake at `STALL_S`. No map changes.

**Found and left?**
- A `wake::tests` thread of the lane crate hung in `pipe_read` for 25 minutes, measured 2026-11-28 (diagram-backlog-b1's `make rust-test` Phase line, 00:03Z to 00:28Z, exit 143; its record `l7r-events/alive/1795824254-rust-gate-crates-lane-1852193.txt`). Not fixed here: the brief's one job is the ceiling and the wake, and that test is found by name only from that tree's code. Filed as T108; lands before T35.

**Performance work?** yes: a `[perf]` task (451 FR-013): it ends a hung gate that held the landing lane for hours and wakes the coordinator over a stall, so the landings go faster. It is not engine speed, so the performance checklist does not apply.

<!-- plan-archive: archived 2026-11-28 -->
### T126 (the GM chose three branches on 2026-11-28 - "a staging branch, a develop branch, and a main branch" - and FR-012 was sized as several builders: the plan first)

- **Approach**: a DESIGN, no source changed. The decisions are D16 to D25 above ("The three branches"), with dated amendments in place to D3, D4, D5, D13 and the knob table, and `data-model.md`'s "The three branches"; the build is split into tasks of its own, T130 to T142 and T145 (D25's table: what each builds, its crates, what it waits on). Priced from `dev/measurements/2026-11-28/461-t126-three-branches/results.md`: of 130 changes on `origin/main` that touch a code file, 39 share such a file with one of the next three (measured 2026-11-28 (`overlap.py`)), the upper bound on how often D21's revert meets a later hand-in, and, replayed at the third later change with a code path, a revert of the whole commit stops in 50 of 127 where the same revert with the record put back stops in 22 (measured 2026-11-28 (`revert-replay.py 3`, the record's section 1c)), why that revert leaves the record in place; the lane's 30 ejections so far hold 6 carry conflicts returned after a hand-in, and neither log has a line for a conflict met AT a hand-in (measured 2026-11-28 (`lane-counts.py`)), which D23 adds.

| what T126's line says the plan owes | where it is |
|---|---|
| D3's base by phase, `HAND_IN_BASE` gaining the staged value | D3's amendment; D17 (the steps, every reader of the knob) |
| D13 under it | D13's amendment; D18 |
| the knob table's two base rows, the tiers' trees and tempo knobs | the knob table; D19 (the one record) |
| the builder's start base, read where `make builder-tree` makes a tree | D18 |
| how a change is ejected from a shared branch without rewriting it | D21 (a revert commit, three mechanisms priced), D22 (the same at the second tier) |
| `data-model.md`'s base and ref rows | its Refs table and `base` row, amended; its new section |
| the US7 counts under both settings | D23 |
| T101's, T120's and T123's place | D22, "T101, T120 and T123 under the tiers" |
| the migration | D24 |
| a later word of 2026-11-28 (evening), in `request.md`'s last two sections: the two branches real on GitHub, pushed as backups only when work is stuck; the layout feature 463's | D16 (its backup-push paragraph and its paragraph on the layout), T145 |

### T126 Approach (checklist part A)

1. **The goal, in the world.** A follow-up task is built on finished work as soon as the whole test suite has passed it, a coverage gap holds nothing but main, and main still moves only on the full checks' green over exactly what lands - with the earlier setting kept as a value of each knob so the two can be compared.
2. **The constraints.** FR-012, US7, SC-008; FR-010 (each compared count with its concurrency); FR-001 (no gate in the coordinator's tree), FR-002 (the hand-in), FR-003 and FR-008 (the lane, its checks and push route unchanged), FR-004 and US4 as amended (attribution, the fix-up, ejection, bisection, nothing pulled in), FR-005 (the wakes), FR-009 (reuse recorded first); the repository's rules: no history rewritten, no branch a hand makes.
3. **Where each comes from.** G: the GM's five blocks of 2026-11-28 in `request.md` (more than two tiers; option 3 as three branches; his yes; a landing under way pulls nothing more in; the second tier runs on everything completed). R: the spec, D1 to D15, R1's reading of bors and Zuul. O: the record's two scripts; the code read 2026-11-28 (`builder_pool.rs`, `land/hand_in.rs`, `land/carry.rs`, `task/builder_tree.rs`, the lane crate, `scripts/sync-with-main.sh`, `no_branch_hooks.rs`, `main_tree_hooks.rs`, `builder_pool_hooks.rs`, `rustc/slot.rs`).
4. **Do they describe the world here?** Read, not run: the knob's readers are D17's table (a grep of `hand_in_base` and `HAND_IN_BASE` over `rust/`, `scripts/` and the Makefile, 2026-11-28); the no-branch guard matches a hand's branch creation only; the carry resolves from the index's stages (D18's "To confirm" says what reading could not settle).
5. **The order.** After the spec's amendment was FAITHFUL (round 5, 2026-11-28); before any of T130 to T142 or T145 is briefed. T101 and T125 are in builders now and T120 follows; D25 orders the new tasks behind them where they share `runner/run.rs`.
6. **The exits.** Green: the plan review CLEAR on these blocks and the tasks T130 to T142 and T145 filed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: nothing was searched for; each mechanism's alternatives are priced in its decision.
8. **The budget.** One landing.
9. **Done, measured.** `make plan-delta F=461` and `make decide F=461 T=T126` CLEAR; the ids `make task-add` gave (T130 to T142, and T145 for D16's backup push) in `tasks.md`; the record's outputs re-derived by its commands.
10. **Before moving a constant.** None moved. New knobs, each a GUESS or a recorded setting with its label in the knob table: `START_BASE`, `check-tier-checks`, `check-tier-wait-s`, `land-tier-checks`, `HAND_IN_TRIES`, `HOLD_WAIT_S`, `STAGE_BACKUP_S`, `STAGE_BACKUP_COMMITS`; `HAND_IN_BASE` gains a value.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a fix: a new setting beside the standing one. What a session would see differently once T142 switches it: a task that waits on another is handed out when that other is on `develop`.

**Decisions.**

- D1: the decisions of this task are plan D16 to D25, each with its label and its alternatives priced there; this section adds none.
- D2: the reading of FR-012's "the failing change never reaches `develop`" as "its code at no tip of `develop`" (D21) is named for spec-fidelity under constitution XVI, with the other reading's mechanism (B) priced beside it. GUESS? No - a reading, the reviewers' to rule.
- D3: a tier's revert covers a failing change's code and KEEPS ITS RECORD - everything under `specs/` and `dev/review-ledger.md` - as the tip has it (D21 step 3), on a measured ground, not for ease, and by the round arbiter's ruling of 2026-11-28 (`arbiter.jsonl`, its last line: "The reading that stands is the record kept"). The ground is the replay alone: replayed at the third later change with a code path, a revert of the whole commit stops in 50 of 127; the same revert with the record put back stops in 22 (those stop on a code path); the other 28 stop on the record alone - measured 2026-11-28 (`revert-replay.py 3`, the record's section 1c). At the first later change the figures are 24, 6 and 18 of 129, and at the fifth 57, 31 and 26 of 125, measured 2026-11-28 (`revert-replay.py 1` and `revert-replay.py 5`, the same section). The replay is git's own merge, which is what D21 step 3's `git revert` does. Measured: each stop reverts a later hand-in that failed nothing, which FR-004's "eject only ... land the rest" does not ask. Not measured: how many of those would be carried back clean. (As context only: 68 of 130 changes SHARE A FILE of the record with one of the next three, measured 2026-11-28 (`spec-overlap.py`, the record's section 1b) - files shared, not stops of a revert.) Nothing acts on the kept record as if the code were there, by D21 step 3's five rules, each a rule of T136: the ejected task is not ticked; it is not "on `develop`"; a box its builder filed waits on it until its repair is on `develop`; the repair's hand-in owes its review again; and a ledger row is the history of a pass that ran, read by no check as a task's state. Where a first-pass red is placed on a file of the record, that file is reverted too, by git's revert, and where that stops it is D21 step 5's case. The same at the second tier (D22): there the kept record reaches main for a task still open and unticked, on FR-012's "a red at either tier handled by FR-004's rules", the same measured cost of reverting changes that failed nothing, and D13's stubs (a plan section on main for an unticked task is the ordinary state), the five rules holding there too.
- D4: under the staged setting a first-pass hold is first asked against the candidate (a task it waits for that is in the snapshot satisfies it); one that still stands cuts the snapshot batch at the prefix ahead of the held change, and where the held change is first the batch ends before any gate, the next formed when `develop` moves or the row clears, one owed line a hold, and past `HOLD_WAIT_S` (a bound on the silence, not on the wait: main waits until that agent's hand-in) a US5 entry for a fresh agent, whose work is the row's own fixing command (D22). The ground for the cut is not ease: FR-008's first pass refuses the held change, no branch is rewritten, and FR-004 keeps a revert for a change that failed; US4's acceptance names the cut ("cut only at a held hand-in"). Its minutes are counted (D23).
- D5: no build slot and no priority is added for the correctness tier (D20): its waits are counted first.
- D6 (added after the design, on the GM's later word of 2026-11-28 evening): `staging` and `develop` are pushed to `origin/staging` and `origin/develop` as BACKUPS only - no push while work flows to main, one push when a branch has stood ahead of `origin/main` past `STAGE_BACKUP_S` or `STAGE_BACKUP_COMMITS` (both GUESS knobs, the time seeded from the GM's "once every hour or something"), checked at each move of the branch with no timer, again only after another bound's worth, a failed push holding nothing (D16, built by T145); the local refs stay the truth, and the move to the main checkout's repository is feature 463's (D16's paragraph lists what it moves). GUESS? The two bounds, yes, labeled; the rest is his words: "Maybe there's some kind of mechanical check where when something lands on the develop branch or the staging branch then if something has prevented things from progressing for some number of commits or amount of time or whatever, then maybe that does cause us to push something to the remote just out of an abundance of caution".

**Found and left?**

- The pool's log writes no line when a hand-in stops on a conflict, so US7's "conflicts met at hand-in" cannot be counted under the `origin` setting today (the record's section 2). Visible effect: the count the GM asked to compare has no baseline. Not fixed here: T126 changes no source. Filed as T133; lands before T141.

**Performance work?** yes: a `[perf]` task (it plans the change to the landings' and the builders' loop that FR-012 asks, and its record measures what the design was priced from). No engine-speed checklist: no engine code.


<!-- plan-archive: archived 2026-11-28 -->
## The three branches (FR-012, US7, SC-008; added 2026-11-28 by T126)

D16 to D25 are the plan for the GM's three branches (`request.md`, 2026-11-28 evening: "a staging branch, a develop branch, and a
main branch"). They ADD a second setting beside everything D1 to D15 describe: the `origin` setting stays whole and is one value
of each knob (US7: "keeps its earlier setting, `origin/main`, as one value of its knob"). Where a decision above reads differently
under the staged setting, it carries a dated note pointing here. The figures priced are in
`dev/measurements/2026-11-28/461-t126-three-branches/results.md`.

The flow, staged: a hand-in is ONE commit on `staging`; the correctness tier moves `develop` forward to a commit of `staging` it
ran green; the lane merges a frozen commit of `develop` into its tree at `origin/main`, gates exactly that, ticks and pushes.
The same commit travels the whole way - nothing is cherry-picked between the branches - so "is it on `develop`", "is it on `main`"
are asked of git's ancestry.

### D16 - `staging` and `develop`: two local branches of the clone, moved only by the tools and only forward

**Decision.** `refs/heads/staging` and `refs/heads/develop`, in the clone's repository, which the clone, every pool tree and both
tiers' trees share (they are worktrees of it: `data-model.md`, first paragraph). Neither is ever checked out: every tree stands
DETACHED at a commit, as today. Each moves only FORWARD - its new value has its old value as an ancestor - and only by
`git update-ref <ref> <new> <old>`, git's compare-and-swap, so two writers never lose one another's move: the one that loses reads
the new tip and does its step again. No lock is held across a builder's turn.

| ref | who writes it | with what |
|---|---|---|
| `staging` | a hand-in (D17); the taking of main (D18); a tier's ejection (D21) | a commit whose first parent is the tip it replaces |
| `develop` | the correctness tier, alone (D20) | a commit of `staging`'s first-parent chain that it ran green |
| `origin/main` | the push route, unchanged (`scripts/sync-with-main.sh`, its lock) | as today |

`make tiers-init` makes both at `origin/main` after a fetch, and is a no-op where they stand. THE LOCAL REFS ARE THE TRUTH: every
tool reads and moves `refs/heads/staging` and `refs/heads/develop`, and nothing in this feature fetches work from origin's copies
of them.

**The backup push** (the GM's later word, 2026-11-28 evening, quoted under Why; it takes the place of the backup branch
`backup/<clone>-staging` this decision first named). `origin/staging` and `origin/develop` are real branches an outside reader
sees on GitHub, written ONLY AS BACKUPS and only when work is stuck:

- **While work flows to main, nothing is pushed.** No hand-in and no move of a tier pushes either branch as a rule.
- **The check, at each move, no timer.** The one function that swaps either ref (the `git update-ref` above) asks, after its
  swap, whether that branch HAS STOOD AHEAD OF `origin/main` (as last fetched; the check fetches nothing) past a bound: the
  oldest commit of `origin/main..<branch>` is older than `STAGE_BACKUP_S` (3600 s, a GUESS knob), or that range holds more than
  `STAGE_BACKUP_COMMITS` (20 commits, a GUESS knob), whichever comes first. Both stand in the knob table: the time is seeded from
  his "once every hour or something"; the count is about three hours of hand-ins at the rate the pool's log shows - 126
  hand-ins in the 21.5 hours to 2026-11-28T17:14Z, measured 2026-11-28 (`lane-counts.py`, the record's section 2) - so it is
  the time that fires as a rule and the count only in a burst.
- **Pushed once, and again only after another bound's worth.** Past the bound, the branch's tip is pushed -
  `git push origin <sha>:refs/heads/<branch>`, fast-forward only and never forced (the branch only moves forward, so its last
  pushed commit is always an ancestor) - and the push's time and commit are kept in `l7r-lane/backup-push.json`, in the git
  common directory. While the branch still stands past the bound it is pushed again only when `STAGE_BACKUP_S` has passed
  since that push or more than `STAGE_BACKUP_COMMITS` commits have been added since its commit. Once main holds the branch
  the entry is cleared; origin's copy is left where it stands, an ancestor of main, and nothing deletes it.
- **Who pushes, under which lock.** The tool that made the move - a hand-in, the taking of main and a tier's ejection for
  `staging`, the correctness tier for `develop` - starts the push as a DETACHED child (`l7r-gate backup-push <branch>`) and
  returns at once, so no hand-in and no tier waits on the network. The child takes `l7r-lane/backup-push.lock` without
  waiting (a second child that finds it held exits: the holder is pushing a tip at least as new as it saw); it never takes
  `.clones/.sync.lock`, main's push lock, so a backup never stands in a landing's way.
- **A failed push holds nothing and is said once.** A push that fails - the network, or origin's copy not an ancestor of the
  tip (a second writer of the branch, which is feature 459's subject; never forced) - writes ONE `backup-push` line on the
  lane's log (`"ok": false`, the push's last line) and is that bound's push: the next attempt comes after another bound's
  worth, like any other. It refuses no hand-in, stops no tier and wakes nobody.
- **Its price.** At the seeded bounds, at most one push a branch an hour and none while work flows. The round trip is NOT the
  7.01 to 14.27 s that R2 gives for "the push's table": those seconds are the push route's own checks (`push-checks
  --every`), which a backup push does not run. A bare round trip to origin took 0.17 s, measured 2026-11-28 (`git ls-remote
  origin refs/heads/main`, one run, in this tree); the push of a branch's commits was not measured, is off every tool's path
  by the detached child, and is timed by the task that builds it (its `backup-push` line carries `seconds`).

`sync-with-main.sh backup` and its sweep are UNCHANGED and know nothing of the two branches (feature 321's rule stands for a
clone's own unlanded work; the sweep's reach - `backup/` names only - is confirmed by a test in the task that builds this).

**The no-branch guard** (`rust/guard/src/guards/no_branch_hooks.rs`) needs to ALLOW nothing: it matches a hand's `git checkout
-b`, `git switch -c` and their spellings, and the tools write the two refs with `git update-ref`, which it never matched. It
GAINS a refusal, because a rule that only the tools write these two is otherwise a remembered one: a hand command that writes,
deletes, renames, pushes or checks out `staging` or `develop` (`git branch -f|-d|-D|-m`, `git update-ref` naming either, `git
checkout` or `git switch` of either without `--detach`, `git push` naming either as a destination) is refused, its message naming
the tool's command for that move (a hand's push is refused; the backup push is the tool's own child and no hand command), the escape `NO_BRANCH_OK` as today; and its standing refusal's text says the two branches
exist and are the tools'. `main_tree_hooks` and `builder_pool_hooks` are unchanged: neither reads a branch, and the correctness
tier's tree joins the pool's registry as the lane's did (D20), so the pool guard already covers it.

**Why.** The GM's word is "branch". Feature 463 keeps the names as an outside reader meets them (its spec, US1), and a local
branch is what `git branch` lists and what is pushed unchanged. On origin's copies, the GM, 2026-11-28 (evening): "I don't
think that that needs to happen like constantly"; "even if they only pushed once every hour or something, that seems like it
would be plenty, and I don't think that we need to do anything silly like push them every time something lands on either
one"; "Maybe there's some kind of mechanical check where when something lands on the develop branch or the staging branch
then if something has prevented things from progressing for some number of commits or amount of time or whatever, then maybe
that does cause us to push something to the remote just out of an abundance of caution". Label: the literal word; where the
truth lives, the easier route; the two bounds GUESS knobs. Alternatives priced:

| what | for | against |
|---|---|---|
| origin's branches the truth (every tool reading and writing them) | one copy; what an outside reader sees is what the tools use | a network round trip inside every hand-in and every tier move, each a new way to fail; several clones would share one `staging`, which is feature 459's subject and out of scope. What reopens it: a second clone handing in |
| a push of each branch after every move | origin's copies never behind | the GM's words above: "way more pushes than is actually doing anyone any good" |
| no push at all | nothing to build | work stuck short of main for hours would exist on one disk only; his "out of an abundance of caution" |
| private refs (`refs/l7r/staging`) | no guard to extend; beside the done refs | not a branch: `git branch` does not list it, GitHub shows none, and 463 would rename it. The GM asked for branches |
| the branches checked out in the tiers' trees | `git merge` and `git commit` move them with no `update-ref` | git refuses a second checkout of a branch, a hand `git commit` in the tree would move it, and the no-branch rule's own incident (a push of the ref named `main` in place of `HEAD`) is this shape |

**The layout is feature 463's, not this plan's** (the GM, 2026-11-28 evening: "we might as well just do all of it now"). No
session-named clone, `/diagram` the clean checkout of main and every worktree off it are built WITH these branches, as feature
463, and nothing of that migration is designed here. There, this decision's "local branches of the clone" become "local branches
of the main checkout's repository"; the refs, their one swap, the tiers and the backup push are unchanged by it. What 463's plan
moves, by where D16 to D25 name the clone's path or its git directory: D16 (the repository that holds the two refs;
`l7r-lane/backup-push.json` and `l7r-lane/backup-push.lock` in the git common directory; `.clones/.sync.lock`), D17 (the knob's
value `clone`), D18 (the clone's HEAD as the `origin` start base and as what D13 asks; `refs/l7r/base/<feature>-<task>`), D19
(the switch record read from the CLONE's `dev/switches.json`, found from the git common directory), D20 (the tree
`<clone>-check` and `l7r-lane/check.lock`; with D1's `<clone>-land`), D21 (the reader `builder_done::uncarried`, which asks
the clone's HEAD), D22 (`refs/l7r/batch/<id>`, a ref of that repository) and D25 (T142's switch "run on the live clone" and its
session-clones documents). D23 and D24 name neither.

### D17 - the hand-in onto `staging` (`HAND_IN_BASE` = `staged`)

**Decision.** D3's steps, with `staging`'s tip as the base. `make builder-done`, in the builder's pool tree:

1. today's refusals, the fetch and the scratch commit, as D3 steps 1 and 2;
2. reads `staging`'s tip T, detaches the tree at T and applies the scratch commit with the no-commit carry (D3 step 3). A conflict
   here is with another builder's hand-in since this tree started, and is THE BUILDER'S (US2): the tree is left with it, the
   paths named, `make builder-done` run again after `git add`. The stop writes one `hand-in-conflict` line on the pool's log (D23);
3. runs the first pass in its hand-in form over the tree against T - the builder's own work and nobody else's (D4, as amended
   below);
4. commits (parent T) and moves `staging` from T to the commit. Where `staging` has moved since step 2 (another hand-in, or main
   taken), the move is not refused: the commit is carried onto the new tip (`carry.rs`'s committed form, its rules) and the move
   tried again, at most `HAND_IN_TRIES` times (3, a GUESS knob); a carry that stops in conflict is step 2's conflict, the
   builder's. The first pass is not asked again after a clean carry: its rows are about the builder's own files, and the landing
   asks them all again (FR-008);
5. keeps the commit at the done ref, logs the `done` line with `"handed_in": true, "base": "staged"`, releases the tree and starts
   both runners where none runs (D20, D22).

**A build half stays off `staging`.** Its hand-in is kept at its done ref on the base its tree started at, as today, and is
applied uncommitted onto its closing half's tree (D14); the closing half's hand-in is the ONE commit that reaches `staging`.
`staging` then never holds a task whose plan section is still owed, which a snapshot (D22) could not leave out.

**Every reader of the knob, and what it does at `staged`** (the knob has a third value; a reader that asks "is it `origin`"
would read the third as phase 1 - no runner started, a quiet Stop rule):

| reader | today | at `staged` |
|---|---|---|
| `builder_pool::hand_in_base` | `origin` or `clone`, any other word refused | `Base::Staged` added; the refusal names all three |
| `land/hand_in.rs` (`*b == Base::Origin`) | fetch, base `origin/main` | fetch, base `staging`'s tip, steps 2 to 5 above |
| `lane_wake::origin_base` (the Stop rule, `make lane-wait`) | true only for `origin` | renamed to what it asks - "the lane serves hand-ins" - true for `origin` and `staged` |
| `builder_tree/env.rs` (`!= Clone`) | D13 on from `origin` | on at `staged` too (already so by its `!=`; pinned by a test) |
| `runner::on_hand_in(.., origin)` | starts the runner from `origin` | starts both tiers' runners at `staged` |
| `lane/wake.rs`, the binary's `land_or_hand_in` | ask `origin_base` | follow its new meaning |

**Why.** FR-002 and US7: "A builder merges its finished work into `staging` after its own checks". Label: the literal step, D3's
mechanics reused. Alternative priced: a lock on `staging` held from step 2 to step 4 - it cannot be held across a builder's
conflict turns, so the carry of step 4 is needed either way, and with it the lock buys nothing.

### D18 - main taken into `staging`, and a builder's start base (`START_BASE`, a new knob)

**Decision.** Two things reach main without passing `staging`: the coordinator's own commits (D13: filings, pushed on the DIRECT
route before a handout) and the landing's own (the ticks, a fix-up, a tooling landing). A builder fills a plan stub the
coordinator filed, so both must be under its tree and under `staging` before its hand-in.

- **Taking main** (`take_main`, in the land crate beside the carry): in a tool-owned tree that is clean, where `origin/main`
  holds commits `staging` lacks, the tree is detached at `staging`'s tip, `origin/main` is merged there (`git merge`, the carry's
  rules over what stops, the registered drivers for the review record and the union files), the merge committed and `staging`
  moved to it (D16's swap; lost, done again). It runs wherever such a tree is in hand: at a handout (the free pool tree, before
  its base), in the correctness tier's tree before each snapshot (D20), and in the lane's tree after each push (D22). A merge the
  rules cannot finish is aborted and filed as ONE `integrate` repair entry, `why` `main` (D7's table: a fresh builder; its
  handout leaves the conflict in the tree, 461 T95's form, and its hand-in is the merge commit).
- **The start base.** `START_BASE` is `origin` (the clone's HEAD, which D13 holds equal to `origin/main`: today's) or `develop`.
  At `develop`, `make builder-tree` brings the free tree to `develop`'s tip; where `origin/main` holds commits `develop` lacks, it
  merges `origin/main` into the tree by the same rules and commits that merge as the TREE'S OWN base, kept at
  `refs/l7r/base/<feature>-<task>` until the tree is released. `develop` itself is not moved: it moves only by the correctness
  tier (D16), so "on `develop`" always means "ran green there". The registry's entry for the tree records `start` (`develop` or
  `origin`) and the base's sha.
- **D13 under it.** Unchanged in what it asks: a handout is refused while the clone's HEAD holds commits `origin/main` lacks.
  What it guards is now the merge above: the coordinator's pushed filings are what the tree's base and `staging` take.
- **A hand-in follows its tree's start.** A tree started at `develop` hands in onto `staging` whatever the knob says later (its
  work may rest on code main lacks); a tree started at `origin` hands in where `HAND_IN_BASE` says. `START_BASE` = `develop` with
  `HAND_IN_BASE` = `origin` is refused when it is set, naming the reason.
- **What "ready" means.** A queue entry with `waits=T<n>` is ready once T<n>'s hand-in is on `develop` and not ejected, at
  `START_BASE` = `develop` (`builder_queue.rs`'s "carried"; US7's acceptance, the red case 461 T124). A task's own successor
  (D14) still builds on its earlier commit at once, applied uncommitted where the base lacks it.

**To confirm in the first task, with a test** (as D3 did for the no-commit form): `carry.rs` says of itself "cherry-picked, never
merged", and `resolve_all` takes the picked commit's sha to restore a tasks.md's boxes from. Read 2026-11-28, it resolves from the
index's three stages and the named sha, which a merge has too (the sha is the merged commit); the review record has a registered
merge driver and the ledgers git's union (`.gitattributes`, `dev/audits/plan-review-merge-driver.md`). Whether its verified end
(`missing`) holds under a merge is not known from reading; the task that builds `take_main` proves it red-first on a scratch
repository, and where a rule does not carry over, `take_main` gets its own form of it.

**Why.** FR-012: "builders branch from `develop`"; "Two bases, each a recorded knob with `origin/main` kept as a value". Label: the
literal base; the private merge the easier route. Alternatives priced: `develop` itself taking main at a handout (a second writer
of `develop`, and the tier's move is then no fast-forward whenever it froze its snapshot first); a handout waiting until the tier
has carried main's filings to `develop` (every dispatch of a newly filed task waits a tier run, and a red `staging` stops every
handout); the coordinator filing onto `develop` in place of main (it moves the coordinator's workspace, which is feature 463's
subject).

### D19 - the knobs: one record, read in one place

**Decision.** The settings FR-012 names are axes of `dev/switches.json`, the project's switch record (each entry its state, its
reason, who and when; `make switches` shows it), set by `make tiers SET=<knob>=<value> REASON="<why>"`, which also appends a
`knob` line to the lane's log so every count can be cut at the change (D23). Every tree reads the CLONE'S file - the main
worktree's, found from the git common directory - never its own checkout's copy and never the environment: a builder's tree
stands at an older commit than the coordinator's, and a variable on one `make` line reaches one process (the reason
`lane_wake::origin_base` is "in code, not a make default"). `HAND_IN_BASE=` on a command line is refused, naming `make tiers`.

| knob | values | starts at | label |
|---|---|---|---|
| `hand-in-base` (`HAND_IN_BASE`) | `clone`, `origin`, `staged` | `origin` | recorded setting (D3, D17) |
| `start-base` (`START_BASE`) | `origin`, `develop` | `origin` | recorded setting (D18) |
| `check-tier-checks` | make targets, in order | `rust-test hooks-test` | the session's choice under the GM's "correctness check tier" (FR-012): every test and every hook suite, no coverage, lint, format or static check. |
| `check-tier-wait-s` | seconds | 0 | GUESS: FR-012 has the tier run whenever `staging` has moved and the tier is free |
| `land-tier-checks` | `full` | `full` | not ours to move: FR-008 keeps the gate and push checks as they are today; recorded so the record is whole, changed only on his words |
| `land-tier-wait-s` (`LANE_WAIT_S`, D5) | seconds | 0 | GUESS (D5) |

`make tiers-staged REASON=` and `make tiers-origin REASON=` set the two bases together, after the checks of D24. Each knob has
its entry in the audit register (`dev/audits/`), as `hand-in-base.md` is today's.

**Why.** US7: "each of the knobs is one recorded setting with its reason, changed in one place", "so that the eventual process
reviewer ... will be able to consider it and make adjustments". Label: convention (the switch record). Alternative priced: a file
in the git common directory - one place too, but unversioned, lost with the clone and unseen by a reader of the repository.

### D20 - the correctness tier: a tree and a runner of its own

**Decision.**

- **Its tree** is `<clone>-check`, a worktree the pool makes once and holds under a reserved holder `check`, as the lane's is
  held under `lane` (D1): never handed out, outside the cap, kept by the sweep. FR-012: "a worktree of its own, never the
  coordinator's". It is new, so its first run compiles everything once; that run's minutes are measured and said, not assumed
  (D1's table has the figure for a cold tree's first full check).
- **Its runner** is a second instance of the lane's (`l7r-gate lane --work --tier check`), with a lock of its own
  (`l7r-lane/check.lock`), started and stopped with the lane's by `make lane-start` and `make lane-stop`. It writes the lane's log,
  each line carrying `"tier": "check"` (D8; `data-model.md`).
- **Its loop**, each poll: take main into `staging` (D18); where `staging`'s tip is not `develop`'s and
  `check-tier-wait-s` has passed, FREEZE the snapshot - S, the tip's sha, written on a `snapshot` line with the hand-ins between
  `develop` and S on the first-parent chain; bring the tree to S; run `check-tier-checks` there, each a `make` in the tree, the
  output the attempt's own file; green, move `develop` to S (a fast-forward: S has `develop` as an ancestor because nothing else
  writes `develop`) and write a `moved` line. A hand-in that arrives during the run is not in S; it is in the next snapshot.
- **Its wake rule.** A green move writes NO line owed to the coordinator (FR-012: "a green move to `develop` is no wake"). It
  writes an owed line only for a red's repair entry or arbiter stop (D21) and for a stall. `make lane-wait` reads the one log,
  so it wakes for either tier's owed lines and for nothing else.
- **T107 and T125 apply to it as to the lane.** T107's ceiling on a test run is the run's own (its kill reads as a red), and its
  bound on a silent run wakes the coordinator once for this tier as for the other. T125's re-run - a run whose ONLY red is hook
  suites runs those suites again once, alone, before anything is placed - is asked before D21's step 1.
- **The build slots: a stated budget.** Compiles take turns on the machine's wide build slots, two today, first come first
  served (`L7R_BUILD_SLOTS`, a GUESS knob of `rustc/slot.rs`; measured 2026-11-26 (its module doc: three coverage builds at once
  were the memory peak)). Under the staged setting up to six trees ask for them: the pool's builders at its cap (4, measured
  2026-11-27 (D1: `L7R_BUILDER_POOL`)), the lane and this tier. This plan adds NO slot and NO priority: the tier waits its turn, its
  wait booked as `slot-wait` as any is, and so counted inside the hand-in-to-`develop` time (D23). FR-012's expected times are a
  gate's own steps; the tier's time includes its waits and is what the first day's counts correct. A slot reserved for the tier,
  or its turn taken first, is a lever those counts price, not built ahead of them.

**Why.** FR-012, literally. Label: the literal tier; the second runner the easier route (the loop, the lock, the log and the wait
exist). Alternatives priced: one runner serving both tiers in turn (a landing's gate of minutes would hold the tier that "really
needs to be fast", the GM's words); the tier in the lane's tree (FR-012 forbids it, and the two would reset one another's tree);
the tier in a pool tree (it takes a builder's place).

### D21 - a red at the correctness tier: place it, move the green part, revert the failing change on `staging`

**Decision.** The snapshot S is the first-parent chain `develop` .. S: hand-in commits c1 .. cn, with the merges that took main
and any earlier revert among them. After T125's re-run:

1. **Place it from the record** (D6 step 2, `attribute.rs` as it is): each red unit maps to the hand-ins of the snapshot whose
   delta touches it. One candidate is the failing change.
2. **Else bisect the chain by PREFIX.** Each commit of the chain is a state that existed: the tree at ci is `develop` plus the
   first i changes. The tier runs its checks at the midpoint of the candidates (every hand-in, where the record names none), and
   halves toward the first red prefix. EVERY GREEN PREFIX MOVES `develop` AT ONCE - the changes ahead of the failing one reach
   `develop` without waiting for it. The first commit whose prefix is red, the one before it green, is the failing change; where
   that commit is a merge that took main, no builder's change is at fault and it is a US5 case (an `integrate` entry, `why`
   `main`, with the run's output). One bad change among n costs at most ceil(log2 n) runs to find, and the next snapshot's run
   after it: US4's bound.
   A CHAIN THAT HOLDS AN EARLIER EJECTION. Between a commit ejected earlier and its revert, every commit of the chain still
   holds the ejected code and is red for that reason alone. Such a stretch is a SPAN, and two rules keep the search true over
   it: neither `develop` nor main ever moves to a commit inside a span - `develop` is not moved there and nothing there is pushed to main (D22; a backup push of `staging`, D16, is a copy and moves neither) - so a move
   goes to a commit ahead of the span or to the revert's commit and past it; and a prefix inside a span is run WITH that
   ejection's revert applied in the tier's tree, uncommitted (D21 step 3's recipe, as a state to test and nothing else), so its
   red or green is the later changes' own. The search then finds the next failing change and never the one already ejected, and
   no task is pinned twice for one failure.
3. **Eject it by a revert commit on `staging`'s TIP**, made in the tier's tree. `git revert --no-commit` of the failing commit;
   then THE RECORD - everything under `specs/` and `dev/review-ledger.md` - is put back as the tip has it, so the REVERT COVERS THE CODE, NOT THE RECORD: the
   plan section, the tasks its builder filed, the ledger rows and the review verdicts stay. THE GROUND is a replay of this
   revert over the changes main holds: replayed at the third later change with a code path, a revert of the whole commit stops in
   50 of 127; the same revert with the record put back stops in 22 (those stop on a code path); the other 28 stop on the record
   alone - measured 2026-11-28 (`revert-replay.py 3`, the record's section 1c). At the first later change the same figures are
   24, 6 and 18 of 129, and at the fifth 57, 31 and 26 of 125, measured 2026-11-28 (`revert-replay.py 1` and `revert-replay.py
   5`, the same section). The replay is git's own merge (`git merge-tree`, the failing commit as the base, the later commit on
   one side, the failing commit's parent on the other), which is what this step's `git revert` does. WHAT IS MEASURED: each
   stop reverts a later hand-in that failed nothing, which FR-004's "eject only ... land the rest" does not ask. WHAT IS NOT
   MEASURED: how many of those later hand-ins the tool's carrying back (below) would put back clean. Ejecting the whole change
   stays possible; what would reopen it is a way to take one hand-in's lines out of a shared spec file beside a later
   hand-in's without a stop, measured by the same replay. THE KEPT RECORD IS INERT - nothing acts on it as if the code were
   there - by FIVE rules, each a rule of the task that builds the revert (T136): (i) the ejected task is not ticked (D22 step
   2); (ii) it is not "on `develop`" for anything that waits on it (D18); (iii) A BOX ITS BUILDER FILED - one the ejected commit
   added to `tasks.md` - WAITS on the ejected task as if its line said `waits=`, until that task's repair is on `develop`; (iv)
   THE REPAIR'S HAND-IN OWES ITS REVIEW AGAIN: the first pass refuses a repair's hand-in whose plan section is the ejected
   commit's unchanged, and a changed section's verdict is void by its text (the review record's own rule), so no verdict given
   to the reverted code passes the repair's; (v) A LEDGER ROW IS THE HISTORY OF A PASS THAT RAN, and is read by no check as a
   task's state - the ejected change's rows stay as that history and nothing more. THE SAME AT THE SECOND TIER (D22): there
   the kept record reaches main for a task still open and unticked, on the ground D22 gives, the five rules holding there
   too. WHERE THE RED IS THE RECORD'S OWN - a first-pass row placed on a file of the record (D6 step 2: "a red first-pass row
   names its file") - that file is not put back: it is reverted too, by git's revert, and where that stops it is step 5's
   case. Where the revert stops on a code path a LATER hand-in also changed, that later hand-in is
   reverted with it, newest first, until it applies; then ONE commit, naming the task, the snapshot and each change reverted
   with it, moves `staging` (D16's swap). Each change reverted with it is then carried back onto the new tip by the tool
   (`carry.rs`, its rules): clean, it is on `staging` again as a new commit, its done ref moved to it, no repair and no pin;
   stopped in conflict, it truly rests on the failing change's lines, and is ejected `why` `with`, its repair entry naming the
   failing change's.
4. **The repair** is D7's, unchanged: a `fix` entry for the failing change (`why` `red`, a pin as D6 step 4 counts one), taken by
   a fresh builder whose handout applies the ejected commit uncommitted onto its base - the record already there is empty
   hunks, the code comes back - and whose hand-in goes onto `staging` like any other.
5. **A revert that cannot be made** (the rules and the newest-first rule both stop) is a US5 case: an `integrate` entry with the
   revert's output, a fresh agent's.

No branch is rewritten: `staging` gains a commit. The tier's next snapshot holds the failing commit AND its revert, runs green
and moves `develop` to it.

**The reading this rests on, named for spec-fidelity** (XVI): FR-012's "the failing change never reaches `develop`" is read as
"no tip of `develop` ever holds the failing change's CODE" - no builder can branch from it, which is what the GM's reason asks
("using what has already been completed ... to perform a follow-up task"). The failing COMMIT and its revert are in `develop`'s
ancestry once the snapshot after the revert moves, and the change's record (everything under `specs/` and `dev/review-ledger.md`) stands on `develop` from then. The other reading -
the commit itself never an ancestor of `develop` - is mechanism B below, with its price.

**What follows from the failing commit staying in the ancestry: "ejected" is asked before "landed".** Every reader that asks
"does main (or `develop`) hold this hand-in" would read an ejected change as landed. Each asks ONE function of `lane_log` from
this feature on - held by the ref AND not the subject of a later `eject` line:

| reader | today | under the staged setting |
|---|---|---|
| `lane_log::state` (`data-model.md`'s state order) | `landed` first | `ejected` first, then `landed`, then `on develop` |
| `runner/run.rs` `held_by` and `on_origin` (what a set still owes; a resumed batch) | author time and subject on the ref | ancestry, less the ejected |
| the done ref's deletion after a push | every change of the set | the landed ones; an ejected change's ref stays for its repair to supersede |
| the pool's `landed` release and the ticks | the tasks `make land` is given | the lane gives only the tasks not ejected (D22) |
| `builder_done::uncarried`, the queue's "carried" | the clone's HEAD, then `origin/main` | on `develop` (D18) or on main, less the ejected |

**The mechanisms priced** against FR-004's rules ("ejected, never rewriting a branch, and returned as a repair"; bisection of a
red placed on no change) and US5 (what the tools cannot do goes to a fresh agent):

| mechanism | the failing change and `develop` | hand-ins that came after it | no rewrite | bisection | cost |
|---|---|---|---|---|---|
| A (chosen): revert on `staging` | its code never at a tip; its commit and its record in the ancestry | stay on `staging`; one whose lines the revert meets is reverted with it and carried back by the tool, a repair only where that conflicts (an upper bound on how often a file is shared: 39 of 130 changes share a code file with one of the next three, measured 2026-11-28 (`overlap.py`, the record's section 1)) | a new commit | prefixes of the chain: states that already exist | the readers above; a revert commit and the failing commit in main's history |
| B: the tier assembles `develop` from `staging`'s hand-ins by cherry-pick, leaving a failing one out | never an ancestor; the readers keep working by author time and subject | `staging` still holds the failing change, so a later hand-in applied beside it carries its context: the tier's pick of it onto `develop` conflicts, a conflict RETURNED LATER, which the hand-in on `staging` exists to prevent; the repair's hand-in on `staging` is the fix alone, which cannot be picked onto a `develop` without the change - so `staging` needs the revert anyway | holds | today's halving, by subsets | every hand-in committed twice; `staging` and `develop` never share a commit, so "moves a frozen snapshot of `staging` to `develop`" (FR-012) is a copy, not the snapshot; the lane's carry, kept for good |
| C: `staging` holds only what the tier is about to check (hand-ins wait at their done refs; the tier forms `staging` from them) | never reaches either | wait in the queue; their conflicts with one another are met by the tier's carry, RETURNED LATER | holds | today's halving | it is today's lane with a shorter gate: FR-012's "`staging` takes a hand-in after the builder's own checks" and US2's conflicts met by the builder are both given up |

Label: A the easier route under the literal flow (one commit, one chain); the reading of "never reaches" is the reviewers' to
rule. What would reopen B: a ruling that the commit itself must never be an ancestor of `develop`.

### D22 - the `develop` to `main` tier: the lane on a frozen snapshot of `develop`

**Decision.** Under the staged setting a BATCH is a frozen snapshot of `develop`: every hand-in `develop` holds that main does
not, at no maximum size, and nothing that reaches `develop` while the batch is open (FR-004 as amended; the GM, 2026-11-28: "we
probably want to iterate on fixing one set of things at a time"). When the lane is idle, `land-tier-wait-s` has passed and `develop` holds such a hand-in:

1. **Form.** D is `develop`'s tip. The `batch` line carries `"mode": "snapshot"`, D, and the hand-ins between main and D in
   chain order. The batch's CANDIDATE is kept at `refs/l7r/batch/<id>`: the lane's tree brought to `origin/main` with D merged in
   - a fast-forward where D holds main (the usual case, since `staging` took main before D was frozen), else a merge commit by
   D18's rules. Everything the batch later adds (a revert, a fix-up) is a commit on that ref.
2. **Gate and push.** `make land` over the batch's features (T101's several-feature landing) with the tasks of the changes not
   ejected: the first pass, `make done`, the ticks, the push - the route and its lock unchanged (FR-003, FR-008). What is gated is
   the candidate, which is exactly what is pushed (SC-008: "`main` moves only on the full checks' green").
3. **After the push** the lane takes main into `staging` (D18), so the ticks and the batch's own commits flow back; deletes the
   done refs of what landed; writes `landed` and the ONE owed line FR-005 gives a landed batch.

**A red**, by FR-004's rules, each in its snapshot form:

- **Placed coverage, lint and format reds** go together to ONE fix-up builder (T120), whose tree starts at the candidate and
  whose hand-in is a commit on `refs/l7r/batch/<id>` (the repair entry names the batch, and that, not the knob, is its base). One
  more gate; green, the batch lands whole. The fix reaches `staging` when main is taken after the push.
- **Any other placed red, a red the fix-up's gate repeats, and the change a bisection finds** eject that change WITHOUT
  REWRITING: D21 step 3's revert, made TWICE - on the candidate, so the batch finishes with nothing pulled in, and on `staging`'s
  tip at once, so `develop` loses the code at the correctness tier's next move rather than a landing later. The two reverts are
  the same change on two chains, which a later taking of main merges as one (to confirm with a test in the task that builds it).
  A change of the batch reverted with it is carried back onto the candidate by the tool, or ejected `why` `with`. The rest runs
  again; the repair is D21 step 4's. THE RECORD IS KEPT HERE TOO: each of the two reverts
  puts back everything under `specs/` and `dev/review-ledger.md`, so at this tier the kept record reaches main, at the batch's push,
  for a task still open and unticked. The ground: FR-012 has "a red at either tier handled by FR-004's rules", so this tier's
  ejection is D21 step 3's and no other; a whole-commit revert costs here what D21 step 3's replay measured, each extra stop
  reverting a change of the batch that failed nothing; and a plan section on main for an unticked task is the ordinary state
  there (D13: the coordinator's stubs and filings go out before a builder builds on them). D21 step 3's five rules hold here
  whole. Where the red is a first-pass row placed on a file of the record, that file is reverted too (D21 step 3's rule for
  the record's own red), so the row's red leaves the batch with the change.
- **A red placed on no change** is bisected by prefix (D21 step 2) over the candidate's chain, and a green prefix is PUSHED at
  once - it was gated exactly as it lands (D6 step 3's "landing as it goes", kept). US4's bound holds as D21 counts it. D21's
  rules for a SPAN hold here whole, and here a span is the ordinary case - the chain from main to the snapshot holds one
  whenever the correctness tier has ejected a change since the last landing: nothing inside a span is pushed, and a prefix
  inside one is gated with that ejection's revert applied.
- **A first-pass hold** (T109's: a row that names a task to wait for) cannot leave a snapshot's middle, so three rules, in
  order. (a) THE HOLD IS ASKED AGAINST THE CANDIDATE: a task the row waits for that is itself in the snapshot, ahead of the held
  change or behind it, satisfies the hold - the two land together, which is what the row waits for. (b) A hold that still
  stands cuts the batch: it is formed again as the prefix ahead of the first held change. Taking every change is not possible
  there: FR-008's first pass refuses the held one, no branch is rewritten, and a change on one chain is left out only by a
  revert, which FR-004 keeps for a change that failed ("eject only a conflict, a red the fix-up's gate repeats, a placed red of
  another kind, or the change bisection finds"); US4's acceptance has the cut ("cut only at a held hand-in"). (c) Where the first change is the
  held one, THE BATCH ENDS with nothing landed, before any gate has run - so nothing is open, and no rule of "nothing pulled in"
  is in play. ONE owed line a HOLD, not a batch: the first batch a hold ends writes it, naming the hold (today's line for
  T109's wait); every later batch the same hold ends writes none; the `HOLD_WAIT_S` entry below is its second and last. The lane forms the next snapshot as soon as
  `develop` has moved or the row no longer refuses; the task the row waits for reaches `develop` through `staging` like any
  other, and rule (a) then lets the two land together. WHAT ENDS IT WHERE NOTHING DOES: a hold that has ended batches for longer
  than `HOLD_WAIT_S` (3600 s, a GUESS knob: FR-005's kind of bound, so a held chain is never silent) is a US5 case - ONE
  `integrate` repair entry, `why` `hold`, naming the held change, the row and the task it waits for, taken by a fresh agent
  (D7's table), and the coordinator's one line. The fresh agent's work is the row's own fixing command (every first-pass row
  names one, FR-002: "a refusal names the fixing command"). The bound ends the silence, not the wait: main waits until that
  agent's hand-in. This is T123's case; under the staged setting it is not cured by passing the
  held change over (that would be a revert of a change that failed nothing, which FR-004's list of ejections does not hold).
  Its cost is counted (D23: the minutes main waited behind a hold).

**What of today's lane is kept, changed or retired.** Nothing is deleted: the `origin` setting keeps every part.

| part | under the staged setting |
|---|---|
| the runner, its lock, its log, `make lane-wait`, the Stop rule, the stall bound (D2, D8, D9, T107) | KEPT; a second instance for the other tier (D20) |
| the lane's tree and `tree_lock.rs` (D1, T113) | KEPT |
| `batch.rs` (D5; T101's every-feature batch) | KEPT for hand-ins made under `origin`; a snapshot batch formed beside it, told apart by the `batch` line's `mode` |
| `make land` over several features (T101) | KEPT and needed: a snapshot holds whatever features `develop` took |
| the lane's carry of each change (`make carry`) | RETIRED for a snapshot batch (the candidate is a merge); KEPT for `origin` batches, for the hand-in's apply (D3, D17) and for the tool's carrying back of a change reverted with another (D21) |
| the done refs (D8, D14) | KEPT as each task's pointer to its hand-in commit; what they are asked changes (D21's table) |
| attribution (`attribute.rs`), T125's re-run | KEPT, asked of a snapshot's changes |
| the halving by subsets (`halve.rs`, D6 step 3) | KEPT for `origin` batches; a snapshot is bisected by prefix (D21 step 2), its "landing as it goes" kept |
| ejection by leaving a change out of the next run | CHANGED for a snapshot: a revert commit (D21 step 3) |
| `repairs.jsonl`, the pins and the tripwire by task (D6 step 4, D7) | KEPT; `why` gains `with` and `main` |
| `integrate` repairs (`conflict`, `carry`, `push`) | KEPT; `conflict` and `carry` arise under `origin` only, `push` under both, `main`, `hold` and a revert that cannot be made under staged |
| the batch fix-up (T120) | KEPT, one constraint added: its base is a ref naming the batch's candidate, so both kinds of batch use it |

**T101, T120 and T123 under the tiers.** T101 is kept as it is being built: both settings need it. T120 is kept, and builds its
fix-up on a ref naming the batch's candidate commit (for an `origin` batch, the lane tree's HEAD after its carries) so D22 reuses
it unchanged. T123 is kept for the `origin` setting; under the staged setting its case is the hold rule above.

**Why.** FR-012: "Under the staged setting, FR-003's lane is the `develop` to `main` tier"; "the tier pulls nothing more in until it
is green". Label: the literal batch; the hold rule the easier route. Alternative priced for ejection at this tier: ending the
batch and freezing a new snapshot once the revert has passed the correctness tier - it pulls in everything that arrived
meanwhile, the "landing forever" the GM named.

### D23 - the counts US7 names, under both settings

**Decision.** Each count is computed from lines that exist under BOTH settings, by one command, `make tier-counts [SINCE=]`
(the measure crate, beside `make task-time`), which cuts its window at every `knob` line (D19) and prints a column a setting.
Every column is headed by its window's concurrency - trees held, time-weighted from the pool's log, and the machine's median
load (D12's sources) - so no count of one setting is read bare beside the other's (FR-010).

| count | from, staged | from, `origin` |
|---|---|---|
| hand-in to `develop` | each hand-in's `done` line (pool log) to the `moved` line (lane log, `tier` `check`) whose snapshot holds it | none: there is no `develop`; printed as "-" |
| `develop` to `main` | that `moved` line to the `push` line of the batch that lands it | hand-in to `main`: the `done` line to its batch's `push` line, the figure the staged two are read against, summed |
| tasks that waited on a landing | queue entries whose `waits=` kept them from a free tree, and for how long, by what they waited on (`develop` or `main`): the cross-blocking row of `make task-time` (D12, D13's "A premise this moves") | the same row |
| conflicts met at hand-in | `hand-in-conflict` lines of the pool's log (new, D17 step 2; written under both settings) | the same |
| conflicts returned later | `eject` lines with `why` `conflict`, `carry` or `with`, and `integrate` entries with `why` `main` | `eject` lines with `why` `conflict` or `carry` (6 of 30 ejections so far, measured 2026-11-28 (`lane-counts.py`, the record's section 2)) |
| what broke on work a later tier refused | at each ejection by the `develop` to `main` tier: the changes ejected `with` it, and each tree whose start base holds the ejected code (the registry's `start` sha, D18), written as `built-on-refused` lines then and at that tree's hand-in; with what became of each (handed in clean, a conflict, a red, a repair) | none by construction (no tree starts on unlanded work); printed as 0 |
| the minutes main waited behind a hold (D22) | from the owed line of the first batch a hold ended to the `push` line that lands the held change, or to its `integrate` entry (`why` `hold`) | T123's case: the hold's owed line to the held change's `push` line |

The tiers' own steps write Phase lines as a landing's do, the correctness tier's with `make=check-tier`, filed where T101's
several-feature landing files a gate's; `make task-time` books them as a category of their own, never as blocking (the tier holds
no task: US7). Label: measured sources, a standing command.

**Why.** US7: the counts "go to the GM and the process reviewer". D12 priced a standing report and declined it for a one-off
comparison, saying what would reopen it - "if the process reviewer, the next feature, wants it standing" - and US7 names that
reader.

### D24 - the migration: switching a running system, each step green by itself

**Decision.** The build lands in the order of D25's table; until its last task the knobs stay at `origin` and nothing a session
does changes. The switch itself is one command each way, and both rest on two rules built before it: A BATCH IS RUN BY THE MODE
ITS `batch` LINE CARRIES, and A HAND-IN FOLLOWS ITS TREE'S START (D18).

**To staged** (`make tiers-staged REASON=`): refuses unless the branches exist and hold `origin/main` (`make tiers-init`), the
tier's tree is in the pool and both runners can start; then sets the two knobs in one commit of the switch record.

| in flight at the switch | what happens |
|---|---|
| a tree held, started at `origin` | its hand-in reads the knob then: onto `staging`. Its work rests on main, which `staging` holds |
| hand-ins waiting at their done refs, made onto `origin/main` | the lane lands them FIRST, as `origin` batches (D5, T101), oldest first; each push is then taken into `staging` |
| the lane mid-batch | the batch finishes in its own mode |
| free pool trees | brought to `develop` at their next handout, as every handout brings a tree to its base |

**Back to `origin`** (`make tiers-origin REASON=`): sets the two knobs; refuses nothing.

| in flight at the switch | what happens |
|---|---|
| a tree held, started at `develop` | hands in onto `staging` all the same (D18): its work may rest on code main lacks |
| what `staging` holds that `develop` lacks, and `develop` that main lacks | both tiers keep running until `staging`, `develop` and main hold the same hand-ins; the lane takes snapshot batches before `origin` batches while `develop` is ahead of main |
| new handouts | from `origin/main`, D13 as today |
| the branches | left standing at main's content, for the next switch |

Each direction has an end-to-end test on a scratch repository (two trees in flight, a batch open, the switch, every hand-in on
main at the end). Label: the easier route (two rules, no drain step a session must remember).

### D25 - reuse (FR-009), where the code lives, and the build, split

**Reuse**, recorded before any part is built (SC-006):

| part | decision | from |
|---|---|---|
| a staging branch a queue tests before main moves | BORROW the shape | bors: the batch is pushed to a `staging` branch, tested, and main fast-forwarded to it (R1). TAKE is impossible for R1's reason: a deprecated GitHub App driven by pull requests and Actions |
| a fast check ahead of the gate | BORROW the shape | Zuul's separate check and gate pipelines (R1's source; its "test each change applied to the tip ... exactly as it is going to be merged" is D22 step 2) |
| the revert | TAKE | `git revert --no-commit`; the carry's rules for what comes back |
| the bisection | BORROW, not take | `git bisect --first-parent` finds the same commit, but drives a checkout by itself and writes nothing of ours; each run here needs its `run` line, its attempt file and the move of `develop` between runs, so the loop is the runner's (a binary search over `git rev-list --first-parent`) |
| moving a ref only if it has not moved | TAKE | `git update-ref <ref> <new> <old>` |
| the tier's runner, lock, log, wait and stall bound | TAKE | this feature's own (D2, D8, D9, T107) |

**Where the code lives**: `land/take_main.rs` and `land/hand_in.rs` (D17, D18); `task/builder_tree.rs` and its `settled.rs`
(D18); `l7r_shared::builder_pool` (the bases), `l7r_shared::lane_log` (the states, D21's one function); the lane crate's
`runner.rs` (the tier's instance), a new `snapshot.rs` (D20, D22's form), `bisect.rs` (D21 step 2) and `revert.rs` (D21 step 3);
the measure crate's `tier_counts.rs` (D23); `no_branch_hooks.rs` (D16).

**The build, split** - each a task of this feature, filed by T126, builder-sized by `scripts/container/builder-brief.md` (a new
command or guard a task of its own; a new mechanism briefed as a build half and a closing half). `runner/run.rs` is edited by
T101, T125 and T120 in turn; every task below that edits it waits on all three, said in its row.

| task | builds | crates | waits on |
|---|---|---|---|
| T130 | D19: the knob record, `Base::Staged`, `START_BASE`, every reader of D17's table, `make tiers` | `rust/guard/shared`, `rust/gate/crates/land`, `task`, `lane`, `rust/gate` | nothing |
| T131 | D16, D18: `make tiers-init`, `take_main`, the carry's rules proved under a merge | `rust/gate/crates/land` | T130 |
| T132 | D16: the no-branch guard's refusal of a hand write of either branch, its suite | `rust/guard` (`no_branch_hooks`) | T131 |
| T133 | D17: the hand-in onto `staging` (the swap and its carry, the build half kept off, the `hand-in-conflict` line, D4's delta) | `rust/gate/crates/land`, `task` | T130, T131 |
| T134 | D18: the start base (the tree's own merged base, the registry's `start`, the hand-in following it, "ready" on `develop`) | `rust/gate/crates/task`, `rust/guard/shared` | T130, T131 |
| T135 | D20: the correctness tier's tree and runner (snapshot, checks, the move of `develop`, no wake on green, T107's and T125's rules) | `rust/gate/crates/lane`, `task`, `rust/guard/shared` | T131, T101, T107, T125, T120 |
| T136 | D21 steps 3 to 5: ejection by revert (the record kept and its five rules, changes reverted with it carried back), "ejected" before "landed" in every reader of D21's table | `rust/gate/crates/lane`, `land`, `rust/guard/shared` | T131, T133 |
| T137 | D21 steps 1 and 2: a red at the correctness tier placed and bisected by prefix, green prefixes moving `develop` | `rust/gate/crates/lane` | T135, T136 |
| T138 | D22 steps 1 to 3 and the hold rule: the snapshot batch (the candidate ref, `make land` over it, main taken after the push), `origin` batches first | `rust/gate/crates/lane` | T101, T120, T125, T131, T135 |
| T139 | D22's reds: the revert on the candidate and on `staging`, the prefix bisection landing as it goes, the fix-up on the candidate, the `built-on-refused` lines | `rust/gate/crates/lane` | T136, T137, T138 |
| T140 | D18, D21 step 5: the staged setting's `integrate` repairs (`main`, a revert that cannot be made, `with`), their handout and their merge hand-in | `rust/gate/crates/land`, `task`, `rust/guard/shared` | T133, T136 |
| T141 | D23: `make tier-counts`, the tiers' Phase lines booked by `make task-time` | `rust/gate/crates/measure` | T133, T135, T138 |
| T142 | D24: `make tiers-staged` and `make tiers-origin`, the two end-to-end tests, THE SWITCH ITSELF (`make tiers-staged` run on the live clone once both tests are green, its `knob` lines the start of the staged counts), the documents (`CLAUDE.md`'s session-clones lines, `docs/session-clones.md`, `quickstart.md`, `contracts/lane-cli.md`), the knobs' audit entries | `rust/gate/crates/lane`, `scripts`, `docs` | every other task of this table |
| T145 | D16: the backup push of `staging` and `develop` (the check at each move, the detached child, its lock and state, a failed push holding nothing), the push's seconds measured | `rust/gate/crates/land`, `lane`, `rust/gate` | T131 |

T101, T120 and T123 are replaced by none of these (D22, "T101, T120 and T123 under the tiers").

<!-- plan-archive: archived 2026-11-28 -->
### T129 (the GM 2026-11-28: a promise to work differently is kept by tooling - the thin coordinator held by a guard; US1, plan D13)

- **Approach**: a new guard, `rust/guard/src/guards/coordinator_hooks.rs` (PreToolUse on `Bash|Edit|Write|NotebookEdit`, in `lib.rs`'s order after `pool_idle_hooks` and before `shell_check_hooks`), its suite `tests/hooks/test-coordinator-hooks.sh`, the agent `.claude/agents/spec-amend.md` (its tier row in `agent_models.rs`, its name in `scripts/container/append-system-prompt.md`), the audit entry `dev/audits/coordinator-guard.md` and the row in `docs/guards.md`. WHO: a payload with no `agent_id` (pool-idle's and context-cap's test), in a clone that resolves and whose common git directory holds a builder pool. THE RULES: (a) `spec` - a write of exactly `<clone>/specs/<one dir>/spec.md` or `plan.md` is refused, naming `Agent(subagent_type: "spec-amend", prompt: "Feature <n> in <clone>: ...")`; (b) `code` - a write of a file under `<clone>/rust/` or `<clone>/scripts/` is refused, naming `make builder-brief`; (c) `carry` - `make carry` that runs in the clone needs `CARRY_HERE_OK="<reason>"`. Paths compare by whole components of real paths, so `<clone>-t271`, `plan-done.md`, `tasks.md` and `request.md` match no rule. A Bash command's writes are read by `shared::tree::written` - the body of the event log's `bash_writes` moved to `rust/guard/shared/src/tree/written.rs`, so the log's `writes` field and this guard are one reader. THE ESCAPES, each through `escape_or_refuse` (the shared reason floor), each recorded as `coordinator` in the guard log: `COORDINATOR_EDIT_OK="<reason>"` in the Bash command that writes; for the Edit and Write tools, which carry no command, the same token in any Bash command first (`COORDINATOR_EDIT_OK="<reason>" true`) writes `<git common dir>/l7r-coordinator-permit.json` and the session's Edit and Write calls pass for `PERMIT_SECONDS`, each recorded with its file and the reason; `CARRY_HERE_OK="<reason>"` for (c).

  THE PROOF, the replay of 2026-11-28, measured 2026-11-28 by the build half, method: every main-session (`by` absent) PreToolUse line of tool Bash, Edit or Write dated that day in the five event-log files with lines that day; each call's `tool_input` and cwd taken from the session transcript by its tool_use id (817 of 817 found) and piped to the built binary (`l7r-guard --only coordinator-hooks PreToolUse`, `COORDINATOR_ROOT` the session's clone, no permit); a call classed by the event log's own `writes` on its end line. Caveat: the Python-literal and directory tests read the disk of the replay, not of the call.

| | calls | refused | passed |
|---|---|---|---|
| Bash | 777 | 77 (spec 30, code 23, carry 24) | 700 |
| Edit | 35 | 33 (spec 19, code 14) | 2 |
| Write | 5 | 0 | 5 |
| all | 817 | 110 (spec 49, code 37, carry 24) | 707 |

  Of the calls that wrote no held file, refused 0 of each: 11 that wrote request.md, 27 that ran `make task-add`, 12 that wrote a port-talk note, 5 that wrote tasks.md. Every one of the 83 Bash and Edit calls whose logged write is a held file was refused; no pass wrote a held file by the log; one write was MISSED (17:03:53Z, a `git apply` of a patch of 462's plan.md).

  WHAT THE CLOSING HALF SETTLED, each from that replay (the messages re-rendered and the suite rerun 2026-11-28, method: `bash tests/hooks/test-coordinator-hooks.sh`):
  - (a) All 10 plan.md refusals and 2 of the code ones (15:25:37Z, 15:25:43Z) were REPAIRS OF A CONFLICT after a carry in the clone, for which the agent and a builder are the wrong route. Settled in the MESSAGE: both write refusals' escape line now names that case ("the repair of a conflict its own CARRY_HERE_OK carry left is"), and `docs/guards.md` says the two escapes do not cover each other. One reason for both was weighed and left: the 12 repairs were shell writes (Python that strips the markers), which the permit - the Edit tool's - does not cover, so it would need a second permit store read on every shell write; the stated second reason is the simpler sound form and is counted on its own in `make guard-log GUARD=coordinator`.
  - (b) 7 Review-history appends to a spec.md and 1 new feature's first spec.md were refused. The agent's file says both are its work; the spec refusal now says so ("an amendment, a new feature's first spec and each Review history line ... the same agent, which writes its Review history line"), and its dispatch line carries the clone, which the agent's file says the dispatch names (the build half's line gave the feature alone).
  - (c) The miss is RECORDED, not closed: `docs/guards.md` and the audit entry list every form not seen with its why. See the deviations.
  - The guard LIVE in the dispatcher, measured 2026-11-28 (the suite's section 8, run in the builder's tree): 21 suite cases send each rule, both escapes (with a reason, bare) and the permit command through `scripts/hooks/l7r-guard.sh PreToolUse` with every guard - the permit command `COORDINATOR_EDIT_OK="<reason>" true` passes make-only and shell-check and opens the permit; a MENTION of it (a request.md note quoting it, a search, a quoted echo) opens none, checked because this is the one escape that outlives its command.

  DEVIATIONS from the task line, each with its reason:
  - A clone with NO BUILDER POOL passes (not in the line): a session with no builders has nobody to hand the work to ("a one-turn edit is the session's own"); pool-idle draws the same line.
  - `PERMIT_SECONDS` = 600 is a GUESS knob (`make phase-read`'s window; in the audit entry's `covers:`), per clone and any held file, not per file.
  - The agent is the DRAFTER: it cannot run the spec-fidelity rounds (a subagent cannot dispatch), so the session dispatches spec-fidelity and sends each verdict back to the same agent. The task line is amended to say so.
  - Rule (c) is in the hook, not in the gate's carry beside `LAND_HERE_OK`: only a hook's payload tells the main session from a subagent.
  - `rust/` and `scripts/` are held whole, their docs included (2 of the 37 code refusals were such files): the line's literal rule.
  - BASH WRITES SEEN: a redirect (`>`, `>>`, a heredoc's), `sed -i`, `perl -pi`, `tee`, `cp`, `mv`, `touch`, `rm`, `dd of=`, and a Python program's string literals that name a file on disk it does not only read. NOT SEEN: what a program writes inside itself - `make` and its recipes, `git apply`, `git checkout <rev> -- <path>`, `git restore`, `git cherry-pick`, `git merge`, `git stash pop`, a formatter, a script run by name; a path only a shell variable or a computed Python expression names; a Python literal naming a file not yet on disk. Label: a limitation ACCEPTED by the builder under the brief's choice ("either see ... or record plainly"). It costs: a coordinator can write a held file through git unseen (1 of the day's 84 held-file writes). Priced: seeing `git apply <file>` and `git checkout <rev> -- <path>` alone (their paths are in the command or a patch file) - left, because cherry-pick, merge and stash pop name their paths only in git's objects (git run inside the hook on each such call), and a reader that sees two git forms of six reads as one that sees them all; the reader is also the event log's `writes`, which `make closing-checks T=` attributes files by. Rule (c) holds the carry those git writes follow.

### T129 Approach (checklist part A)

1. **The goal, in the world.** The coordinating session's context goes to dispatching and to the GM: its own spec and plan writing, code edits and carries stop at a refusal that names the agent, the builder or the lane that does them.
2. **The constraints.** US1 and plan D13 (the coordinator's code changes go to a builder); the task line's ALLOWED list (request.md appends, `make task-add`, the port-talk notes, the review ledger, dispatches); one escape a rule, a reason of two words or more, recorded and counted; the proof before landing.
3. **Where each comes from.** G: the GM 2026-11-28, "anytime you say you'll do something differently, it should be presumed that you cannot simply just remember"; R: plan D13; O: the replay of 2026-11-28 above.
4. **Do they describe the world here?** Yes, measured 2026-11-28 (the replay, its method above): the rules refuse 110 of that day's 817 main-session calls and none of the 55 that the ALLOWED list covers.
5. **The order.** After the build half (`refs/l7r/done/461-T129`); before T148, which would see the git forms.
6. **The exits.** Green: the suite, the crate's tests and coverage, the replay's zeros. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none - a tooling rule, no research question.
8. **The budget.** One landing.
9. **Done, measured.** measured 2026-11-28 in the builder's tree: `bash tests/hooks/test-coordinator-hooks.sh` 81 passed (the build half's 57, 3 on the wordings, 21 through the whole dispatcher); `make crate-checks CRATE=rust/guard` 651 tests passed and coverage clean, after its first run named one line no test reached (the cheap screen's return; the fixture's own path held a screened word) and a test was added; `make builder-checks` over the three crates green; `make guard-messages`: the suite renders 13 wordings of the guard, the longest 666 characters of the 1,800 budget, each owed its message-check verdict (the session's dispatch). Red first, by the build half, measured 2026-11-28 (its handoff's record of both runs): against a guard that refuses nothing 28 of its 57 cases fail; with `judge` stubbed 6 of 9 unit tests fail. The 24 cases added here, measured 2026-11-28 (the suite's count, 81 less 57), were not run red.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** A coordinating session that edits a spec, a plan or code in its clone, or carries there, is stopped with the route; nothing else it does changes: 707 of the day's 817 calls pass, measured 2026-11-28 (the replay above).

**Found and left?**
- The guard does not see a git write of a held file (`git apply`, `git checkout <rev> -- <path>`, `git restore`, `cherry-pick`, `merge`, `stash pop`): a coordinator's write of a spec, a plan or code through git is not refused - 1 of 817 calls, measured 2026-11-28 (the replay above). Not fixed here: seeing all six means running git inside the hook, a mechanism of its own, and seeing two of six was priced and left (above). Filed as T148; lands before T30.

**Performance work?** no

<!-- plan-archive: archived 2026-11-28 -->
### T147 (a hand-in's and the lane's carry of plan-review.json kept the tree's verdicts on other tasks' unfilled stubs over main's: `(removed) ### T94 ...` refused at 461 T126's hand-in and at batch 461-16 attempt 1, 2026-11-28)

- **Approach**: the cause is the RECORD's merge (`rust/gate/crates/plan/src/plan/merge.rs`), not plan.md's (`land/carry/sections.rs`). Reconstructed 2026-11-28 from the three real sides of each case (`git show <rev>:specs/461-landing-lane/plan.md` and `plan-review.json`): T101's done commit 8ebe07a70c, its parent 3a02076f82, carried onto main 5a9b463df7 (the newest `origin/main` commit before the lane's `batch` line of 18:14:48Z); T126's scratch commit 7d2dff5b3f (the tree's reflog), its parent 630074a137, handed in onto 9e9c7051ff. In both, plan.md merged right: main had filled T94 under a new heading, landed it (4a9866ec78) and archived it out of plan.md, the commit held T94's stub unchanged, and the section rule dropped it ("the clone removed it and the builder left its words alone"). What refused was the record: a plan review in a pool tree writes a `blocks` entry for every block it read, other tasks' stubs among them, so the commit's record held `### T94 (<why: ...>)` and `### T94 Approach (checklist part A)` at the stub's digests (and T107's two), which its parent's record lacked. The merge kept the first as the incoming side's addition (base none, ours none) and gave the second to the incoming side on the same-day tie (both sides changed it; the merged plan held neither digest, T94 archived, so 451 T495's text rule decided nothing) - two recorded blocks plan.md no longer holds at digests plan-done.md does not hold, the first pass's `(removed)`. The rule built: where the carry knows the carried commit's plan.md, its parent's and the tasks it is kept for (`Carried`, asked through `merge_carried`), a `blocks` or `tasks` key that is not the commit's OWN takes the clone's side whole - its entry or its having none. Own (`Own::of`): the tasks named at the hand-in, each block their heading leads (`leading_tasks`, the first pass's own reading) or their section holds, and every block and task section whose text the commit's plan changed, added or removed against its parent's - a stub it filled, a stub it filed, a stub it removed, a decision it amended. The carry reads the two plans by `git show <sha>^:` and `<sha>:` and the tasks from the refs at the commit, `refs/l7r/done/<n>-<task>` and `refs/l7r/hand-in/<n>-<task>` (`carry.rs`, `own_sides`); git's own driver, given no plan, is unchanged. Replayed over the real sides (a scratch test, removed): entries that are neither main's nor on a block the merged plan holds, old rule 4 in each case (T94's and T107's stub heading and Approach), new rule 0 of them; the new merge of T126's differs from its builder's hand resolution (ecb1298083) by one `blocks` key, the stale `### T107 (<why: ...>)` entry the hand kept.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the record's merge takes the clone's side of every entry not the carried commit's own | `plan/merge/tests/own.rs`: 4 failed, 15 passed of `plan::merge`'s 19 with the rule switched off; 19 passed with it. `land/carry/tests/record.rs`: 1 failed, 2 passed; 3 passed after | new | none (no engine code) | none |

### T147 Approach (checklist part A)

1. **The goal, in the world.** A hand-in or a lane's carry from a tree cut before main moved brings its own tasks' verdicts and nothing else: no first pass refuses a `(removed)` block that is another task's, and no builder or session resolves plan-review.json by hand for it.
2. **The constraints.** The task line and the brief's rule (a section or entry not the hand-in's own takes main's side whole: its text, its entry, its presence or absence; own = the tasks named at the hand-in, the stubs it filed, what its commit changed against its base); 451 T256 (an entry merged whole, never field by field); 451 T495 (the verdict on the text the merged plan holds); 451 T300 and T419 (plan.md by section); `plan/inside.rs` (a builder removing a stub of a task built inside its section).
3. **Where each comes from.** G: none beyond the task line. O: the two reconstructions above, `.git/l7r-lane/attempts/461-16-1.log`, and T126's hand-in logs.
4. **Do they describe the world here?** Yes for the record; no for the task line's guess about plan.md: the section rule held in both cases, measured 2026-11-28 (each case's three plan.md read by `git show`, the T94 headings compared), so `sections.rs` is unchanged and its case is already pinned (`carry/tests/spec.rs`, the archive-marker fixture: a section the clone archived and the builder left).
5. **The order.** After 451 T495 (the merged plan given to the record's merge), which this builds on; nothing waits on it.
6. **The exits.** Green: the new tests and the first tier on `plan` and `land`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/land rust/gate/crates/plan"` green, 2026-11-28: land 240 passed, plan 266 passed, lint and format clean.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The lane no longer stops a batch, and a hand-in is no longer refused, on `(removed)` blocks of a task the change never touched (batch 461-16 stopped twice so, 18:17Z and 18:25Z; T126's builder hand-resolved the record).

**Decisions.**
- D1: own is read from the TEXT (the commit's plan against its parent's) and the tasks' refs, never from the record: "the base lacks the entry and theirs has it" is exactly how the stale stub entries looked. A task named by a ref is own with its text unchanged, so a closing half's review of a section its build half wrote keeps its verdicts; a commit no ref names (a hand `make carry FROM=<tree>`) has only what its plan changed.
- D2: where the clone has no entry for a key that is not the commit's own, the commit's entry is kept only if the merged plan holds its digest - a verdict on text that stands there, which nobody else reviewed, costs nothing and saves a round; on any other text it is dropped. The algorithmically easier route where the brief's rule ("main's absence") and 451 T495's ("the text there") meet; pinned by `an_entry_main_lacks_is_kept_only_on_the_text_the_merged_plan_holds`.
- D3: `block_reviews`, the append-only log of rounds, is merged as before: no verdict is read from it (the round guard counts a task's trailing rows; `status` reads `blocks` and `tasks`), so the tree's rows of its own rounds are true history.
- D4: `sections.rs` is not changed to throw away a builder's edit of another task's section: its three-way rule already gives the clone every section the builder did not change, and an edit the builder did make is, by D1's reading, its own.

**Found and left?** none

**Performance work?** no


<!-- plan-archive: archived 2026-11-28 -->
### T108 (a `wake::tests` run of the lane crate hung in a builder's tree until ended by hand, observed 2026-11-28, method: its alive record and the task line, 00:03Z to 00:28Z)

- **Approach**: the hang was no pipe held open: it was a wait with no end on the tests' fake clock, and the tests' fake clock now has a ceiling (`rust/gate/crates/lane/src/wake/tests.rs` alone; `wake.rs` is unchanged). THE CAUSE, read 2026-11-28 from the 461 T56 builder's own transcript (its commands at 00:03:17Z and 00:28:40Z): the run was its red-first run, `wake::unserved` a stub that returned nothing, and `a_waiting_hand_in_no_runner_serves_is_said_once_from_phase_2_s_base` waited with the sleep `nothing` for a line only `unserved` could bring. A fake sleep returns at once, so `wait` looped with no end - the record's thread in state `R`. The record's other thread, `wake::tests::a_` in `pipe_read`, is not the hang: it is `l7r_shared::tempdir::signals`' standing watcher on its own pipe, started by the first `TempDir::new` and so named after that test's thread. REPRODUCED, measured 2026-11-28 (in this tree, the stub put back, the two sleeps `nothing` again, `L7R_RUST_CEILING_MS=45000 make rust-test CRATE=rust/gate/crates/lane ONLY=wake::tests`), 1 run of 1 hung and was killed at the ceiling, its five thread samples over 8 s each the record's two threads (`pipe_read`, `R`), every pipe of the binary shared only with its launcher (`l7r-rust`, the `sh` under it), no child alive. THE RULE: every fake sleep of these tests first calls `tick`, which is red once a wait has slept more than `SLEEPS` (1,000) times - in `run_on` and `run_live_at`, and through the poll count of the one test that builds its `Wait` inline. With the same stub the run then ended, measured 2026-11-28 (the same command's result line), in 2.35 s, 13 passed and 3 failed, the test that hung failing on `1001 sleeps and no line came`. `make under-load` was not run: the hang needs no load (1 of 1 without any) and the landing lane needed the build slots.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| a wait of the wake tests whose line never comes is red at its 1,001st fake sleep | `wake::tests`' two new tests: measured 2026-11-28 (`make rust-test ... ONLY=wake::tests`, the ceiling knob at 45 s), on the old helper the run hung and was killed at that ceiling with no result line, and 16 passed after | new | none (no engine code of a map) | none |

### T108 Approach (checklist part A)

1. **The goal, in the world.** A wake test whose awaited line never comes ends red in seconds, naming the wait, on any machine; no builder's red-first run of `wake.rs` can hold a tree's build slot for minutes.
2. **The constraints.** The task line (find the test, bound what it waits on); the brief (the test ends on the event it waits for, never by a timeout that hides it; stay within `wake.rs` and its tests, 461 T101 holding the rest of the crate; check whether production's wait has the same hold); 461 T107's 15-minute ceiling, which stays the last resort.
3. **Where each comes from.** G: none beyond the task line. O: the alive record `1795824254-rust-gate-crates-lane-1852193.txt`, the T56 builder's transcript, and the reproduction above.
4. **Do they describe the world here?** In part: the task line's and the brief's lead, a pipe whose write end something holds, is not what happened - the reproduction shows the `pipe_read` thread is a standing one and the hang is the `R` thread.
5. **The order.** After 461 T107 (its stall tests' helper `run_live_at` is bounded here too); beside 461 T101, which edits neither file.
6. **The exits.** Green: the two new tests and the lane crate's first tier green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** Measured 2026-11-28 (the commands' own result lines): the stubbed run killed at its 45 s ceiling before, FAILED in 2.35 s after; `make builder-checks CRATE="rust/gate/crates/lane"` green.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** A builder whose change to `wake.rs` is wrong, or stubbed for a red-first run, reads a red naming the wait at once, where one read nothing until it ended the run by hand (since T107, until the test ceiling ends it).

**Decisions.**
- D1: the bound is a count of the wait's own fake sleeps, not a wall-clock timeout, so it hides nothing the brief's rule guards: the run is red at the same sleep under any load, and it is red, never green. Chosen over leaving each test to guard itself (observed 2026-11-28, method: every `wait` call of `wake/tests.rs` counted by its sleep argument - three call sites did, `assert!(n < 50)`, since 461 T62 and T56; eighteen did not - six through `nothing`, eleven ended by a sentinel line, one built inline - and the one that hung was of the first kind, as first written).
- D2: `SLEEPS` is 1,000, a GUESS knob: 20 times the 50 of the longest guarded wait here, and at the tests' 5 s poll 83 minutes of the wait's own clock, past `STALL_S`'s 45, so no test of a stall is cut short. The three `n < 50` guards stay: they are those tests' own tighter reds.
- D3: `wake.rs` is unchanged, and production's `make lane-wait` has no such hold, observed 2026-11-28, method: `wake.rs` and what it calls read whole - its sleep is real (`WAIT_POLL_S`), so it cannot spin, each tick opens no pipe but git's output in `waiting_on` (`lane::git`, `builder_done::held_by`, `speckit::tasks::all_text_at` - read-only commands that leave no child behind to hold the pipe), asked only with no runner from phase 2's base, its `flock` children take the lock file as stdin with stdout and stderr null, the mark's lock and the runner's probe are let go by `flock -u`, 462 T567's form, already, and a mark lock another reader holds costs a tick at most `LOCK_S` and is asked again at the next. A line is late by at most one poll plus that.
- D4: the real-clock tests of `wait_cli` (observed 2026-11-28, method: the file's `thread::spawn` calls counted - three waits in two tests, each ended by a line a writer thread appends) are left as they are: they end on that line, no run has hung there, and a writer that could not append is ended red by T107's ceiling. No defect seen, none filed.

**Found and left?** none

**Performance work?** no


<!-- plan-archive: T109 to T109 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T110 to T110 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->

<!-- plan-archive: archived 2026-11-28 -->
### T101 (the lane's batches of one: at 2026-11-28T06:17Z batch 462-5 took one change of a queue of ten because a batch held one feature; the GM the same day: the second tier runs "on everything that has been completed since the last time we landed things")

- **Approach**: a lane batch is now EVERY hand-in waiting when it forms, in hand-in order, whatever its feature, and one `make land` lands it: one gate, one push. THE GM'S WORDS (request.md, three sections of 2026-11-28, "later that afternoon"): "I don't know why we're not batching more, because that was originally the whole point of the two tiered landing process"; "I would expect the second tier of the landing process to literally just run on everything that has been completed since the last time we landed things"; and, on what bounds it: "if we are working on fixing the set of all things that were completed since the last time we did a landing, then we probably want to iterate on fixing one set of things at a time. Such that if we have other tasks completed while we are iterating on fixing the set of things to land which we already began, then we probably want to complete those before pulling in the next thing. because otherwise we could end up in a state where we are just landing forever. Because the rate at which we are fixing things is slower than the rate at which tasks are being completed. But I don't think that that is the same as needing to enforce a maximum size, because that's more about not in more things mid-landing." So THE FREEZE, NOT A SIZE CAP, BOUNDS A LANDING: a batch's changes are its `batch` line's, read once when it forms (D14), and a hand-in that arrives while the batch gates, halves, stands stopped or holds a change for the arbiter joins the next one (pinned three ways, `runner/run/tests/freeze.rs`).
  THE LANE HALF (`rust/gate/crates/lane`): `batch::form` takes every waiting hand-in in order, cut only at the first one D14 holds behind an open batch and at `LANE_MAX`; `next_id` gives `lane-<n>`; `runner/run.rs` `land()` calls `F=461 T="T01 T02"` for one feature and `F="461 462" T="461:T01 462:T01"` for several, `SPECIFY_FEATURE` the first (filing) feature's (`runner/run/names.rs`); `attribute.rs` reads `461:T12` row heads; `eject.rs` files an `integrate` entry a feature and asks the arbiter once a feature, under the held task's own feature; `tripwire::awaiting` reads a stop line by the changes it holds, so two features' holds of one batch are ruled apart.
  THE LAND HALF (`rust/gate/crates/land`): `land/groups.rs` parses the features and tasks into groups (one feature takes `T=` as written; several take `<feature>:<task>` alone, a task of no named feature and a feature with no task each refused with the form); `land_groups` is the landing - once: the first pass's shared checks, the gate, the claims wait, the push; a group: its task rows, ledger rows, carries, hold, and its ticks (`land/ticks.rs`); the `Makefile`'s post-steps (the scratch sweep, `builder-tree landed`) loop a feature with plain ids.
  THE DECISIONS, each with its label: (1) `make land` takes several features, rather than the runner sequencing one landing a feature: the gate, the ticks and the push live in `Land::land`, and sequenced landings would meet the second feature's first pass only after the first's gate - 13 to 23 minutes a lane gate, measured 2026-11-28 (`dev/measurements/2026-11-28/461-t23-lane-first-batches/results.md`, at load 30) - and push the first's ticks under the second's `L7R_LAND_TICKS` (the literal order: one gate, one push). (2) `LANE_MAX` stays a GUESS knob at NO LIMIT, written `usize::MAX` rather than an `Option` so `form`'s callers are unchanged; a number set there cuts a batch as before (`dev/audits/lane-batch-cap.md` carries its falsifier and threshold). (3) The batch id is `lane-<n>`: a batch is no feature's, and nothing derives a feature from a batch id (grepped lane, land, reviews `left/lane.rs`, `tree/state.rs`; re-read at the closing: `lane.rs` `report` and `wake.rs` print the id as the log wrote it, and the one `split('-')` of the crate, `run.rs:246`, splits a spec directory's name); ids of before T101 (`461-10`) stay as the log wrote them. (4) Qualified tokens (`461:T01`) only in a set of several features and only at the edges - `T=`, the rows, the `end` line; inside, a group holds plain ids. (5) ONE TICK COMMIT A FEATURE, in the existing subject `<spec>: T.. ticked (make land)`, because three readers parse the feature from that subject (`task/src/closing_split.rs` `LANDED`, `measure` `task_time/sized.rs`, `scripts/land-alone.sh`); a tick refused puts every feature's ticks back; a tick commit that fails puts back its own and the later features' ticks and reverts the earlier features' tick commits (a new commit each, nothing rewritten); a failed push reverts each. (6) THE PUSH NAMES ONE GROUP AND IS TOLD EVERY GROUP'S RULING: `SPECIFY_FEATURE` and `L7R_LAND_TICKS` are the primary group's (`Land.primary`: the first the first pass ruled ready beside a started task, else the first), and `L7R_LAND_READY` holds the primary group's tasks by plain id and each other ready group's as `<its spec directory's name>:<task>`, which the push's hold (`shared::speckit::holding_for`, a guard file) reads for that feature - so every group ruled ready lands in the one push and none waits for a later landing. The build half had held a second ready group for the next landing, the variables being one feature's; this section's first plan review ruled that a narrowing of "everything that has been completed" for the variables' sake, and it was rebuilt at the closing (`ready.rs` `hold` and `export_ready`, `cheap.rs`, `ticks.rs`; pinned by `land::tests::mixed::the_push_names_the_group_ruled_ready_and_is_told_every_ready_group_s_ruling` and `speckit::tests`). The ticks stay the primary's alone: by the push every landed box is ticked, and a ticked box holds nothing. (7) A MIXED LANDING OVER UNCOMMITTED WORK IS REFUSED (`SEVERAL_ALONE`), never sent to `land-alone.sh`, which takes one feature's commit apart: an ACCEPTED LIMITATION - it costs a hand landing of several features from a dirty clone being committed first or split a feature (the lane's tree is clean, so no batch meets it); priced and not taken, teaching `land-alone.sh` feature and task pairs; chosen by the builder. (8) An `integrate` entry and the tripwire's ask are a feature's own, the ruling recorded in the held task's feature's `arbiter.jsonl` where `file_ruled` reads it. (9) T123 is rescoped, not closed (below).
  THE 63-TASK RECORD, read again (spec.md's baseline, 2026-11-27 02:00Z to 15:00Z, one read-only agent over the logs): that night's 50 landing attempts were 18 landed, 19 refused before a gate, 10 red gates and 3 refused at the tick, "partly inferred: several attempts overwrote one log", and "The 63-task batch took 14 attempts over about 5 hours" - each refusal and red repaired by hand and the whole batch run again, which is not shown to be its size's cost, where a lane batch attributes and ejects or halves. Size does bear in one way, observed 2026-11-28, method: the `attribute` and `run` lines of `lane.jsonl` read at 16:50Z - 8 of the lane's 12 `attribute` lines placed no change, and the two of those batches that went on to halve took 9 runs for 6 changes (461-5) and 4 for 2 (461-7); a halving costs about log2(n) more gate runs. A bound, were one set: the size where an unplaced red's halving costs more gate minutes than the batches it replaced. And the two-tier threshold's "about six tasks" (`docs/process-decisions.md`) is the most that may WAIT without a gate, never the most a gate may hold.
  THE REPLAY, an estimate, measured 2026-11-28 (the build half's script over `lane.jsonl` and the pool's log of the clone, read about 16:45Z, at each actual formation time): the lane's 50 hand-ins to that hour (another 50 than the night's attempts) formed 23 batches under one feature a batch and the cap of 6, and ran 41 gates; under the new rule they form 16 batches (6, 4, 1, 2, 3, 10, 3, 4, 2, 4, 1, 2, 1, 1, 3, 3), 8 of two features, the 06:17Z queue one batch of 10. It keeps the actual formation moments (understating the merging) and counts every hand-in on the log as waiting (overstating it where one was a build half's or held). Gate runs are not replayable: the floor is one a batch, 16 against the 41 run, observed 2026-11-28, method: the `run` lines of `lane.jsonl` counted.
  NOT YET PROVED, A RISK: no mixed landing has gone through the real Makefile, gate and push. In `land/tests/mixed.rs` the four gates, `l7r-gate.sh`, `make` (so `make done`) and `sync-with-main.sh` are the crate's shell stub and the ledger, holding and claims answers the fixture's; the ticks, the plan gate inside them, git, the commits, the reverts and the put-backs are real. The lane's `runner/run/tests/mixed.rs` covers the runner's call with its stand-in Makefile; the `Makefile`'s loop was read with `make -n` (`F="461 462" T="461:T01 462:T05,461:T02"` gives `[461] [T01 T02]`, `[462] [T05]`). The lane's first batch of several features is the first real proof: a red or a refusal there is to be read as T101's before any change's.
  THE THREE BRANCHES (the GM's choice that evening: staging, develop, main; its design is T126's, not this task's): the batch rule and the landing of several features are what the develop-to-main tier will use.
  Red-first: on the old `form`, `batch::tests::a_batch_is_every_waiting_hand_in_in_order_whatever_its_feature` failed (left two changes, right four); with `parity.rs`'s skip narrowed to the first group, `mixed::a_hold_on_one_feature_names_its_task_and_its_directory_is_no_other_feature_in_progress` failed on `specs/450-y has a task IN PROGRESS`. Decision (6)'s rebuild was not run red: the test it replaced asserted the refusal itself (exit 2 and the `held by` row for the second ready group), and now asserts both groups landed by the one push, told `449-x [T2] [T2 450-y:T2]`. Green at the closing: `make builder-checks CRATE="rust/guard/shared rust/gate/crates/land rust/gate/crates/lane"`.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| a batch of every waiting hand-in; one landing of several features; the freeze | `batch::tests`, `runner::run::tests::mixed` and `freeze`, `land::tests::mixed`, `land::groups::tests`, `tripwire::tests` | n/a (the lane and land crates, the Makefile's post-steps) | none | none |

### T101 Approach (checklist part A)

1. **The goal, in the world.** The lane's gate runs once over everything handed in since the last batch formed, whatever its feature, and lands it by one push; a landing under way pulls nothing more in.
2. **The constraints.** FR-003 (in hand-in order), FR-004 as amended 2026-11-28, D5 (amended here), D14 (the freeze), D6 and D7 (a red placed or halved, a repair its change's), T109 (a hold waits), 451 T101 (the ready ruling beside a started task), constitution XIII (nothing rewritten: a put-back is a new commit).
3. **Where each comes from.** G: request.md's three sections of 2026-11-28 quoted above. O: `lane.jsonl` and the pool's log (the replay, the `attribute` lines), spec.md's baseline of 2026-11-27 (the 63-task batch). R: none - a process rule, no research page.
4. **Do they describe the world here?** Yes for the lane's log, measured 2026-11-28 (`lane.jsonl` and the pool's log, the build half's replay script): the queue batch 462-5 met is the fixture of `batch/tests.rs`. Not yet for a real landing of several features (the risk above).
5. **The order.** After T14, T18 and T109; before T120 (the fix-up works on the batch as formed), T123's remainder, T128 and T126.
6. **The exits.** Green: the land and lane crates' tests and the builder checks, then the lane's first batch of several features landing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/guard/shared rust/gate/crates/land rust/gate/crates/lane"` green (land 252 tests, lane 137, the guard's shared crate 657, 2026-11-28); in the world, `lane.jsonl`'s first `batch` line whose changes are of two features followed by its `landed` line.
10. **Before moving a constant.** `LANE_MAX` moves from 6 to no limit: a GUESS knob claimed by no research page; its audit entry `dev/audits/lane-batch-cap.md` restated with the replay, its falsifier and its threshold.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** `make lane` shows one batch `lane-<n>` holding hand-ins of several features where it showed a batch of one a feature; the 06:17Z queue of ten is one gate run where it was five batches.

**Found and left?**
- A repair entry named the ATTEMPT's filing feature (`eject.rs` `file_groups`, `red.spec`), so in a batch of several features a 462 change's repair would be filed, and its fresh builder briefed, under 461: fixed here - the entry names its change's own feature (`spec_of`), pinned by `runner::run::tests::mixed::a_placed_red_in_a_mixed_batch_files_its_repair_under_the_change_s_own_feature`. The same for the arbiter's ask and its `stop` line (the held task's feature, `a_second_pin_in_a_mixed_batch_asks_the_arbiter_under_the_held_task_s_own_feature`): fixed here.
- T123's first half is gone with the cut at another feature: a held hand-in, the oldest waiting, no longer stops another feature's hand-ins, which are in its batch and land (pinned by `a_hold_on_one_feature_s_task_leaves_the_other_feature_s_task_of_the_same_id_to_land`). Its remainder: the runner still stops after a batch that left a held change waiting (`Run::waited_stop`, `runner/run.rs`), so a hand-in arriving later waits for a `make lane-start`, and each start forms the held change again, alone if nothing else waits, to be refused again until the task holding it lands. Not fixed here: when a held change is formed again is T109's rule, a design of its own. Filed as T123, its line amended to that remainder; lands before T120.
- The arbiter's ask names its subject by task alone (`tripwire::subject`: `lane-<task>`), so two features' tasks of one id, each pinned a second time in one batch, ask under one subject: each ask is recorded in its own feature's log, but the second's bundle directory (`arbiter-<slug>`) and its `<attempt>.arbiter.log` overwrite the first's, and a round-arbiter dispatched on the first manifest would read the second feature's bundle. Observed 2026-11-28, method: `eject.rs` `ask` and the arbiter bundle's path read; no incident. Not fixed here: it moves the ask's key, which `tripwire::awaiting` and the recorded rulings read. Filed as T128; lands before T120.

**Performance work?** yes - a `[perf]` task under 451 FR-013: it makes the landings faster (fewer batches and gate runs for the same hand-ins; the replay above, 16 batches against 23). It is no engine-speed task, so the checklist's questions do not apply. Its box's `[perf]` tag is the session's to write: the clone amended the box's line after this tree was cut, and an edit of it here would conflict at the hand-in.


<!-- plan-archive: T113 to T113 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T146 (a hand-in resumed after a resolved conflict committed on the base it stopped on, though that base had moved: 461 T101 was resolved on 3a02076f82 and handed in as 8ebe07a70c with `origin/main` at 5fc9ae9bc6, three landings on, and the lane's carry met three of its files again and a test of T77's - observed 2026-11-28, method: the task's line, written by the session from the lane's batch 461-16)

- **Approach**: in `rust/gate/crates/land/src/land/hand_in.rs`, the resume (step 5) now reads the hand-in base AGAIN once its end is verified, through `base_now`, the one reading the fresh hand-in uses too (step 2: `origin/main` after `git fetch origin`, or the clone's HEAD, by `HAND_IN_BASE`). Where that base is the recorded one, or the tree holds nothing the old base lacks, nothing changes. Where it moved, the stop's scratch refs and files are dropped and the tree - its HEAD the old base, the work uncommitted as the builder resolved it, which is exactly what a fresh hand-in finds - goes through steps 3 and 4 again (`scratched`, the tail of `handed` made a function): a new scratch commit of the resolved work on the old base, the refs and the base file moved to it, the tree detached at the base as it is now and the commit applied there by the same no-commit carry. The reply's first line says the base moved (`old -> new`); a conflict there is the standing STOPPED reply, naming only what the newer base brings, and the next run resumes on the new base. Measured 2026-11-28 by the suite's new tests (`make rust-test CRATE=rust/gate/crates/land ONLY=land::hand_in::tests`): on the old code 4 of the 6 new tests red (35 ran, 31 passed), on the new code 35 passed.

| a resume | before | now |
|---|---|---|
| still unmerged, or its end not verified | stopped, said | the same; no fetch asked |
| verified, the base unmoved | first pass, commit on the base | the same (one fetch more under `origin`) |
| verified, the base moved, the work clean onto it | committed on the OLD base: stale on arrival | re-applied, first pass asked on the new base, committed there |
| verified, the base moved, the newer base conflicts with the resolved work | committed on the old base; the lane's carry met the conflict | STOPPED on the new base with only the new conflict; the work as resolved kept at the scratch ref |
| verified, the base moved, the fetch fails | (no fetch) | refused, nothing done, the stop standing; the next run resumes |
| the tree's HEAD not the recorded base, or no base file | refused with `git update-ref -d`, never resumed | the same, pinned now with a base file present too |

### T146 Approach (checklist part A)

1. **The goal, in the world.** A hand-in that `make builder-done` reports `handed in to the lane` stands on the hand-in base as it was at that run, however long the builder took to resolve a conflict; the lane's carry meets only what landed in the seconds between that fetch and its batch.
2. **The constraints.** Plan D3 (the hand-in's steps; step 5's resume and its refusal of a tree not on its recorded base, kept); D3's "no history is rewritten" (a scratch commit is never moved or amended, only left unreferenced); T05's verified end and its `.resolved` list; `HAND_IN_BASE` as the one knob for the base (461 T22), so the rule is "the current hand-in base", not `origin/main` by name - 461 T126 (handed in, not on main) adds a `staged` value.
3. **Where each comes from.** O: the task's line (T101's hand-in, 2026-11-28); R: `hand_in.rs`'s module doc, steps 2 to 8, read 2026-11-28; R: the brief's note on T126's D17.
4. **Do they describe the world here?** Yes: the old doc said "a resume never reads the clone's HEAD again, which may have moved since the stop", and the first new test, written before the change, landed its commit on the old `main` (its parent the stop's base, not the pushed one), 2026-11-28.
5. **The order.** After T22 (on main). T126 (handed in) changes the base's reading; `base_now` is one `match` over `Base`, so its `staged` arm is one more arm there and the compiler names the place. T101 (in the lane) does not touch `hand_in.rs`.
6. **The exits.** Green: the six new tests green, four of them red on the old code (figures in the Approach), and `make builder-checks` over the crate. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make rust-test CRATE=rust/gate/crates/land ONLY=land::hand_in::tests`: 35 passed after the change (37 with T144's two), measured 2026-11-28.
10. **Before moving a constant.** n/a - no constant.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A wrong outcome: the command said `handed in` for a commit the lane then stopped on (batch 461-16, the day's first incident under T123), costing a repair round where the builder, who had the context, could have resolved it.

**Decisions.**

- D1: the base is read again only at a VERIFIED resume, never while the stop still stands (unmerged paths, an end not verified): there is nothing to move until the builder's resolution holds, and a run that only repeats the stop should not fetch.
- D2: the resolved work is moved by committing it as a NEW scratch commit on the old base and applying that, not by applying the first scratch commit again: the first holds the work as it was before the builder resolved anything, and re-applying it would ask every resolution a second time. The first scratch commit is left unreferenced, as step 8 leaves one; nothing is amended or moved.
- D3: the stop's files (`.base`, `.resolved`) and refs are dropped before the second placing and written afresh by it: the old `.resolved` list names what the rules resolved against the old base, and a resume on the new base reading it would take a file missing there for one a rule resolved back.
- D4: the rule holds for `clone` too (phase 1's base, the clone's HEAD), so step 5's sentence that a resume never reads the clone's HEAD again is restated: a hand-in that lands on a base no longer current is stale under either knob, and "the current hand-in base" is what T126's third value needs. Label: the brief's wording, taken literally.
- D5: a fetch that fails at the resume refuses with nothing done and the stop left standing (the fresh hand-in's own refusal, the same words), rather than committing on the recorded base: a commit known to be possibly stale is the defect.
- D6: a resume whose tree holds nothing the old base lacks is not re-applied (there is nothing to commit as a scratch commit); `committed` says "nothing to hand in" as before.
- D7: every resume asks again, a rerun after a first-pass refusal too, so a builder who answers a refusal during a busy hour may meet a new conflict at the rerun. Accepted: that conflict is real and would otherwise be the lane's; the cost is one fetch a resume. Chosen by this task's builder; the alternative priced was asking only after a conflict's resume, which leaves the same staleness for a builder who spent the hour on a refusal.

**Found and left?** none

**Performance work?** no - a `[bugfix]`; what it saves is a lane repair round for each hand-in resolved while main moved.


<!-- plan-archive: T147 to T147 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T144 (a builder could not hand in the round arbiter's tooling fix made in `rust/`: the hand-in's first pass refused the open fix, `make arbiter-fix-done LANDING=` refused until the fix was committed, and a builder makes no commit by hand in a pool tree - 461 T125 stood built and CLEAR until the session carried it by hand and landed it with `LAND_HERE_OK`, observed 2026-11-28, method: the task's line)

- **Approach**: `make builder-done` takes `ARBITER_FIX="<trigger(s)>" NOTE="<what was built>" TEST=<its test>` - `make arbiter-fix-done`'s own three words, read from the environment as `MSG` and `GUARD` are (`hand_in.rs`'s `fix_of`; `NOTE` and `TEST` read only beside `ARBITER_FIX`). Before the hand-in's first pass is asked (`pass_with`), each trigger is kept PENDING on the hand-in's task through the arbiter's existing path, `fix done ... --landing` (`settle_fix` -> `pend_fix`, 451 T182), by a new public door of the arbiter crate, `arbiter::pend_at_hand_in`: the same refusals (no such open fix, a note under two words, a `TEST` that is no test file, a task not open), the same entry in the same file (`arbiter-fix-landing.json` of the clone's git directory, which the builder's tree and the lane's tree share), with one difference - nothing is asked committed, since the hand-in's commit holds the tree whole; the entry's `files` are the hand-in's delta against its base. With the entry kept, the tick check's hold of an open fix leaves it out exactly as it does for a landing (`fix_hold_landing`, unchanged), the hand-in commits, and the lane's `make land` of the task writes the done row into its tick commit (`settle_landing`, unchanged). The refusal a builder meets (`reviews::closing::hold_of`) gains a line naming the form. `land` now builds on `arbiter` (one `Cargo.toml` line; no cycle: `arbiter` builds on nothing that builds on `land`). Measured 2026-11-28: the new hand-in test, run with `pass_with` ignoring the fix, red (37 ran, 36 passed, 1 failed on the open-fix hold); with it, 37 passed (`make rust-test CRATE=rust/gate/crates/land ONLY=land::hand_in::tests`).

| the hand-in of a task holding an open arbiter fix | before | now |
|---|---|---|
| no `ARBITER_FIX=` | refused by the first pass, the cure naming `LAND=` and `LANDING=`, neither a builder's | refused, the cure naming `make builder-done ... ARBITER_FIX= NOTE= TEST=` too |
| `ARBITER_FIX=` with a fix the arbiter's path refuses | - | refused by the first pass, that one reason in the arbiter's words, nothing kept or committed |
| `ARBITER_FIX=` with its note and test | - | the fix pending on the task, the hand-in committed; the lane's landing settles it |

### T144 Approach (checklist part A)

1. **The goal, in the world.** A builder whose task holds the round arbiter's tooling fix hands in with one command, and the fix's done row reaches main in the tick commit of the lane's landing of that task; the session carries nothing by hand.
2. **The constraints.** Feature 379 FR-004 (no going on while an arbiter tooling fix is open - kept: the fix is pending only on its own task, and settled only as that task lands); 451 T182 (the pending entry, the tick gate's excuse and the landing's settling - reused, not written again); the pool's rule that a builder makes no commit by hand (`scripts/container/builder-brief.md`); D4 (the first pass at hand-in answers what the builder can).
3. **Where each comes from.** O: the task's line (T125, 2026-11-28); R: `reviews/closing/landing.rs`'s doc and `arbiter/fixes.rs`'s `pend_fix`, read 2026-11-28; R: the brief ("reuse it rather than writing a second path").
4. **Do they describe the world here?** Yes: the new test's first step reproduces the refusal on a fixture with an open fix (`T1: tick: refused - the round arbiter's tooling fix is open`), and `pend_fix`'s `committed_here` is the one step a pool tree cannot satisfy (read 2026-11-28).
5. **The order.** After T08 (the first pass at hand-in) and 451 T182, both on main. Beside T146 in one hand-in: both edit `hand_in.rs`, T146 the resume and this the first pass's seam.
6. **The exits.** Green: the land test red with the fix ignored and green with it (figures in the Approach), the arbiter's new test green, `make builder-checks` over land, arbiter and reviews. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make rust-test CRATE=rust/gate/crates/land ONLY=land::hand_in::tests`: 37 passed, measured 2026-11-28; the arbiter's `a_hand_in_pends_a_fix_that_stands_uncommitted_in_its_tree` green in the crate's whole run.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A wrong outcome: a built, reviewed task could not be handed in by any command a builder may run, and its landing took a recorded escape (`LAND_HERE_OK`).

**Decisions.**

- D1: the fix is kept pending INSIDE the first pass's seam, before the pass is asked, not as a step of its own after the commit: the pass's tick check is what refuses, so the entry must stand before it; and the seam is where the hand-in already holds the applied tree, its base and its tasks.
- D2: in process, through a new edge `land` -> `arbiter`, rather than by running `l7r-gate arbiter fix done` as a program from the tree: the program form would need its own flag to skip the committed check, a runner seam in the hand-in's tests and a second start of the gate; the edge is one manifest line and pulls no crate the gate binary does not already build. Its cost: an edit of `arbiter` or `bundle` now moves `land`'s test key.
- D3: the entry is the clone's, in its git directory, as 451 T182 keeps it - NOT written into the hand-in's commit. The task's line says "in the hand-in's commit"; read literally that would be a second record of pending fixes, in the tree, which the tick gate and the landing do not read. Every tree of the clone - the builder's, the lane's - reads the one file (`checks::common_dir`), so the entry kept as the hand-in commits is the one the lane's landing settles. Label: a deviation from the line's wording, for the brief's "reuse it rather than writing a second path".
- D4: a bundle's fix is pending on the hand-in's FIRST task (the hand-in's own key): the lane lands a bundle's tasks together, and the excuse needs only one of the landing's tasks to carry the entry.
- D5: an entry stays where the first pass then refuses for another reason: the rerun needs no `ARBITER_FIX=` again, the entry is replaced by a later one for its trigger, and only a landing of that task reads it. Its cost: a builder that gives the form and never hands in leaves an entry that the task's eventual landing would settle with that note. Accepted over forgetting it at each refusal, which would make every rerun repeat three arguments the printed rerun command does not carry; `LANDING=` already keeps an entry across a failed landing the same way. Chosen by this task's builder.
- D6: the test must be a test file in the tree (the arbiter's own `is_test_file`), and is not asked to be part of the hand-in's delta: `LANDING=` asks only that it be committed as it stands, and the hand-in's commit makes every file of the tree so.

**Found and left?** none

**Performance work?** no - a `[bugfix]` of the builders' process.

<!-- plan-archive: T108 to T108 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->

<!-- plan-archive: T146 to T146 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T143 (the GM 2026-11-28, request.md "a promise to do something differently is checked for whether it deserves tooling": that day the session dropped or left open three one-offs it had put off - the `.gitignore` line for land-tooling, T117's bugfix tag, the hand-in deadlock's filing - and promised a change in how it works that nothing held it to, observed 2026-11-28, method: the session's transcript replayed, `l7r-guard --escalation promise-scan`)

- **Approach**: the escalation Stop hook gains the modules `rust/guard/src/guards/escalation_hooks/promise.rs` (the detection and the Stop rules) and `owed.rs` (the owed list, the rulings, their commands, the replay), wired at `escalation_hooks.rs::judge`, with the make targets `owe`, `owed`, `owed-done` and `promise-ruled` and `escalation-check`'s `MODE: PROMISE`. THE PROOF, on the final binary, measured 2026-11-28 (the replay named here, each hit read by hand against its message): `scripts/hooks/l7r-guard.sh --escalation promise-scan <corpus> <day>` over a frozen copy of the session's transcript for 2026-11-26..28 (the user and assistant records, cut 2026-11-28 13:46 local, since the live transcript grows: 375 finals at the build half's run and 390 at this one). On 2026-11-28's 390 final messages, measured 2026-11-28 (that replay): 15 turns held (12 reading the final message alone), 14 deferred lines and 3 standing, and the four must-catch promises are caught (13:11Z the `.gitignore` line, 14:44Z T117's tag said mid-turn at 14:41Z, 17:33Z the deadlock's filing mid-turn and in the final's list, 17:11Z the thin coordinator), and none of the 15 is a next-step line. Out of sample, measured 2026-11-28 (the same binary and replay): 2026-11-26, 363 finals, 15 held, 0 next-step lines, and 2026-11-27, 503 finals, 11 held, of which 3 are no deferred one-off (Found and left).

| the Stop's case | what it does |
|---|---|
| a deferred one-off anywhere in the turn (`I'll file X once it lands`; a list item `I'll <verb>` under a lead-in with a trigger; an item opening with the bare verb under a to-do heading, `Still to do:`) | refused `PROMISED FOR LATER, NOT OWED`, both counts named, until `make owe` has written as many items at or after the turn's start as the turn puts lines off (Decision D4); escape `OWED_OK: <reason>` |
| the same, the verb `file`, and a `make task-add`, `make claim` or `make trial` later in the turn whose result is no error, the promise not said again after it | that line is released, one line a filing, recorded `filed-in-turn` (Decision D10) |
| an open owed item written or last named `HOLD_MINUTES` or more ago (an hour, a GUESS knob) | refused once, `OWED, STILL OPEN`, the item named, then not again for that interval |
| any prompt (`UserPromptSubmit`) with an open owed item | one printed line naming up to three items, holding nothing (Decision D11) |
| a standing change (`from now on`, `starting now`, `I'll always`, `I'll make future`, `What I'll change`) | open across turns; refused `STANDING PROMISE, NOT RULED` until `escalation-check` was dispatched for it and `make promise-ruled` recorded its ruling; escape `PROMISE_OK: <reason>` |
| the same, the check dispatched and out, under `WAIT_MINUTES` (a GUESS knob, Decision D9) | passes: its return wakes the session |
| the same, the check out `WAIT_MINUTES` or more | refused `STANDING PROMISE, ITS CHECK NOT BACK` until it is dispatched again or ruled (Decision D9) |
| a NOT-ENFORCED ruling | the final message must say `intention` and `no guarantee`, else `PROMISE NOT ENFORCED, AND NOT SAID SO` |

### T143 Approach (checklist part A)

1. **The goal, in the world.** A one-off the session says it will do later is on a list a hook reads until it is done, and a change it promises in how it works is ruled by `escalation-check` - a guard named, a task filed, or said to be an intention and no guarantee - before the turn ends; the next step of the work in hand is never held.
2. **The constraints.** The task's line (the two kinds, the four rulings, what is not read, the proof on 2026-11-28's messages); the GM's fear of both forgetting and noise (request.md, the same passage); the guard rules of the root CLAUDE.md (match invocations, an escape with a two-word reason, every firing recorded, a message naming the compliant command).
3. **Where each comes from.** G: the GM 2026-11-28, "any time that you say that you will do something in the future, then we ask whether or not that deserves a tooling change". O: the replay of 2026-11-26..28 (the Approach's figures). O: the hook protocol as Claude Code documents it (code.claude.com/docs/en/hooks.md, read 2026-11-28): a Stop's `additionalContext` keeps the conversation going, a Stop's plain output is not among those the model reads, a `UserPromptSubmit`'s is. O: the session's 76 escalation-check runs (Decision D9).
4. **Do they describe the world here?** Yes for the day it was fitted to (the proof); out of sample it holds 3 next-step lines in 26 held turns of two days (measured 2026-11-28, the replay on 2026-11-26 and 27, each hit read by hand), filed as T150.
5. **The order.** After the build half (`refs/l7r/done/461-T143`, superseded by this hand-in). Beside T129 (`coordinator_hooks`), which also adds a row to `docs/guards.md` and may touch `suite_tools/messages.rs`: here one row is added under the `escalation_hooks.rs` row of the guard table's second table, and in `messages.rs` only the `quoted` mask's pattern moves.
6. **The exits.** Green: the replay's four must-catch promises caught with no next-step line held on 2026-11-28 (measured 2026-11-28, the Approach's command), the crate's first tier and its coverage green, the suite green through the shim. Not proved here: a live Stop of the real session, whose hooks run the mirror's binary until this lands. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: each pattern added by the closing half was run against all three days before it was kept, and one tried form was dropped for cause (Decision D12).
8. **The budget.** One landing.
9. **Done, measured.** `tests/hooks/test-escalation-hooks.sh`: 111 passed, 0 failed (measured 2026-11-28, that command; 67 before the task, 104 at the build half); `make rust-test CRATE=rust/guard ONLY=escalation_hooks`: 29 passed (measured 2026-11-28, that command).
10. **Before moving a constant.** Two GUESS knobs and one convention are new, none moved: `HOLD_MINUTES` 60 and `WAIT_MINUTES` 10 (`dev/audits/owed-hold-interval.md`, each with its falsifier), `NOTED` 3 (how many items the prompt's line names, a CONVENTION).
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A reader of the session sees a put-off filing held at the Stop until it is written down, named at every prompt and again each hour until closed, where on 2026-11-28 two of three were dropped: a wrong outcome (work promised to the GM and not done), not a difference.

**Decisions.**

- D1: THE WHOLE TURN IS READ, not the final message alone - a deviation from the task's line ("reads the final message"), forced by the proof: two of the four must-catch promises were said only mid-turn (14:41Z, 17:32Z). Cost, measured 2026-11-28 on the replay: 15 held turns that day against 12 reading the final alone.
- D2: a deferral is `I'll <a bookkeeping verb>` (file, tag, add, record, write, note, update, document, amend, fix, log, raise, rename, remove, delete, and `bring ... in(to) line`) with a trigger (after, afterwards, once, when, later, as soon as) in the same clause, or as a list item under a lead-in holding the trigger. The verbs of the work in hand (restart, land, brief, carry, run, hand in) are never read. Label: a GUESS list, fitted to one day and read against two more; its data to widen or narrow it is the guard log's `detected` rows and escapes (`make guard-log GUARD=owed`, `GUARD=promise`).
- D3: fitted exclusions, each from a real line: `at least once` (02:55Z), `write ... rows` (03:43Z, 15:35Z), `always` only within three words of `I'll` (13:20Z), a standing phrase needs the session's `I` (13:11Z), and a clause ends at a colon as at a full stop (2026-11-26 16:02Z, `I'll add it to T294: when a landing proceeds ...`: the `when` describes what is added).
- D4: "owed" and "ruled" are judged by TIME AND COUNT, not by matching the promise's words to a row's: a turn that puts n lines off owes n items written at or after its start, and the refusal names both counts (`puts 2 one-off(s) off and the owed list holds 1 written this turn`). ONE `make owe` NO LONGER ANSWERS FOR A TURN'S EVERY LINE (the build half's form, which the plan review of 2026-11-28 ruled not legitimate: a `Still to do:` list of three cleared by one item is the incident again). Matching words stays unbuilt: it would be a guess of its own, and a wrong match would refuse a correct `make owe`. Its costs, measured 2026-11-28 (the replay over 2026-11-26..28, each hit read against the earlier ones): (i) a promise said twice in one turn in different words counts twice, so it owes a second item or `OWED_OK` - 2 of the 41 held turns (2026-11-28 17:33Z, 2026-11-26 13:19Z), beside 1 turn whose 2 lines are 2 things (2026-11-28 13:31Z); (ii) an item already on the list and said again in a later turn is held again, answered by `OWED_OK: <it is item n>` or a second item - 2 of the 41 (2026-11-28 13:31Z, 2026-11-27 17:20Z). What would reopen it: the guard log showing `OWED_OK` escapes on restatements outnumbering first sayings. `OWED_OK` answers for the turn's every line, as each escape of this hook does, with its reason recorded.
- D5: the promise rule holds on EVERY Stop until ruled or escaped, and ACROSS TURNS: escalation-check runs async here (10 of 10 dispatches on 2026-11-28 returned as a task notification, a new turn; counted by the build half from the transcript), so the promise's lines are kept in the hook's state from the turn that makes them.
- D6: the session records the ruling (`make promise-ruled`), as `make gm-escalated` does; the agent prints the command.
- D7: with no readable transcript the turn's start is empty, so any row answers and the filter counts as dispatched (the question rule's own "never refuse on a transcript the hook cannot see").
- D8: the standing-change list is thin by design: three hits on 2026-11-28, three on 11-26, one on 11-27 (measured 2026-11-28, the replay).
- D9 (the closing half; the build half's "an open promise whose filter never returns passes every Stop"): the check's wait has an age. Its dispatch stamps `filter_out` with the second; `WAIT_MINUTES` (10, a GUESS; `L7R_PROMISE_WAIT_MINUTES`) later a Stop is held again, `STANDING PROMISE, ITS CHECK NOT BACK`, on every Stop until a new dispatch (a new stamp) or a ruling. Measured 2026-11-28 (each agent transcript's first to last record under the session's `subagents/`): the session's 76 escalation-check runs took a median of 32 s, a 90th percentile of 65 s and at longest 110 s, and the knob is five times that longest. The open promise itself is not aged out: only a ruling or `PROMISE_OK` closes it, which is the rule's point.
- D10 (the closing half; the build half's "a promise made and done within the same turn is still held"): a sound mechanical test exists for ONE verb and is built: `I'll file ...` said before a `make task-add`, `make claim` or `make trial` of the same turn whose tool result is no error, and not said again after it, is released (`promise.rs::promises`), with no escape. The result is read because a filing tried under a running gate is refused: 2026-11-28 12:57Z is exactly that, a `make task-add` that failed and then "I'll file the T82 gap after the landing finishes". A line that puts a second thing off is released of nothing. For every other verb (tag, add, record, write, update, ...) there is NO sound test - the doing is an edit like any other of the work in hand, and no command names it - so `OWED_OK` stays their answer. What it spares, measured 2026-11-28 on the replay: 0 of the 41 held turns of the three days (5 turns held an `I'll file` and a filing command, none of them a detected deferral followed by a filing that succeeded), so it is built for the case the brief names, not for a measured load. ONE LINE A FILING (`Turn::filed`): each filing that did not fail answers the oldest `I'll file` line said before it and not yet answered, so two filings promised and one made leave the later line held; which filing was for which line is not read (matching words, as in D4).
- D11 (the closing half; the brief's "one-line notice of open owed items on every Stop"): built at the PROMPT, not at the Stop. A Stop has no word that does not hold the turn: its `additionalContext` "keeps the conversation going" (a notice on every Stop would be a hold on every Stop), and its plain output is not read by the model (the documented protocol, constraint 3). A `UserPromptSubmit`'s printed line is read, and it fires on a typed prompt and on a background agent's report, which is where the coordinating session's turns start. Label: the easier route the protocol allows. Its line names three items and counts the rest. Cost: one line of context a prompt while anything is owed.
- D12 (the closing half; the build half's four KNOWN MISSES). Caught now, each with no new next-step hold on the three days (the replay before and after): 05:04Z `I'll bring the spec in line once this is landed` (`bring` only with `in(to) line`); 03:02Z `What I'll change now.` (`what I'll change|do differently` as a standing phrase); 13:31Z the `Still to do:` list (an item opening with the bare bookkeeping verb under a to-do heading: `still to do`, `left to do`, `to do later`, `to do after`, `still owed`). Weighed for the list: its two items restate promises already caught at 12:57Z and 13:11Z, so on that day the catch adds a hold and saves nothing (D4's cost ii); it is kept because the same form on 2026-11-26 14:29Z (`Still to do: - Record the three-builder memory figures in the decision entry`) is a first saying no other pattern reads, and the same heading over next steps (2026-11-28 17:06Z: Land, Re-hand, Plan) is not held. A bare verb under a TRIGGER's lead-in (`When the gate fails: - Record the failure`) is NOT read: it is as often what a tool does. LEFT: 16:10Z `I'll pass that warning into the remaining conflict-repair briefs` - no trigger and a verb of the work in hand; any pattern for it reads every next-step line.
- D13: the suite's commands go through the shim (`tests/hooks/guard-shim.sh` routes `owe`, `owed`, `owed-done`, `promise-ruled` to `--escalation`), since a direct call of `l7r-guard.sh` names its binary by `$HOME`, which hooks-test moves.

**Found and left?**

- Out of sample the detection holds next-step lines (observed 2026-11-28, method: the replay over 2026-11-26..28, every hit read by hand against its message): 3 of 2026-11-27's 11 held turns (17:09Z and 17:20Z `Once the review clears, I'll write the task list and start building phase 1`; 18:27Z `Say go and I'll file the placeholder feature ...`), against 0 of 15 on each of the other two days; its visible effect is a Stop held on correct work, answered by `OWED_OK`. Not fixed here: one more fitted exclusion a line is the search smell, and a week of the guard log's escapes is the data that says whether `write` leaves the list. Filed as T150; lands before T31.

**Performance work?** no - a `[bugfix]` of process.


<!-- plan-archive: T144 to T144 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T149 (a carry of 461 T101's done commit 8ebe07a70c onto main re-added five review-ledger rows main held; main's ledger held the 9-block and 28-block plan review rows twice each - found by T101's re-applying builder and T147, 2026-11-28)

- **Approach**: the cause is GIT'S OWN `union` MERGE (`.gitattributes`: `dev/review-ledger.md merge=union`), not a rule of the carry: a union file never conflicts, so `carry.rs`, `added.rs` and `words.rs` never saw the ledger. Where both sides changed one place union writes ours' lines and then theirs', a line both hold among them twice. Measured 2026-11-28 (`wc -l` and `git merge-file` over the pair's three real files, each `git show <rev>:dev/review-ledger.md`): base 3a02076f82, the commit's parent, 10,686 lines; ours 2388e7c4ba, 10,713; theirs 8ebe07a70c, 10,691; the re-application 2b28bbcc72, 10,715; `git merge-file --union -p ours base theirs` gives 10,720 lines, the re-application's file and five rows a second time - the three the commit's tree had written that main's landing wrote too (the second 28-block BLOCKED, the 28-block CLEAR, an escalation-check) and two BASE rows that stood between the commit's additions (the 9-block CLEAR, the first 28-block BLOCKED). The rule built, in T147's and 451 T495's shape (the driver failed, the file merged in process): both picks (`carry.rs`, `carry/apply.rs`) run with `-c merge.union.driver=false`, so a union file both sides changed stops unmerged with its three stages (git asks a driver its config names before its built-in of that name; probed 2026-11-28 on git 2.53 in a scratch repository, `cherry-pick` and `cherry-pick -n`), and `resolved` merges it (`carry/ledger.rs`): the LEDGER by row - the clone's text whole, less the rows the commit removed (as many of the clone's first copies kept as the commit kept), then at the table's end the rows the commit added that the clone did not gain since the base; every other union file, and the ledger where the row rule does not apply (the commit changed a line that is no row; the clone's text does not end in a row), by `git merge-file --union` of the stages - the text the pick gave before, so nothing new stops. A row's identity is the writer's own, exported once: `ledger_passes::line_key` (`reviews/ledger_passes/settle.rs`, `row_key`, which `unanswered` now calls) - a whole row's check, wall and tokens cells; a line that is no whole row is itself. Replayed over the real sides whole, measured 2026-11-28 (a scratch test of `ledger::merged`, removed): the rule's result is 2b28bbcc72's file byte for byte, 10,715 lines.
- THE ROWS ALREADY DOUBLED are cut in this hand-in (`dev/review-ledger.md`, a tracked-file edit): 55 whole-line copies of 43 rows removed, the first of each kept, 10,738 lines to 10,683 (counted 2026-11-28 by a script over the measured table's ten-cell rows; `sort | uniq -d` over its rows then lists none). They were counted twice: `make review-yield` (`measure/review_yield.rs`, `rows()`) counts every row - spec-fidelity 2,535 passes and 108.16 hours before, 2,485 and 105.86 after; escalation-check 247 and 243 (`l7r-gate measure review-yield --ledger <file>` over HEAD's file and the cut one) - and `make review-census` (`reviews/census.rs`) adds a row's class and author-missed before its `seen` gate (its runs, wall and tokens once, by date, check, subject and wall). `ledger-owed`'s `unanswered` reads a set and is indifferent. 36 of the doubled rows were in the base before T101's carry.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| a union file both sides changed stops at the pick and is merged in process: the ledger by row, any other by git's union | `land/carry/tests/union.rs` with `NO_UNION` naming no driver: 4 failed, 8 passed of the 12 of `carry::tests::union`, `carry::ledger` and `carry::tests::held`; 12 passed with it (the real pair's fixture: 42 lines by union, 37 by the rule); measured 2026-11-28 (`make rust-test CRATE=rust/gate/crates/land ONLY=` those three, and `git merge-file --union` over the fixture) | new | none (no engine code) | none |

### T149 Approach (checklist part A)

1. **The goal, in the world.** A hand-in or a lane's carry leaves the review ledger with each pass's row once: what main held is not added again, and `make review-yield` and `make review-census` count a pass once.
2. **The constraints.** The task line ("keep a row once, and pin it with the pair"); the ledger's writer's identity of a pass (feature 371, `ledger_passes`: the check and the two cost cells); 461 T73 (a change held is read by counts against the commit's parent); 451 T495 and 461 T147 (a driver failed at the pick, the file merged in process); 451 T215 and feature 271 (the other union files, which stay git's union); no history rewritten (a clean pick is never amended).
3. **Where each comes from.** G: none beyond the task line. O: the reconstruction above, the probe of git 2.53, and the counts over the tree's ledger.
4. **Do they describe the world here?** Yes for the pair (the replay, byte for byte). No for the task line's guess that a carry rule merged the ledger: none did, measured 2026-11-28 (the same replay: `git merge-file --union` alone reproduces the 10,720 lines).
5. **The order.** After 461 T73 and T147, whose shapes it follows; T166 (the same pass under another acted-on cell) after it.
6. **The exits.** Green: the new tests and the first tier on `land` and `reviews`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/land rust/gate/crates/reviews"` green, 2026-11-28: land 270 passed, reviews 227 passed, lint and format clean.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** `make review-yield`'s passes and hours no longer count a row twice (spec-fidelity 50 passes and 2.30 hours fewer), and a carried commit no longer grows the ledger by rows main holds (five at T101's carry).

**Decisions.**
- D1: the hook is the pick's driver, failed (`merge.union.driver=false`), not a named driver in `.gitattributes` and not a step after the pick. A named driver needs a command in every clone's git config (a new command, and a text merge wherever it is not defined); a step after a clean pick would have to amend its commit. The override reaches every union file of `.gitattributes`, so each is given git's own union in process (pinned against a plain `git cherry-pick` of the same commit, `another_union_file_is_carried_as_gits_union_gave_it`).
- D2: a row the commit adds is compared with what the clone GAINED since the base, not with all it holds, the same line first and then the same pass, one of the clone's for one of the commit's. Two passes can share a key - 16 rows of the tree's ledger hold the key of an earlier row of another subject (short units of one wave, `5 s | 14k in (10k cached) / 0.6k out`; counted 2026-11-28 by awk over the measured rows) - so a key the base already held says nothing about a row the commit adds. Label: the easier route; the record is silent.
- D3: where the row rule does not apply the ledger takes git's union, as before, rather than stopping: a stop would hold a lane's batch on a file that never stopped one.
- D4: merged by counts against the base (461 T73's reading), so a removal is carried too: this hand-in's own cut of the doubled rows reaches a clone that appended since, where an append-only rule would put them back (`a_row_the_commit_removed_stays_removed_though_the_clone_appended`).
- D5: only whole-line copies are cut from the ledger. The 58 rows that repeat a pass under another `acted on` cell (451 T105's kind; measured 2026-11-28 (awk over the cut ledger's measured rows: the same key and subject as an earlier row)) are two writers' words for one pass, and which stands is a choice: filed as T166.

**Found and left?**
- `dev/review-ledger.md` holds 58 rows (measured 2026-11-28 (awk over the cut ledger's measured rows)) that repeat an earlier row's pass under another `acted on` cell, which `make review-yield` counts twice; and a merge outside the carry (`scripts/sync-with-main.sh`'s pull) still merges the ledger by git's union. Not fixed here: which of two writers' rows stands is a choice the task line does not make, and no pull was observed doubling a row. Filed as T166; lands before T106.

**Performance work?** no

<!-- plan-archive: archived 2026-11-28 -->
### T130 (plan D19 and D17's table: the knobs of the three branches had no record - the one that existed, `HAND_IN_BASE`, was read by each process from its own environment, with two values)

- **Approach**: the knob record and its one reader, and every reader of the hand-in base moved to it; no branch, tier or runner is built (T131 to T142). `l7r_shared::tiers` (`rust/guard/shared/src/tiers.rs`) holds D19's six knobs as axes of `dev/switches.json` - `hand-in-base` (`clone`, `origin`, `staged`), `start-base` (`origin`, `develop`), `check-tier-checks`, `check-tier-wait-s`, `land-tier-checks`, `land-tier-wait-s` - and reads each from the CLONE'S file, the parent of the git common directory, with no git spawned (the Stop hook reads it every turn). A missing file or entry reads the default, which is today's behavior; a record or entry that does not parse and a value the knob does not take are refused with the knob's values. `make tiers` shows the record and `make tiers SET=<knob>=<value> REASON=` sets one knob in the clone (`rust/gate/crates/lane/src/tiers.rs`), writes the `knob` line of `data-model.md` on the lane's log and commits the file. `builder_pool::Base` gains `Staged`. Measured by the tests alone (no timing asked): red first, 2 of the Stop rule's 10 tests failed with the old environment reading under the new tests (measured 2026-11-28 (`make rust-test CRATE=rust/guard/shared ONLY=lane_wake`, the old `holds` body put back for one run)).

| reader (D17's table) | what it reads now | at `staged` |
|---|---|---|
| `builder_pool::hand_in_base` | the value's words, three of them | `Base::Staged`; the refusal names all three |
| `land/hand_in.rs` (`base`, `run`) | the clone's record, by `cwd`'s common directory | refused first, nothing done, naming 461 T133 and `make tiers SET=hand-in-base=origin` |
| `lane_wake::serves_hand_ins` (was `origin_base`) | the base as read | true, as at `origin` |
| `lane_wake::holds` (the Stop rule) | the clone's record, from the common directory it is given | a waiting hand-in holds with or without a runner, as at `origin` |
| `builder_tree/env.rs` (`knobs`) | the clone's record | D13 on, as at `origin` (pinned); `start-base` `develop` refused at the handout, naming 461 T134 |
| `runner::on_hand_in` | the caller's `serves` | the lane's runner started (the correctness tier's is T135's) |
| `lane/wake.rs` (`make lane-wait`) | the clone's record | the unserved hand-in is said, as at `origin` |
| the binary's `land_or_hand_in` | the land crate's reading through `serves_hand_ins` | follows it |

### T130 Approach (checklist part A)

1. **The goal, in the world.** Each setting FR-012 names is one recorded entry with its reason, who and when, changed by one command and read the same by every tree and every process of the clone; a session running today sees no change until a knob is set.
2. **The constraints.** FR-012, US7 ("each of the knobs is one recorded setting with its reason, changed in one place"); plan D19 (the record, the clone's file, never the environment, `HAND_IN_BASE=` refused), D17's table (each reader at `staged`), D18 (`start-base`), D23 (the `knob` line), `data-model.md`'s `knob` row; T130's line: "staged is readable and refused for use until the branches exist".
3. **Where each comes from.** G: the GM 2026-11-28, "a staging branch, a develop branch, and a main branch" (`request.md`). R: plan D17, D19 as T126 landed them; `data-model.md`. O: the readers found by a grep of `hand_in_base`, `HAND_IN_BASE` and `origin_base` over `rust/`, `scripts/`, `.claude/` and the Makefile (read 2026-11-28).
4. **Do they describe the world here?** Read 2026-11-28: every reader D17's table names exists as named; nothing under `scripts/` or `.claude/` exports `HAND_IN_BASE`, so refusing it breaks no running command; the pool's trees and the lane's tree are worktrees of the clone, so the common directory's parent is the clone.
5. **The order.** First of the three branches' build tasks; T131 to T142 wait on it. 461 T146, in the lane when this was built, rewrote `hand_in.rs`'s base reading as a match over `Base`: this task's `Staged` meets it as one arm, added at the hand-in.
6. **The exits.** Green: `make builder-checks` over every crate changed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: nothing was searched for.
8. **The budget.** One landing.
9. **Done, measured.** The tests of each knob's reading, default and refusal, of each D17 reader at each value, and of `make tiers` on a scratch repository, green in `make builder-checks`.
10. **Before moving a constant.** None moved: every knob starts at D19's value, which is today's behavior.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect of the landed code but a setting with no record: a session that gave `HAND_IN_BASE=clone` on `make builder-done` moved the hand-in alone, the Stop rule, `make lane-wait` and the handout staying at `origin` (D19's reason). What a session sees differently: `make tiers`, and `HAND_IN_BASE=` on a command refused with the command that sets the knob.

**Decisions.**

- D1: the reader lives in `l7r_shared` (the guard's library), beside the research switch's, because the Stop rule reads the base and the guard builds on no gate crate; it takes the git common directory its callers already hold and spawns nothing. The record: D19. GUESS? No.
- D2: a record or an entry that does not parse is REFUSED, not read as the default. The record is silent; the research switch reads a malformed entry as its binding state, and a knob has no binding state - `origin` for a clone set to `staged` would hand work in past both tiers. Each caller keeps its stricter reading of a refusal: the hand-in stops, the handout keeps D13 on, the Stop rule and the runner start read "does not serve" as they did for an unknown word. GUESS? No - the easier safe route, named.
- D3: at `staged` only the USES are refused - the hand-in (T133 builds it) and a handout at `start-base` `develop` (T134) - each with `tiers::unbuilt`'s one sentence naming the task and the setting that works today. The readers D17's table gives an answer at `staged` (the Stop rule, `make lane-wait`, the runner start, D13) give that answer now, so T133 changes the hand-in alone. A `SET` of `staged` or `develop` is taken and says the value is unbuilt. GUESS? No: T130's line.
- D4: `HAND_IN_BASE=` in the environment is refused by the three commands that read the base for themselves - `make builder-done`, `make builder-tree`, `make lane-wait` - and ignored by the Stop hook, which is no command anyone gives a variable to and must not go quiet on a stray export. GUESS? No: D19's "refused, naming `make tiers`", the hook's case the easier route.
- D5: `make tiers SET=` is refused outside the clone (a pool tree, the lane's tree): it writes the clone's file and the recipe commits it where it runs, and a commit in a tree would record a copy no reader reads. The record is silent on where it runs; this is the route with one writer. GUESS? No.
- D6: `ci::switches::write` (the claims, port and research throws) now keeps the tiers' knobs as they stand. It wrote its three axes alone, so the first `make research-open` after a knob was set would have reset every knob to its default with no line anywhere. Other unknown keys are still dropped (feature 185's rule, pinned). fixed here.
- D7: `make switches` lists the knobs after the three switches (D19: "`make switches` shows it"), from the clone's file.
- D8: `start-base` `develop` with `hand-in-base` `origin` is NOT refused at the set here: T134's line builds that refusal with the start base itself, and until then the handout refuses `develop` outright. The `tiers-staged` and `tiers-origin` pair, the audit register's entries (`dev/audits/hand-in-base.md` still names the variable) and the documents are T142's line.
- D9: the four tier knobs (`check-tier-checks`, `check-tier-wait-s`, `land-tier-checks`, `land-tier-wait-s`) have their rows, their typed readers (`tiers::targets`, `tiers::seconds`) and no caller yet: T135 and T138 build the tiers that read them. `land-tier-wait-s` is D5's `LANE_WAIT_S`, which has no constant today (a batch forms at once), so no reader is moved. GUESS? The two waits are D19's GUESS knobs, labeled there.

**Found and left?** none - the three things this task leaves are each in an open task's own line already (D8: T134, T142; D9: T135, T138).

**Performance work?** yes: a `[perf]` task (the first build task of FR-012's change to the landings' and the builders' loop). No engine-speed checklist: no engine code.


<!-- plan-archive: archived 2026-11-28 -->
### T35 (the GM's sixteenth process-reviewer message of 2026-11-27 asked that the number of builders be measured and settled for now, and on 2026-11-28 he asked whether to add a fifth builder now that the lane is no longer the limit)

- **Approach**: a MEASUREMENT, no source changed. The record is `dev/measurements/2026-11-28/t35-builders/results.md`, its tables `tables.txt` printed by `t35-analyze.py` and what ran at each maximum `episodes.txt` by `t35-episodes.py`, read from the clone's sampler, the pool's log and the event logs' `Phase` lines. In the bullets below `M` stands for the one label every figure of this section carries where no other is given: measured 2026-11-28 (`python3 dev/measurements/2026-11-28/t35-builders/t35-analyze.py`, the sampler's lines from 2026-11-26T20:52Z to 2026-11-28T20:19Z joined to the pool log's holdings), and each sentence with a figure repeats the label in full.
  - The regimes are A, before the container's rebuild with caches warm, 36.2 h, B, after it and cold, 2.3 h, and C, warm again, 4.1 h, measured 2026-11-28 (`t35-analyze.py`, section 0 of the record).
  - Anonymous memory in A, median / 90th percentile / maximum against a cap of 10.00 GiB, is 1.14 / 2.23 / 5.91 GiB at three trees held over 11.6 h and 1.36 / 2.70 / 8.43 GiB at four over 14.2 h, measured 2026-11-28 (`t35-analyze.py`, `tables.txt` section 2).
  - In C it is 4.00 / 5.17 / 7.61 GiB at three over 0.9 h, 3.95 / 5.15 / 7.02 GiB at four over 2.7 h and 4.74 / 6.63 / 7.18 GiB at five over 0.2 h with the fifth tree cold, measured 2026-11-28 (`t35-analyze.py`, `tables.txt` sections 2 and 6).
  - No OOM kill and no sample over 9.0 GiB at any count, the highest 8.97 GiB in B with 60 rustc at the first cold builds, measured 2026-11-28 (`t35-analyze.py`, `tables.txt` sections 2 and 3).
  - The tail is the builds' and not the trees': at a fixed count of rustc the trees held do not move it, and 36 of the 40 highest samples are three episodes of coinciding builds, measured 2026-11-28 (`t35-analyze.py` section 3, `t35-episodes.py`).
  - A rust-analyzer the session's LSP plugin started at 14:11Z holds 3.0 GiB and the floor of anonymous memory rose from 0.8 to 3.8 GiB, on which the two worst coincidences seen at four trees, 7.6 and 8.1 GiB above the floor, would pass the cap, measured 2026-11-28 (`RssAnon` of `/proc/674300/status`, and `t35-analyze.py` section 1's floor by hour).
  - Hand-ins in A are 6.36 a wall hour at three trees and 7.80 at four, counted at the trees held the instant before each, which is 2.12 and 1.95 a tree-hour, and by whole clock hours a median of 7 over 12 hours and 8 over 14 hours, measured 2026-11-28 (`t35-analyze.py`, `tables.txt` sections 4 and 8).
  - A code task's brief-to-hand-in median is 19.7 minutes at three and 19.5 minutes at four in A, measured 2026-11-28 (`t35-analyze.py`, `tables.txt` section 4), read beside the size of what those tasks handed in (FR-007), a median of 94 non-test and 108 test lines at three over 67 tasks and 110 and 118 lines at four over 96 tasks, measured 2026-11-28 (`t35-size.py`, `size.txt`, each done commit's `git show --numstat`), so the hand-ins an hour above at three and four count tasks of one size.
  - The tasks of regime C are twice that size, a median of 224 non-test and 352 test lines over 19 tasks with a median of 25.2 minutes, measured 2026-11-28 (`t35-size.py`, `size.txt`), so C's minutes against A's say nothing about the machine and are not compared.
  - A fix's minutes follow its size, a median of 16.9 minutes over 56 fixes of 50 to 200 code and test lines and 21.2 minutes over 73 fixes of 200 to 600 lines, measured 2026-11-28 (`t35-size.py`, `size.txt`).
  - The coordinator integrated for the first 29 of A's 37 wall hours (36.2 h of them sampled), the lane's first batch at 2026-11-28T02:07Z, so that ratio does not carry past the lane, and since T101 the record holds 0.60 h at four and 0.20 h at five, measured 2026-11-28 (`t35-analyze.py`, `tables.txt` sections 0 and 4).
  - The lane's queue wait, a hand-in to its first batch, is a median of 44.7 minutes over 64 hand-ins while the lane ran before T101 and 5.2 minutes over the 3 since, and a hand-in to landed a median of 50.2 minutes over 36 and 12.5 minutes over 3, measured 2026-11-28 (`t35-lane.py`, `lane.txt`).
  - Tokens a landed task, every model together, are 260.7M over 10 tasks landed in the night at four (3.95 trees held, time-weighted), 25.2M over 111 landed in the stretch at three (2.92 trees) and 140.9M over 27 landed in regime C (3.61 trees), measured 2026-11-28 (`make task-time SINCE= UNTIL=` over each window, `task-time-*.txt`), a tenfold swing.
  - The tasks landed in those three windows are of one size (FR-007), a median of 122 non-test and 145 test lines in the night at four, 130 and 96 lines in the stretch at three and 148 and 86 lines in regime C, measured 2026-11-28 (`t35-window-size.py` over the same runs' table of 451 T512's lines, `window-size.txt`), so size accounts for none of the swing, which follows when the landings fell (10 tasks landed in the first window's five hours and 111 in the second's three hours, measured 2026-11-28 by the same runs), and the three are not a reading of what a tree more costs.
  - The cross-blocking row is 0.0 minutes, 16.9 minutes and 22.8 minutes over the same windows, measured 2026-11-28 (`make task-time`, the same runs), and it counts only while fewer than 3 trees are held (GUESS, its default), so it is zero by construction at four.
  - Slot waits from builders' trees are 0.34 minutes a tree-hour at three and 0.56 at four in A, and 0.19 and 1.98 in C, where one `LOAD=1` task's `make under-load` is 8.9 of the 21.4 minutes and the rest is 1.15 minutes a tree-hour, measured 2026-11-28 (`t35-analyze.py`, `tables.txt` sections 5 and 7).
  - The answer: the record cannot settle whether a fifth builder adds hand-ins. The machine carries one on the typical sample and not on the worst, at four or five, while the analyzer stands. A fifth tree (b2) was made at 20:06:40Z on 2026-11-28, so the trial runs, to be read against the record's section 7.

| what T35's line asks | where it is, or why it is not here |
|---|---|
| three against four over like windows, trees held and load stated | the record's sections 0 to 4, which say where a window falls short of FR-010's like window (every window since the lane) |
| hand-ins a wall hour and a tree-hour | section 3 (hand-ins, the builders' output: landings at the lane block no builder) |
| the lane's queue wait | section 3b: read, with a threshold on it in section 7, since a hand-in that does not land is no landing |
| CPU stall and memory peak by trees held | section 1 |
| total tokens a landed task by model (451 T532), the cross-blocking row | section 3c: read over three windows with their trees held, and found not comparable across the count as recorded, with why. The reading at five is T159's |
| the knob set by the result, with its `dev/audits/` entry | the entry is written, `dev/audits/builder-count.md`: four, with five on trial. The two constants are source and are T159's first step (D4) |

### T35 Approach (checklist part A)

1. **The goal, in the world.** The session runs the number of builders the machine and the coordinator carry, chosen from figures that say what was running when they were taken, and it knows which fields to watch and what each does to the count.
2. **The constraints.** FR-010 (every figure with its concurrency, and what a like window is), FR-006 (tokens beside throughput: read in the record's section 3c) and FR-007 (task size beside every per-task figure: the record's section 3a gives the non-test and test lines of the hand-ins beside the hand-ins an hour and the brief-to-hand-in minutes, tokens a landed task with the landed tasks' lines of each window beside them in section 3c, and the trial's threshold on a fix's minutes is set by size band), SC-005 (its comparison is T159's second step), 451 FR-013 (a measurement task is performance work), the brief's rule that a measurement changes no source, and the GM's cautions of 2026-11-28: say what a total blocks, give the distribution beside a sum and name an item over a tenth of it, say what was going on when a figure was taken.
3. **Where each comes from.** G: his sixteenth process-reviewer message, copied whole into `request.md` (its last section, added with this task), his thirty-second, with its incident (`specs/449-rust-codebase/port-talk-gm-goal.md`), and his question of 2026-11-28 about a fifth builder, which reached this builder only as the brief relays it and is so marked in `request.md`. R: the spec's FR-006, FR-010. O: the record.
4. **Do they describe the world here?** Yes, read from the logs. The sampler's count of trees held agrees with the pool log's take and release at 15,847 of 15,937 samples, measured 2026-11-28 (`t35-analyze.py`, `tables.txt` section 0). The cold/warm boundary is a judgment the logs do not give: the builders' test-build step has a median of 4.2 s in A and a 90th percentile of 73.5 s at 14Z, 34.5 s at 15Z, 84.4 s at 16Z and 26.3 s at 18Z, measured 2026-11-28 (`t35-analyze.py`, `tables.txt` section 1). Read again with the boundary at 15:00Z, no row the record relies on changes its reading, measured 2026-11-28 (`T35_BOUNDARY=2026-11-28T15:00:00Z` on the same script, `tables-boundary-15z.txt`). The analyzer's size was read from `/proc/674300/status` at 20:10Z, 20:12Z and 20:17Z.
5. **The order.** After T23 (the lane running) and T101 (a batch of every waiting hand-in), as its line says, and before T159, which reads the trial and sets the knob.
6. **The exits.** Green: the record written, its levers filed, this section CLEAR. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: nothing was tuned, and one script reads the logs.
8. **The budget.** One landing.
9. **Done, measured.** `T35_UNTIL=2026-11-28T20:19:10Z python3 dev/measurements/2026-11-28/t35-builders/t35-analyze.py` prints `tables.txt` again from the same logs, `make audits` lists `dev/audits/builder-count.md`, and T157, T159, T161, T162 and T163 are open boxes of `tasks.md`.
10. **Before moving a constant.** None moved here. `builder_queue::BUILDERS` and `builder_pool::CAP` stay as they are, each a GUESS, and T159's first step moves them.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a fix. Nothing drawn changes.

**Decisions.**

- D1: the recommendation is a trial at five and not a count: a like window (FR-010) with five trees held, read against the record's section 7, the rust-analyzer dealt with first (T157). The session started the trial out of that order, the fifth tree made at 20:06:40Z on 2026-11-28 with the analyzer running and the hooks reading four, and the record and the audit entry say so. Chosen over staying at four (nothing measured says four is the machine's limit, and the fifth tree's cold start is already paid) and over settling on five (the record at five is minutes long).
- D2: every threshold of the record's section 7 is a GUESS, a knob set from this record's rows at four trees and to be moved by the trial. Back to four on any OOM kill, on one anonymous-memory sample over 9.0 GiB or a minute over 8.0 GiB (GUESS), on a memory stall over 180 s an hour (GUESS), on a CPU stall median over 2.0 s a sample or an hourly load median over 44 (GUESS), on a fix's median, in its size band, over half again four's, which is 25 minutes at 50 to 200 code and test lines and 32 minutes at 200 to 600 lines (GUESS), with eight or more fixes in the band. A slot wait over 5 minutes a tree-hour (GUESS) tries a third wide slot first. A release-to-handout median over 3 minutes (GUESS) says the coordinator is the limit.
- D3: the regimes' cold/warm boundary is put at 16:00Z on 2026-11-28 as a judgment, the logs giving none, and the tables are printed a second time with it at 15:00Z so a reader sees that no reading turns on it.
- D4: the count the result gives is four, with five on trial, and it is set where this builder may set it: `dev/audits/builder-count.md` is written here with its measurement, falsifier, thresholds and cadence, as the task line asks. The two constants (`builder_queue::BUILDERS`, `builder_pool::CAP`) are source, which a measurement's builder does not edit (`scripts/container/builder-brief.md`, THE FOUR KINDS: a measurement changes no source and its report is the next builder's brief, and `builder_brief_hooks.rs` refuses a measurement that orders a source edit). T159 moves them to the trial's five as its FIRST step, so the pool-idle guard and the sweep cover the fifth tree, and reads the trial as its second. Until T159 lands the session runs five trees with the hooks reading four, which the audit entry states.
- D5: tokens a landed task by model and the cross-blocking row are READ here over three windows, each with its time-weighted trees held, and reported as not comparable across the count, with the reason for each (the record's section 3c). SC-005's comparison at five needs a like window after the lane, which does not exist yet, and is T159's second step.
- D6: a builder's pace is counted in HAND-INS, the builders' output, since minutes at the landing tier block no builder, and the landing side is read beside it: the lane's queue wait (the record's section 3b) with a threshold of its own in section 7, so hand-ins piling up unlanded send the count back.

**Found and left?**

- A rust-analyzer started by the session's LSP plugin holds 3.0 GiB of the container's 10 GiB, observed 2026-11-28, method: `RssAnon` of `/proc/674300/status`. Visible effect: the memory stall is 55 to 92 s an hour at three and four trees in C against 22 to 29 s in A, and the worst build coincidences seen at four trees would pass the cap, observed 2026-11-28, method: `t35-analyze.py`, `tables.txt` section 2. Not fixed here: T35 changes no source, and the plugin is the GM's setting. Filed as T157; lands before T159.
- The builder count is two knobs a running session cannot raise for its hooks: with a fifth tree the pool-idle Stop guard is silent while four are held and the fifth is free, and the scratch sweep keeps only the first four trees' caches, observed 2026-11-28, method: reading `pool_idle_hooks.rs`, `scratch_sweep_hooks/sweep/evict.rs` and `/proc/7015/environ`. Visible effect: a fifth tree left unfilled is refused by nothing, and past the cache budget its next handout is cold, 166 to 198 s for a first `builder-checks`, observed 2026-11-27, method: 451 T520's record. Not fixed here: T35 changes no source. Filed as T161; lands before T159.
- Builds the slots do not bound: the highest warm memory sample, 8.43 GiB with 46 rustc at 2026-11-28T03:59Z, had no check step open and only prewarm lines, observed 2026-11-28, method: `t35-episodes.py`. Visible effect: the one warm episode within 1.6 GiB of the cap, observed 2026-11-28, method: `t35-analyze.py`, `tables.txt` section 3. Not fixed here: T35 changes no source and the builds are not yet traced. Filed as T162; lands before T159.
- `make sampler-report` gives the 95th percentile and a 7 GiB margin (GUESS, its knob) and not the rows this question needs, and it does not show a process outside the builds. Visible effect: the analyzer went unseen from 14:11Z to 20:10Z on 2026-11-28 and this reading took a script. Not fixed here: T35 changes no source. Filed as T163; lands before T159.

**Performance work?** yes: a `[perf]` task (451 FR-013: it measures where the builders' loop is bounded and what a fifth builder meets). No engine-speed checklist: no engine code.

<!-- plan-archive: T34 to T06 moved to plan-done.md, 2026-11-27 (feature 375 FR-044) -->
<!-- plan-archive: T37 to T34 moved to plan-done.md, 2026-11-27 (feature 375 FR-044) -->
<!-- plan-archive: T38 to T34 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->

<!-- plan-archive: T36 to T36 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T77 to T77 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: T79 to T79 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T153 (the runner of 2026-11-28T19:28:09Z, pid 195410, ran as the lane tree's tool of before 461 T101 for two batches, 461-18 and 462-18, until stopped and started by hand, observed 2026-11-28, method: the clone's `l7r-lane/lane.jsonl` lines of 19:18:21Z to 19:43:03Z and the lane tree's reflog)

- **Approach**: THE MECHANISM, read from the log and the reflog (observed 2026-11-28, method: `l7r-lane/lane.jsonl` and `git reflog` of `diagram-backlog-land`): runner 2103 formed batch 461-18 at 19:18:21Z, carried it at 19:18:22Z (the reflog's cherry-pick, HEAD 806e4673d5) and was killed at 19:19:00Z (`make lane-stop NOW=1`), leaving the lane's tree clean at the carried commit - off `origin/main`, no pick in progress. 461 T101 reached `origin/main` at 19:27:03Z by a landing elsewhere. The start of 19:28:09Z asked `reset_stopped`, which brought the tree only for a stopped carry (`CHERRY_PICK_HEAD` and a `carry` line whose code is not 0) or for a clean tree strictly BEHIND `origin/main` - and this tree was neither, so `prebuild` found the tree's tool fresh, built from the sources before T101, and the start spawned it. One second later the runner's own resume brought the tree to `origin/main` (the reflog's checkout to 67ffc8ed17 at 19:28:10Z) and the launcher rebuilt the tool under the running process - the task's line gives the tool's file as dated 19:28:47Z and the old one as `(deleted)` in `/proc/195410/exe`, neither read again here (the file has been rebuilt since); which launcher call rebuilt it, `bring`'s or the carry's, is inferred from the code, not observed - and the runner went on as the old build: it ran 461-18 and formed 462-18 on the rule before T101. The same holds of a LIVE runner today, with no start at all: every batch's `bring` resets the tree to `origin/main`, a landed batch that changed the lane's own code leaves it there, and nothing compares the runner with its tree's tool - the loop (`work`) runs its first image until it stops.

  THE FIX, one mechanism in the runner and the start's third case. (1) Before a batch is formed (`run::step`, after the batch is picked and before its `batch` line) and before an open one is resumed (`run::resume`, once the tree's lock is had), `run::outrun` brings the tree to `origin/main`, runs its launcher as `L7R_GATE_PRINT_FRESH=1` - the build WAITED for, no sleep and no retry - and `runner::tool_moved` compares the build's id the launcher wrote beside the binary (`<binary>.build.json`, 451 T197: the commit and the uncommitted sources) with the id the launcher handed this runner (`L7R_GATE_BUILD`). Where they differ the step forms nothing and the resume runs nothing; the loop ends with a `stop` line saying so, and `work_cli` replaces the process with the tree's launcher (`exec(3)`, `exec_live`), the lock's descriptor left open across it and named to the new image (`L7R_LANE_LOCK_FD`, which `adopt` takes up) - the same pid, the same process group, the lock never free - so the batch's rule and its run are the tree's build's. A build that fails is the step's or the resume's error, the runner's `stop` line naming `l7r-lane/tool-build.log`, where its words are kept. (2) `behind` gains the case of the incident: a clean tree off `origin/main` while the log's last batch is open is that batch's finished carry, brought to `origin/main` before the build as the resume would bring it, so the start builds and spawns that tree's tool; a start's failed build keeps its words in the same file and names it. (3) The runner's `start` line carries `built`, the commit of its build's id, and `make lane` prints one line (`runner::built_line`) with it beside `origin/main`'s where they differ.

| the tree's tool moves under the runner by | before | now |
|---|---|---|
| a start over an open batch's finished carry, `origin/main` moved since (the incident) | tree left, the old tool spawned, the resume moves the tree under it | the start brings the tree first and builds and spawns its tool |
| a start that could not hold the tree's lock (461 T113: reset and build left to the runner) | the runner brings the tree and goes on as the build before it | the runner's first step or resume finds the tool moved and the runner goes on as the tree's build, the same pid |
| a landing elsewhere, or the lane's own landed batch, changing the lane's code under a live runner | the runner keeps its first image for every later batch | the next batch's step finds the tool moved before its `batch` line and the runner goes on as the tree's build, the same pid |
| a reset to the same commit that rebuilds the tool (a red attempt's rest run again) | n/a | the same id: no restart |
| a rebuild at a later commit whose lane code is the same (the id names the commit built at) | n/a | a different id: a restart the code did not need, harmless - the next runner is the tree's build |

### T153 Approach (checklist part A)

1. **The goal, in the world.** The runner that forms and runs a batch is the build of the lane's tree as just brought to `origin/main`; a landing of the lane's own code is in force at the next batch with no hand stop and start.
2. **The constraints.** D2 (one detached runner a clone, its lock the truth of whether it lives), data-model.md "Recovery" (an open batch is resumed by the next runner), T51 (the build before the spawn, waited for), T54 (the build at the reset), T55/T72 (the start's reset), T113 (the tree's lock), 451 T197 (the build's id), the brief (no sleep, no retry loop: wait on the build).
3. **Where each comes from.** O: the incident above; R: the spec and plan say nothing of the runner's own build against its tree's, so the choice is the task line's and the brief's - "the start waits for the tool build of the tree it just advanced and execs THAT binary (or refuses, naming the build's log, where it fails)", "a re-exec between batches when the tree's tool moved is the obvious shape; take the simpler sound one".
4. **Do they describe the world here?** Read in `runner.rs` (`reset_stopped`, `behind`, `stopped_carry`, `prebuild`, `start`, `work`), `runner/run.rs` (`step` forms the batch BEFORE `run_batch`'s `bring`), `scripts/gates/l7r-gate.sh` (the stale rule, `touch`, the id written at a build, `L7R_GATE_BUILD` exported at the exec), and the incident's log and reflog (the Approach).
5. **The order.** After T101 (the rule the old runner did not have), T113 (the lock the check runs under); before the lane runs unattended across landings of its own code again.
6. **The exits.** Green: the incident's test red on the old code - 1 failed, 9 passed, measured 2026-11-28 (make rust-test CRATE=rust/gate/crates/lane ONLY=runner::start_tests before the change) - and the crate's first tier green, 173 passed, measured 2026-11-28 (make builder-checks CRATE=rust/gate/crates/lane after it; 160 before, fourteen tests new and one, of a function removed, deleted). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: the tree is brought by `builder-tree lane` alone, called from `reset_stopped` (the start) and `run.rs` (`reset`, under `bring` and `outrun`); both are covered.
8. **The budget.** One landing.
9. **Done, measured.** `make rust-test CRATE=rust/gate/crates/lane ONLY="runner"` green: `start_tests`' seven new tests, `tests`' four, `run::tests::outrun`'s three.
10. **Before moving a constant.** n/a: no knob moves.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A reader of the lane sees a batch formed and run by the rule `origin/main` holds: 462-18 was formed one feature a batch, with the old id, after the rule that ended both had landed (the Approach's times) - a wrong outcome, not a difference.

**Decisions.**

- D1: the runner is compared by the BUILD'S ID (`L7R_GATE_BUILD` against `<binary>.build.json`), not by the binary's inode or time: a rebuild at the same commit writes a new file with the same id, and the launcher's `touch` moves the time of an unchanged one. The id names the commit built at, so a rebuild at a later commit is a different id whatever moved: a restart the code may not have needed, and harmless. GUESS? No - read from the launcher.
- D2: the runner REPLACES ITSELF in place (`exec(3)` of the tree's launcher) and is not stopped and spawned again: the pid and the process group are kept and the lock is held throughout by the descriptor handed down, so there is no instant with no runner - `make lane-stop` asked at any time names the pid the new image has, whose loop reads the request (a request naming the runner's own pid is kept at its start), and `make lane-stop NOW=1` ends the group the new image is in. A spawn after the lock is let go was built first and dropped on this section's first review: between the old runner's end and the new one's lock a stop missed the new runner, which spec D2's stop does not allow. A stop request read at the move itself (`moved_stop`) ends the runner there, the tree's build not started for nothing. An `exec` that fails writes a second `stop` line (`error: ...`), which `make lane-wait`'s dead-runner line quotes, and the runner ends, its lock let go. The descriptor is adopted only where it is the new image's own, the lock's file and holds the lock, and its variable is among `STRIPPED`, so no start's spawn and no batch's `make` inherits it.
- D3: the comparison is asked ONCE A BATCH, before its `batch` line or its resumed attempt, never at a later attempt's reset inside `run_batch`: a halving's state lives in the runner, and a batch is served whole by one build. A tool that moves mid-batch is found before the next batch.
- D4: a runner handed no id (a test's, or a binary no launcher started) is never compared and builds nothing in `outrun`: there is nothing to compare, and the runner started in its place would be handed none either - a loop. The launcher hands every runner it starts an id (451 T197).
- D5: a build that fails at the comparison STOPS the runner with the error, before any `batch` line (T54's "a failure stops nothing" is kept at `bring`, for the unstamped runner and the later attempts): a runner that went on as the build before its tree's is this task's defect, and its carries would each fail on the same launcher and be ejected as repairs for a build that is no change's fault.
- D6: the start's new reset is of a CLEAN tree off `origin/main` with the log's last batch OPEN: with no batch open such a tree is a landing alone's (T72's test, kept), and a tree holding a pick or changes is left to T55's rule (its test, kept).
- D7: `make lane`'s line is added after `report`'s text in `status` (in `lane.rs`'s `status` alone; `report` and its tests untouched), the line itself `runner::built_line` - 461 T152 holds `lane.rs` in another tree, and the merge is of a single hunk.

**Found and left?** none - T115 (a start beside a hand landing saying "holds no lock" of a runner that comes up after its build) is left as filed: the runner such a start spawns is now corrected at its first step (the table's second row), its message is T115's own.

**Performance work?** no.

<!-- plan-archive: archived 2026-11-28 -->
### T151 (a round arbiter's fix a hand-in kept pending stayed pending on its TASK when that hand-in never ended, so the task's later landing - another builder's work - would settle it with the first builder's note and test: raised by T144's plan review, 2026-11-28, against T144 D5, method: the task's line and `reviews/closing/landing.rs` read whole)

- **Approach**: the entry `make builder-done ... ARBITER_FIX=` writes (`arbiter/fixes.rs` `pend_fix`, the hand-in's form) now names the pool TREE whose hand-in asked it, and is that hand-in's alone. `reviews/closing/landing.rs` reads it by one rule, `carries`, which both the first pass's excuse (`fix_hold_landing`) and the landing's settling (`settle_landing`) ask, so they cannot disagree: an entry naming a tree is carried only by a landing rooted at that tree (the hand-in's own first pass, and its rerun without the form, which T144 D5 kept); once the hand-in ends, `builder_done`'s `kept_in` names its commit on the entry in place of the tree (`landing::kept`, before the release), and it is carried only where the landing's HEAD holds that commit - the one rule of "carried", the author's time and the subject (`builder_done::holds`, a new public door over `held_by`, handed to both as a function; observed 2026-11-28, method: the diff read). A hold that ends without a done commit DROPS its tree's unended entries, one line each (`landing::released`, asked by `builder_tree`'s `release` and by the landed-hold loop of a handout); another tree's hand-in of the task ending drops an unended one too, one line (`landing::kept`'s `same`). A tree handed out to build on a done commit (461 T09) holds that work uncommitted, so the entry names that tree beside its commit (`landing::built_on`) until that tree's hand-in names the new commit. Measured 2026-11-28: the new hand-in test on the old code, red (`make rust-test CRATE=rust/gate/crates/land ONLY=land::hand_in::tests::fix`: 3 ran, 2 passed, 1 failed - the release said nothing and the entry stood); after, `make builder-checks` over the four crates: reviews 229 passed, arbiter 50, land 263, task 176, lint and format clean.

| the entry names | it is | a landing carries it | ended by |
|---|---|---|---|
| neither a tree nor a commit | one written before this task | always, as before | its landing's push |
| a tree | a hand-in not yet ended | only one rooted at that tree | the hand-in's end (to its commit), or the tree's release, which drops it and says so |
| a commit | a hand-in ended in that commit, or `make arbiter-fix-done LANDING=`'s (451 T182), naming the clone's HEAD its files stand committed in | where the landing's HEAD holds the commit | its landing's push |
| both | that commit's work applied in a tree built on it | at that tree, or where the commit is held | that tree's hand-in (to the new commit), or its release (the tree alone goes) |

### T151 Approach (checklist part A)

1. **The goal, in the world.** A round arbiter's fix is marked done on main only by the landing that carries the work built for it; a builder that names the fix and never hands in leaves nothing behind, and the next builder of the task meets the open fix.
2. **The constraints.** Feature 379 FR-004 (no going on while an arbiter tooling fix is open); 451 T182 (`LANDING=`'s entry, its excuse and its settling - kept, the entry now naming its commit, D7); 461 T144 (the hand-in's form, and its D5: the rerun after a refusal needs no form again - kept, in the hand-in's own tree); 461 T09 (a closing half or a repair built on a done commit commits that work again); the brief (`hand_in.rs` kept to the one call site: T130 and T155 change it tonight).
3. **Where each comes from.** O: the task's line (T144's plan review, 2026-11-28); R: `landing.rs`, `fixes.rs` `pend_fix`, `builder_done.rs` `kept_in`, `build_on` and `held_by`, `builder_tree.rs` `release` and `take`, read 2026-11-28; R: the brief.
4. **Do they describe the world here?** Yes: on the old code the new test hands in with the form, is refused for another reason, releases the tree, and the entry still stands with the release silent (the red run above).
5. **The order.** After T144 (on main). Beside T130 and T155, which edit `hand_in.rs`: this task changes one doc line there, at `pass_with`.
6. **The exits.** Green: the red test green, each path pinned (below), `make builder-checks` over reviews, task, arbiter and land. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/reviews rust/gate/crates/task rust/gate/crates/arbiter rust/gate/crates/land"`: 229, 176, 50 and 263 tests passed, lint and format clean, measured 2026-11-28 (that command's own lines).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A wrong outcome: a done row on main for a fix whose work never landed, written with a note and a test of a builder whose tree was released - and, before that, a first pass excused of an open fix by it.

**Decisions.**

- D1: the entry is tied to its TREE, then to its COMMIT, rather than forgotten at each refusal (which T144 D5 priced and declined: every rerun would repeat three arguments) or tested only by "the entry's test file is in the landed tree" (the task line's second option): a test file is very often a shared `tests.rs` that stands in every tree, so its presence proves nothing about whose work landed. The tree is known where the entry is written, and the commit where the hand-in ends, with no new argument.
- D2: one reading rule (`carries`) for the excuse and for the settling. Were the excuse wider than the settling, a landing would pass its first pass, write no done row and tick its task with the fix still open.
- D3: "carried" is `builder_done`'s one rule (the author's time and the subject, which a cherry-pick keeps), not ancestry - the lane's carry picks the commit. `reviews` cannot build on `task` (`task` builds on it), so the rule is handed to `fix_hold_landing` and `settle_landing` as a function (`Held`, answered by `builder_done::holds`) by their three callers (`tick.rs`, `tick/refusal.rs`, `land/ticks.rs`; observed 2026-11-28, method: grep of both names over `rust/`), rather than written a second time in `landing.rs`, where it would drift.
- D4: the drop is asked where a hold ends - `release` (which `make builder-tree-release` and a done's keeping both run; the done names its commit first, so its entry stays) and a handout's landed-hold loop. `make builder-tree-drop` asks nothing: it takes only a free tree, and a tree is freed by one of those two.
- D5: an unended entry of another tree is superseded where a hand-in of the task ENDS (`kept_in`), not where one is asked: a hand-in without `ARBITER_FIX=` never reaches the arbiter's door, and asking it at the first pass would be a second edit of `hand_in.rs`. Until then that entry excuses nothing (D1), so nothing is read wrongly in between. A later hand-in naming the same trigger replaces the entry as `landing::add` always has, silently - the new entry is the truth for that trigger.
- D6: an entry follows its commit into a tree built on it (`built_on`). Without it a closing half, or a repair, built on a build half that named the fix would be refused at its own first pass - its base does not hold the first commit - and its commit, which holds both halves, is not the one the entry names. Released with no commit of its own, the entry keeps the first commit, whose done ref still stands.
- D7: `LANDING=`'s entry is tied the same way (the plan review's round 1 ruled leaving it "carried always" a narrowing of this task's own goal): `pend_fix` asks its files committed as they stand, so the entry names the clone's HEAD, and it is read through `holds` like a hand-in's - a landing in that clone holds the commit, the lane's landing holds it where it carried it, and a landing that carries neither meets the open fix. An entry naming neither a tree nor a commit is one written before this task and is carried as before; the clone's file held none on 2026-11-28 (read: the file absent), so that row is for another clone's leftover only.
- D8: amends T144 D5: the entry still stands across a refusal, and now only for the tree that wrote it; its stated cost is gone.

**Found and left?** none

**Performance work?** no - a `[bugfix]` of the builders' process.


<!-- plan-archive: T153 to T153 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-29 -->
### T152 (no way to HOLD the lane for a landing by hand that a builder's hand-in will not undo: `make lane-stop` held it and a hand-in restarted it three times on 2026-11-28 - T108's at ~19:08Z, whose batch 461-17 landed under the hand landing's gate and refused its push on a merge conflict in plan-done.md; T146/T144's at ~19:18Z, stopped by hand with `NOW=1`; once more before the re-landing - observed 2026-11-28, method: the task's line, written by the session from the lane's log)

- **Approach**: a recorded hold, `make lane-hold REASON="<two words or more>" [WHO=]` and `make lane-release`. The hold is one file, `l7r-lane/hold.json` of the git common directory (`utc`, `reason`, `who`), read and written by the new `rust/guard/shared/src/lane_hold.rs` (the guard reaches no gate crate, and the Stop guard reads it too); the verbs are the new `rust/gate/crates/lane/src/hold.rs`, which also writes a `hold` and a `release` line of the lane's log (`log.rs`'s events 11 to 13, the row in `data-model.md`). `rust/gate/crates/lane/src/runner.rs` asks the hold in four places (the table); `lane.rs` shows it on `make lane`'s first line and carries the two verbs; `wake.rs` writes no dead-runner line under it, and wakes `make lane-wait` once where work has waited under it past the bound (D16). In the guard, `pool_idle_hooks.rs` holds a coordinator's Stop where hand-ins wait under a hold older than `LANE_HOLD_STALE_S`, and `clone_sync_hooks.rs` names a standing hold in one line at every prompt. `rust/guard/shared/src/protocol.rs`'s `run` now asks a stop-block before a printed text (D13) and says a printed text with another guard's notice or rewrite (D17). `rust/gate/crates/lane/src/runner/run.rs` is untouched (461 T120's builder is in it): the batch step does not read the hold, only the loop around it. Measured 2026-11-28 by `make builder-checks`, one crate a run: `rust/guard/shared` 669 passed, `rust/guard` 672 passed, `rust/gate/crates/lane` 171 passed, lint and format clean on each. Red first, by taking the behavior out and running the tests (the build half: `lane_hold::read` made to answer "no hold" and `run`'s order put back; the closing half: the prompt's line switched off): `rust/guard/shared` 664 passed and 4 failed, `rust/guard` 651 passed and 3 failed, the lane crate 160 passed and 10 failed, the prompt's test 47 passed and 1 failed of `clone_sync_hooks` and `pool_idle_hooks` (48 of 48 after), the prompt merge's test 9 passed and 1 failed of `protocol` with the old return put back, and the stale hold's wake 17 passed and 1 failed of `wake` with `held_stale` answering nothing. The hook suites, each run once on the built guard, 2026-11-28: `test-pool-idle-hooks.sh` 55 passed, `test-clone-sync-hooks.sh` all passed with its four new cases. Not exercised: the real lane - every test is on a scratch repository with a stand-in runner, so the real runner ending on a hold while idle and a real hand-in under one are first met at the session's next landing by hand. `dev/audits/lane-hold.md` is the knob's audit entry and holds each decision's weighing; `dev/audits/lane-runner.md` and `lane-wake.md` are not amended and do not name the hold.

Built here: T154 - the standing hold named at the prompt (`clone_sync_hooks.rs`'s `prompt`, beside its `lane_wake::take_unread` call), the passing Stop's printed line taken out.

Built here: T158 - a printed line at a prompt said with another guard's notice (`protocol.rs`'s `run`, D17).

| where the hold is asked | under a hold |
|---|---|
| `make lane-start` (`runner::start`) | refused, exit 1, naming the hold and `make lane-release`; asked at its top and again after the reset and prebuild, which can run minutes (461 T51) |
| a hand-in (`runner::on_hand_in`) | commits and queues as before, prints one line that the lane is held and why, starts no runner; its exit untouched |
| a runner coming up (`runner::work_cli`) | leaves before its lock, its start line and its resume |
| a running runner (`runner::work`'s loop) | reads the hold each tick, between batches, and ends with a `stop` line whose `why` is `make lane-hold`; the batch in flight runs to its end (`make lane-stop NOW=1` still ends it at once) |
| `make lane` | first line `lane: HELD (<age> min, by <who>: <reason>) - no runner starts and make lane-start is refused until make lane-release` |
| `make lane-wait` with no runner | neither the dead-runner line nor the unserved one, and its grace restarts at the release; once the hold is `LANE_HOLD_STALE_S` old with a hand-in waiting or a batch open under it, one `owed` line (`why` `hold`) naming the hold and `make lane-release`, said once a hold |
| `make lane-release` | the hold lifted, then the runner started where a hand-in waits or a batch is open, from phase 2's base; its exit that start's |
| a prompt of the coordinator (`clone-sync-hooks`) | one line: `lane: the lane is HELD (<age> min, by <who>: <reason>), N hand-in(s) waiting under it - no runner starts until: make -C <clone> lane-release` |
| a Stop of the coordinator (`pool-idle-hooks`) | held, with the release command, where hand-ins wait under a hold of `LANE_HOLD_STALE_S` (1800 s, a GUESS knob) or more; escape a line starting `LANE_HOLD_OK: <reason>`; a passing Stop says nothing; another rule's block ends with the prompt's line |

### T152 Approach (checklist part A)

1. **The goal, in the world.** A coordinator about to land by hand holds the lane with one command, and no hand-in arriving meanwhile starts a runner under that landing's gate; the hand-ins queue, and one command afterwards serves them. A hold left standing is in front of the coordinator at every prompt, and once it is past its bound with work waiting under it, it stops the coordinator's turn and wakes a coordinator that has none.
2. **The constraints.** Plan D9 (the coordinator's wake-up: `make lane-wait`, the Stop rule, the prompt's unread lines) and T12 Decision 6 (every hand-in from phase 2's base starts the runner), which the hold suspends and the release restores; 461 T56's unserved line and T15's dead-runner line, quiet under a hold; the hook protocol as 461 T143's D11 records it (a Stop's plain output is not read by the model, its `additionalContext` keeps the turn going, a prompt's printed line is read); the guards' escape form (a token that starts a line, a reason of two words or more, recorded); `runner/run.rs` left to T120.
3. **Where each comes from.** O: the task's line (three restarts, 2026-11-28); R: `runner.rs`, `wake.rs` and `pool_idle_hooks.rs` as read 2026-11-28; R: 461 T143's plan section, D11; G: none beyond the task's filing.
4. **Do they describe the world here?** Yes: on the code with the hold's reader answering "no hold", 10 of the lane crate's tests fail - a hand-in under a hold starts the runner and `make lane-start` is not refused - measured 2026-11-28 (the red-first run in the Approach).
5. **The order.** After T113 (the tree lock, on main) and T143 (on main: the prompt's printed note, whose mechanism the hold's line shares). Beside T120, which holds `runner/run.rs`: this task edits `runner.rs` only. Before T160, filed here.
6. **The exits.** Green: `make builder-checks` over each crate changed and the pool-idle and clone-sync hook suites, as measured in the Approach. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make rust-test CRATE=rust/gate/crates/lane ONLY="hold"` green (its 9 tests, among the crate's 171), `bash tests/hooks/test-pool-idle-hooks.sh` 55 passed and `bash tests/hooks/test-clone-sync-hooks.sh` all passed, 2026-11-28.
10. **Before moving a constant.** n/a - one new constant, `lane_hold::STALE_S` (1800 s), a labeled GUESS knob (D12); none moved.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A wrong outcome: batch 461-17 landed under a hand landing's gate and the hand landing's push was refused on a merge conflict, after a lane the coordinator had stopped was started again by a hand-in.

**Decisions.**

- D1: the hold itself asks the runner's stop; the caller runs no `make lane-stop` beside it. The runner reads the hold file at each tick, between batches, and ends itself. Not the stop-request file: it names one pid and the next runner drops it at its start, which is the restart the hold exists to prevent. `make lane-hold` waits `runner::STOP_WAIT_S`, as `make lane-stop` does, and says either that the runner ended or that it ends after its batch in flight.
- D2: the hold is enforced in the runner as well as in `start`: `start`'s prebuild can run minutes (461 T51), so a hold placed meanwhile is asked again before the spawn, and a runner that still comes up leaves in `work_cli` before it takes the lock.
- D3: `make lane-release` starts the runner where, from phase 2's base, a hand-in waits or a batch is open, and its exit is that start's. The hand-ins queued under the hold started none, so otherwise they lie unserved until the next hand-in and `make lane-wait` calls it a fault once its grace has run. In phase 1 (`HAND_IN_BASE=clone`) it starts nothing.
- D4: under a hold younger than the bound `make lane-wait` is quiet for both no-runner lines - the unserved hand-ins and a batch a dead runner left open. Both say `make lane-start`, which the hold refuses. Waking the coordinator over its own deliberate state, mid-landing, would cost a read of its whole context to tell it a command the hold refuses. Cost: a batch a killed runner left open under a young hold is said only by `make lane` until the hold is released or goes stale (D16). A live runner's stalled batch is still said.
- D5: a hold file that does not parse is a hold (its reason "its file does not parse"): read as free it would start a runner under the landing it was placed for. Its age is unknown, so with a hand-in waiting it is stale at once.
- D6: a second `make lane-hold` is refused (exit 1) and the first stands, rather than replacing its reason: the first holder's landing may still run.
- D7: `who` is `WHO=` where given, else "the tree <top directory's name>" of where the command ran: the gate has no session id.
- D8: the Stop rule's escape is a token of its own, `LANE_HOLD_OK: <reason>`, in the guard's usual form. `LANE_WAIT_OK` means "nothing need wake this session" and `POOL_IDLE_OK` is the free tree's; neither says "the lane stays held". Label: the easier reading of the brief's "its usual escape", chosen by the builder.
- D9: a hold nothing waits under holds no Stop and wakes no wait, however old: it delays no one's work. It is still named at every prompt.
- D10: a standing hold is named at the PROMPT, never at a passing Stop. The build half printed its line at every passing Stop (`Answer::Print`); a Stop's plain output is not read by the model (T143 D11), so the closing half moved the line to `clone_sync_hooks::prompt`, beside the lane's unread lines and by their mechanism - the one a prompt already has (T20's lines and T143's owed note are both a printed prompt text; no third is added). It is read at every prompt, not once, since the hold stands; a subagent's prompt (an `agent_id`) says nothing, as T143's note does. The wording is one function, `lane_hold::Standing::line`, which the pool-idle guard also puts at the end of any block of its own under a hold, where the model does read it. Cost: one read of a missing file at each prompt while no hold stands, one line of context a prompt while one does; the notice of another guard that such a line used to drop is kept by D17.
- D11: the lane rule (`LANE_WAIT_OK`, "no make lane-wait runs") is left as it is under a hold: the wait is still what wakes the coordinator after the release.
- D12: the bound, 30 minutes, is a labeled GUESS knob (`lane_hold::STALE_S`, the environment's `LANE_HOLD_STALE_S`; `dev/audits/lane-hold.md` holds its why and its falsifier): the lane's own gate attempts ran 0.3 to 28.5 minutes (observed 2026-11-28, method: the `run` lines of the lane's log, as `wake.rs`'s `STALL_S` records them) and a landing by hand runs that gate once. No record states the figure: a knob to move, never a target to defend.
- D13: `protocol::run` asks a stop-block before a printed text, and the block carries the printed lines after its reasons. Before, `run` returned the printed text first, so one guard's `Print` at a Stop dropped another guard's `StopBlock` of the same Stop unsaid: finished-run prints its reminder of a finished run at a Stop, and pool-idle, set-down, escalation, pair and wakeup block Stops. With D10 this task no longer prints at a Stop, so the fix stands on finished-run's case alone; it is kept because the lost block is a wrong outcome (a held turn ends unheld). A printed text alone, at a prompt or from a hand-run mode, returns as before (D17 is the prompt's merge). No hook suite pins the old order - `test-finished-run-hooks.sh` 84, `set-down` 46, `escalation` 111, `pair` 104, `wakeup` 24, `idle-tests` 39 passed, each run once on the changed guard, 2026-11-28 - and `protocol::tests::a_stop_block_wins_over_a_printed_line_and_carries_it` pins the new one.
- D14: `make land` and `scripts/land-alone.sh` do not read the hold, and that is right, not a gap: the hold exists for a landing by hand, so a landing refused under it would refuse the landing it protects. The coordinator places it before and releases it after; the Stop rule (D9's bound) catches one forgotten. Having the hand landing place and lift the hold itself is the improvement, filed below.
- D15: the batch step (`runner/run.rs`) does not read the hold: a batch in flight - halving and re-attempts included - runs to its end under one, as under `make lane-stop`. Label: the brief's wording, and T120's file.
- D16 (the plan review's first ruling): a hold gone stale wakes `make lane-wait` once. The Stop rule and the prompt's line reach the coordinator only when it takes a turn; a hold forgotten right after its landing by hand is younger than the bound at that turn's Stop, the Stop passes, and nothing else would wake the session while hand-ins wait - the "idle since 3am" failure 461 T107's stall line was built for. So in `wake.rs`, with no runner and a hold of `LANE_HOLD_STALE_S` or more (the Stop rule's knob, one bound for both; an unread age is stale at once), where a batch is open or - from phase 2's base - a hand-in waits, the wait writes one `owed` line, `why` `hold`, `held_since` the hold's time: `lane: the lane is still HELD (<age> min, by <who>: <reason>) and <what waits> under it, which no runner serves until it is released - make lane-release lifts the hold and starts the runner`. Said once a hold (the key is `held_since`), so a re-armed wait is quiet until another line; this also says the batch a dead runner left open under a hold, which D4 alone left to `make lane`. Cost: past the bound the wait reads the lane's log and the waiting hand-ins each tick until the line is said or the hold lifted, as it already does with no runner and no hold.
- D17 (the plan review's second ruling): a printed text no longer drops another guard's notice or rewrite. `protocol::run` returned the printed text before it built `additionalContext`, so clone-sync's or escalation's printed prompt line dropped scratch-sweep's disk note, and D10's line would have done so at every prompt under a hold. Now a printed text beside a notice or a rewrite goes first among the notices, in the one `additionalContext`; alone it is the plain reply as before. Not at a Stop or a SubagentStop: there `additionalContext` keeps the turn going (T143 D11), so the printed text stays the reply and a notice beside it is dropped as before - no guard answers a Stop with a notice (observed 2026-11-28, method: `grep -n "Answer::Notice"` over `rust/guard/src/guards/*.rs` against each guard's `events`). Pinned by `protocol::tests::a_printed_line_is_said_with_another_guard_s_notice_and_rewrite`.

**Found and left?**

- A guard's printed line at a prompt dropped another guard's `Notice` of that prompt (`protocol::run` returned the printed text before it built `additionalContext`): scratch-sweep's disk note was lost on a prompt where clone-sync or escalation printed. Found by T143's builder; observed 2026-11-28, method: `grep -n "Answer::Notice"` over `rust/guard/src/guards/*.rs` against each guard's `events` - scratch-sweep's is the one `Notice` a `UserPromptSubmit` guard answers; fixed here (D17). T158, the task that named it, is built here: its stub is left unfilled and it lands with this task.
- A landing by hand does not place or lift the hold itself, so a hold not placed is caught by nothing, and one forgotten leaves hand-ins unserved until `LANE_HOLD_STALE_S` (30 minutes, a GUESS knob), when the wait wakes the coordinator (D16). Not fixed here: it is a change to the landing's own command (`rust/gate/crates/land`), past this task's three jobs. Filed as T160; lands before T30.

**Performance work?** no - a `[bugfix]`; what it saves is a landing by hand repeated after a batch landed under its gate.

<!-- plan-archive: T151 to T151 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->

<!-- plan-archive: archived 2026-11-29 -->
### T120 (the GM, 2026-11-28, on a lane that ejected each coverage gap to a repair builder and a gate of its own: "I would have expected that we'd be doing something like "6 tasks landed, so let's fix all the coverage issues allat once"" - `request.md`; batch 461-6's one coverage gap ejected 461 T82/T94 as repair r12, observed 2026-11-28, method: the `eject` line of `l7r-lane/lane.jsonl`)

- **Approach**: THE LANE SIDE of the batch fix-up, built by the build half (handoff `l7r-handoffs/T120-build.md`) and closed here; the builder's road to the batch (the brief's kind, the queue's offer, the hand-in that moves the ref) is 461 T155, and T120 LANDS IN ONE LANDING WITH T155, T156 AND T165, never before them: alone, a batch red only in coverage would wait open for a builder no tool can brief and a commit no tool can deliver, the freeze holding every later hand-in behind it; and without T156 and T165 the fix-up path can still eject a change FR-004 keeps (Found and left). One new module, `rust/gate/crates/lane/src/runner/run/fixup.rs`, called from ONE arm of the runner, `flaky::red`, after a hooks-only red has had its re-run alone (T125) and before `Run::red` places, halves or ejects anything; `attribute.rs` gains `Red::one_pass` and `format` among `STEPS`; `rust/guard/shared/src/lane_log.rs` gains the batch state `Fixing` (`awaiting its fix-up`); `wake.rs` keeps the death line and the stall bound off such a batch and gives it a bound of its own; `log.rs` gains the events `fixup` and `fixed`; `rust/guard/shared/src/builder_queue/repairs.rs`'s copy of `STEPS` gains `format` (Decision D11). The rule in full is plan D6 step 2a, its wake D9's "The fix-up wake", its hold D5's amendment of 2026-11-28, its data `data-model.md` (the `fixup` entry, the `fixup` and `fixed` lines, the state, the ref's row). What it answers, read 2026-11-28 from `l7r-lane/lane.jsonl`: 29 gate runs had landed 15 changes, each placed red ejecting its change to a repair builder and a further gate of its own (the session's count, `request.md`). What the fix-up itself saves is NOT MEASURED: no fix-up builder has run and no tool can yet brief one; `dev/audits/lane-fixup.md` names the first audit (the first ten batches that ask one). Measured here, 2026-11-28: the tests of Done, measured, and one coverage run of each changed crate (`make crate-checks CRATE=rust/gate/crates/lane`: 173 passed, `cover clean on 1 crate(s)`; `make crate-checks CRATE=rust/guard/shared`: 662 passed, `cover clean on 1 crate(s)`, run before Decision D11's one-line change and its test, which the first tier then ran).

| the red attempt | before | now |
|---|---|---|
| every red a file with lines no test reaches, a crate's `lint` or a crate's `format`, each naming a change (one or several) | each placed change ejected to its own repair builder (`why` `red`, a pin), the rest run again; a red one line places on several changes halved; a `format` red no unit at all, so the batch halved | nothing ejected: the batch as carried kept at `refs/l7r/batch/<id>`, ONE `fixup` entry, one `fixup` line, ONE `owed` line, the batch open `awaiting its fix-up`; its builder's one commit on that ref is the next attempt; green, the batch lands whole |
| such reds beside a red of another kind, the record placing every red on one change each | every placed change ejected | the changes holding a red of another kind ejected as before; a change red only in one-pass reds stays, the rest runs again, and that run's red asks the fix-up |
| any red after the batch's one fix-up | placed ejects, unplaced halves | the same (FR-004: "a red the fix-up's gate repeats") |
| such reds beside another kind's placed on several changes or on none; a one-pass red on several changes beside another kind's on one; a one-pass red naming no change beside placed ones; any red inside a halving | halved, a change red only in a coverage gap ejected | STILL THE SAME, a known defect against FR-004 and not a decision: owed the rule of D6 step 2a, built by T165 in the same landing (Found and left) |
| a batch awaiting its fix-up, at `make lane-wait` | - | no death line, no `LANE_STALL_S` line; past `LANE_FIXUP_STALL_S` (3 hours, a GUESS) one line, once |

### T120 Approach (checklist part A)

1. **The goal, in the world.** A batch whose gate is red only in lines no test reaches, a lint or a format lands WHOLE after one fix-up builder's one commit and one more gate, however many of its changes the reds touch, with one coordinator wake for it; while it waits nothing joins it and nothing says it is dead or stalled.
2. **The constraints.** US4 and FR-004 as amended 2026-11-28 (the fix-up; what leaves the batch); FR-005 as amended (once for a red batch's fix-up; the stall bound's wake); FR-008 (nothing pushes ungated: the fix-up's attempt is a whole `make land`); D5 (the freeze), D6 (attribution, the halving, the tripwire by task), D8 (the log, an event a transition, states computed), D9 (the wake), D14 (done refs), D22 (the candidate ref's name).
3. **Where each comes from.** G: his words above, as FR-004 and US4 render them. R: plan D6 step 2 as first written, which left `format` out (Decision D3), and D22, which names `refs/l7r/batch/<id>`; O: the lane's log read 2026-11-28 (the Approach's figures); the plan and spec say nothing of the order where a batch is red in both kinds, of the wait's bound, or of where the batch is kept at the `origin` setting - those choices are this task's (Decisions D2, D5, D8).
4. **Do they describe the world here?** Yes for the red it answers: batch 461-6's attempt named `<file> cover-run` units placed on one change, which today's rule ejected (read 2026-11-28, the handoff and `dev/audits/lane-fixup.md`). Not yet for the fix-up itself: no fix-up builder has run. The tests' landing is a stand-in Makefile's, so the real `make land`'s first pass over a HEAD holding a commit no task of `T=` owns is NOT tested (Found and left, T155).
5. **The order.** After T101 (cross-feature batches), T107 (the stall bound) and T125 (the hooks re-run), all on main, each of which edits the runner. In ONE landing with T155, T156 and T165, never before them (the Approach). Before T135, T138 and T139, which wait on it.
6. **The exits.** Green: the tests of Done, measured green; every suite of Decision D12 shown red on a stub of the code it pins; the first tier green on both crates. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing, shared with T155, T156 and T165.
9. **Done, measured.** 2026-11-28: `make rust-test CRATE=rust/gate/crates/lane ONLY="fixup awaiting one_pass"` green (the crate's tests unchanged since its whole green run, whose result stands: 173 passed, the fix-up's 13 among them); `make builder-checks CRATE="rust/gate/crates/lane rust/guard/shared"` green (lane 173 passed, guard/shared 663 passed, lint and format clean on both, the audit register naming the new knob). The acceptance of US4 on a real batch (SC-003) is not measurable until T155 lands: the audit entry's first audit.
10. **Before moving a constant.** Two new, both labeled GUESS and in the knob table: `LANE_FIXUP_STALL_S` = 3 hours (nothing measured; `dev/audits/lane-fixup.md` sets it from the first fix-up builders' own times) and `fixup::NAMED` = 5 (a reading aid). `attribute::STEPS` gains `format` (Decision D3); `LANE_STALL_S`, `LANE_DEAD_GRACE_S` and `LANE_RETRY` are not moved.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A reader of the lane sees a batch land whole where its changes were ejected one by one, each to a repair builder, a pin and a gate of its own: a wrong outcome by FR-004 as amended, not a difference.

**Decisions.**

- D1: "placed" means a red names AT LEAST ONE change, so a red one line places on several changes asks the fix-up too rather than being halved. Label: the literal thing - US4, "however many of its changes the reds touch"; FR-004 calls such a red "placed on several".
- D2: A BATCH RED IN BOTH KINDS settles the other kind first, then asks the fix-up for what is left - and a change whose only reds are placed one-pass reds is never ejected (D6 step 2a's rule, FR-004's closed list). Label: the order is the easier route (the record is silent on it), at the cost of one more gate for such a batch; priced and not taken, asking the fix-up first (its builder would work on a tree still red in what it is not sent to fix). BUILT HERE: the case where the record places every red on one change each - the changes holding a red of another kind are ejected as before, a change red only in one-pass reds STAYS (the verdict narrowed in `fixup::owed`), the rest runs again and that run asks the fix-up. NOT BUILT HERE, and no decision to narrow FR-004: every other mixed red and every red inside a halving is still halved, which can eject a change red only in a coverage gap - a defect, Found and left, T165.
- D3: `format` IS READ AS A UNIT - a labeled DEVIATION from D6 step 2 as first written, which left it out of the Phase lines that name their crates. Why: FR-004 as amended names "a format" among the reds one pass fixes, and a red must be a unit placed on its crate's changes before it can be sent anywhere; left out, a batch red in a format alone had no unit, was placed on no change and was halved. Its cost outside the fix-up: a format red beside another kind's now places its crate's change where the batch was halved - fewer runs, and the right change, since the format check reads a crate's own files.
- D4: what one pass fixes is read from the red's KIND, not its unit's words: a crate's own red `cover-run` Phase line (a failed run: a failing test under coverage) ends in the same words as a file the cover step lists (`<file> cover-run`), and only the second is a gap one pass closes.
- D5: THE CANDIDATE REF at the `origin` setting is `refs/l7r/batch/<id>`, D22's name, written only when a batch asks its fix-up (the lane's tree's HEAD, the batch as carried) and deleted when the batch ends. Label: the easier route - one name, so the staged setting (D22, not built here) re-points it. A ref that cannot be written asks no fix-up: the red goes on by ejection, never a wait nothing could end.
- D6: THE WAIT IS A STATE READ FROM THE LOG, not a stopped runner: the run returns with the batch open and no `stopped` line. Why: a `stopped` batch is resumed, and gated again, by every later hand-in's `make lane-start`; a batch `awaiting its fix-up` is passed by at a start (`fixup::waits`, writing nothing) until its commit arrived.
- D7: THE NEXT ATTEMPT CARRIES AGAIN: the tree brought to `origin/main`, each change carried, then the fix-up's commit cherry-picked on top by `make carry COMMIT=` (one `fixed` line). Label: the easier route over setting the tree at the fix-up's commit - a main that moved meanwhile is met as every attempt meets it. The arrival test is literal: ONE commit whose first parent is the `fixup` line's `base` (`fixup::arrived`).
- D8: ONE FIX-UP A BATCH, counted from the log so a resumed batch counts it (asked today only outside a halving; inside one, T165). Label: the literal thing (FR-004: "eject only ... a red the fix-up's gate repeats"). The commit rides every later set of the batch (the rest after an ejection, a halving's sets), since the changes that stay still need their share of it; a carry of it that stops drops it for the rest of the batch.
- D9: THE ENTRY has `ejected: []` and no `eject` line. Why: today's queue reader offers an entry only once an `eject` line names it, so nothing briefs the fix-up as an ordinary `fix` before its brief kind exists (T155); and `repairs::file`'s dedup (same batch, same `ejected`) files it once across a kill.
- D10: THE WAIT'S BOUND is its own, longer one (`LANE_FIXUP_STALL_S`, 3 hours, a labeled GUESS with nothing behind it), not `LANE_STALL_S` and not none: the batch is waiting, not silent, so the 45-minute bound and the death line stay off it; but the fix-up's wake may be the last line the lane writes until a commit arrives, and every later hand-in waits behind the open batch. Its line is written under the stall bound's `why` (`stalled`), FR-005's stall wake, said once.
- D11: fixed here, the build half's handoff item 11: `l7r_shared::builder_queue::repairs`'s copy of the steps lacked `format`, so from the moment `attribute::STEPS` gained it an ordinary `fix` entry whose unit is `<crate> format` (a format red beside another kind's, its change ejected) would have been offered with no `CRATE=` in its command. The copy gains `format`, with a test line. Label: a defect this task would have caused, fixed where found (constitution XIV).
- D12: RED-FIRST, as run. The build half wrote its tests after its code and showed the runner's suite red by stubbing `fixup::owed` to return false (its handoff's figures, observed 2026-11-28, method: its run of the fix-up's suite on the stub and after: 13 tests, 6 failed and 7 passed on the stub - those pin what must NOT ask a fix-up and readings the stub does not touch - and 13 pass after). The three it did not run red were each shown red here, 2026-11-28, by a stub of the code they pin, then restored (`git diff --quiet` on each file): the two fix-up tests of `wake::tests` against `wake.rs` with the `Fixing` filters of `dead` and `stalled` removed and `awaiting` returning none, 2 failed; `attribute::tests::what_one_pass_fixes_is_a_file_no_test_reaches_a_lint_and_a_format` against `one_pass` returning false, 1 failed (one run, `make rust-test CRATE=rust/gate/crates/lane ONLY="wake::tests attribute::tests"`: 26 passed, 3 failed); `lane_log::tests::a_batch_s_state_is_read_from_its_lines_in_order` against `state_of` without its `fixup` arm, 1 failed of 8 (`left: Halving`, `right: Fixing`) - the handoff's "would not compile" holds for the variant removed, not for the arm; D11's new test, written first, 1 failed on the five-step list (`left: ["rust/y"]`) and passes on the six.

**Found and left?**

- The builder's road to the batch does not exist: no tool briefs a fix-up builder, the queue does not offer the `fixup` entry, no hand-in moves `refs/l7r/batch/<id>` or starts the runner after it (`wake::dead` is quiet for an awaiting batch even once the commit is there), the `owed` line names no command, `make lane` lists no fix-up entry as open, and the real `make land`'s first pass is untested over a HEAD holding a commit no task of `T=` owns. Visible effect, were T120 landed alone: a batch red only in coverage waits open until someone writes the ref by hand, every later hand-in behind it. Not fixed here: it is the work of other crates (task, guard/shared, land), a builder's own road and a new brief kind. Filed as T155; lands before T139, in the one landing with T120.
- A red only in the fix-up commit's OWN files (a lint in a test file it adds, a file it adds with lines no test reaches) is placed on no change - the commit is no change of the set - and is halved with the commit riding every half, so each change of the batch is ejected `red` and pinned for the fix-up's fault. Not fixed here: it needs the commit's delta read as the fix-up's own in the attribution and a drop-and-run-again in the runner, a change to the eject path of its own with its own red-first test. Filed as T156; lands before T139, and in the one landing of T120 and T155, never after it: the defect goes live with the fix-up path.
- A fix-up's carry that fails for the lane's tree's own reasons (a `make` that cannot start, the carry's refusal of a tree holding unfinished work) drops the fix-up for the rest of the batch (`Fix::top` reads only the exit code), and the ref's deletion at the batch's end then loses the builder's commit - where a change's carry so failing stops the runner with the batch open. Visible effect: a builder's fix lost to a tree fault, its batch's changes ejected one by one. Not fixed here: the same eject path as the item above, built and tested with it. Filed as T156; lands before T139, and in the one landing of T120 and T155, never after it: the defect goes live with the fix-up path.
- A ref moved to anything but ONE commit on the base (several commits, a rebased one, a merge whose first parent is not the base) reads as not arrived: the batch waits, and the three-hour line then says "none ... yet" though something is there - a wrong word to the coordinator. T155's hand-in writes only the one form, so this is a hand-moved ref's case. Not fixed here: the wait is a reader of the log alone and would have to read the ref, with its own test. Filed as T156; lands before T139, and in the one landing of T120 and T155, never after it: the defect goes live with the fix-up path.

- A change whose only reds are placed one-pass reds is still ejected by a halving in the mixed cases the build half left to step 3: another kind's red placed on several changes or on none beside one-pass reds; a one-pass red placed on several changes beside another kind's placed on one; a one-pass red naming no change beside placed ones; any red inside a halving before the batch has used its fix-up. Visible effect: such a change goes to a repair builder of its own with a pin, the per-change repair FR-004 as amended ends ("eject only a conflict, a red the fix-up's gate repeats, a placed red of another kind, or the change bisection finds"). Not fixed here: it is new runner and halving code (the bisection over the other kind's candidates alone, the fix-up asked once the halving ends), a builder's job with its own red-first tests, past a closing half. Filed as T165; lands before T139, and in the one landing of T120 and T155, never after it.
- Not a defect: `unserved` (a hand-in waiting with no runner) is quiet behind a batch awaiting its fix-up, as behind any open batch (pinned by the wake test). Cost: a hand-in behind such a batch is told nothing until the batch ends or its three-hour line. Chosen by the build half's builder under D5's freeze; the alternative, a line a hand-in held, is a wake FR-005 does not list.
- Not a defect: the staged setting's fix-up (the tree started at the candidate, a revert on the candidate and on staging) is not built: D22's, T138 and T139.

**Performance work?** yes in its aim - fewer gate runs and repair builders a landed batch - though its box carries no `[perf]` tag and nothing of the fix-up is measured yet (the Approach: the audit entry's first audit is its measurement). Not an engine-speed task: no answers to `docs/performance-checklist.md` are owed.

<!-- plan-archive: archived 2026-11-29 -->
### T121 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T121 Approach (checklist part A)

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
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


<!-- plan-archive: T122 to T122 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->


# 493-lane-builder-followups-4 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-21 -->
### T36 (make queue 37-46 s and make builder-next 76 s, measured 2026-12-16 at load ~36)

- **Approach**: profiled, then three read fixes and one CPU fix in `rust/guard/shared/src/builder_queue/`, each pinned by a
  test that counts the git starts (`crate::spawn::SPAWNED`). Measured 2026-12-17 by a git shim on PATH logging each call and by
  callgrind, this tree's `l7r-gate` run directly (`make builder-next` runs the shared tools build, `UNBUILT`).
  - BEFORE (old code, this tree's build): `make queue` 123.5 s and 119.7 s real (44-53 s user, load 59-84), 3,463 git starts,
    2,969 `git show` (36 s) and 460 `git cat-file --batch` (33 s), measured 2026-12-17 (`/usr/bin/time` and the git shim), and
    `make builder-next` (the shared tools build, old code: the recipe's `UNBUILT` runs it, not this tree's) 45.1-69.6 s real,
    31.8-39.4 s user, at load 22-28, measured 2026-12-17 (`/usr/bin/time`). The loads differ before and after, so user time
    is the like-for-like figure.
  - (1) `policy/run.rs` `confine`: each run-list name the ranking did not read open asked `mark`, which read its feature's
    tasks part by part (`git show` each) and its archive (two `cat-file`) afresh - 477's 23 parts 107 times, 485's 86 times. Now
    each listed feature is read once (`Listed`), through the ranking's reads (`Reads::spec`, `Reads::done`); `mark` itself,
    `make pool-run`'s, is unchanged. Red first: 33 git starts with 12 ticked names against 13 with 2.
  - (2) `facts.rs` `Reads::preload`: it read `tasks.md` and `plan.md` in one `cat-file` but none of their rolled-over parts
    (477 T330, 477 T329), so each part was a `git show` of its own - 187 of a `make builder-next`'s 307 starts. `preload_parts` runs
    each feature's whole-tasks and whole-plan readers over what is read, gathers the names they lack and reads them in one
    `cat-file` a round, until nothing is new (at most 4 rounds; a part a fifth layer names is still read as before, by `spec`).
    Red first: 21 starts with 8 parts against 15 with 2.
  - (3) `policy/closed.rs` `at_close`: its `git log -G'^**Status**:'` over the closed specs walked all 30,581 commits of
    `staging`, ~6 s whatever the features, measured 2026-12-17 (`time` over the logged command, and without `-G`). At `staged` each feature's boxes at its close are kept in
    `<common>/l7r-cache/at-close.json` under the feature directory's tree id at `staging` (`task_index::generations`, the task
    index's generation): a commit that changes the Status changes the directory, so a generation kept is a close unchanged; only
    moved features are walked. Red first: a second reading saved nothing (6 starts and 6) where it now saves the log and the
    close's read.
  - (4) `guards/set_down_hooks.rs` `waits`: the `lands before T<n>` regex ran over every other open box once a task (~200 in
    477, so ~40,000 `fancy_regex` scans): 3.7 of a `make queue`'s 6.9 billion instructions. A `contains("lands before ")` test
    first - the pattern is case-sensitive, so a line without those words cannot match. No behavior change; the existing
    lands-before tests hold it.
  - AFTER: `make queue` 3.03-3.61 s real (2.5-3.0 s user), `make builder-next` 3.54-3.99 s (8.55 s the first run, filling the
    close cache), a builder-next's git starts 74, measured 2026-12-17 (`/usr/bin/time`, three runs each at load 10-16, and the
    git shim).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| (1) run list's marks | `tests/run.rs` a_run_list_s_ticked_names_start_no_git_of_their_own, red 33 vs 13 | n/a | none | n/a |
| (2) parts preloaded | `tests/parts.rs` a_rolled_over_tasks_md_s_parts_start_no_git_of_their_own, red 21 vs 15 | n/a | none | n/a |
| (3) close kept | `tests/closed.rs` a_close_is_kept_until_its_feature_moves_on_staging, red 6 vs 6 | n/a | none | n/a |
| (4) lands-before prefilter | the existing `set_down_hooks` lands-before tests | n/a | none | n/a |

### T36 Approach (checklist part A)

1. **The goal, in the world.** `make queue` and `make builder-next`, asked on every scheduling decision and by the Stop hooks,
   answer in under 2 s, the task line's bar (CONVENTION: its own target).
2. **The constraints.** The same rankings and listings as before (no output change); the queue reads `staging` at
   `hand-in-base` `staged` (464 T144, 477 T154); a cache is content-addressed or read afresh (477 T356's task index).
3. **Where each comes from.** G: the task line (the 2 s bar, CONVENTION: its own target), O: the git shim's counts and
   callgrind, measured 2026-12-17 (a git shim on PATH, `valgrind --tool=callgrind`).
4. **Do they describe the world here?** Measured on the coordinator's tree's live specs and logs, this tree's build.
5. **The order.** The git starts first (69 of ~70 s of git time, measured 2026-12-17 (the git shim)), then the CPU.
6. **The exits.** Green: each under 2 s (CONVENTION: the task line's target), Red: what failed recorded and the task set down, a claim that it cannot be done ruled
   through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Not met: `make queue` 3.03-3.61 s real from 119.7-123.5 s (2.5-3.0 s user from 44.2-53.1 s), `make
   builder-next` 3.54-3.99 s real from 45.1-69.6 s (3.2-3.4 s user from 31.8-39.4 s, its before the shared tools build of
   the old code), measured 2026-12-17 (`/usr/bin/time`), the rest CPU, the whole of it filed as 494 T32 (below).
10. **Before moving a constant.** n/a (the 4-round bound of (2) is a bound on work, a part past it read as before).
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The session and the lane's runner waited 40-120 s on each scheduling decision, 3-4 s after, measured
    2026-12-17 (`/usr/bin/time`).

**Found and left?**
- `make queue` and `make builder-next` still take 3.0-4.0 s, the 2 s bar unmet, 5.3 billion instructions a builder-next, 1.65
  billion of them `lane_log::objects` parsing the 11.6 MB lane log about 12 times a run, its callers inlined past callgrind,
  measured 2026-12-17 (`/usr/bin/time`, `valgrind --tool=callgrind`).
  Not fixed here: the rest is CPU spread over the lane log's readers (runner_held, before_next, held_by_main, repairs::open_in,
  held_over, board_in) and, past them, allocation, copying, lossy UTF-8 reads, SipHash hashing and serde_json parses of the
  other logs, each its own profiling round past this task's git starts. Filed as 494 T32, which carries
  the WHOLE remaining gap for both commands to the 2 s bar (CONVENTION: the task line's target), the profile beyond the lane log named, a bar found unreachable
  ruled through `make arbiter-ask`; lands before none (no open task waits on it).

**Performance work?** Yes - a `[perf]` task: the builders' loop's scheduling commands faster. Not engine speed, so no
performance-checklist answers.

**Decided by a measurement?** No - the figures above are the task's own before and after; nothing adopted or declined.

<!-- plan-archive: 477 T643 to 477 T643 moved to plan-done.md, 2026-12-17 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-23 -->
### T08 (477 T540: the round arbiter's agent file names no road for a ruled hand-in, so a ruling can still say "commit by hand")

- **Approach**: a paragraph in `.claude/agents/round-arbiter.md`, under the PROCESS QUESTION (`ask:<subject>`) bullet, the trigger such a ruling comes under. No code changes: `RULED=` exists (477 T537, `rust/gate/crates/land_hand_in/src/hand_in/waived.rs`). The cause: `RULED=` reads the waiver from the ruling's own `what`, and the one agent that writes `what` was never told so, nor that the command exists.
  - **T08-D1, the road.** A hand-in `make builder-done` refused is still made by `make builder-done`, never by a commit by hand, because a hand commit skips every check the command asks. Where the refusal is of a file whose change was dropped because the base holds it already, the ruling is `continue` or `accept` (the two `waived.rs` takes) and its `what` says to run the command again with `RULED="<the trigger>"`.
  - **T08-D2, the `what` names each waived file by path, and no other file of the work.** `waived.rs`'s `names_file` holds every file of the work, outside `specs/`, whose whole path or tail of two components or more stands anywhere in `what`; a bare file name matches nothing. So a file mentioned only in passing would be waived too, and the paragraph says to name no other.
  - **T08-D3, no wider waiver.** `RULED=` waives a dropped change alone. For any other refusal the paragraph sends the ruling to the fix or the escape the refusal prints; it gives the arbiter no new power.
  - Other sites of the cause, observed 2026-12-23, method: `git grep` for `RULED=` and for arbiter lines speaking of a commit by hand, over `docs/process`, `scripts/container`, `.claude`, the Makefile and `rust`: the builder's side names the road already (`relocated.rs`'s not-verified reply, the Makefile's `builder-done` help). The agent file alone lacked it.
  - No rule of ROUND_ARBITER_RULES_AT_TRIPWIRE changes: its card's `asked_first` and `ruling_binds` stand as written.

### T08 Approach (checklist part A)

1. **The goal, in the world.** A ruling past a hand-in's refusal names a command that still runs every other check, so no ruled work reaches `staging` unchecked.
2. **The constraints.** What `waived.rs` accepts; the md-size bar, which the agent file stays under (17,064 bytes after the edit, observed 2026-12-23, method: `wc -c`); the arbiter judges the process and gains no power here.
3. **Where each comes from.** O: `ask:t515-hand-in`'s row in `arbiter.jsonl` (route (b), a commit by hand) and 477 T537's section; the code of `waived.rs`.
4. **Do they describe the world here?** Yes: `waived.rs` read 2026-12-23 at this tree's base.
5. **The order.** After 477 T537, landed; stands alone.
6. **The exits.** Green: `make builder-checks` over the changed file and the plan review CLEAR. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The agent file names `make builder-done` with `RULED=`, the two rulings that waive and how `what` names a file, each as `waived.rs` reads it.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The defect: `ask:t515-hand-in` sent finished work to a commit by hand (90f1884a89), which skipped the audit register's delta check, and lane-474 to lane-478 landed nothing (477 T537).

**Found and left?** none.

**Performance work?** no.

**Decided by a measurement?** no.

<!-- plan-archive: archived 2026-12-25 -->
### T34 (the GM, 2026-12-16 ~15:1xZ: "what actually is making it take that long?" - the reviews crate's tests about 8.1 min in every correctness-tier snapshot since 2026-12-12, check-2921's reviews 8.12 min of 12.0, observed 2026-12-16, method: the task line's check-N.log counts)

- **Approach**: FIRST timed each of the crate's 345 tests, observed 2026-12-16, method: the crate's test binary run with libtest's per-test times (`RUSTC_BOOTSTRAP=1 <binary> -Z unstable-options --format json --report-time`, from the crate's directory): 489.7 s whole, of it ONE test 480.7 s - `wait_reply::tests::a_resumed_agents_earlier_reply_is_owed_until_a_new_one_follows_it` (477 T390, 2026-12-12) - the next nine 5.02, 4.98, 4.10, 4.09, 4.06, 3.77, 3.75, 3.71, 3.65 s (`owed::tests::declared::*`, `owed::redrawn::tests::*`, `prereq::scoped`, `wait_reply::close_out_dry::a_resume_reruns_the_step_that_stopped`), each in parallel and none near the 60 s line. Not a serial lock: the slow test asks `cli`, which waits the real `WAIT` (160 s, 477 T407) before saying a reply is owed (exit 3), three times, once per owed stage: 3 x 160 = 480 s, observed 2026-12-16, method: wait_reply.rs read beside the per-test times. THEN the fix: the three owed stages ask `await_new_reply` with the same transcripts, the same PRIOR and a zero wait and step (as `await_reply`'s own tests at lines 108-141 already do), asserting exit 3 and no reply saved; the test's `cli` calls that return at once (exit 0, saved; exit 1, PRIOR unreadable; the no-PRIOR stale take) stay, so `cli`'s argument shape and its `Ok` mapping are still asked. No case lost: 345 tests before and after, observed 2026-12-16, method: the two runs' test result lines. Measured 2026-12-16 (the two make runs named here): `make rust-test CRATE=rust/gate/crates/reviews FRESH=1` before (finished in 481.94 s, measured 2026-12-16) and `make builder-checks CRATE="rust/gate/crates/reviews"` after (finished in 3.50 s, 345 passed).
- **Already built, this landing the tick alone**: the fix landed 2026-12-16 as 3b43170c4a under the task's old id, 477 T622, and is on develop and staging; the task then moved here with its box open. No code changes here. The test has since moved with its module to `rust/gate/crates/wait_reply`, its three owed stages still asked with a zero wait: that crate's 85 tests finished in 8.03 s, measured 2026-12-25 (`make rust-test CRATE=rust/gate/crates/wait_reply`, a loaded machine).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the slow test's owed stages | n/a: tooling, a test's wait | n/a | none | n/a |

### T34 Approach (checklist part A)

1. **The goal, in the world.** The reviews crate's tests back under their old time (about 0.15 min before 2026-12-12, observed 2026-12-16, method: the task line's check-N.log counts), every case kept, and the correctness tier's green run with them.
2. **The constraints.** The task line (keep every case, measure before and after, the 10 slowest reported first); 477 T390's resumed-agent cases; 477 T407's WAIT and STEP unchanged for real callers.
3. **Where each comes from.** G: the GM's question 2026-12-16; O: the per-test times above.
4. **Do they describe the world here?** Yes: timed in this tree on the crate's own binary, 2026-12-16.
5. **The order.** No dependency; the per-crate budget after it (493 T35).
6. **The exits.** Green: the crate under 0.15 min with 345 tests passing, measured 2026-12-16 (make builder-checks). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none: one test held 98% of the time, observed 2026-12-16, method: the per-test times above.
8. **The budget.** One landing.
9. **Done, measured.** 481.94 s before, 3.50 s after, 345 passed both, by the methods above, measured 2026-12-16 (the make runs of the Approach).
10. **Before moving a constant.** n/a: `WAIT` and `STEP` unchanged.
11. **Before fitting things into room.** n/a
12. **Before any fix.** Not a map defect: a test waited a real 480 s for an outcome it can ask with no wait (observed 2026-12-16, method: the per-test times); no reader of the map sees a difference.

**Found and left?**
- No tier compares a crate's test time with its past, so this 8-minute regression ran 4 days unseen (observed 2026-12-16, method: the task line's check-N.log 'finished in' counts). Not fixed here: a new report over the correctness tier's logs, the task line's THEN, beyond one test's fix. Filed as T35; lands before T52.

**Performance work?** yes - a `[perf]` task (451 FR-013): the correctness tier's green run loses about 8 minutes a snapshot, observed 2026-12-16, method: the task line's check-N.log counts.

**Decided by a measurement?** no

<!-- plan-archive: 477 T623 to 477 T623 moved to plan-done.md, 2026-12-17 (feature 375 FR-044) -->

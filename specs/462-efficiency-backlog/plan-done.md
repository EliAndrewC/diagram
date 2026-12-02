# 462-efficiency-backlog - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-11-28 -->
### T278 (451 T278's line: the cargo-variant sweep keeps 16 variants a crate and prunes only after 12 idle hours, and the clone's `cover-gate` held 44 GB where a fresh one is 2.65 GB, measured 2026-11-26 (`dev/measurements/2026-11-26/build-levers`); measured again 2026-11-27 after T325 and T515 had landed)

- **Approach**: a measurement, no code changed. The record is `dev/measurements/2026-11-27/t278-variants/results.md`, its scripts and tables beside it (`t278-count.py`, `t278-net.py`, `t278-live.py`, `t278-prune.py`, `t278-build.sh`, `t278-arms.sh`; `t278-count.tsv`, `t278-net.tsv`, `t278-runs.tsv`). Every read of a live cache was by `lstat` alone; every build ran on a copy in the session scratchpad, and the copies were deleted after.
  - **What was measured.** The variants per crate in all 27 `cover-*` directories, and what the sweep (`rust/guard/src/guards/scratch_sweep_hooks/sweep/cargo.rs`, `KEPT = 16`, `L7R_CACHE_IDLE_HOURS` = 12) would take at keep 16, 8, 4, 2 and 1, each at idle cutoffs of 12, 6, 1 and 0 h, gross and net of T515's 48 h prune, measured 2026-11-27 (`t278-count.py`, `t278-net.py`). Then the gate family's coverage build, a hand replica of `cover.rs`'s call (validated: 0 units compiled, 80 fresh, 0.5 s after the warm-up), on a copy of `diagram-backlog-t270/cover-gate` warmed to HEAD, with the rule applied at keep 16, 4 and 2: a warm whole-family build, a warm `-p l7r_gate_claims` alone, and the whole family after a one-line edit of `rust/gate/crates/registry/src/lib.rs`, measured 2026-11-27 (`t278-arms.sh`). Units compiled is the figure to go by: wall time moved from 124 to 202 s across arms that compiled the same 27 units, with the machine at load 14 to 57 on 22 cores, measured 2026-11-27 (`t278-runs.tsv`).
  - **Today, the rule as it stands takes almost nothing.** Keep 16 at 12 h takes 0.02 GB, all of it in the clone's `cover-gate` (17.27 GB, 1,349 entries, largest group 17), and 0.00 GB in every other directory, measured 2026-11-27 (`t278-count.py`). T515's prune did the work: the clone's `cover-gate` went from 44 GB to 17.3 GB, measured 2026-11-26 and 2026-11-27 (`build-levers`, `t278-count.py`).
  - **The levers priced**, measured 2026-11-27 (`t278-net.py`, `t278-arms.sh`):

    | lever | GB taken, all 27 `cover-*` | net of T515 | of which the clone's `cover-gate` | time lost |
    |---|---|---|---|---|
    | keep 16 → 8 | 3.11 | 0.78 | 0.78 | 0 (no live entry within 4 of the cut) |
    | keep 16 → 4 | 11.52 | 5.69 | 3.78 | 0 measured (0 units warm; the same 27 after the edit as at keep 16), but no margin: keep 3 takes a live entry |
    | keep 16 → 2 | 26.40 | 16.68 | 6.48 | 62 units, 297.9 s on the next warm build, and 14 units, 41.9 s on a second `-p` selection, measured 2026-11-27 (`t278-runs.tsv`) |
    | idle 12 h → 0 h, at keep 16 | 0.02 | 0.02 | 0.02 | 0, measured 2026-11-27 (`t278-net.tsv`) |

    The net is an upper bound: `t278-net.py` leaves out T515's newest-of-kind keep.
  - **Why keep 4 has no margin.** `variant_of` groups a crate's library, its build-script compile and its build-script run under one name, so a crate with a build script has 3 live entries in `.fingerprint`, and two `-p` selections that resolve an outside crate differently add a fourth. Keep 3 already takes `.fingerprint/serde_json-864f8b427ec4b3cb`, a live build-script run unit, measured 2026-11-27 (`t278-prune.py ... 3 12 --live`).
  - **The idle cutoff is no lever.** At every keep the take at 12, 6, 1 and 0 h is the same to the hundredth of a GB in every directory, measured 2026-11-27 (`t278-count.tsv`'s `take_k*_h*` columns): the entries past rank 16 are all older than 12 h, so the cutoff never decides what goes and frees 0 GB.
  - **The decision: no lever is adopted here.** Keep 16 stays. Keep 2 loses time, so the GM's rule (time saved outranks disk, 462 T301's restatement of 2026-11-26) rules it out. The idle cutoff frees 0 GB, measured 2026-11-27 (`t278-count.tsv`). Keep 4 lost no time, but only by luck of today's groups: one more live unit in a group (a fourth `-p` resolution, a second build script) and it evicts a live entry. Keep 8 is safe with 4 of margin but frees only 0.78 GB net, measured 2026-11-27 (`t278-net.tsv`). Adopting either changes `cargo.rs` and its suite, which a measurement does not do. Filed as T556: adopt keep 4 only with the group split by unit kind (library, build-script compile, build-script run, as T515's newest-of-kind does), else keep 8.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| no code changed: a measurement, its record and scripts in `dev/measurements/2026-11-27/t278-variants/` | n/a: nothing fixed | n/a: tooling | none | n/a |

### T321 (451 T104's and T304's builders each held the machine at a load of 240 to 400 for over an hour by hand on 2026-11-26, slowing two batch gates and failing a third suite; a reproduction under load had no bounded tool)

- **Approach**: a new command, `make under-load CMD="<command>" COPIES=<n> LOOPS=<n> MAX_MINUTES=<m> [BURNERS=<n>]`, running `l7r-gate rust under-load` (`rust/gate/crates/rustc/src/rustc/under_load.rs` and `under_load/warden.rs`). Built by the task's build half (its handoff, `T321-build.md`); this section is the closing half's.
  - **What it runs.** COPIES copies of CMD at once (`sh -c CMD`, each told `L7R_UNDER_LOAD_COPY` and `_LOOP`, its output to `c<copy>-l<loop>.log`), each LOOPS times one after another, beside BURNERS pure busy loops (default 0). Both kinds of load are offered because the task line names copies, loops and burners, and the hand runs of 2026-11-27 were 10 and 30 concurrent copies of the test itself (461 T58's "6x10" is COPIES=10 LOOPS=6). Label: the easier route, the record silent (tooling).
  - **The bound, two layers.** The caller re-runs its own program as a WARDEN in a process group of its own, its stdin a pipe the caller holds and never writes. The warden spawns a SENTINEL first (`sh -c 'sleep "$0"; kill -s KILL 0'` for the bound plus twice GRACE_S) in a new group G, which every burner and copy then joins; the warden stays outside G. The warden polls every 0.5 s (a GUESS knob) - the 1-minute load, every copy done, the caller's pipe at EOF, the deadline - and at the end shuts a gate (no loop starts after it), sends TERM to G, waits up to GRACE_S (10 s, a GUESS knob) and sends KILL to G, reaping the burners and the sentinel last so G's id is never reused while it can be signalled. The warden alone would not survive a SIGKILL; the sentinel alone gives no early stop and no Phase line. A per-run `timeout` was rejected: `/usr/bin/timeout` here is uutils 0.8.0, and it leaves the group anyway.
  - **What it prints and books.** Red (exit not 0, not cut), cut (exit not 0 with the gate shut, counted apart) and green; up to 10 red logs named; the load at start, peak and end with ISO times; why it ended; the logs' directory (`$TMPDIR/l7r-under-load-<stamp>-<pid>/`, green logs removed). Exit 1 where any run was red. ONE Phase line (`phase.rs` `wrote_with`: `src: rust`, `step: under-load`, make target `under-load`, fields `cmd copies loops burners max_minutes runs red cut load_start load_peak load_end ended group logs`). `columns::category()` gives it no category and `ran::kind()` counts it as no unit-test run, so it adds no false test count; its minutes go to `tests` by a new row of the guard's BUCKETS table (`make under-load`), and the inner `make rust-test` calls' own `build` and `test` lines book as ever. `cli` dispatches it ahead of the run lock, as the pre-warm is, so the copies' own `make rust-test` runs are the same run and overlap rather than queue. Rejected: reusing `(rust, test)` (a false unit-test count) and `src: quick` (a false source).
  - **Caps** (GUESS knobs, `dev/audits/under-load.md`): MAX_MINUTES at most 60 (MAX_MINUTES_CAP), COPIES + BURNERS at most 3 a core (PER_CORE, a GUESS knob, so 66 on this 22-core machine), GRACE_S 10 s (a GUESS knob), so every process of a run is gone by MAX_MINUTES plus 20 s (twice GRACE_S, a GUESS knob).
  - **Moved, unchanged.** `event_log_hooks.rs` stood at 1,000 lines and the BUCKETS row took it to 1,002, past the file-size bar (constitution X clause 13), so the category table (`BUCKETS`, its doc and `bucket_of`, 177 lines) moved to `event_log_hooks/buckets.rs`, re-exported, every old path resolving, observed 2026-11-27, method: the hand-in's first pass refusing the file at 1,002 lines and `wc -l` after the move (826).
  - **The brief's clause.** "Runs ALONE in its batch" was already in `scripts/container/builder-brief.md` (`LOAD=1`; 451 T321; feature 460); nothing rebuilt, and the Makefile help says it again.
  - **Measured 2026-11-27, pool tree `diagram-backlog-t269`, 22 cores.** A real run (`make under-load CMD='make rust-test CRATE=rust/gate/crates/rustc ONLY="rustc::tests::under_load::the_words"' COPIES=2 LOOPS=2 BURNERS=1 MAX_MINUTES=1`): 4 of 4 green in 3.0 s, its four inner `test` Phase lines under make target `under-load` overlapping in pairs, and one `under-load` line. The caller's group SIGKILLed mid-run: the load group of 10 processes empty 0.7 s later, `ended: the caller went away`, 3 runs, 3 cut, measured 2026-11-27 (`setsid make under-load CMD='sleep 60' COPIES=3 LOOPS=2 BURNERS=2 MAX_MINUTES=2`, then `kill -KILL -- -<pgid>`). The warden SIGKILLed with the caller: the group empty 25.9 s after the kills - the sentinel at 6 s plus 2 x 10 s, measured 2026-11-27 (MAX_MINUTES=0.1, `kill -KILL <warden>` and the caller's group).
  - **Red-first**, measured 2026-11-27 (each mutation alone, `make rust-test ONLY=rustc::tests::under_load`, 10 tests): no sentinel kill 9 passed 1 failed; no caller watch 9/1; no TERM 9/1; no KILL 8/2; gate never shut 7/3; the warden in the caller's group 9/1; after, 10 of 10.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the command `make under-load` (`under_load.rs`, `warden.rs`, `phase.rs`, `rustc.rs`, the Makefile) | n/a: a new command, each part pinned by the six red-first mutations above | n/a: tooling | none | n/a |
| the BUCKETS row and the table's move to `buckets.rs` | n/a: a booking, pinned by the guard crate's own tests | n/a: tooling | none | n/a |

### T371 (lever B of 451 T365, `dev/measurements/2026-11-26/tmp-clutter/t365-results.md`: TempDir's sweep lists the whole temp directory)

- **Approach**: `l7r_shared::tempdir::TempDir::new` makes its directory under `<temp dir>/l7r-tmp/` (the new `SUBDIR`) and its
  once-a-process sweep (`sweep_dead`, T370) lists that subdirectory alone (`rust/guard/shared/src/tempdir.rs`). The two runners'
  leak checks, which fail on anything a run leaves in its own `TMPDIR`, pass over an empty `l7r-tmp` and name what is inside one
  as `l7r-tmp/<name>` (`rust/gate/crates/rustc/src/rustc/run.rs`'s `leak_checked`, `tests/hooks/hookrun.sh`'s LEAK line). By T365:
  one listing of `/tmp` 14 to 16 ms (5,443 entries, 21.9 MB directory file), of a directory that never grew 0.06 ms + 0.41 ms each
  1,000 entries, measured 2026-11-26 (a 300-call loop of the real helper, T365's `t365-loop-new.txt`), and the leak pin listed `/tmp`
  once a crate run, 21.6 ms, measured 2026-11-26 (an `LD_PRELOAD` shim counting `opendir` of the temp directory,
  `t365-shim-rust-test.txt`). After: see the performance checklist's item 5.
- **Built here, found beside it**: `tree::command_head` no longer cuts a walk target's `head` at 120 characters. The cut hid a long
  command's end from two guards: `builder_pool_hooks` read no `worktree remove` behind a `git -C <path> ` of 106 characters,
  observed 2026-11-27, method: the failing test's message, its prefix counted with `wc -c`; and `parked::shell_hits` read a
  `git mv`'s destination from `segment`, also cut at 120. Both tests failed once the fixtures' paths grew by `l7r-tmp/`; the parked
  reader now reads `head`, and the context-cap band's message cuts its own copy at 120 as before. A guard now refuses a long command
  it already refused short - no new rule, the same rule at any length.
  One test only measured its fixture's path: `builder_brief::tests::each_kind_s_block_opens_with_its_marker_and_stays_short` counted
  a block naming the fixture's tree, 2,024 characters against its 2,000 cap, observed 2026-11-27, method: the test's failing
  message (`{n}`) in a `FRESH=1` run of `rust/gate/crates/task`; it now counts the block with the fixture's directory read as
  `/diagram/.clones`. Not a defect: the block's length moved only with the fixture's path, which is about 91 characters to a pool
  tree's 37 (`/diagram/.clones/diagram-backlog-t269`), observed 2026-11-27, method: both counted with `wc -c`; the command's code that
  writes a real brief is unchanged.
- **The leak checks pass over an empty `l7r-tmp` only**: every test process that makes a `TempDir` now leaves that one empty
  directory in its run's `TMPDIR`, by design (it is never removed, `SUBDIR`'s comment says why); a run that leaves anything inside
  it still fails, named `l7r-tmp/<name>` (pinned by the leak pin test's `l7r-tmp/l7r-leak-3`). It goes with the run's directory.
- **How it leaves T377, T378 and T379** (their lines in tasks.md): T377's says "the alternative to T371, build one of the two", so
  with this landed it is for the session to withdraw; T378's says "withdraw it when T371 or T377 lands"; T379's says "withdraw it
  when T371 and T372 land", so it stays open while T372 (the hook suites' glob, untouched here) is. This task withdraws none.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the subdirectory and its sweep | `tempdir::tests::its_directories_and_its_sweep_stay_in_one_subdirectory` | n/a (no engine) | none | none |
| the leak pin over it | `rustc::tests::what_a_crate_s_tests_leave_in_their_tmpdir_fails_it_by_name_and_goes` | n/a | none | none |
| the head uncut | `tree::tests::the_walk_judges_a_python_program_run_from_stdin` | n/a | none | none |

### T533 (451 T517's backlog: the landing session's scratchpad held 17.86 GB of 451 tasks landed before T517, observed 2026-11-27, method: `du -s` against `tasks-done.md`)

- **Approach**: a one-off take by hand, no code. The landing session is the coordinating session itself (`CLAUDE_CODE_SESSION_ID=c6fd72d1-ab6c-4736-b723-0697a1f5ca51`, the only scratchpad under `/tmp/claude-1000` past 100K, observed 2026-11-27, method: `du -sb` and `ls | wc -l` of the scratchpad and `measure.py`), so the session ruled that its brief's ban on that scratchpad gives way for this take, done from a computed list rather than a new sweep mode: `--scratch-sweep landed` has no dry form and also takes `/tmp/t<N>`, the clones' `.git/t<N>` and the start marks, and the rule's own fix is T550.
- **The list**: an entry of the scratchpad whose name is `t` then a whole number N (`t51` is never `t515`'s, `leftovers::number`), N ticked `[x]` in 451's `tasks-done.md`.
- **Excluded**: N held by another feature's open start (`open_elsewhere` as built, re-run over the clone's `task-starts.jsonl` and `specs/*/tasks.md`, the numbers 6, 11, 12, 27, 34, 36, 42, 55, 106, 127, 158, in 49 entries, observed 2026-11-27, method: `du -sb` and `ls | wc -l` of the scratchpad and `measure.py`), an entry a live process holds (`/proc/*/cwd` and `fd`, 4 entries, observed 2026-11-27, method: `du -sb` and `ls | wc -l` of the scratchpad and `measure.py`), one holding a registered worktree (none), 451's open numbers (`t537`, 44 entries of 0.37 GB, observed 2026-11-27, method: `du -sb` and `ls | wc -l` of the scratchpad and `measure.py`), the 101 numbers 451 ticks as `Withdrawn: moved to 462` (observed 2026-11-27, method: `du -sb` and `ls | wc -l` of the scratchpad and `measure.py`), every task number of 461 or 462 open or ticked, and every entry without a `t<N>` prefix (597 entries of 2.52 GB, `m14` among them, observed 2026-11-27, method: `du -sb` and `ls | wc -l` of the scratchpad and `measure.py`).
- **Removed** with `rm -rf` over the list, and no guard refused. The list, the wrong removals and the script are `dev/measurements/2026-11-27/t533-scratchpad-take/` (`take.txt`, bytes and name a line, `wrongly-taken.txt`, `measure.py`).
- **Measured**: before 17,965,240,831 bytes in 4,177 entries, after 3,354,947,305 bytes in 1,260 entries, taken 2,917 entries of about 14.61 GB (`t373` 3.50 GB, `t388` 2.99 GB, `t386-bench` 0.99 GB, `t457-clone` 0.91 GB and `t419` 0.77 GB the largest), observed 2026-11-27, method: `du -sb` and `ls | wc -l` of the scratchpad and `measure.py`, just before and after.
- **The 144 wrong removals**: the 461 and 462 numbers were read from the `/diagram` mirror's `tasks.md`, which is behind the session clone's, the mirror's 461 holding no T50-T70 where the clone's lists them open. So 144 entries of 1,385,388 bytes of 461 T50, T53, T54, T56, T58 (22 entries), T59, T60, T61, T62 (68 entries, its `t62-load-*` series and `t62-section.md`), T65, T67, T68 and T69 were taken with 451's same numbers (observed 2026-11-27, method: `du -sb` and `ls | wc -l` of the scratchpad and `measure.py`, `wrongly-taken.txt`). Harmless, the session confirmed: each of those tasks was already handed in and carried, its section, records and tests committed, and no builder was working one. Read from the clone, the list would have held 2,773 entries (observed 2026-11-27, method: `du -sb` and `ls | wc -l` of the scratchpad and `measure.py`). The lesson is T550's: another feature's task numbers are read from the clone that lands, never the mirror.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the landed `t<N>` entries of feature 451 in the session's scratchpad taken once, the exclusions above kept | n/a: a one-off take, no code, before and after measured 2026-11-27 (`du -sb`) | n/a: no code | none | n/a |

### T545 (moved here from 462 FR-004's 451 T537 by the round arbiter's accept, ask:451-T537-plan-review-json, 2026-11-27: 451's plan-review.json stood at 5,074,158 bytes, its live entries a small part, and the tools read it whole every call; observed 2026-11-27, method: `ls -la` of the feature directory)

- **Approach**: `make archive-split` (`l7r-gate plan split`, now `plan/split.rs`) cuts the record after plan-done.md and tasks-done.md are folded: the flat `plan-review.json` keeps its own format and its LIVE entries only, and each closed task's entries go to JSON parts under `archive/plan-review/` beside T537's, named in `archive/index.json` (`parts` and `tasks` under `plan-review.json`) and in `archive/INDEX.md`.
  - **What is live** (decided here): every key but the three maps kept; `blocks` of a block key plan.md holds (`plan_text::blocks`); `tasks` of a task with a section in plan.md or an open box in tasks.md; `block_reviews` rounds naming a live block or a live task. Each closed entry is grouped under its task (a tasks entry by its key, a block by its heading's leading task, a round by its first `tasks` id, else its first block's), groups packed in id order into parts of at most `archive::BOUND` (64 KiB, T537's GUESS knob), a group larger than it alone in its part; each part names every task it holds, its rounds' too. The parts are written before the flat file is rewritten (the plan crate's `pretty`, so the next `plan-verdict` does not reformat it): a failure between leaves an entry in both places, never in neither.
  - **The readers, checked first** (observed 2026-11-27, method: `grep -rn plan-review.json` over `rust/`, each hit read): the writers (`record.rs`, `slim`), the plan gate (`status.rs`, `task.rs`'s `push_held` at HEAD through `judge_held`), `plan-delta`'s bundle, the review-round guard (`review_round_hooks.rs`, its streaming reader), `task_withdraw.rs`, `accept_scope` and the arbiter bundle's `plan_rounds` read live tasks or the latest rounds - the flat file, unchanged. Two read a CLOSED task's verdict and are repointed to `archive::review(read, task)` (the parts the index names for that task, then the flat record): `inside.rs` `built_inside` for a host archived in plan-done.md, and the ledger's `rows.rs` `in_the_record` where the live record has no entry for the task. `left.rs` reads tasks.md, not the record. `feature_report/sources.rs`'s `plan_blocks` reads every committed version of the flat file through `git log -p`, so the split loses it no version. Name-keyed skips extended to the parts: `research_pointers::exempt` and `stale_terms::skipped`.
  - **The merge driver** (`merge.rs`): a map entry the split removed, unchanged on the other side from the base, already stays removed (`whole`); the `block_reviews` rows did not - a pre-split tree carried as OURS kept every base row (pinned red: `a_pre_split_side_resurrects_no_archived_entry`, 1 of 1 failing on the old `rows`). Fixed here: a base row the other side dropped is dropped, as a map entry is. The carry's usual direction (the clone ours, the builder's pre-split tree theirs) was already safe.
  - **The real split of 451** (observed 2026-11-27, method: `make archive-split F=451` in this tree, then the parts and the flat record joined in Python against a copy taken before): the flat record 5,074,158 -> 129,646 bytes, 12 of 788 blocks, 0 of 323 tasks and 15 of 588 rounds live (451 is closed, so the task line's 36/8/42 of before its close no longer hold); 88 parts, every one at most 65,536 bytes but T243's own group (70,116 bytes, alone in its part); parts plus flat equal the original's `blocks` and `tasks` maps key for key and its rounds as a multiset, no entry in two places.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the review's cut, its reader, the two readers repointed, the rows merge, the real split of 451 | n/a: tooling, no map drawn | n/a | none | n/a |

### T278 Approach (checklist part A)

1. **The goal, in the world.** The `cover-*` build directories hold no variant a later coverage build cannot reuse, and the sweep never evicts one a later build would rebuild; the session knows, from measurement, which keep and which idle cutoff do that.
2. **The constraints.** The GM's rule that time saved outranks disk and that nothing a later run would reuse is evicted (462 T301's restatement, 2026-11-26); the task line's order to adopt what loses no time; no live process or live cache touched, every build on a copy; T325 (one feature set per family) and T515 (the stale prune, `L7R_CACHE_STALE_HOURS`) landed first, so the measurement sees the variants that are left after them.
3. **Where each comes from.** G: the GM's words of 2026-11-26 on the disk work, restated in 462 T301's task line and held verbatim in `specs/451-time-retro-and-efficiency/request.md`: time saved outranks disk usage. O: `dev/measurements/2026-11-26/build-levers` (the clone's `cover-gate` that filed the task, measured 2026-11-26 there) and this record, `dev/measurements/2026-11-27/t278-variants/results.md`.
4. **Do they describe the world here?** Yes: the copy used for the builds matched its original's counts row for row, and the hand replica of the gate's coverage call compiled 0 units with 80 fresh after the warm-up, measured 2026-11-27 (`t278-count.py`, `t278-build.sh`).
5. **The order.** After T325 and T515 (both landed 2026-11-26/27, which change how many variants are live); before T556 (the keep change, filed here) and T558 (462 T301's part 2, what else no later run can reuse), which read this record.
6. **The exits.** Green: each lever priced in GB freed and units recompiled, measured 2026-11-27 (`t278-net.tsv`, `t278-runs.tsv`), and a lever adopted only if it lost nothing with margin. Keep 8 qualified (0 units lost, 4 of margin), but adopting it, or keep 4 with the group split, changes `cargo.rs` and its suite, which a measurement does not do, so the adoption is T556's. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing, of this section, the record and its scripts, and T556's line.
9. **Done, measured.** Keep 16 → 8, 4, 2 and the idle cutoff 12 → 0 h each priced at 0.78, 5.69, 16.68 and 0.02 GB net of T515, losing 0, 0 (no margin), 62 units and 297.9 s, and 0 units, measured 2026-11-27 (`t278-net.py`, `t278-arms.sh`).
10. **Before moving a constant.** No constant is moved here: `KEPT` stays 16 and `L7R_CACHE_IDLE_HOURS` 12. Moving `KEPT` is T556's, with the margin this record measured.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing is fixed here, and nothing a reader would see changes: no map moves, and the sweep is left as it is. The one finding with a cost - `variant_of` grouping three unit kinds under one name, so a smaller keep evicts a live build-script unit - is a defect only once the keep is lowered, and it is T556's.

**Found and left?**
- `variant_of` in `rust/guard/src/guards/scratch_sweep_hooks/sweep/cargo.rs` groups a crate's library, build-script compile and build-script run under one name, so at keep 3 the sweep takes a live entry (`.fingerprint/serde_json-864f8b427ec4b3cb`) and at keep 2 the next warm build of the gate family compiles 62 units in 297.9 s, measured 2026-11-27 (`t278-prune.py --live`, `t278-arms.sh`); visible effect: today none at keep 16, but it caps the keep the sweep can safely use at 4 with no margin, holding 5.69 GB net of T515 in place, measured 2026-11-27 (`t278-net.py`). Not fixed here: a measurement changes no source, and the fix (split the group by unit kind, then keep 4; else keep 8) is a change to `cargo.rs` and its suite. Filed as T556; lands before T558.

**Performance work?** no: disk work, ordered by the GM's order for 462 (T549); rebuild time was measured only to make sure no lever costs a later build any time.

### T321 Approach (checklist part A)

1. **The goal, in the world.** A builder that must reproduce a failure under load runs one command that loads the machine as asked and is gone by its bound whatever the builder does - killed, timed out at its context cap or forgotten - and the load's minutes appear in `make task-time`.
2. **The constraints.** The task line (COPIES, LOOPS, MAX_MINUTES, burners, the red count, the load and its start and end, a Phase line, the brief's ALONE clause); the builder-brief's `LOAD=1` rule (451 T321, feature 460); the file-size bar (constitution X clause 13); a guard file edited through `make guard-edit`.
3. **Where each comes from.** G: none beyond the task line as filed. O: the hand loads of 2026-11-26 (240 to 400 for over an hour, 451 T104, T304) and of 2026-11-27 (30 copies on 22 cores, a load of 38 to 86), and the build half's measurements above.
4. **Do they describe the world here?** Yes: the three runs above were made in a pool tree on this machine, a real `make rust-test` among them, measured 2026-11-27 (the runs above).
5. **The order.** After 451 T321's brief clause (landed); before any builder next loads the machine by hand.
6. **The exits.** Green: the module's tests green, the first tier over the build half's crates green, and `l7r-gate.sh rust cover` over `rustc` and `guard/shared` naming no line, each measured at the closing half (`make builder-checks`, the cover run). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The killed-caller run's group empty 0.7 s after the kill and the killed-warden run's 25.9 s after (inside its bound plus 20 s), measured 2026-11-27 (above); the coverage run naming no line.
10. **Before moving a constant.** n/a: MAX_MINUTES_CAP, PER_CORE and GRACE_S are new GUESS knobs, recorded in `dev/audits/under-load.md`.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing is fixed: a new command. No map changes; a builder's load run is bounded where it was not.

**Found and left?**
- A CMD that starts its own process group (`setsid`, `timeout`, a cargo the pre-warm starts) leaves G, and only its own parent ends it; visible effect: such a process can outlive the bound. Not a defect (constitution XIV): an accepted limitation of the design, not filed: a `/proc` sweep by an environment mark was priced and not built, and the checks' own cargo calls stay in the group (`dev/audits/under-load.md`, the module doc; the build half's choice).
- A kill at the bound can cut a rustc mid-write (`prewarm.rs`: 29 of 54); visible effect: one stale link on the next build, which `stale.rs` heals once. Not a defect (constitution XIV): an accepted cost, not filed, the help saying build first.

**Performance work?** no: the task is not a `[perf]` task; it bounds a reproduction's load so that batch gates beside it are not slowed, and makes no step faster itself.


### T371 Approach (checklist part A)

1. **The goal, in the world.** No `TempDir` listing reads `/tmp`'s top level: a process's one sweep reads only the helper's own
   subdirectory, which holds only live and dead helper directories.
2. **The constraints.** The coordinating session's brief for this task: measure before and after on a copy or a fixture, never
   deleting outside one - this deletes nothing anywhere new; the leak pins (449 T101) keep failing a run that leaves anything but
   the two known directories (the shared one, and `l7r-tmp` while empty), by name; the sweep's three-hour and dead-pid rule (the GM
   2026-11-11) unchanged.
3. **Where each comes from.** O: T365's measurement (above). G: 462's request.md (the disk tasks first); the before-and-after on a fixture is the brief's.
   R: none - tooling, no research page.
4. **Do they describe the world here?** Yes: `/tmp` held 5,434 top-level entries, measured 2026-11-27 (`ls -A /tmp | wc -l` at 17:43 EST).
5. **The order.** After T370 (once a process, landed); before T377/T378 (withdrawn by it) and independent of T372.
6. **The exits.** Green: the subdirectory test, the leak pin test and the head pin green, and the shim's count of `/tmp` listings
   by the leak pin at 0. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The shim over `make rust-test CRATE=rust/gate/crates/task FRESH=1`: `l7r-rust`'s listings of `/tmp` 1 before
   (T365) and 0 after.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No map changes. The `head` cut is a defect by its outcome: a pool tree removable by hand, and a parked stage
   movable into the phases unrefused, by any command longer than 120 characters.

**Found and left?**
- `tree::command_head` cut every walk target's `head` at 120 characters, so `builder_pool_hooks` and `parked::shell_hits` passed a
  long command they refuse at a short length: fixed here, pinned by the tree test above. observed 2026-11-27, method: `grep -rn
  "\.head\b\|\.segment\b"` over `rust/` for every reader of a target's cut text - `gm_tree_hooks`, `gate_write_hooks` and
  `make_only_hooks` read the program at its start, which no cut reached; `verdict.rs`, `gate_write_hooks` and `make_only_hooks`
  show or key by `segment`, unchanged; `readme_hooks` handles the cut on purpose (its `SEGMENT_KEPT`); `builder_pool_hooks` (the
  verb after `git -C <path>`) and `parked` (the last word) were the two that read past it.
- The helper-form leftovers already at `/tmp`'s top level are no longer swept by any `TempDir`: one, an empty directory
  (`l7r-guard-sweep-sweep-p2301309-0`), observed 2026-11-27, method: `ls -A /tmp` filtered to the helper's `l7r-<tag>-p<pid>-<seq>`
  form. Not a defect: nothing a reader sees and no finding broken, so not filed; T374's wider `/tmp` rule takes it if the GM rules for it.

**Performance work?** Yes (a `[perf]` task, 451 FR-013: the checks' and the builders' loop). Not an engine-speed task.

### T371 Performance checklist (docs/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** The one `read_dir` of the temp directory a process's first `TempDir::new` makes (T365, section 1).
2. **Removes work, or only moves it?** Removes it: the listing reads a small directory in place of `/tmp`'s 21.9 MB directory
   file, measured 2026-11-26 (T365, `ls -ld /tmp`).
3. **What do you expect it to save, and why?** By T365's estimate about 40 s a day at the leak pin (2,483 crate runs, one listing
   each) and at most 7 s at `make static`'s self-tests, 14 to 16 ms a listing down to about 0.1 ms, measured 2026-11-26 (T365's
   event-log count and timing loop, `t365-events-totals.txt`, `t365-loop-new.txt`).
4. **How does the work grow with the settlement?** n/a; the listing grows with the subdirectory's live entries, not with `/tmp`'s.
5. **What did the before and after show, and under what conditions?** BEFORE: `l7r-rust` listed `/tmp` once, 5,445 entries read, 21.6
   ms, measured 2026-11-26 (T365's shim over `make rust-test CRATE=rust/gate/crates/task`). AFTER: `l7r-rust` listed `/tmp` 0 times,
   and `/tmp/l7r-tmp` once, 3 entries read, 0.015 ms, with `/tmp` at 5,425 top-level entries and load 4.6 to 5.0, measured 2026-11-27
   (T365's `t365-shim.c` built to the scratchpad, two `FRESH=1` runs of the same crate, the shim watching `/tmp`, then `/tmp/l7r-tmp`).
   Counted listings of `/tmp` a crate run: 1 to 0, measured 2026-11-27 (the same two runs). Nothing was deleted outside a fixture.
6. **Did any map move, and does it still keep the research?** No map is drawn by this code.


### T533 Approach (checklist part A)

1. **The goal, in the world.** The coordinating session's scratchpad no longer holds the landed 451 tasks' scratch worlds that no landing ever took; nothing an open task or a live process uses goes.
2. **The constraints.** T533's line and T517's rule (whole numbers, `open_elsewhere`, live holds, worktrees); the session's ruling of 2026-11-27 (461 and 462 numbers, moved numbers, 451's open ones and unprefixed entries excluded; by hand from a computed list; no new sweep mode).
3. **Where each comes from.** G: the GM's order of 2026-11-27 putting 462's disk tasks first (request.md); R: 451 T517's section, `sweep/leftovers.rs`; O: the measurements above.
4. **Do they describe the world here?** Yes: the real scratchpad listed and sized, the session id read in the shell, the real starts file and task files read, measured 2026-11-27 (`du -sb`, `measure.py`). But the mirror's `tasks.md` of feature 461 was stale, measured 2026-11-27 (`grep` of its task lines against the clone's), the cause of the wrong removals above.
5. **The order.** After 451 T517 (landed); beside T550, which fixes the rule.
6. **The exits.** Green: the take measured before and after. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** 14.61 GB in 2,917 entries taken, 3.35 GB in 1,260 entries left, observed 2026-11-27, method: `du -sb` and `ls | wc -l` of the scratchpad and `measure.py`.
10. **Before moving a constant.** n/a: no constant or knob.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing on a map; the host's disk has the taken bytes free (observed 2026-11-27, method: `du -sb` and `ls | wc -l` of the scratchpad and `measure.py`).

**Found and left?**
- The landed-scratchpad rule matches by number alone, so an open or moved task of another feature with no live start loses its scratch when 451's same number lands (observed 2026-11-27, method: the rule's matching re-run read only, `measure.py`: 247 entries of 0.46 GB of moved-to-462 numbers). Not fixed here: a rule change with its red-first test, outside a one-off take. Filed as T550; lands before T301.

**Performance work?** no


### T545 Approach (checklist part A)

1. **The goal, in the world.** A session that opens 451's plan-review.json meets its live entries (129,646 bytes, observed 2026-11-27, method: `ls -la` after the split), and a closed task's verdict is one part away through `index.json`; every tool reads what it read before.
2. **The constraints.** 462 FR-004 and SC-002; T545's line; T537's layout (`archive.rs`, the index, the note); the record's writers, merge driver and gate unchanged in format.
3. **Where each comes from.** G: the GM's words of 2026-11-27 (462 request.md); R: the round arbiter's accept, ask:451-T537-plan-review-json; O: the readers' census and the real split above.
4. **Do they describe the world here?** Yes: measured on 451's own record in this tree, 2026-11-27 (the split, then the join against the copy).
5. **The order.** After 462 T548 (the real split of plan-done.md and tasks-done.md); inside the same `make archive-split` run as T555, after its plan.md move, so the live blocks are the closed plan.md's.
6. **The exits.** Green: the new tests green, `make builder-checks` green over the six changed crates, the join equal. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The flat record 129,646 bytes (observed 2026-11-27, method: `ls -la` after the split), parts plus flat equal to the original, `built_inside` and `in_the_record` answering from a part (their tests).
10. **Before moving a constant.** n/a: `BOUND` is T537's, unmoved.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing a map shows. The rows merge: a carry from a pre-split tree would have brought back archived rounds, which the review-round guard counts.

**Found and left?**
- Fixed here: the rows merge kept a base row one side dropped (above), observed 2026-11-27, method: the new test over both orders of the two sides.

**Performance work?** yes: it bounds what a reader of 451's review record reads (5,074,158 to 129,646 bytes flat, observed 2026-11-27, method: `ls -la` after the split), which the GM tied to builders' context use; no engine-speed work.

<!-- plan-archive: archived 2026-11-28 -->
### T555 (observed 2026-11-27, method: `ls -la` of specs/451-time-retro-and-efficiency/ after 462 T548: report.md 1,496,878 bytes and plan.md 267,986 stood whole past the 64 KiB part the split keeps)

- **Approach**: `make archive-split` cuts the report too (`archive::report`, new), and first moves a CLOSED feature's finished plan.md sections to plan-done.md, so the fold takes them.
  - **Why plan.md held sections** (observed 2026-11-27, method: `make plan-archive F=451` on a copy, 0 moved, then each remaining section's heading and `l7r-gate plan decided` read): 19 tasks' sections stood, every task ticked. Two causes. (1) 18 of them carry `part B (2026-11-27T07:20Z ... 09:53Z)` blocks, appended by the red-gate tripwire's arbiter rulings to every task of that batch after the task's review and never reviewed, so the archive's test (`task_current` at plan.md, or `section_clear` of the whole section) found no current CLEAR and the archive moves only a CLEAR section (13 of them say so at `l7r-gate plan decided`; five pass it by its other route, `owed_for`). (2) T18's heading, `### T18 (FR-011: T="T1,T2" read as one task ...)`, named T1 and T2 as its example: the archive took every id a heading names (`TASK_ID`), and T1 and T2 are no ticked tasks, so the section never moved - a defect, fixed here: a heading's tasks are its leading ids (`plan_text::leading_tasks`), every named id only for a heading that opens with none (375's `### Wave 1 (T01)`). Measured: with the fix alone, `make plan-archive F=451` on a copy moved T18 and nothing else (observed 2026-11-27, method: a copy of HEAD's 451 directory in a fresh repository).
  - **The closed move** (decided here): where tasks.md holds no open box and a task is ticked, `make archive-split` - and it alone - moves every section whose tasks are all ticked, its verdict unasked (`task::archive(dir, when, closed)`): no review reads a closed feature's section again. The tick's archive keeps its CLEAR rule, so a feature's last tick never archives an unreviewed section.
  - **The report's cut** (decided here): `report.md` is cut at its `## ` sections; a section past `INLINE` (16 KiB, a GUESS knob: 451's ran 83 to 24,344 bytes but for its tables) moves to `report/NN-<slug>-K.md` parts, each at most `BOUND`, cut between table rows - every table of the section (451's critical path holds eight), a part opening with the section's heading and, inside a table, its header and separator; a task's rows (the first cell) stay together up to half of `BOUND`, longer runs (451's decision-log skeleton held runs of 120 KB) cut between rows. `report.md` becomes the index: its title, a marker line, a note opening "Load this file when:" with its WHY, the small sections inline and each moved one's heading with its parts, bytes and row range. `make feature-report WRITE=1` writes through the same `report::write`, split only where the feature has `archive/` (as T537's fold), so an unsplit feature's report is as before and the close's check (`closing.rs`, `report.md` stands) holds.
  - **The real split of 451** (observed 2026-11-27, method: `make archive-split F=451` in this tree, its outputs compared with copies taken before): plan.md 267,986 -> 28,573 bytes (19 sections moved, T18 T312 T313 T341 T364 T365 T369 T373 T403 T404 T406 T409 T413 T419 T420 T424 T425 T427 T428); `make plan-section F=451` of those 19 printed every line it printed before (0 missing), now from plan-done.md, where each task's earlier-archived sections print beside them (253,729 -> 314,480 bytes); report.md 1,496,878 -> 27,636 bytes and 29 parts, the largest 65,435 bytes, every table row of the original in a part.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the closed move and the heading-ids fix, the report's cut and its writer, the real split of 451 | n/a: tooling, no map drawn | n/a | none | n/a |

### T555 Approach (checklist part A)

1. **The goal, in the world.** 451's report.md and plan.md open at under 30 KB each, a reader sent to one part by an index, and no finished section left in a closed plan.md.
2. **The constraints.** 462 FR-004 and SC-002; T555's line; T537's layout and `BOUND`; the close's check that `report.md` stands.
3. **Where each comes from.** G: the GM's words of 2026-11-27 (462 request.md); O: the plan-archive run on a copy and the report's sections measured, 2026-11-27.
4. **Do they describe the world here?** Yes: measured 2026-11-27 (`make archive-split F=451` on 451's own files in this tree, the split above).
5. **The order.** After 462 T548; in one `make archive-split` run before T545's review cut.
6. **The exits.** Green: the new tests green (the heading test and the closed split red on the old code, 2 of 3 failing), `make builder-checks` green, the real split's figures above. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** plan.md 28,573 and report.md 27,636 bytes, every report part at most 65,536, nothing lost (observed 2026-11-27, method: `ls -la` after the split and the joins above).
10. **Before moving a constant.** n/a: `INLINE` is new, a GUESS knob.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing a map shows. The heading-ids defect kept a finished section in plan.md, where `make plan-delta` and every plan reader read it (observed 2026-11-27, method: the 19 remaining sections' headings read against `TASK_ID` and `leading_tasks`, T18 the one instance).

**Found and left?**
- Fixed here: the archive's heading ids (cause 2 above), observed 2026-11-27, method: each of the 19 remaining sections' headings read against `TASK_ID` and `leading_tasks`; T18 the only heading naming ids it does not lead with.

**Performance work?** yes: it bounds what a reader of 451's report and plan reads (1,496,878 to 27,636 and 267,986 to 28,573 bytes, observed 2026-11-27, method: `ls -la` after the split); no engine-speed work.


<!-- plan-archive: archived 2026-11-28 -->
### T543 (make plan-delta read 451's plan-done.md eleven times a call and plan-review.json twice: 451 T536's read counter, dev/measurements/2026-11-27/t536-record-readers/results.md)

- **Approach**: every reader on `plan delta`'s path reads through one module, `rust/gate/crates/plan/src/plan/once.rs`: inside
  `once::held`, which the `plan delta` arm of `plan.rs` alone enters, a file is read from disk once and served from memory after, and
  the review record is parsed once (`once::record`); outside it each read goes to disk as before, so decide, tick and record, which
  write the records between their reads, see no change. Routed: `plan_delta`'s plan.md, `status::delta_keys` (plan.md, the record,
  plan-done, tasks.md, tasks-done) and the earlier-text check's plan-done (`status.rs`, the eleven-fold read: one a changed block),
  `lint.rs` (`tasks_without_approach`, `findings`' request.md), `lint/deferral.rs` (`boxes`), `lint/task_line.rs`, and `bundle.rs`'s
  `read`, `plans_of` and `review_of` (its `cited` and `section` children read through `bundle::read`). The archive's own reader
  (`l7r_shared::speckit::archive::text`, T545's tree) is untouched: `once` hands it a caching reader closure.
  FOUND MEASURING, and the wall time's larger part (observed 2026-11-28, method: the read shim and spawn logger on the copy): each `History::block` looked the clone's common git directory up again,
  `git rev-parse --path-format=absolute --git-common-dir`, 413 processes in one `plan delta 451`; a History now looks it up once
  (`history.rs`, `git_dir`). Measured 2026-11-28 on a `git clone --shared` copy of this tree (451 split under `archive/`, 461 flat;
  method: T536's `LD_PRELOAD` read shim, an `LD_PRELOAD` `posix_spawn` logger, 7 interleaved runs a side, load average 11 to 23):

| `plan delta` | plan-done | plan-review.json | plan.md | tasks-done | index.json | processes | wall median | label |
|---|---|---|---|---|---|---|---|---|
| 451 before | 40,579,308 (11x) | 10,148,316 (2x) | 1,339,930 (5x) | 1,823,772 (3x) | 801,879 (13x) | 422 | 2,644 ms | observed 2026-11-28, method: the read shim and spawn logger on the copy |
| 451 after | 3,689,028 (1x) | 5,074,158 (1x) | 267,986 (1x) | 1,823,772 (3x) | 123,366 (2x) | 11 | 1,802 ms | observed 2026-11-28, method: the read shim and spawn logger on the copy |
| 461 before | 2,248,496 (8x) | 853,370 (2x) | 705,585 (5x) | 284,060 (5x) | - | 24 | 1,263 ms | observed 2026-11-28, method: the read shim and spawn logger on the copy |
| 461 after | 281,062 (1x) | 426,685 (1x) | 141,117 (1x) | 170,436 (3x) | - | 11 | 1,207 ms | observed 2026-11-28, method: the read shim and spawn logger on the copy |

  Through `once` every file is now read once (the trace of its disk reads, one line a path); the repeats left (observed 2026-11-28, method: the read shim and spawn logger on the copy) are the spec lint's
  beside it (`rust/gate/src/lib.rs` `linted_plan`, the checks crate: tasks-done and tasks.md twice more, 451's spec.md 16 times) -
  outside this crate, filed as T560 with the claims hint's 0.6 s. Unchanged (observed 2026-11-28, method: the read shim and spawn logger on the copy), checked on the same copy: stdout, exit code and every
  file of the bundle (`diff -r`, 8 files) for 451 and 461, the "no block owed" reply of 449 and 450, the no-directory refusal, and a
  lint refusal (a made-up GM quote added to 461's plan.md).
  RED FIRST: `once/tests.rs` `plan_delta_reads_each_file_once_flat_and_split` with the readers routed and nothing held failed with
  tasks.md 7, request.md 6, tasks-done.md 6, plan.md 5, plan-done.md 3, archive/index.json 3, plan-review.json 2 reads (flat case);
  held, 1 each, flat and split. `history/tests.rs` `a_history_looks_its_git_directory_up_once`: 6 lookups for five blocks before, 1 after.

### T543 Approach (checklist part A)

1. **The goal, in the world.** `make plan-delta` reads each record once a call and starts no process a block, so a builder's plan
   review is dispatched sooner (9.2 s median over 142 real calls, observed 2026-11-27, method: the event logs' PostToolUse ms, T536).
2. **The constraints.** 462 FR-004 (the record readers); every block, verdict and bundle the command writes stays the same; T545 owns
   the archive code and plan-review.json's split, so the shared archive reader is not edited.
3. **Where each comes from.** O: T536's measurement; O: this task's copy runs (the table above); G: the brief's "every block, verdict
   and bundle it writes must stay the same".
4. **Do they describe the world here?** measured 2026-11-28 (the read shim on a copy) on today's tree (451 split by T548) and on 461's current plan, the live feature.
5. **The order.** After 462 T548 (the split it measures on); before or beside T545 (plan-review.json's split: its reader of the record
   in this crate becomes `once::record`'s one line).
6. **The exits.** Green: the two red-first tests pass and the shim shows one read of each record through the plan crate. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** The table above (observed 2026-11-28, method: the read shim and spawn logger on the copy): 451 2,644 -> 1,802 ms, plan-done 11x -> 1x, plan-review.json 2x -> 1x, 422 -> 11 processes.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** nothing a reader sees differently: the bundle and reply are byte for byte the same; the command is faster.

**Found and left?**
- The 413 `git rev-parse` processes of a `plan delta 451` call, observed 2026-11-28, method: the spawn logger over one call, every
  process listed (about 0.8 s of its 2.6 s, the wall medians before and after): fixed here (`history.rs`).
- The claims hint (`triage_hint` -> `claims triage-owed`, 0.6 s a call, observed 2026-11-28, method: the command timed alone, n=3) and the spec lint's repeated reads beside plan-delta (451's
  spec.md 16 times, tasks-done three): Not fixed here: outside the plan crate (the claims and checks crates), not plan-delta's own
  read path. Filed as T560; lands before T547 (decide's repeats, whose call runs the same lint and hint).

**Performance work?** yes - a `[perf]` task (451 FR-013): it makes the gate's `make plan-delta` faster; not an engine-speed task.


<!-- plan-archive: archived 2026-11-28 -->
### T550 (T533's one-off take: the landed-scratchpad rule matches a `t<N>` entry by number alone and protects only another feature's open START, observed 2026-11-27, method: the rule's matching re-run read only over the session scratchpad, 462 T533's `measure.py`)

- **Approach**: `sweep/leftovers.rs`'s `open_elsewhere` now holds a number while ANY other feature has an OPEN box of it (`- [ ] T50`, an older feature's `- [ ] **T007**`, at any indent; `open_box`) in its `tasks.md` or `tasks-done.md`, started or not, read from `specs/` beside the git directory holding `task-starts.jsonl` - `make land` passes the landing clone's `git rev-parse --git-common-dir`, so the clone that lands, never the `/diagram` mirror (T533's cause: the mirror's 461 `tasks.md` lacked T50-T69). A start of another feature whose `tasks.md` cannot be read still holds its number (T517's conservative branch, kept); a start whose task is open is now held by its box. A feature is matched by its leading number, so `F=462` and `462-efficiency-backlog` are one. Name, signature, `why` strings and callers unchanged (`sweep.rs`'s doc line restated).
- **Which, and why - by number, open boxes only**: an entry's contents and owner do not name its feature: a builder's scratch is named `t<N>-` (451 T271) with no feature and every entry has the one uid. The pool log's take/release windows DO attribute some: the scratchpad's `t22-*` (00:11-00:25Z on 11-28, `ls` shows the container's EST) fall inside 461 T22's window (00:02-00:26Z), observed 2026-11-27, method: `stat` of the scratchpad's entries against `grep` of `.git/builder-pool.log` (the T550 plan review's note caught the zone). But not all: the coordinating session's own `t<N>-` scratch falls in no window, nor does any entry from before the pool's log began (2026-11-26), an mtime is a last write and not a creation, and two features' same number can run at once. So keying by window is a second mechanism over the log, with its own misattribution to price, not this fix: by number here, the window lever filed as T553. The brief's "open or ticked" was priced and not taken: over the clone's specs (28 features with an open box), holding ticked boxes too would hold all 70 of 461's numbers and 94 of 462's 113, the take all but gone (T517's growth back), while open boxes only hold 184 of 451's 537, 56 of 461's 70 and 14 of 462's 113, observed 2026-11-27, method: `scratchpad/t550-measure2.py` over `specs/*/tasks*.md` (5,975 of 7,287 box lines carry a plain id; the bold-id form of features before 130 parsed too; the rest are id-less boxes such as `GM review`). A ticked box needs no hold: its own landing took its scratch since T517. Each case the brief names is covered: an unstarted open task of another feature is held by its box; a `Withdrawn: moved to 462` line is ticked and holds nothing itself, but the moved task keeps its id open in 462 (462 tasks.md's preamble), so it is held at every other feature's landing and taken at 462's own; a builder's `t<N>-` scratch of another feature is held while that task is open. Chosen by the T550 builder; cost: a landed number another feature holds open keeps its scratch until that box closes or the session ends.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| another feature's open box holds its number, started or not, an old bold id too; a ticked box or a moved-to-us line does not; by number or full name | red first: `every_open_number_of_another_feature_holds_whether_started_or_not` (`sweep/leftovers/tests.rs`; 1 failed, 5 passed on the old code: `left: [] right: [7, 22, 50]`) | n/a: tooling | none | n/a |
| T517's rows kept: a start open elsewhere held, ticked not, an unstarted start with no open box (its fixture's T172) not, unreadable held | `another_feature_s_start_holds_the_number_while_its_task_is_open_whatever_its_age` unchanged and green; `disk/tests.rs`'s landing test green | n/a: tooling | none | n/a |

### T550 Approach (checklist part A)

1. **The goal, in the world.** A landing takes its own tasks' scratch in the session's scratchpad and never another feature's work in flight, whether that task was started, never started or moved under the same number.
2. **The constraints.** T550's line (key to the feature or exclude another feature's open and moved numbers, started or not; read the landing clone, never the mirror); T517's rule (whole numbers, live holds, worktrees, the unreadable branch); T533's lesson.
3. **Where each comes from.** R: T517's and T533's sections, 462 `tasks.md`'s preamble (moved boxes keep their 451 ids); O: the measurements above.
4. **Do they describe the world here?** Yes: the clone's real specs counted (`t550-measure2.py`), the Makefile's `--scratch-sweep landed` call read (the clone's `--git-common-dir`), the pool log and scratchpad read, 2026-11-27.
5. **The order.** After T517 and T533 (landed); before T301 (it edits `sweep/tmp.rs`; no overlap); T553 after it.
6. **The exits.** Green: the red-first test green, `make builder-checks CRATE=rust/guard` (637 passed) and `tests/hooks/test-disk-floor.sh` (16 passed). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The take's held numbers on the clone's specs: 451 184 of 537, 461 56 of 70, 462 14 of 113, observed 2026-11-27, method: `scratchpad/t550-measure2.py`.
10. **Before moving a constant.** n/a: no constant or knob.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing on a map; another feature's open work is no longer deleted at a landing of the same number.

**Found and left?**
- A scratch entry carries no feature, so an entry whose number another feature holds open is kept past its own landing (461: 56 of 70 numbers), observed 2026-11-27, method: `scratchpad/t550-measure2.py`. Not fixed here: naming scratch by feature changes `make builder-brief`'s block and every builder's habit, a mechanism of its own. Filed as T553; lands before T301 (no dependency either way).

**Performance work?** no


<!-- plan-archive: archived 2026-11-28 -->
### T562 (the GM's host freezes and IO pressure stood high at 2026-11-28T04:38Z with four pool trees and the lane busy, as T562's line records: measure who writes and price the levers)

- **Approach**: a MEASUREMENT; no source file changes. The record is `dev/measurements/2026-11-28/t562-io-contention/results.md`,
  its window 04:44:28Z-05:09:37Z at load about 30, measured 2026-11-28 (uptime at the window's start). Its method: per-process
  `/proc/<pid>/io` every 0.5 s, D-state wait channels every 0.2 s, the jbd2, diskstats and cgroup series every 5 s and a
  `find -newermt` census, measured 2026-11-28 (`t562-sampler.py`, `t562-dstate.py`). The levers were A/B'd ABAB on a `git archive`
  copy or this builder's own tree.
  - The disk wrote 32.1 GB and read 30.8 GB in 25 minutes, 97% of the reads page-cache refaults under the 10 GiB cap, measured 2026-11-28 (diskstats, cgroup memory.stat deltas).
  - rustc writes at least 51% of the bytes and `incremental/` holds 78% of the bytes still present, measured 2026-11-28 (`t562-leaves.py`, `census-summary.txt`).
  - All 1,951 journal commits were forced, none by the timer, and the journal's moving-average commit time reached 1,975 ms, measured 2026-11-28 (jbd2 info deltas).
  - Journal waits are 45% of the IO-wait time and git in the tests' fixture TMPDIRs 67% of it while writing 0.06 GB, measured 2026-11-28 (`t562-dstate.py` by wait channel and cwd).
  - Who requests most forced commits is not measured, measured 2026-11-28 (no tracefs, ptrace refused): the fixtures are one source (a 40-fixture loop forced 26-32 commits by default against 2-3 with `core.fsync=none`, measured 2026-11-28 (`t562-git-fsync-ab.sh`)), and the commit rate barely followed them (6.4 against 10.1 a 5 s slice without and with fixture git sampled, measured 2026-11-28 (`samples.json`)).
  - Lever A, git `core.fsync=none` for the tests: the shared suite's tests 9.3 s to 4.2 s mean at load 23-25, measured 2026-11-28 (`t562-suite-ab.sh`, two rounds, noisy), no change below load 14, measured 2026-11-28 (the same) - filed as T563 for a trial at load.
  - Lever B, a tmpfs for the tests' TMPDIRs (peak 17.6 MB live, measured 2026-11-28 (`t562-tmpdu.sh`)), and lever G, a larger memory cap: host-level, for the GM.
  - Lever C, the GM's question, a tmpfs for cargo's small files: 0.14 GB live across every target, measured 2026-11-28 (`du`), so it fits, and those files took 3.7 MB and 2,256 of the 20,042 files written in the window, measured 2026-11-28 (`census-summary.txt`); a cold 96 s cargo build of the phases and guard crates, which writes those files, forced 0.42 commits a second against 0.57 in the minute before and after it, measured 2026-11-28 (`t562-cargo-commits.sh`, `cargo-commits2.tsv`), so moving them would remove no forced commit; its time saved is unmeasured (a mount, which the brief leaves to the GM) and expected small: listed for the GM beside B and G as his question's answer, not recommended.
  - Lever D, a tmpfs for incremental: 118 GB live, measured 2026-11-28 (`du`), so it does not fit: rejected.
  - Lever E, `CARGO_INCREMENTAL=0` for coverage: 0.2 GB less a cold build and 13-22 s more a warm rebuild, measured 2026-11-28 (`t562-incr-ab.sh`): rejected.
  - Lever F, batched appends: under 0.5% of the bytes, measured 2026-11-28 (`census-summary.txt`): rejected.
  - **The attribution's limit**, observed 2026-11-28, method: a shell's `/proc/self/io` before and after a 20 MiB `dd` child:
    the counters include reaped children, so the per-kind figures are LEAVES (processes with no child seen), a lower bound -
    16.4 of the cgroup's 29.6 GB written; the bytes by path come from the file census instead.
  - **What could not be measured here**: the fsync callers by name (no tracefs, `perf_event_paranoid` 4, ptrace refused) and
    per-process IO delay (`task_delayacct` off): the record gives the GM the host-side `perf trace` and `bpftrace` commands.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the five things measured and written up; levers A/B'd on scratch copies and this builder's own tree | n/a: a measurement, no source changed | n/a: tooling | none | n/a |

### T562 Approach (checklist part A)

1. **The goal, in the world.** The session and the GM know who writes to the disk, what the IO stall costs the builders, and which lever buys back the most time, with the host-level ones named for the GM.
2. **The constraints.** T562's line; the brief's limits (no source change, no mount, sysctl or anything outside the repository, no lever measured on the clone's or the lane's live caches, at most 4 copies at once); the GM's measure of 2026-11-28, *"if looking into it speeds up your overnight work then it might be helpful"* (request.md), time saved, and his question of the same day on a tmpfs for cargo's much-written files (request.md, 2026-11-28).
3. **Where each comes from.** G: the GM's two messages of 2026-11-28, relayed in the brief. R: `rust/guard/shared/src/tempdir.rs` (the tests' TMPDIR root honors `TMPDIR`), `rust/Cargo.toml`'s profiles, `scripts/gates/l7r-gate.sh`, T520's record. O: the window's samples and the A/Bs above.
4. **Do they describe the world here?** Yes: the window was 25 minutes of the real overnight work at load about 30, read from `/proc` and the cgroup, measured 2026-11-28 (`t562-sampler.py`, uptime). The A/Bs ran real gate commands on a `git archive` copy of HEAD or this tree.
5. **The order.** After T520 (the cache's working set). Before T563, whose trial sits on lever A's figures.
6. **The exits.** Green: the record with the five things and every lever priced. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** Three probes were redone. The first attribution subtracted a reaped child's window share where its parent takes the child's whole lifetime, putting 26 GB on claude, measured 2026-11-28 (`t562-analyze.py`), and the leaves are the fix. The first coverage A/B's "cold" removed `cover-*` under a `CARGO_TARGET_DIR` override that the cover build uses directly, so its cold row is the prime run. The lever A/Bs after the window ran at load 6-29, measured 2026-11-28 (each `.tsv` row's load column), mostly below the window's IO pressure, so lever A's wall figures are a signal for T563's trial, not its price.
8. **The budget.** One landing.
9. **Done, measured.** `results.md`'s tables answer (1)-(5), observed 2026-11-28, method: the scripts named beside each.
10. **Before moving a constant.** n/a: no constant moved.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing on a map; no defect is fixed in a measurement. The lever found is filed below.

**Found and left?**
- The tests' fixture git repos run with git's default fsync, which can force journal commits every writer on the partition waits on (a 40-fixture loop forced 26-32 commits by default against 2-3 with `core.fsync=none`), and git in `/tmp/l7r-tmp` is 67% of the container's IO-wait time, observed 2026-11-28, method: `t562-dstate.py`'s wait channels by cwd and `t562-git-fsync-ab.sh`; whether the fixtures are the main requester of the forced commits is not measured (no tracing); not a defect (constitution XIV): slower tests, no wrong outcome - a speed lever, filed as T563 for its trial at load.

**Performance work?** yes, a `[perf]` measurement (451 FR-013): it measures where the builders' time goes to IO and prices the levers. It is no engine-speed task, so the checklist below is answered for the record only.

### T562 Performance checklist (docs/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** IO waits: journal waits 45%, page or buffer waits 39%, a full device queue 13% of the D-state time, measured 2026-11-28 (`t562-dstate.py`), and the test phases ran at the highest IO pressure (`builder-checks test` 34.3%, `land suite` 30.7% mean), measured 2026-11-28 (`phases.txt`).
2. **Removes work, or only moves it?** Lever A removes work (fsyncs nobody needs on throwaway repos); the tmpfs levers move it, and only lever B's fits.
3. **What do you expect it to save, and why?** Lever A: up to about 12 phase-minutes per 25-minute busy window if fixture-heavy suites halve under pressure as shared did, measured 2026-11-28 (`phases.txt`: the test phases' 1,442 s - land suite 1,077, builder-checks test 210, hooks-test 155 - halved), an upper bound that T563's trial prices.
4. **How does the work grow with the settlement?** n/a: not engine work.
5. **What did the before and after show, and under what conditions?** `suite-ab.tsv`, `git-fsync-ab.tsv`, `incr-ab*.tsv`, each row with its load.
6. **Did any map move, and does it still keep the research?** n/a: no source changed.


<!-- plan-archive: archived 2026-11-28 -->
### T146 (the guard launcher's tool-profile build and `make rust-test`'s dev-profile test builds failed their links on stale incremental units, `rust-lld: undefined hidden symbol` - l7r_shared's units under l7r-rust twice on 2026-11-22, l7r_gate_archive's lib test on 2026-11-19 - with no heal reaching either; filed from 451 beside T142's launcher heal)

- **Approach**: no new code: both halves were built after this task was filed, and this section records what heals each and why the two are not one code.
  - **`make rust-test`'s test builds: healed by `stale.rs` (451 T336, landed 2026-11-26).** Every test build `rust-test` asks reaches `stale::built`: the binary key's build (`kept.rs`'s `binary_key`, `--message-format=json`, its link error in its JSON) leaves `verdict.built` false when it fails, so `answer`'s loop asks `stepped`, whose `--no-run` build is `stale::built` with `phase::JSON` (`json-render-diagnostics`: rustc's diagnostics rendered on stderr, where `healed` reads them), for `test` and `test-counters` alike; observed 2026-11-27, method: read `rustc.rs` `answer` and `stepped`, `kept.rs` `binary_key` and its caller, `phase.rs` `JSON`. Cost: a mixed session's first red build is asked once more before the heal (the binary key's, then `stepped`'s), one failing link of seconds.
  - **The guard launcher's build: healed by `scripts/hooks/l7r-guard.sh` itself (451 T449, landed 2026-11-27).** On a link failure it drops tool/deps, tool/.fingerprint and tool/incremental of `l7r_guard` and `l7r_shared` - every path crate the guard builds on (`rust/guard/Cargo.toml` names `l7r_shared` alone) - under cargo's lock, rebuilds once inside its ceiling, and says so; once a source change (`guard.healed`). Its drop is wider than `stale.rs`'s (the rlibs too) on T449's own measurement: a bad rlib with a fresh fingerprint, healed only once deps and fingerprints were set aside.
  - **Why not one healing code** (the brief: "one healing code, reached from each - or say why one cannot"). The heal in Rust is `stale::healed_under`, reached from both builds the gate's tool runs (this task and T206). The launchers cannot reach it: `l7r-guard.sh` and `l7r-gate.sh` (451 T142) each build the binary that would hold it, in the tool profile whose `l7r_shared` is what fails to link, so the healer would be broken by what it heals; and the guard's hooks must not wait on the gate's tool, which the launcher would have to build first (`check guard-deps` keeps the two apart). A guard-binary subcommand on the last good binary was priced: a new command and a guard edit, a builder of its own, for a rule each launcher already holds - not taken, not filed: no wrong outcome is left (constitution XIV).
  - **The record**: `stale.rs`'s header (it said the guard's launcher and the coverage build "do not yet"; now it names the one heal, the builds reaching it and why the launchers heal apart).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| a red test build of `make rust-test` on `undefined hidden symbol` drops the named crates' sessions and fingerprints and builds once more | pinned by `a_link_on_a_mixed_session_drops_the_named_crates_sessions_and_builds_once_more` (451 T336) | n/a: tooling | none | n/a |
| the guard launcher's link failure drops the state of `l7r_guard` and `l7r_shared`, rebuilds once, and is stamped failed only when the rebuild fails too | pinned by `tests/hooks/test-l7r-guard.sh` case 6f (451 T449) | n/a: tooling | none | n/a |

### T146 Approach (checklist part A)

1. **The goal, in the world.** No test build of `make rust-test` and no build of the guard by its launcher stays red on a stale incremental unit its code did not cause: each heals once and says so.
2. **The constraints.** T146's line in tasks.md; the brief: one healing code reached from each, or why one cannot; red first on a stub cargo; the first tier only.
3. **Where each comes from.** O: the failures of 2026-11-19 and 2026-11-22 the line names; T336's measurement (`dev/measurements/2026-11-26/prewarm-link/`) and T449's (its comment in `l7r-guard.sh`).
4. **Do they describe the world here?** Yes: both heals are in this tree's HEAD and their tests pass (item 9).
5. **The order.** After 451 T336 and T449, which built it; beside T206, which reaches the same heal from the coverage build.
6. **The exits.** Green: `make builder-checks CRATE="rust/gate/crates/rustc"` and `tests/hooks/test-l7r-guard.sh`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing (with T206).
9. **Done, measured.** RED FIRST, measured 2026-11-27 (method: `stale::built`'s heal replaced by the first build's answer, `make rust-test CRATE=rust/gate/crates/rustc ONLY="rustc::tests::stale"`): 1 passed, 2 failed - one build asked against two, and exit 101 against 0; restored, 3 passed. The guard launcher: `bash tests/hooks/test-l7r-guard.sh` 119 passed, 0 failed, measured 2026-11-27 (its case 6f the forced link failure on a stub cargo: two builds, the two crates' state dropped and the rest kept, a second failure stamped failed after no third build).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect of a map. The wrong outcome: a build red on right code until directories were removed by hand; fixed by 451 T336 and T449, none left.

**Found and left?** none.

**Performance work?** yes: it keeps the checks and the builders' loop from stopping on a stale link (451 FR-013); not an engine-speed task, so `docs/performance-checklist.md` does not apply.


<!-- plan-archive: archived 2026-11-28 -->
### T206 (the coverage build's link failed on stale `l7r_shared` incremental units, `rust-lld: undefined hidden symbol`, and no retry reached it: observed 2026-11-23, `make crate-checks` on `rust/guard/shared`, healed only by deleting the `l7r_shared-*` directories under the family's `cover-guard/target/debug/incremental` by hand)

- **Approach**: the coverage build reaches the test build's heal (`stale.rs`, 451 T336), one code.
  - **`stale.rs`**: `healed` becomes a wrapper over `healed_under(world, target, manifests, ...)`, which reads the linker's units under the target directory it is given (the coverage build's is its family's own, `cover_dir/target`, not the tree's) and writes its `link-heal` `Phase` line over every crate the build was asked for. `SIGN` is shared with `cover.rs`. The rule, the wording and `LOCK_S` are unchanged.
  - **`cover.rs`'s `build`**: where the family's group build fails with `undefined hidden symbol`, `healed_under` is asked over the build's `CARGO_TARGET_DIR`, its second build the same cargo call with the same arguments and environment, under the build slot already held and inside the `cover-build` line's span (that line carries the healed build's code and count); a heal that linked is said on stderr, as `stale::built` says it. ONCE A FAMILY: where the healed build fails too, the crate-by-crate builds that follow are told not to heal, so cargo writing the crate's sessions anew in them cannot start a heal a crate (pinned: item 9).
  - **The record**: the `rustc` row of `rust/gate/CLAUDE.md`, the headers of `stale.rs` and `cover.rs`'s `build`.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| a coverage group build red on `undefined hidden symbol` drops the named sessions and fingerprints in the family's directory and builds once more, a `link-heal` line written | pinned by `a_coverage_build_s_link_on_a_mixed_session_is_healed_once` | n/a: tooling | none | n/a |
| a healed coverage build that fails again heals nothing more in its crate-by-crate builds | pinned by the same test (its builds and `link-heal` lines counted, item 9) | n/a: tooling | none | n/a |

### T206 Approach (checklist part A)

1. **The goal, in the world.** `make crate-checks` and the gate's coverage step never stay red on a stale incremental unit: the coverage build heals once, as the test build does, and says so.
2. **The constraints.** T206's line in tasks.md; the brief: the one heal of `stale.rs`, reached from the cover build; red first on a stub cargo; the first tier only.
3. **Where each comes from.** O: the failure of 2026-11-23 the line names; T336's measurement of the heal's scope (`dev/measurements/2026-11-26/prewarm-link/`).
4. **Do they describe the world here?** Yes: the coverage build's directory is `cover-<family>/target` under the tree's target (`cover_dir`), the one the 2026-11-23 failure named, and its diagnostics are rendered on stderr (`json-render-diagnostics`), where `healed_under` reads them.
5. **The order.** After 451 T336; beside T146.
6. **The exits.** Green: `make builder-checks CRATE="rust/gate/crates/rustc"`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing (with T146).
9. **Done, measured.** RED FIRST, measured 2026-11-27 (method: the new test on HEAD's `cover.rs`, `make rust-test CRATE=rust/gate/crates/rustc ONLY="rustc::tests::cover"`): 2 passed, 1 failed - 4 builds asked (the group and three crates, no heal) against 2; with the heal, 3 passed; with the once-a-family guard removed, 1 failed, 8 builds against 5. NOT run live: the heal on a really broken coverage cache (as 451 T362 for the test build).
10. **Before moving a constant.** n/a: `LOCK_S` reused as it stands.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect of a map. The wrong outcome fixed: a coverage step red on right code until directories were removed by hand.

**Found and left?** none.

**Performance work?** yes: it keeps the checks from stopping on a stale link (451 FR-013); not an engine-speed task, so `docs/performance-checklist.md` does not apply.


<!-- plan-archive: archived 2026-11-28 -->
### T107 (the bundle crate's `the_rare_paths_of_a_depiction_bundle` returned -1 where 0 was expected under load near 30, 2026-11-21 at 451 T102's landing; its -1 is the tests' 150 ms crop bound outlasted by the fake crop's `sh` start, measured 2026-11-27 (the bundle binary 30 at once))

- **Approach**: the defect is the TESTS' crop bound, not the bundle: `rust/gate/crates/bundle/src/record/bundle/depiction.rs`'s
  `#[cfg(test)] CROP_TIMEOUT` goes from 150 ms to 30 s (a GUESS knob with its measured why beside it), a ceiling no green run waits
  out - the fake crop of a page that is not slow ends in milliseconds and the 1 ms poll ends the wait at once - while the `slow`
  page keeps its own 20 ms (`crop_timeout`), so the timeout test's time is unchanged. The production `CROP_TIMEOUT` (180 s, observed 2026-11-27, method: read
  `depiction.rs`) and `glyph_crop` are untouched. `depiction/tests.rs`: each success assertion says `run.err` (on the assertion's own line), so a
  future -1 names its cause where this one was thrown away (`let (code, _)`).
- **Measured** (method for each figure: the bundle crate's test binary run whole, 30 or 20 at once, under `uptime`'s load on 22
  cores, its failures' messages counted, 2026-11-27):
  - What -1 is: `subprocess.TimeoutExpired: the crop of well timed out after 180 seconds` (the message names the production
    bound; the test's is 150 ms) - 17 red of 90 at load 18-333, 18 failures, all three crop tests (the rare paths 5, the crop 5,
    the cannot-crop 8), measured 2026-11-27 (the bundle binary 30x3). Not a signal and not the browser: the tests' crop is a `sh`
    script, never `l7r-browser`.
  - After: 0 red of 80 at load 437-469, measured 2026-11-27 (the bundle binary 20x4). At 30 at once a third round hit the
    container's `pids.max` (2048): `failed to spawn thread`, EAGAIN, across the crate's tests, one in the rare-paths test, at load
    259-606, measured 2026-11-27 (the bundle binary 30x3, its second run) - the machine's limit under the measurement's own load,
    no test's defect.
- **Decision 1 - fix the tests' bound, not the bundle.** No production crop failed: the -1 came from the test-only 150 ms bound (observed 2026-11-27, method: read `depiction.rs`),
  which the history beside it set at "many times a start under load" twice (449 T108, T160) and load outran both times. A bound
  that only a hung crop reaches stops that race for good; the slow page keeps its own 20 ms (observed 2026-11-27, method: read `depiction.rs`), so FR-008's tenth
  of a second is not spent. So the rare paths are pinned with no load sensitivity the task line names: a crop that ends at all passes, however slow its start, and only one that never ends meets the ceiling, measured 2026-11-27 (the slowed fake crop and the 20x4 run). Label: the algorithmically easier route, the record silent (tooling, no research question).
- **Decision 2 - fixed here, the merge-base test's stale-page case.** The same load run turned up
  `the_candidates_at_the_merge_base_and_the_geometry` red 1 of 90 at load 12-340 (the first run after the bound's fix): it writes `g.svg` a statement after `g.html` and
  expects "not stale" from `stale_page`'s one-second tolerance, which a slow second statement crossed. The drawing's time is now
  set to the page's plus one second (the tolerance's edge), not left to the clock.
- Red first, measured 2026-11-27 (make rust-test, ONLY the depiction module): the fake crop slowed 0.3 s for every page that is not
  `slow` or `nocrop` (a scratch edit, removed after) against the old 150 ms bound, 8 passed and 2 failed with
  `subprocess.TimeoutExpired` (`the_rare_paths_of_a_depiction_bundle` and `a_depiction_bundle_with_its_crop`), and against 30 s 10 of 10 passed, measured 2026-11-27 (make rust-test).

### T107 Approach (checklist part A)

1. **The goal, in the world.** The depiction bundle's tests are green at any load, and the crop's timeout is still proved by the
   slow page's own test.
2. **The constraints.** 449 T167's 20 ms slow-page bound, FR-008's tenth of a second a test and the production `CROP_TIMEOUT`
   (180 s), observed 2026-11-27, method: read `depiction.rs` and its history comments, with the crate's own-tests coverage and an
   assertion's message on its own line (451 T343).
3. **Where each comes from.** R: tasks.md T107, the history comments beside `CROP_TIMEOUT` (449 T108, T160, T167). O: the load
   runs above (2026-11-27).
4. **Do they describe the world here?** Yes: the runs used the crate's own test binary, whole, 20 or 30 at once on the shared
   machine at the loads named, and the cause was read from the failures' own messages, measured 2026-11-27 (the bundle binary 30x3
   and 20x4).
5. **The order.** Any; it touches only the bundle crate's depiction module.
6. **The exits.** Green: the 20x4 run at load clean. Red: what failed recorded and the task set down, a claim that it cannot be
   done ruled through `make arbiter-ask`.
7. **The search smell.** None: one test constant and one fixture's time.
8. **The budget.** One landing.
9. **Done, measured.** 17 of 90 red before at load 18-333, 0 of 80 after at load 437-469, measured 2026-11-27 (the bundle binary
   30x3 and 20x4).
10. **Before moving a constant.** The test-only `CROP_TIMEOUT` was no claim's; now 30 s, a GUESS with its measured why. The
    production 180 s unmoved (observed 2026-11-27, method: `git diff`).
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No map changes: a red batch gate's false red from these tests is gone; the bundle behaves as before.

**Found and left?**

- `the_candidates_at_the_merge_base_and_the_geometry`'s stale-page case read the clock (Decision 2): fixed here.
- The container's `pids.max` of 2048 failed thread spawns at 30 test binaries at once and load 606, measured 2026-11-27 (the
  bundle binary 30x3, `/sys/fs/cgroup/pids.max`): not a defect - the measurement's own load, no test's wrong outcome.

**Performance work?** no

<!-- plan-archive: archived 2026-11-28 -->
### T173 (tests/hooks/test-finished-run-hooks.sh section 6's five refusal cases failed twice chained after the rust/guard crate builds at load ~15, 2026-11-23 (451 T171's finisher), the cause the fixture's 12 s life, which one slow Stop call outlasts, measured 2026-11-27 (the suite with its first Stop slowed))

- **Approach**: the defect is the SUITE's fixture, not the guard: every live run the suite starts was `make sleeper`, `sleep 12`,
  so all the checks of a section had to finish inside 12 s of its start (observed 2026-11-27, method: read the suite).
  `tests/hooks/test-finished-run-hooks.sh` alone changes: the fixture sleeps `RUN_S` (600 s, a GUESS knob beside its measured why),
  a ceiling no green run waits out since every section ends its runs itself, in section 6, 6b (the sleeper and 6d's `p2`, while
  `p1`'s 3 s, the transition 6d waits for, is kept, observed 2026-11-27, method: read the suite), 6e's nested and sibling clones,
  and so in 6c, 6g, 6f, 9, 10 and 11, which run the same Makefile. `endruns <clone>` (new) ends a clone's live makes and their
  direct children (`pkill -P`, then `kill`) where each section killed only the make, which left its `sleep` to run out; `endone`
  does it for 6f's one run, and the EXIT trap runs `endruns` over the three fixture clones, so a red run leaves no `RUN_S` sleeper
  behind.
- **Measured**:
  - THE CAUSE: the first Stop call on the live clone slowed 13 s (a scratch wrapper hook sleeping once before the real one, a
    marker directory saying it had) - on HEAD's text 79 passed and 5 failed, exactly section 6's five refusal cases ("stop refuses
    a turn that would close over a live run", "...and says so", "...and what to do about it", "a token in a command cannot escape
    a Stop hook", "the refusal is recorded with its own rule"), the run gone before they asked and nothing else red, measured
    2026-11-27 (the first-Stop-slowed suite on HEAD's text). The line's shape: the five together, and green alone.
  - What can slow a call that much: a stale guard binary (a guard source touched) makes the suite's first call rebuild it, and
    the wrapper waits up to 45 s (`L7R_GUARD_BUILD_SECS`) on that build, observed 2026-11-27, method: read
    `scripts/hooks/l7r-guard.sh`. It did NOT reproduce the line's failure here: one stale-binary run put its 15.2 s rebuild in
    section 1's first call and left section 6 green, measured 2026-11-27 (each call timed by a scratch wrapper, load 189). The
    2026-11-23 runs' logs are gone, so which call waited then is not measured, and the fix does not depend on it: any one Stop
    call past the fixture's 12 s fails the five, measured 2026-11-27 (the first-Stop-slowed suite on HEAD's text).
  - Unslowed under load: 20 of 20 green at load 52-71, measured 2026-11-27 (the suite 10 at once, 2 rounds) - a wait of 12 s is
    rare, as the line's "passed alone" says.
  - A shared state file: none - the said-once record (`<git dir>/l7r-said/`) and the told marker are in the suite's own temp
    clone, a stale waiter is scoped by the per-run `NEVER` token, observed 2026-11-27, method: read `once::file`,
    `common_git_dir` and the suite.
- **Decision 1 - the fixture outlives the slow call; no hook change.** The guard's refusal is right whenever the run is live, and
  the test's 12 s was the bound, measured 2026-11-27 (the first-Stop-slowed suite on both texts). A longer fixture costs a green
  run nothing (each section ends its runs); the price is a sleeper that a killed suite would leave, which the EXIT trap and
  `endruns`' child kill answer. Priced and declined: a fresh guard binary before the suite (the rebuild wait is one possible slow
  call of several - load is another - and the suite is run by `make hooks-test` after the builds anyway). Label: the
  algorithmically easier route, the record silent (tooling, no research question).
- Red first: on HEAD's text the first Stop slowed 13 s fails the five (79 passed, 5 failed), and on the fixed text the same run
  passes 84 of 84, measured 2026-11-27 (the first-Stop-slowed suite on both texts). Unslowed, 20 of 20 green at load 25-29 and
  alone 84 of 84 in 8.0 s, with no `sleep 600` left after any run, measured 2026-11-27 (the suite 10x2, alone, and `pgrep` after
  each).

### T173 Approach (checklist part A)

1. **The goal, in the world.** The finished-run suite's refusal cases hold however slow a hook call is, and still fail a guard
   that lets a live run through.
2. **The constraints.** 451 T115's `settle` (a state that never comes fails, its SETTLE_S 30 s, observed 2026-11-27, method: read
   the suite), the per-run `NEVER` token (no cleanup reaches another clone's suite), and the guard's hook suite run as
   `make hooks-test` runs it.
3. **Where each comes from.** R: tasks.md T173, 451 T115's and T171's sections. O: the runs above (2026-11-27).
4. **Do they describe the world here?** Yes: the suite was run whole through its own shim, alone, 10 at once, and with its first
   Stop slowed, on the shared machine at the loads named, measured 2026-11-27 (the runs above).
5. **The order.** Any; it touches the suite alone.
6. **The exits.** Green: the first-Stop-slowed suite green on the fixed text and the 10-at-once runs clean. Red: what failed
   recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one fixture's length and its cleanup.
8. **The budget.** One landing.
9. **Done, measured.** The first Stop slowed 13 s: 5 red (section 6's five) before, 84 of 84 after, measured 2026-11-27 (the
   first-Stop-slowed suite on both texts).
10. **Before moving a constant.** The fixture's 12 s was no claim's, observed 2026-11-27, method: read the suite; now `RUN_S`,
    600 s, a GUESS with its measured why.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No map changes: a false red of the hook suites at a landing is gone; the guard behaves as before.

**Found and left?** none

**Performance work?** no

<!-- plan-archive: archived 2026-11-28 -->
### T544 (make task-time took 61 s median over 31 real calls and 260 s a call on a copy, reading about 5.0 GB, observed 2026-11-27, method: 451 T536's record, dev/measurements/2026-11-27/t536-record-readers/results.md)

- **Approach**: what it re-reads, measured first: `make task-time` read 4,585,082,516 bytes of 7,138 files (observed 2026-11-28, method: T536's read-count shim over the 2026-11-27 02:00Z-14:29Z window, every path, each file's bytes against its size). Almost nothing is RE-read, 6,999 files once (observed 2026-11-28, method: T536's read-count shim over the 2026-11-27 02:00Z-14:29Z window). The re-reads are each main transcript twice, 857 MB for 429 MB (observed 2026-11-28, method: T536's read-count shim over the 2026-11-27 02:00Z-14:29Z window), since `columns::enqueued` and `columns::read_subagents` each read every `<sid>.jsonl`, and the pool log and `task-starts.jsonl` about 10 and 8 times, 2.3 MB together (observed 2026-11-28, method: T536's read-count shim over the 2026-11-27 02:00Z-14:29Z window), filed as T559. The bytes are the subagent transcripts read once, 3.58 GB, 4,460 files of them (2.57 GB) last written before the report's read-back start (observed 2026-11-28, method: T536's read-count shim over the 2026-11-27 02:00Z-14:29Z window, each file's mtime). So the fix is both: (1) `enqueued`'s rows read in `read_subagents`' one pass (`enqueue_rows`, the map `Subagents::enqueued`; `enqueued` removed, its three callers - task-time, where-time, the task progress view - reading the field), and (2) a transcript whose mtime is before the window's start less `SLACK_S` (an hour, a GUESS knob) is not read: every row it holds was written before it, so its usage rows are outside the window, and a run of the window has its `Bash` call, its notice and any `TaskStop` written at or after its start (the call seconds before its hook line); its agent or session is still entered with no calls (`tokens.read(path, "")`), so every map keeps its keys. An unbounded window (`stopped`, where-time with no readable `since`) skips nothing. After, 1,626,899,295 bytes of 2,722 files, transcripts 4.44 GB to 1.48 GB (observed 2026-11-28, method: T536's read-count shim over the 2026-11-27 02:00Z-14:29Z window). The output is byte-identical before and after on both windows, three pairs each, 1,131,096 and 1,830,443 bytes (observed 2026-11-28, method: `cmp` of each pair's outputs over 02:00Z-14:29Z and 2026-11-27T00:00Z-11-28T00:00Z), and the before binary is stable run to run (observed 2026-11-28, method: `cmp` of its first and third). Wall time on the night window is not resolved by the machine's noise, before median 106.3 s and after 115.6 s over eight alternated runs each at load 6 to 78 on 22 cores (observed 2026-11-28, method: `/usr/bin/time`, one binary's user time ranging 62 to 180 s). System time fell in every pair, 4.5-6.7 s to 1.8-3.8 s (observed 2026-11-28, method: `/usr/bin/time`). The quietest pair, at load 6-7, ran 85.0 s before and 64.0 s after (observed 2026-11-28, method: `/usr/bin/time`). The read phase was about 120 s of a 201 s run before, rchar flat from 123 s, so the rest is compute, T559's (observed 2026-11-28, method: `/proc/<pid>/io` rchar every 2 s).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| one pass and the mtime skip | `transcripts_tests.rs`: s.jsonl read 2 and the old subagent 1 on the old code, 1 and 0 after | n/a, no block | none: no map is drawn | n/a |

### T544 Approach (checklist part A)

1. **The goal, in the world.** `make task-time` reads each transcript once and none that cannot hold a row of its window, printing the same report.
2. **The constraints.** 462 FR-004 (read each record once); every figure the report prints stays the same (the brief).
3. **Where each comes from.** O: the shim's counts above, the A/B diff of outputs; G: the brief's "every figure it prints must stay the same".
4. **Do they describe the world here?** Measured on the live logs and transcripts at fixed past windows (an ISO SINCE and UNTIL), before and after binaries alternated, outputs diffed run by run.
5. **The order.** Red test first (the read counter `READS`, test-only), then the one pass, then the skip.
6. **The exits.** Green: the read-once test passes, the outputs identical, the bytes down. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** Bytes read a call 4.59 GB to 1.63 GB on the night window, the report identical (observed 2026-11-28, method: T536's read-count shim over the 2026-11-27 02:00Z-14:29Z window).
10. **Before moving a constant.** n/a: `SLACK_S` is new, a GUESS knob with its reasoning beside it.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A report reader sees nothing different: every figure is identical (diffed); the change is its time.

**Found and left?**
- Not fixed here: the report spends about 75 s of its 201 s after its last read, rchar flat at 4.58 GB from 123 s (observed 2026-11-28, method: `/proc/<pid>/io` rchar every 2 s), and re-reads the pool log and `task-starts.jsonl`, 2.3 MB (observed 2026-11-28, method: T536's read-count shim over the 2026-11-27 02:00Z-14:29Z window); neither is a transcript re-read, and the compute wants its own profile. Filed as T559; it orders no other open task.

**Performance work?** yes - a `[perf]` task (451 FR-013): it makes `make task-time`, `make where-time` and the task progress view read less.


<!-- plan-archive: T533 to T545 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T120 (the plan hold's refusal judges a split task section by its joined text, which stands nowhere in the plan: found by 451 T80 on 2026-11-21, a Write of 444's plan unchanged refused under a live T22 hold and passed under T25's)

- **Approach**: `refusal` (rust/guard/shared/src/checks/planhold.rs) judged a write against `held`, which joined a task's places
  (`places.concat()`) wherever the section stood in two or more. The joined text stands nowhere in the plan, so every judgment that
  looks the text up in the plan went wrong for such a section:
  - a Write: `!content.contains(joined)` was always true, so a Write of the plan unchanged was refused;
  - an Edit: `edit_hits` found the joined text nowhere, so an edit running across a place's edge (from the gap before the far place
    into its heading, or from the near place's end into the next task's heading) went unseen; only an `old_string` wholly inside
    the joined text was caught;
  - a shell write: `outside` returned None (a held text not in the plan), so a live foreground write on text every section shares
    was refused, T78's rule not applied; and a place's own heading past the first was no head, so `sed` on `## T01 part B` passed.
  - THE FIX: `held` returns the plan's body and the byte spans of each place (`places`, which the write-back already reads, 451
    T80); a Write is refused where a place's text is missing from the content, `edit_hits` tests overlap against each span (and
    `old` inside a place, for a `replace_all`), and `outside` cuts each span out of the body, end first, a NUL in each place. Spans
    are in document order and never overlap (`section_places` joins adjacent spans; `plan_text::blocks` are heading to next
    heading), so the end-first cut stays in bounds. The plan is read once a hold, where `edit_hits` and `outside` each read it again.
  - MEASURED 2026-11-27, red-first: `a_split_section_is_judged_in_each_place`, ten cases on a split T01, misjudged 5 of 10 on HEAD
    (`[0, 3, 4, 7, 9]`: the unchanged Write, both edge-crossing Edits, the shared-text foreground shell write, the far heading's
    `sed`), 0 with the fix. T78's pin in `a_shell_write_on_shared_text_is_refused_only_where_nothing_writes_it_back` (a split
    section's shared text refused) flips to passing, the reason it was pinned so - the joined text standing nowhere - gone.
  - SCOPE, measured 2026-11-27 (an awk pass over every `specs/*/plan.md`, a task id whose `#` heading recurs after another task's,
    an approximation that also counts a heading naming another task): 16 split task ids in 3 plans of 70 ids with such headings
    (417: 4, 444: 4, 452: 8); 444's T22 stands at lines 227 and 482, T25 at 316 alone - T80's pair as found.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| refusal judged per place, red-first | n/a - no map | n/a | none | n/a |

### T120 Approach (checklist part A)

1. **The goal, in the world.** No map changes. A plan review's hold on a task section that stands in several places refuses a
   write exactly where it would change one of those places, as it does for a section standing in one: a Write of the plan
   unchanged passes, an Edit crossing a place's edge is refused, and a live foreground shell write on text the rest of the plan
   holds too passes (T78's rule).
2. **The constraints.** T120's line (the refusal reads each place, `held_places`' places, red first); T78's rule (a live hold's
   foreground shell write refused only on text standing in the held text alone); T77's overlap rule (both ends exclusive); T123's
   tree rule unchanged; 100% line coverage of new code by its own tests.
3. **Where each comes from.** O: the red run and the scope count, both 2026-11-27 (Approach); R: T120's line, T80's finding as
   it records it, T78's and T77's rules in planhold.rs's comments; G: none.
4. **Do they describe the world here?** The test's plan is SPLIT, the shape of 444's T22 (a section's heading and Approach, another
   task, then a part B), and the count found three live plans of that shape, measured 2026-11-27.
5. **The order.** After 451 T80 (the write-back per place, whose `places` it reads) and 461 T70 (the block-key reader, untouched).
6. **The exits.** Green: the red-first test's cases all judged right and the guard's suites green. Red: what failed recorded and the task set
   down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none - one function's input changed, its three users each reading spans.
8. **The budget.** One landing.
9. **Done, measured.** `a_split_section_is_judged_in_each_place` 0 of 10 misjudged; `make builder-checks CRATE=rust/guard/shared`
   627 passed, lint and format clean; `tests/hooks/test-record-edit-hooks.sh` 14 passed, 2026-11-27.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A wrong outcome: a session's Write of a plan under review was refused although it changed nothing held,
    and an Edit that changed held text across a place's edge was let through, so the review's verdict was voided by `make
    plan-verdict` and the review run again.

**Found and left?** none.

**Performance work?** no.


<!-- plan-archive: archived 2026-11-28 -->
### T563 (462 T562's record: git in the tests' TMPDIRs was 67% of the IO-wait time and every journal commit was forced, measured 2026-11-28 (T562's `t562-dstate.py`, jbd2 info); trial lever A, git's fsyncs off, against lever B, a tmpfs TMPDIR, at load, and build the winner)

- **Approach**: both levers trialled at load on one workload, then lever A built. The record is
  `dev/measurements/2026-11-28/t563-fsync-tmpfs/results.md`, measured 2026-11-28 12:00-12:40 UTC (`t563-driver.sh` over
  `t563-trial.sh`). The workload: the shared, guard, lane and task suites' built binaries with `side.rs`'s environment, one arm a
  window. Each window was `make under-load` with COPIES=4 and LOOPS=2, in the order default, A, B, AB, AB, B, A, default, with a
  45 s ambient slice before each, observed 2026-11-28, method: `t563-driver.sh`'s arguments. Load was 30-60 at the windows' starts, peaking about 84; IO pressure ran 0.4-69.
  - The suites' summed mean wall time: default 56.8 s, A 52.2 s, B 33.8 s, AB 39.2 s, 16 runs an arm, measured 2026-11-28 (`runs.tsv`).
  - The forced commits did not follow the arm: 0.83-1.22 a second in the windows against 0.96-3.55 in the ambient slices, measured 2026-11-28 (`windows.tsv`, jbd2 `requested` deltas).
  - B failed two tests on every run, observed 2026-11-28, method: `runs.tsv`'s exit column and `B-*-red.log`: they read file owners and sizes as the disk gives them. Its leak pin would read an empty
    directory from outside the namespace. The tmpfs peaked at 4.9 MB a suite, measured 2026-11-28 (`runs.tsv`'s last column, `B-*-red.log`).
  - **Built: A.** `tests_tmp` in `rust/gate/crates/rustc/src/rustc/run.rs` sets a test run's TMPDIR and `GIT_CONFIG_COUNT=1`,
    `GIT_CONFIG_KEY_0=core.fsync`, `GIT_CONFIG_VALUE_0=none`. `cargo_call` (where a TMPDIR is given), `side.rs`, `cover.rs` and
    `times.rs` call it in place of their own TMPDIR insert. Red first: `side.rs`'s stand-in binary prints `git config core.fsync`,
    which was empty before and is `none` after.
  - **A deviation from the brief's "build the one that saves more".** B saves more, about 40% against A's 8%, which is about the
    noise's size, measured 2026-11-28 (`runs.tsv`). But B is a new mechanism: the runners' namespace wrap, the leak pin moved inside
    it, a fallback where `unshare` fails, and two tests fixed, observed 2026-11-28, method: this trial's red logs and
    `leak_checked`'s code. The builder-brief sizing rules make that two builders, not a `fix`, so it is filed as T565. A costs
    nothing and removes T562's measured 26-32 forced commits a 40-fixture loop. Under B, A adds nothing (AB against B), so T565 may
    leave A in place or drop it.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| levers A and B trialled at load; A built in the test runners | n/a: tooling, no map | n/a: tooling | none | n/a |

### T563 Approach (checklist part A)

1. **The goal, in the world.** The tests' throwaway git repositories cost the disk no fsyncs. The measured faster lever is priced and filed.
2. **The constraints.** T563's line; the brief's limits: at most 4 copies, the load set through `make under-load`, no mount outside
   a namespace the trial made. The GM's measure, time saved (T562's request.md, 2026-11-28). The sizing rules of
   `scripts/container/builder-brief.md`: a new mechanism is two builders.
3. **Where each comes from.** G: the GM's 2026-11-28 message relayed in T562's brief. R: T562's record; git's `core.fsync`
   (`none` means no fsync). O: this trial's windows and runs.
4. **Do they describe the world here?** Yes. The suites are four of the landing's suites, run at load 30-84 from their built
   binaries with the runner's environment, measured 2026-11-28 (`runs.tsv`, `windows.tsv`).
5. **The order.** After T562. Before T565 (B), whose wrap would sit on `tests_tmp`, and T568 (the hooks suites).
6. **The exits.** Green: the rustc crate's tests with `side.rs`'s red-first case, its first tier and its coverage. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** One probe was redone. The first B probe could not write into the tmpfs as the nested uid 1000, because
   the mount's root was ns-root's 0755; `mode=1777` fixed it (`t563-ns-probe.sh`).
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE=rust/gate/crates/rustc` green (172 tests), and its cover run names no line,
   observed 2026-11-28, method: the two commands.
10. **Before moving a constant.** n/a: no constant moved.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing on a map. No defect: slower tests, no wrong outcome (constitution XIV), a speed lever.

**Found and left?**
- The task crate's lane-drop test, `builder_tree::tests::lane::the_lane_s_tree_goes_by_the_drop_once_no_runner_lives_and_no_batch_is_open`,
  failed 2 of 16 default runs at load, a red landing gate with no defect in the change, observed 2026-11-28, method: this trial's
  `runs.tsv` and `default-task-red.log`. Not fixed here: it is outside the four runners, and this brief is one job. Filed as T567;
  lands before T565.

**Performance work?** yes, a `[perf]` task (451 FR-013): it makes the test phases of the checks and the landings cost less IO. It is no engine-speed task, so the checklist is answered for the record only.

### T563 Performance checklist (docs/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** IO waits in the test phases. T562 measured `land suite` at 1,077 s of its window, `builder-checks test` at 210 s and hooks-test at 155 s, measured 2026-11-28 (T562's `phases.txt`).
2. **Removes work, or only moves it?** A removes work: the fsyncs of repositories that nobody reads after a crash. B would move
   it into memory (T565).
3. **What do you expect it to save, and why?** A: little in wall time at this load, about 8% of four suites, near the noise, and B about 40%, measured 2026-11-28 (`runs.tsv`).
4. **How does the work grow with the settlement?** n/a: not engine work.
5. **What did the before and after show, and under what conditions?** The table in `results.md`: two windows an arm at load 30-84, four copies.
6. **Did any map move, and does it still keep the research?** n/a: no engine code.

<!-- plan-archive: archived 2026-11-28 -->
### T559 (T559's line: `make task-time` spent about 75 s of its 201 s computing after its last read, and read the pool log about 10 times and `task-starts.jsonl` about 8, observed 2026-11-28 by /proc rchar and the T536 read-count shim)

- **Approach**: profiled the old binary under callgrind, cut the two hot spots it named, and read the two logs once. The figures
  are from the window 2026-11-27T02:00Z-05:00Z with `--back 6h` (callgrind), and from T559's window 02:00Z-14:29Z (native),
  measured 2026-11-28 08:55-09:55 UTC at load 38-82 on 22 cores.
  - **The tie** (`where_time/columns/ran.rs`, `tie`). Each `Phase` line weighed every run and read its own `sid` again for each
    one: 10.2 million `or_s` calls, 12.0 G of the 59.2 G instructions, measured 2026-11-28 (callgrind, `ran::tie` inclusive).
    Now each session's runs are indexed once, in the runs' order, and a line weighs only its own session's runs. The `max_by`
    sees the same candidates in the same order, so it keeps the same latest-started tie-break. Measured after: 1.9 G.
  - **The program class** (`task_time/program.rs`, `class`). `WAIT_LOOP` and `SCRATCH` cost 5.1 G over 11,244 `is_match`
    calls on 5,686 commands, about 450,000 instructions a call, measured 2026-11-28 (callgrind). Neither pattern can match
    without its literal (`sleep`, `run.sh`), so each is asked only of a command that holds it. This is exact: both literals
    are case-sensitive substrings of every match. `class` measured after: 1.6 G of its 6.5 G.
  - **Instructions, the 3-hour window** (callgrind): old 59.16 G, the tie fix alone 48.91 G, final 44.25 G, of which the reads
    (`read_subagents` 20.9 G, `load` 15.8 G) are now 83%, measured 2026-11-28.
  - **The reads.** `bases()` now keeps one tree for each git directory, so a clone's pool trees, which are worktrees, no longer
    read its logs again. `held::logs` reads each pool log once, and `run` hands that text to `holds_in`, `tiers::takes_in` and
    `cross::dones_in`. The path forms `holds`, `takes` and `dones` remain for `make task-progress` and `make where-time`.
    Measured 2026-11-28 (callgrind call counts of `read_to_string` by caller, 3-hour window): `task-starts.jsonl` 12 reads
    became 4, one for each git directory. The pool log took 19 reads (takes 11, holds 4, dones 4) and now takes 4, one for each.
  - **Output identical.** `cmp` of the old and new binaries' stdout on both windows is SAME, run back to back on the same
    logs, observed 2026-11-28, method: `t559-old`, `t559-new1` and `t559-final` in the builder's scratch directory.
  - **CPU, T559's window**, the three binaries run one after another: old 174.3 s user and 6.0 s sys, the tie fix alone
    106.9 s and 5.6 s, final 47.8 s and 3.5 s, measured 2026-11-28 09:44-09:52 UTC (`/usr/bin/time`).
  - An earlier pair, old then final but for its tests, gave 161.9 s and 39.0 s user, measured 2026-11-28 08:55-09:30 UTC (`/usr/bin/time`).
    Wall time is not compared, because the load swung it.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| tie indexed by session, class literal-gated, the pool log and task starts read once | n/a: tooling, no map | n/a: tooling | none | n/a |

### T559 Approach (checklist part A)

1. **The goal, in the world.** `make task-time` prints the same report with its compute cut. Each clone's pool log and task starts are read once.
2. **The constraints.** T559's line. The brief requires output identical by `cmp`, and figures in instructions and CPU, not wall time alone.
3. **Where each comes from.** G: the brief relayed from the session (462 T559). O: the callgrind profiles and the native timings above.
4. **Do they describe the world here?** Yes. The profiles and timings ran on the live logs of every clone, on T559's own window.
5. **The order.** After T536 (the read-count shim) and T544. No task waits on this one.
6. **The exits.** Green: `cmp` SAME on both windows, the measure crate's first tier green, and the red-first `bases` test. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None. The first profile named both hot spots.
8. **The budget.** One landing.
9. **Done, measured.** CPU on T559's window was 174.3 s user before and 47.8 s after, with output identical, observed 2026-11-28, method: `/usr/bin/time` and `cmp`.
10. **Before moving a constant.** n/a: no constant moved.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing changes on a map or in a report. No defect: a slow command, no wrong outcome (constitution XIV), so this is a speed fix.

**Found and left?** none. What remains is mostly reading, a speed matter and no defect. On the 3-hour window, `columns::read_subagents`
(the transcripts' token rows) costs 20.7 G instructions and `task_time::load` (the event logs) 15.7 G, mostly `serde_json` building
`Value` trees, measured 2026-11-28 (callgrind). That is its own perf task, T571.

**Performance work?** yes, a `[perf]` task (451 FR-013): it makes a measuring command faster. It is no engine-speed task, so the checklist is not answered.


<!-- plan-archive: archived 2026-11-28 -->
### T560 (T543's found-and-left: `make plan-delta`'s claims hint, `claims triage-owed`, about 0.6 s of every call, observed 2026-11-28, method: the command timed alone, n=3)

- **Approach**: the hint needs the count of claims owed a triage, and the common answer, 0, takes the whole walk either way, so "is anything owed"
  in place of the count buys nothing; the walk itself is cut, in the claims crate alone. Profiled (observed 2026-11-28, method: callgrind over
  `claims triage-owed` on a `git clone --shared` copy of this tree): 93% of it is building the current rows (`all_units` 74%, `rows_of` 20%),
  the owed comparison under 2%. Four cuts, every fingerprint unchanged:
  `units.rs` `all_rust_units` reads and parses each walked file once and seeds the crates' tables from that parse (`context.rs`
  `Tables::seed`; `Tables::of` read and parsed every crate file again, 9%, observed 2026-11-28, method: callgrind over `claims triage-owed`; a crate holding a file whose `\r` the walk normalizes is left
  to `Tables::of`), and tokenizes each unit body once for its core, its references and its core with the values (`tokens`,
  `Tables::refs_of_tokens`, `reads::values_of_tokens`, `core_of_tokens`; three times before, 25%, observed 2026-11-28, method: callgrind over `claims triage-owed`; a unit reading no constant keeps its
  core, where `reads::core` hashed it again); each constant's value is worked out once a walk (`Tables::value`); `imported`'s
  `\b{name}\b` is a byte scan where both are ASCII (a pattern compiled a call, 3,334 a walk, about 6%, observed 2026-11-28, method: callgrind over `claims triage-owed`); `splitlines_keep` slices at line
  ends (a char pushed at a time, 9%, observed 2026-11-28, method: callgrind over `claims triage-owed`).

| `claims triage-owed` (this tree's data) | instructions | user CPU median | wall median | label |
|---|---|---|---|---|
| before | 4,119,621,373 | 0.61 s | 0.64 s | observed 2026-11-28, method: callgrind once; 7 interleaved runs a side, load average 15 to 22 |
| after | 2,610,200,857 | 0.41 s | 0.44 s | observed 2026-11-28, method: callgrind once; 7 interleaved runs a side, load average 15 to 22 |

  `make plan-delta 461` on the copy, 11 interleaved runs a side (observed 2026-11-28, method: `/usr/bin/time`, load average 16 to 22): user
  CPU median 1.51 -> 1.09 s; wall 1.75 -> 1.96 s median, 1.30 -> 1.18 s fastest - the wall under this load spreads 1.2 to 5.4 s a side,
  so the CPU and instruction counts are the measure (observed 2026-11-28, method: `/usr/bin/time`, the same runs). Unchanged (observed 2026-11-28, method: the old binary beside the new, `cmp`):
  `claims triage-owed`, `claims owed` and `claims report --all` on the pristine copy ("no claim is owed": every one of the index's 3,697
  rows' fingerprints the same), and on the copy perturbed - two constants' values (their readers owed a code triage), a function body,
  two research pages, one file given a `\r` (37 owed a triage, 41 owed lines) and again without it; `plan delta 461`'s output.
  The spec lint's repeated reads beside it are T547's (handed in, `refs/l7r/done/462-T547`: each feature file read once a lint): not redone.
  RED FIRST (observed 2026-11-28, method: `make rust-test` on the routed code, then after): `reads/tests.rs` `the_walk_tokenizes_each_body_once_and_reads_each_file_once`, the tokenizer and the source reads routed
  through counted doors (`units::tokens`, `units::source_text`) and nothing else changed, failed with 25 tokenizations for 7 units
  (3 a body and 4 constant reads; wanted 10) and 4 reads of 2 files; after, 10 and 2.

### T560 Approach (checklist part A)

1. **The goal, in the world.** `make plan-delta` and `make decide` say whether claims are owed a triage with a third less work, so a
   builder's plan review is dispatched sooner; every claims command that walks the units (`claims owed`, `triage`, the landing's) gains it.
2. **The constraints.** 462 FR-004; constitution XIII: every output plan-delta writes does its job - the hint's count and every claim
   fingerprint stay the same (a moved fingerprint would owe every claim); T547 owns the spec lint's reads and `plan.rs`, so the plan crate
   is not edited.
3. **Where each comes from.** O: T543's measurement; O: this task's callgrind profile and copy runs (the table above); G: the brief's
   "Every output plan-delta writes must still do its job".
4. **Do they describe the world here?** measured 2026-11-28 (callgrind and `/usr/bin/time` on a shared clone of this tree): its walked crates
   `rust/phases` and `rust/mode_a` and its 124 research pages.
5. **The order.** After T543 (landed) and beside T547 (handed in; no file shared); before T566 (the page reading left).
6. **The exits.** Green: the red-first test passes, the claims crate's tests pass, and the copy's outputs are the same from both binaries. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** The table above (observed 2026-11-28, method: callgrind and interleaved runs on the copy): 4.12 -> 2.61 G instructions,
   0.61 -> 0.41 s user CPU for `claims triage-owed`.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** nothing a reader sees differently: the same fingerprints, counts and lines; the walk is faster.

**Found and left?**
- The walk's remaining cost: each claim's research fingerprint parses its cited pages (`index.rs` `research_fp` -> `findings_of` ->
  `l7r_shared::checks::pages::read_page`, 124 pages, about 500M of the 2,610M instructions) and the items parse (`units::items`, 341M),
  observed 2026-11-28, method: callgrind over `claims triage-owed`: Not fixed here: the page reader is the guard's `shared` crate's, a
  reader every page check shares, and a cache of findings by content is a new mechanism. Filed as T566; lands before T559.

**Performance work?** yes - a `[perf]` task (451 FR-013): it makes the gate's `make plan-delta` and `make decide` faster; not an engine-speed task.

<!-- plan-archive: T559 to T559 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T547 (make decide and make task-add read a split archive's parts again and again in one call: 451 T537's AFTER figure)

- **Approach**: each file `make decide` and the spec lint read is read once a call. Two readers, one each: (a) the plan crate's, under
  462 T543's per-call cache `rust/gate/crates/plan/src/plan/once.rs` - `decide` (and `section-sha`, its other verb) now runs inside
  `once::held` as `plan delta` does, its own plan.md read, `inside.rs`'s two readers (`built_inside`, `decide_findings`) and
  `approach::refusal`'s plan.md and plan-done.md going through `once`, beside the lint readers T543 moved; decide writes none of the
  files it reads (its bundle goes under the bundles root, an escape to the guard log), so nothing it serves is stale. (b) the spec
  lint's (`rust/gate/crates/checks/src/checks/spec_lint.rs`, the checks crate, where `once` cannot be reached and no cache is wanted):
  `lint` reads spec.md and each task file once and hands the texts to checks 1, 3, 4 and 7, where check 4 read spec.md once more for
  every task file and checks 4 and 7 each read every task file. That lint is the one reader of the parts in `make task-add`'s quick
  (its `check spec-lint --delta` lines) and the second reader in `make decide` (the push's spec lint beside it, 451 T527). This tree's
  base lacked once.rs (T543 is on the lane, `refs/l7r/done/462-T543`), so T543's `rust/` changes are applied here unchanged and this
  task's built on them: a carry after T543 lands meets the same lines on both sides.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| decide held, inside.rs and approach.rs through `once` | `plan::once::tests::decide_reads_each_file_once_flat_and_split` | n/a | none (no engine code) | n/a |
| the spec lint reads each file once | `checks::spec_lint::tests::a_lint_reads_each_file_once_flat_and_split` | n/a | none | n/a |

### T547 Approach (checklist part A)

1. **The goal, in the world.** `make decide` and `make task-add` read each of a feature's records once a call, and still do their
   job.
2. **The constraints.** 451 FR-013 (performance work); constitution XIII (no known regressions; a differing output is not one); the brief's
   order to reuse T543's `once` for the plan crate's reads rather than a second mechanism.
3. **Where each comes from.** G: the brief; O: the read counts below.
4. **Do they describe the world here?** Yes, measured 2026-11-28 (an `LD_PRELOAD` read counter, T536's `t536-readcount.c`, and a
   backtrace on each open, on a `git clone --shared` of this tree with a stub task T900 added to 451, its records split as on main).
   `make decide F=451 T=T900` read the 10 tasks-done parts five times before (3,039,620 bytes of 607,924), index.json four times,
   plan.md three times, spec.md fifteen times and tasks.md six times, measured 2026-11-28 (`t547-run.py`, T536's read counter on a copy).
   Three of those part reads were the plan crate's (the deferral rule's boxes twice, the `Built here:` rule once) and two the spec
   lint's, measured 2026-11-28 (`t547-run.py`, T536's read counter on a copy).
   `make task-add F=451`, its quick red already and so run twice, read the parts eight times (4,863,392 bytes), every read the spec
   lint's and two a lint, measured 2026-11-28 (`t547-run.py`, T536's read counter on a copy).
5. **The order.** After 462 T543 (whose cache it extends; its changes are carried in this tree); before nothing.
6. **The exits.** Green: the two read-count tests, red on the old code, pass, and decide and the spec lint still do their job (item 9's
   comparison is the evidence).
   Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** On the same copy, after: `make decide F=451 T=T900` read the parts twice (1,215,848 bytes, once a reader -
   the plan crate's and the spec lint's), index.json twice, plan.md, tasks.md and request.md once each and spec.md three times, measured 2026-11-28 (`t547-run.py`, T536's read counter on a copy).
   `make task-add F=451` read the parts four times (2,431,696 bytes, once a lint of its four, against eight) and spec.md 12 times
   (three a lint, against 60), measured 2026-11-28 (`t547-run.py`, T536's read counter on a copy).
   Every case printed the same and wrote the same bundle, file by file (`make decide` of 451 T900, 462 T22 and 462 T49,
   `section-sha` of 462 T22, `make plan-delta F=451`), measured 2026-11-28 (`t547-same.py` on the copy).
   Wall medians before and after, n=7 each, interleaved: decide 451 T900 218 / 211 ms, decide 462 T22 1,060 / 856 ms, decide 462 T49
   3,703 / 3,579 ms, measured 2026-11-28 (`t547-same.py` on the copy).
   `make task-add F=451` took 2,640 / 2,397 ms, n=3 each, one after the other, measured 2026-11-28 (`t547-run.py` on the copy).
   `check spec-lint` over every feature printed the same 3,379 findings before and after, and `make task-add F=451` the same
   output, tasks.md and plan.md, measured 2026-11-28 (`cmp` of each output on the copy).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** nothing a reader of a map would see: not a defect but repeated work (constitution XIV), the outputs unchanged.

**Found and left?**
- `make decide` still reads the parts twice, once a crate (the plan crate's `once` and the checks crate's spec lint, which share no
  reader), and spec.md three times a lint (`lint`, `spec_figures::check_measured_figures` and `check_approval`, which reads it as
  bytes): not a defect, repeated work of 0.6 MB and 57 KB a call, measured 2026-11-28 (`t547-run.py`, T536's read counter on a copy). Not fixed here: a reader shared by the plan
  and checks crates is a new mechanism, outside this fix's size. Filed as T564; lands before T22.

**Performance work?** yes (a `[perf]` task, 451 FR-013: it makes the plan gate's decide and the filing tool faster).

### T547 Performance checklist (docs/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** Reading and joining the archive's parts: each whole read of 451's tasks-done set is 10 files and
   607,924 bytes, joined (measured 2026-11-28, the read counter above).
2. **Removes work, or only moves it?** Removes it: a kept text served from memory, and texts handed to the checks in place of a read each.
3. **What do you expect it to save, and why?** The repeated reads' share of the call: small against decide's bundle building, and
   about half of the spec lint's file work.
4. **How does the work grow with the settlement?** It grows with the feature's archived tasks, now once a call (twice for decide).
5. **What did the before and after show, and under what conditions?** Item 9's figures, on a copy, the host otherwise loaded by the
   pool's other builders.
6. **Did any map move, and does it still keep the research?** No map: no engine code.

<!-- plan-archive: archived 2026-11-28 -->
### T301 (the host's scan of 2026-11-26: one cargo target directory holds 20 to 31 hashes of one crate, and the GM asking that day why a builder's repeated test runs could not reuse more of their compilation; PART 1 of the task's four, the measurement of why - the task stays open for parts 2 to 4)

- **Approach**: a measurement, no code changed. This is PART 1 of T301 (why the hashes); its parts 2 (what to evict), 3 (the scratch sweep's patterns) and 4 (the loose profraw files) are later builders'. Scripts kept in `dev/measurements/2026-11-26/cargo-hashes/` (`fingerprints.py`, `eras.py`, `gate-call.sh`); every read of the session clone's cache was read-only, every build was in the pool tree `diagram-backlog-t271`'s own target directory.
  - **The verdict.** No setting flips between the gate's cargo calls and forces a crate to be rebuilt: each call run again with nothing changed is all `Fresh`, before and after every other step. The hashes are NOT source history either - a source edit rebuilds in place under the same hash. They are (a) the build CONFIGURATIONS that live side by side by design (a test build against clippy's check, a crate's own features on and off), (b) those multiplied by every past value of the profile (CONFIG history: `debug = "line-tables-only"` became `debug = 0` on 2026-11-25, 451 T246), and (c) siblings that differ only in a DEPENDENCY's hash, which come from which features a dependency gets from the packages one call selects, and from past edits of a manifest's dependency list. (c) is real compile time and is filed (T325); (a) and (b) cost disk only.
  - **A hash is not a source state**, measured 2026-11-26 (`gate-call.sh`: the gate's `cargo test --no-run --message-format=json` with `-v` for `--quiet`, from the tree's root into the tree's target): `rust/gate/crates/registry/src/lib.rs` touched twice and rebuilt twice, `.fingerprint/l7r_gate_registry-*` 9 directories before and 9 after; `rust/gate/crates/core/src/lib.rs` touched and all 28 gate manifests rebuilt, the workspace's fingerprint directories 214 before and 214 after. Cargo's `-<hash>` is its metadata hash - package, features, profile, mode, the dependencies' hashes, the compiler - and a path crate's source content is not in it.
  - **How the gate invokes cargo** (read 2026-11-26: `rust/gate/crates/rustc/src/rustc.rs`, `rustc/kept.rs`, `rustc/side.rs`, `rustc/cover.rs`, `rustc/times.rs`, `scripts/gates/l7r-gate.sh`, `scripts/hooks/l7r-guard.sh`, the Makefile). Every call runs from the tree's root, so `.cargo/config.toml`'s rustflags are the same for all. `<cache>` is `~/.cache/l7r-cargo-target/<tree's name>`.

    | call | target directory | profile and mode | packages selected | features |
    |---|---|---|---|---|
    | the test build: `cargo test --no-run --message-format=json --quiet` (`kept.rs` `binary_key`; `rustc.rs` `test_args`; `times.rs`) | `<cache>/debug` | dev and test, build | ONE manifest a call | default; `--all-features` for `test-counters`; every feature but `counters` for `test-no-counters` |
    | the doctests: `cargo test --doc --quiet` (`side.rs`) | `<cache>/debug` | dev and test, build | one manifest | as the test build |
    | lint: `cargo clippy --quiet --all-targets`, then the same with `--all-features` | `<cache>/debug` | dev and test, CHECK | one manifest | default, then all |
    | the counting run: `cargo run --quiet [--features F] --bin B` with `HAMLET_DEV` | `<cache>/debug` | dev, build, no dev-dependencies | one manifest | as asked |
    | the engine: `cargo run --release --quiet` (`rustc.rs` `hamlet`; the Makefile's `HAMLET_RUN`) | `<cache>/release` | release | one manifest | as asked |
    | coverage: `cargo test --no-run --lib --quiet --message-format=json-render-diagnostics -p <each OWED crate of the family>` (`cover.rs` `build`) | `<cache>/cover-<family>/target/debug` | dev and test, build, under `cargo llvm-cov show-env`'s environment with the coverage flags moved to a `RUSTC_WORKSPACE_WRAPPER` | the owed crates, a set that changes run to run | default |
    | the tools: `cargo build --profile tool --quiet -p <one of l7r_gate, l7r_gate_rustc, l7r_browser, l7r_embed, l7r_mode_a, l7r_phases>` (`l7r-gate.sh`, flag variables cleared; a failed link once more with `CARGO_INCREMENTAL=0`) and `-p l7r_guard` (`l7r-guard.sh`) | `<cache>/tool` | tool (incremental release) | one package of seven | default |

    So `debug/` is shared by five kinds of call in two modes and three feature forms, each selecting one manifest; `tool/` by seven package selections; a family's coverage directory by one call whose `-p` set varies.
  - **What cargo fingerprints that does NOT vary**, measured 2026-11-26 (every `.fingerprint/*/*.json` of the session clone's `diagram-backlog/debug`, `cover-gate/target/debug` and `tool`: 1,514, 528 and 697 files): one `rustc` value, one `rustflags` value and one `compile_kind` in each. No RUSTFLAGS, toolchain or target difference made any of the hashes.
  - **Three crates, hash by hash**, measured 2026-11-26 (`fingerprints.py` over the session clone's cache: each fingerprint's unit, `features`, `profile` and dependency hashes, and its mode read from `deps/` - an `.rlib` a build, an `.rmeta` alone a check, a bare name a test executable).
    - `debug`, `l7r_mode_a`, 29 directories: four units (the library 9, its test 7, the binary 6, its test 7). Per unit: build against check, times `counters` off and on, times two profile values (by their dates, before and after 451 T246's `debug = 0` of 2026-11-25: the one profile edit in `git log` of `rust/Cargo.toml` in the cache's life; the hash itself does not say which setting moved). 16 of the 29 carry the old profile; 12 are the live mode-and-feature configurations; 1 is a sibling by a dependency's features (`l7r_gate_core`, `registry` and `research` vary 6 ways where the outside crates vary 4).
    - `cover-gate`, `l7r_gate_measure`, 23 directories: the library 12, its test 11, ONE mode and ONE feature set throughout. 16 carry the old profile. Within one profile value every hash differs from the next only in its dependencies' hashes - `l7r_gate_trials` and `l7r_gate_cohort` under it, and under those `l7r_gate_owed` (15 hashes, `testkit` off and on) and `l7r_gate_registry` (12, off and on).
    - `debug`, `l7r_gate_core`, 24 directories (the library 17, its test 7): check against build, `testkit` off and on, three profile values (the two above and one seen only on 2026-11-22 from 01:27 to 02:06 - not identified; the night of 451 T142, when a session exported `CARGO_INCREMENTAL=0`, which is its own profile hash), and `l7r_shared` under it with `test-env` off and on.
  - **Counted over every workspace crate**, measured 2026-11-26 (`eras.py`: a fingerprint whose profile value no build in the day-old `diagram-backlog-t271` cache produced for that unit is counted as config history - an upper bound, since that tree has built no test of the guard, `mode_a` or `phases` and no counting form, so their live hashes are counted as history too; sizes are the `deps/` files of that hash). This split is a COUNT, not an eviction list: part 2 must derive what no live configuration can produce from the configurations themselves, since evicting a live one costs its build again. The incremental caches, the host's 90 GB, follow the same explanation: `incremental/` holds one directory a workspace fingerprint directory (153 and 153 in `diagram-backlog-t271/debug` before these runs, 214 and 214 after, 72 and 72 in its `cover-gate`, measured 2026-11-26 by `ls`), under a hash of its own, so its bytes are not attributed to a row here.

    | target directory | workspace fingerprint directories | config history (a profile value no build at HEAD made) | current profile: distinct unit, mode and own features | current profile: siblings by a dependency's hash only | explained by source content | explained by a flag, toolchain or environment flip | label |
    |---|---|---|---|---|---|---|---|
    | `diagram-backlog/debug` | 681 | 520 (5.8 of 6.0 GB of `deps/`) | 131 | 30 | 0 | 0 | measured 2026-11-26 (`eras.py`) |
    | `diagram-backlog/cover-gate` | 448 | 320 (12.8 of 14.0 GB) | 61 | 67 | 0 | 0 | measured 2026-11-26 (`eras.py`) |
    | `diagram-backlog-land/debug` | 410 | 378 (1.1 of 1.2 GB) | 30 | 2 | 0 | 0 | measured 2026-11-26 (`eras.py`) |
    | `diagram-backlog-t271/debug` (a day old, after this measurement's builds; the reference) | 214 | 0 | 178 | 36 | 0 | 0 | measured 2026-11-26 (`eras.py`) |

    `tool/` was counted more coarsely: `diagram-backlog/tool` 282 directories for 41 units and 80 distinct (unit, features, profile), `diagram-backlog-t271/tool` 47 for 39.
  - **The dependency-feature axis, shown without compiling**, measured 2026-11-26 (`cargo tree --offline -e normal,dev -f '{p} [{f}]'` over `rust/Cargo.toml`): `-p l7r_gate_claims` resolves `l7r_gate_owed []`, `l7r_gate_research []`, `l7r_gate_registry []`; adding `-p l7r_gate_bundle` makes it `owed [testkit]`, `research [testkit]`; adding `-p l7r_gate_owed` instead makes it `registry [testkit]`; adding `-p l7r_gate_semantic`, `archive [testkit]`, `research [testkit]`; `-p l7r_gate_core` alone resolves `core []` where every other gate crate's tests resolve `core [testkit]`. Five gate crates carry a `testkit` feature a dev-dependency turns on (`core`, `research`, `registry`, `owed`, `archive`; `l7r_shared`'s `test-env` is the guard's), so a crate below them is built once for each combination the selected packages ask for.
  - **The reproduction in the pool tree**, measured 2026-11-26 (`gate-call.sh` in `/diagram/.clones/diagram-backlog-t271`, load average 6 to 18 of 22 cores; the replica held to the gate - after `l7r-gate.sh rust test --crate rust/gate/crates/measure` and `rust lint` of it, the hand calls found 12 of 12 packages `Fresh`).
    - The test build of `owed` twice, nothing changed: the second 0.4 s, 0 rustc runs, 5 of 5 `Fresh`, measured 2026-11-26 (`gate-call.sh`).
    - `registry/src/lib.rs` touched, then each step: the test build of `registry` (3.9 s, 2 rustc runs), of `owed` (1.2 s, 3), lint of `registry` plain (0.7 s, 2) and with all features (0.7 s, 2), lint of `owed` plain (1.5 s, 2) and with all features (1.4 s, 2), measured 2026-11-26 (`gate-call.sh`); then the test build of `registry`, of `owed` and the lint of `registry` again: 0.1 s, 0.1 s, 0.2 s, 0 rustc runs, all `Fresh`, measured 2026-11-26 (`gate-call.sh`). One edit of `registry` compiled its library four times - a build with `testkit` off (its own tests), a build with it on (under `owed`'s tests), a check off, a check on - and nothing twice in one configuration.
    - Every `Dirty` reason cargo gave, verbatim: "the file `gate/crates/registry/src/lib.rs` has changed", "the dependency l7r_gate_registry was rebuilt", "the dependency l7r_gate_core was rebuilt", "the dependency l7r_gate_owed was rebuilt", "the dependency l7r_gate_claims was rebuilt", "the file `gate/crates/measure/src/lib.rs` has changed". None names a flag, a feature, a profile or an environment variable.
    - `core/src/lib.rs` touched, then the 28 gate manifests' test builds in turn: 75 rustc runs for 58 distinct targets, so 17 (23%) were a library compiled again in another configuration - `l7r_gate_owed` 4 times, `bundle`, `archive` and `registry` 3, `claims`, `arbiter`, `research`, `core`, `semantic`, `uncited`, `trials` and `record` twice, measured 2026-11-26 (`gate-call.sh`); 34.5 s in all, measured 2026-11-26 (`gate-call.sh`) (a touch changes no content, so rustc's incremental cache answers most of it: a floor, not an edit's cost).
    - A real one-line edit of `rust/gate/crates/measure/src/lib.rs` (a constant appended, then removed): 2.4 s and 2.0 s, 2 rustc runs each (the library and its test), and unchanged 0.1 s, measured 2026-11-26 (`gate-call.sh`).
    - A configuration this tree had never built compiles from nothing with NO `Dirty` line: the first test build of `owed` here took 20.0 s for 3 rustc runs, and bringing all 28 gate manifests' test builds up took 246 s and 67 rustc runs, of which 9 were `Dirty` and 58 first builds (`measure` 19.5 s, `reviews` 21.5 s, `record` 21.9 s, `arbiter` 19.6 s), measured 2026-11-26 (`gate-call.sh`). The tree had been handed out WARM, and was: for the lint and the coverage builds its earlier tasks ran. Of the five workspace crates with the most hashes in its `debug/` before these runs, one (`l7r_shared`) had a plain test executable; the likely reason, not measured, is that until the two-tier trial of 2026-11-26 a builder's tests ran inside the coverage build, whose green keeps the plain tests' too.
  - **What this says to the GM's question** (a builder's test runs of about 19 s each, as the brief relays it), every figure measured 2026-11-26 (`gate-call.sh`, the bullets above): a run that changes one crate compiles that crate's library and test, 2 to 4 s for a large gate crate at this load, a run that changes nothing compiles nothing (0.1 to 0.4 s of cargo), and about 19 s is what the FIRST plain test build of a large gate crate costs in a tree that has not built it, or it is the tests' own run time, which no compile cache holds: `dev/measurements/2026-11-26/build-levers/m9-results.md` has the guard family's test run with nothing to compile at 14.6 s and at 23.8 s after a touch of its root library, a band about 19 s sits in. `make task-time` splits a run's `build` from its `test` (451 T05) and says which.

- **Approach, PART 3 (the scratch sweep's `/tmp` rule) and T374 built inside it**: `rust/guard/src/guards/scratch_sweep_hooks/sweep/tmp.rs` widens the rule from `t<N>...` and `tmp.*` to every top-level `/tmp` entry of this uid, the new kinds at the sessions' threshold.
- Built here: T374 - the scratch sweep's `/tmp` rule widened to every top-level entry of this uid idle past the sessions' threshold, the session root, the seven directories a later step reads and an entry holding a socket or a pipe excepted (`sweep/tmp.rs` `READ_LATER`, `scratch`, `rendezvous`, `idle_scratch`).
  - **Today's `/tmp` against the old patterns**, measured 2026-11-27 (`du -sk` of each of 5,431 top-level entries and the newest mtime under each, `t301-kinds.sh` in the shared scratchpad): 5.13 GB outside `claude-1000/`, 2.96 GB of it idle three days or more. By kind, all and then idle three days, measured 2026-11-27 (the same walk): hand-named directories 667 / 656 (909 / 889 MB), hand-named files 1,468 / 1,438 (67 / 66 MB), `l7r-*` of the pre-449-T101 checks' tests 1,196 / 1,174 (229 / 220 MB), `guardlog-fixtures*` 828 / 828 (75 MB), Python's `tmpXXXXXXXX.*` 348 / 348, `plan-verdict-*` 228 / 184, `rollchild*` 116 / 116, `pymp-*` 53 / 53, `s<N>` 197 / 191 (819 / 603 MB), `p<N>` 180 / 132 (66 / 6 MB), `c<N>` 115 / 113 (304 / 238 MB), `fb-mr<N>` 8 / 8 (170 MB), `probe<N>` 2 / 2 (343 MB), `dl<N>` 2 / 2 (85 MB), `rh` 1 / 1 (282 MB). The old rule's kinds: `tmp.*` 15 / 0, `t<N>` 1 / 0 - it took everything it could name. `l7r-check` (1,078 MB), `l7r-pass` (566 MB) and `l7r-dl` (200 MB) were each written within three days, measured 2026-11-27 (the same walk).
  - **What the sweep must never take, and how it tells**: a running session's or check's entry is kept by the filter every plan passes through (a live process's cwd, binary or open file under it) and by the idle test (nothing inside changed since the threshold); a builder's scratch keeps the scratch threshold (`SCRATCH_SWEEP_TMP_HOURS`, a day); a hand-named entry, which no rule can tie to its session, waits the sessions' (`SCRATCH_SWEEP_DAYS`, three days: it goes when a finished session's own scratchpad would; the threshold a GUESS knob). Excepted by name, `READ_LATER`, from every fixed `/tmp/` literal outside the tests of `rust/`, `scripts/`, the Makefile and `.claude/agents/` and every `session_file` default, observed 2026-11-27: `l7r-check` (the gate's bundles and verdicts), `l7r-pass` and `l7r-dl` (the research-pass agent's), `l7r-archive-first`, `l7r-guard-default`, `claude-measure`, `claude-batching` (guards' state across turns). The session root `/tmp/claude-<uid>` by path (it has its own rules). An entry holding a socket or a pipe (`tmux-1000`, idle by mtime but a live server's: a listening socket shows in `/proc` only as `socket:[n]`). `l7r-tmp/` and `l7r-test-scratch/` are not excepted: their contents are dead processes' (`sweep_dead`) or emptied at each process's start (`beside_binary`), and a live run's are fresh.
  - **Red first**, 2026-11-27, `make rust-test CRATE=rust/guard ONLY="guards::scratch_sweep_hooks::sweep::tmp guards::scratch_sweep_hooks::sweep::cargo"` with only `idle_scratch`'s new threshold argument added: 2 failed, 10 passed - `a_hand_named_entry_goes_once_idle_three_days_but_the_read_later_ones_the_root_and_a_socket_s_stay` listed `[]` against the eight hand-named kinds (and part 4's, below). Green after: the module's 51 tests, then the crate's 638, measured 2026-11-28 (`make rust-test ONLY=`, `make builder-checks CRATE="rust/guard"`).
  - **Done, measured**: 5,199 top-level `/tmp` entries, 3,162.5 MB, under the new reason, measured 2026-11-28 (`l7r-guard --scratch-sweep dry` on the real disk from this tree's binary); none of `READ_LATER`, `tmux-1000` or `claude-1000/`.
- **Approach, PART 4 (coverage output in the wrong place)**: the writers are found dead; what changes is that the loose files go while a build runs.
  - **The writers**, observed 2026-11-28 (`find /` for `default*.profraw`, `find` of the cache for `*.profraw`, `git log` of the writers): the 27 `fixture-*.profraw`, `fixture-profraw-list` and `fixture.profdata` of 2026-10-30 18:10 are 444 T17's Python coverage driver (`scripts/gates/rust_checks.py`, 9c257f30ca) over the fixture crate `tests/fixtures/rust/fixture`, its llvm-cov target the cache root, deleted with the Python (449 T067); five `rust-<pid>-<id>.profraw` at `diagram-backlog/cover-{gate,guard,phases}/target/` of 2026-11-11 are `cargo llvm-cov show-env`'s `LLVM_PROFILE_FILE` in the family directory before 449 T108 gave each crate's run its own `view/` (`rustc/cover.rs` `run_one`, removed after its report), none newer; the `default_*.profraw` in builder trees were an instrumented gate tool (451 T247, 2026-11-25: `l7r-gate.sh` clears the coverage variables and removes an instrumented binary) and `make builder-done` removes strays (461 T08) - none on the disk today. The two `env_clear()` spawns (`pages/runner/work.rs`, `diffrun/run.rs`) start other programs, not an instrumented test binary. No live writer, so no writer is changed.
  - **Why T523's rule had not taken the root files**: the cache's share is planned only while no build runs, and a build ran in 28 of 30 samples 2 s apart, measured 2026-11-28 (`/proc/*/comm` at 00:54Z, three builders in flight); `cache-dry` said "a build runs". `sweep/cargo.rs` `loose` now plans every file at the cache root but `CACHEDIR.TAG`, and a `*.profraw` at a `cover-*/target/` top, idle past the threshold, while a build runs too (`sweep.rs` `beside`, `take` lets `cargo::STRAY` go): no build reads or writes either. A shell of cargo's markers stays in the build-gated plan (a build may start into one).
  - **Red first**, the same run: `a_loose_file_and_a_stray_profile_go_while_a_build_runs` listed `[]` against the root profile and the cover-target one under a fixture `cargo` process.
  - **The leftovers, taken once** by hand from the dry run's list: 35 files, 5.5 MB (30 at the cache root, `.rustc_info.json` among them, and the five cover-target profiles), measured 2026-11-28 (the dry run's lines, `rm -v`); after it 0 `*.profraw` in the cache to depth 4, measured 2026-11-28 (`find`).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| no code changed: a measurement, its scripts in `dev/measurements/2026-11-26/cargo-hashes/` | n/a: nothing fixed | n/a: tooling | none | n/a |
| part 3 and T374: the `/tmp` rule widened (`sweep/tmp.rs`) | pinned: `a_hand_named_entry_goes_once_idle_three_days_but_the_read_later_ones_the_root_and_a_socket_s_stay` red on the old rule | n/a: tooling | none | n/a |
| part 4: the loose files planned while a build runs (`sweep/cargo.rs` `loose`, `sweep.rs`) | pinned: `a_loose_file_and_a_stray_profile_go_while_a_build_runs` red on the old plan | n/a: tooling | none | n/a |

### T301 Approach (checklist part A)

1. **The goal, in the world.** The session knows why a target directory holds 20 to 31 hashes of one crate, and whether any of the gate's builds is repeated needlessly, before any cache is swept. Parts 3 and 4: no stale `/tmp` scratch of any kind outlives the sweep's thresholds, nothing a later step reads is taken, and no coverage output lies loose.
2. **The constraints.** The GM's rule that disk work begins later and that time saved outranks disk (the task line's restatement of 2026-11-26): nothing deleted, the session clone's cache read only. 451 T278 (the variant sweep) and T301's part 2 read this record. Parts 3 and 4: the same rule - nothing a later run reuses is taken (T365's lever D: `l7r-check/`, `l7r-dl/`, `l7r-pass/` excepted); a live session's and a running check's entries never (the brief).
3. **Where each comes from.** G: the task line and the GM's question of 2026-11-26 about a builder's repeated test runs, as the coordinating session's brief relays it; for part 3 the GM's putting disk work first after orchestration on 2026-11-27, relayed by the session with T374's line. O: the host's report `~/.claude/disk-report-from-host-2026-11-26.txt`, `dev/measurements/2026-11-26/tmp-clutter/t365-results.md` and the measurements above.
4. **Do they describe the world here?** Yes: the host's counts were found again from inside (`l7r_gate_pool` 31 and `l7r_mode_a` 29 fingerprint directories in `diagram-backlog/debug`, `l7r_gate_measure` 23 in `cover-gate`), measured 2026-11-26 (`fingerprints.py`); `/tmp`'s kinds re-measured 2026-11-27 and the cache's loose files 2026-11-28 (parts 3 and 4 above).
5. **The order.** Before T301's part 2 (what to evict) and before T278; T325, filed here, before either sweep is tuned, since it changes how many hashes are live. Parts 3 and 4 depend on neither.
6. **The exits.** Green: each crate's hashes explained field by field, and the pool tree's re-runs all `Fresh`, measured 2026-11-26 (`fingerprints.py`, `gate-call.sh`); parts 3 and 4, the two pins green and the real disk's dry run as above. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing, of this section, the three scripts and T325's line; the task is not ticked. Parts 3 and 4: one landing of the sweep's change; the task stays open for part 2.
9. **Done, measured.** 0 of 1,539 workspace fingerprint directories in three target directories explained by source content or by a flag flip, at most 1,218 by config history, the rest by live configurations and dependency-feature siblings, and every unchanged re-run 0 rustc runs, measured 2026-11-26 (`eras.py`, `gate-call.sh`, above). Part 3: 5,199 `/tmp` entries, 3,162.5 MB, planned by the dry run, none excepted among them, measured 2026-11-28 (`l7r-guard --scratch-sweep dry`), and part 4: 0 `*.profraw` loose in the cache after the leftovers went, measured 2026-11-28 (`find`).
10. **Before moving a constant.** n/a; part 3's threshold reuses `SCRATCH_SWEEP_DAYS` (a GUESS knob), no claim moves.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing is fixed here: no call rebuilds what it built, so there is no flipping setting to fix. The one cost found - a library compiled 2 to 4 times, once a feature combination - is a design choice between two forms that each need measuring, filed as T325. No map changes. Parts 3 and 4 change no map: disk freed under `/tmp` and the cache, and the cache's loose files no longer held by every running build.

**Found and left?**
- A crate below a `testkit` crate is compiled once for each feature combination the selected packages ask for: 17 of 75 rustc runs after a touch of `core` across the 28 gate test builds, measured 2026-11-26 (`gate-call.sh`), and in the coverage build a `-p` set never asked before must compile its downstream crates instrumented from nothing - inferred from the fingerprints and `cargo tree`, no coverage build was run to time it (67 of `diagram-backlog/cover-gate`'s 128 current-profile hashes differ from another only in a dependency's hash); visible effect: seconds of every test and coverage build below `core`, `research`, `registry`, `owed` or `archive`, and the sibling hashes the sweeps then keep. `rust/Cargo.toml`'s "ONE FEATURE SET FOR EVERY GATE CRATE" comment says testing one crate never rebuilds what another built with other features, which holds for outside crates only. Not fixed here: the fix is a choice between naming the whole family in every test and coverage build and compiling the test helpers always, each to be measured, and it changes `kept.rs`, `side.rs` and `cover.rs` - a builder of its own by the sizing rule. Filed as 451 T325; lands before T278.

- A pool tree handed out WARM compiles from nothing each configuration its earlier tasks never built: 58 first builds, 246 s for all 28 gate manifests' plain test builds in `diagram-backlog-t271`, measured 2026-11-26 (`gate-call.sh`). Not a defect and not filed: nothing is built twice, the cost is paid once a tree and a crate, and the builds are kept, and it is recorded here because it is one reading of the test runs the GM asked about.

- A running session's scratchpad is never judged by the sweep, and the coordinating session's holds 21.8 GB, about 5.06 GB of it in files over three days old (`find -mtime +3`, 219,570 files, measured 2026-11-27); visible effect: disk the sweep cannot free while that session lives. Not fixed here: the brief excludes a live session's scratch, and an entry-by-entry rule for one is the GM's decision on disk. Filed as T551; lands before T278.
- The sweep's `tmp` and `root` default to the real `/tmp` whatever `HOME` says (`scratch_sweep_hooks.rs` `Config::from_env`), so a guard run with a moved `HOME` and no `L7R_SELF_CHECK` on a prompt could start a real sweep with an empty session registry - read from the code, not observed; visible effect, if it happens: real `/tmp` scratch idle past the thresholds taken by a test's sweep, now 2.96 GB of hand-named entries, measured 2026-11-27 (the part 3 walk). Not fixed here: whether any suite reaches it is a measurement first. Filed as T552; lands before T278.

**Performance work?** yes for part 1: a measurement task, counted as performance work for ordering by the GM's words of
2026-11-20 (it makes nothing faster itself; what it found to make faster is T325's, a `[perf]` task). Parts 2 to 4 are disk work,
which by the GM's words of 2026-11-26 in `request.md` (on the disk work and the principle behind it, recorded in 451's request.md) begins after the talk on
parallelizing and is ordered by time saved, never by disk freed.


<!-- plan-archive: archived 2026-11-28 -->
### T565 (462 T563's trial: a tmpfs TMPDIR cut the shared, guard, lane and task suites' summed wall time 56.8 s to 33.8 s, -40%, at load 30-84, four copies, measured 2026-11-28, `dev/measurements/2026-11-28/t563-fsync-tmpfs/results.md`; a new mechanism, built in two halves)

- **Approach**: every test run the Rust checks start goes on a tmpfs in a user and mount namespace of its own, built in
  `rust/gate/crates/rustc/src/rustc/tmpfs.rs` (the build half's handoff, `T565-build.md`).
  - **The wrap.** `Tmpfs` (a `World` field, read from `L7R_TESTS_TMPFS`, `0` off, on by default) probes once a process:
    `unshare -Urm sh -c 'mount -t tmpfs ... && unshare --map-user=<uid> --map-group=<gid> -U true'`. Where the probe fails it says so
    once on stderr with a `fix:` line, and every run keeps the on-disk TMPDIR. `Tmpfs::dir` writes the empty listing
    `<base>.tmpfs-left` beside the run's directory, which marks it a mount point; `tests_tmp` (`run.rs`) then sets the internal entry
    `L7R_TESTS_TMPFS_WRAP=1`, and `run_seen`, the one spawn of every runner, starts the program through `tmpfs::wrapped` and removes
    the entry. So `tested`, `side.rs`'s binaries and its doc tests, `cover.rs`'s run and report, and `times.rs` all wrap with no change
    at their calls. The tmpfs is mounted over the run's own directory, so TMPDIR is exactly as long as on the disk (a `tmpfs`
    subdirectory, six characters more, turned up T570). The tests run as the caller's uid and gid in the nested namespace, so a
    read-only file still refuses a write, pinned by `tests/tmpfs.rs`.
  - **The leak pin inside.** From outside, the mount point reads empty. Each wrapped run, still inside, appends its tmpfs's entries
    (two levels, `find -printf '%P'`) to the listing, and `leak_checked` reads it through `tmpfs::left` with the same SHARED and
    SUBDIR filter as before. The process half (`left::ended`) is unchanged: a process in the nested namespace runs as the caller's
    uid globally, so `/proc/<pid>/environ` reads and SIGKILL lands, pinned by a test.
  - **`size=2g` is a GUESS knob** (`tmpfs.rs` `SIZE`): set far above T563's measured peak of 4.9 MB a suite, measured 2026-11-28
    (`runs.tsv`), so no test meets ENOSPC. A tmpfs's pages cost memory only as written, so the cap costs nothing unused. A suite that
    writes gigabytes would fail on it, and the knob moves.
  - **`make test-times` subtracts the wrap's cost** (the closing half's decision). Each test there runs alone, so it starts its own
    namespaces, where a crate's run starts them once a binary. The wrap costs about 16 ms a run, measured 2026-11-28 (20 wrapped
    `true`s, load 19-35, the build half), which against FR-008's 0.1 s bar would flag tests the checks run well under it. Running
    `times.rs` unwrapped was priced and declined: it would time each test with its fsyncs on the disk's journal, not as the checks
    run it. So `wrap_cost` times `CALIBRATE` (15, a GUESS knob) wrapped `true`s, keeps the best, takes it off each test's best
    (never below 0), and the report says how much. 15 and not `RUNS`' 3: under load a best of three sits high, and taking that off
    would hide a test over the bar.
  - **The two tests that failed on every T563 B run**, each fixed at its assumption, directory order, not skipped: shared's
    `session::tests::the_name_sources_read_as_the_python_read_them` (tmpfs readdir lists newest first) and guard's
    `scratch_sweep_hooks::disk::audit::tests::the_audit_names_every_place_...` (five entries tied at 8,000 bytes once a tmpfs
    directory holds 0 blocks), observed 2026-11-28, method: T563's `B-*-red.log` and the build half's red-first runs, red first under a tmpfs and green after.
  - **Every other crate under the wrap** (the closing half): `make rust-test FRESH=1` a crate, wrapped, over all 32 crates the build half had not run: every one green, none fell back to the disk (no `stays on the disk` or `did not mount` line), 1,022 s summed at load 11-61, observed 2026-11-28, method: `t565-sweep.sh`, its `dev/measurements/2026-11-28/t565-tmpfs-wrap/sweep-summary.txt`. No further readdir-order, EXDEV, statfs or block-count assumption showed.
  - **Before and after** (the closing half): `make rust-test FRESH=1` over T563's four suites through the real runner, the wrap off and on interleaved (off, on, on, off, off, on; the last run wrapped so the kept green ran on the tmpfs), one copy, load 13-28, measured 2026-11-28 (`dev/measurements/2026-11-28/t565-tmpfs-wrap/ab-runs.tsv`, `t565-ab.sh`). The tests' own time (cargo's `finished in`), the median of three a crate, summed, went off 20.5 s to on 15.2 s (-26%), shared 5.44 to 3.13 s, guard 3.59 to 2.38 s, lane 8.47 to 6.77 s, task 2.95 to 2.89 s, measured 2026-11-28 (`ab-runs.tsv`). Every run green. It is lower than T563's -40% at load 30-84 and four copies, measured 2026-11-28 (T563's `runs.tsv`), as expected, since the journal's contention is what the tmpfs removes, and there was less of it.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the Rust test runners' TMPDIR on a tmpfs in namespaces, the leak pin inside, the fallback, test-times' subtraction | n/a: tooling, no map | n/a: tooling | none | n/a |

### T565 Approach (checklist part A)

1. **The goal, in the world.** The tests' TMPDIR writes, fixture git and the browser test's Chromium profile among them, never reach
   the disk's journal. A host that cannot make the namespaces runs as before and says so once.
2. **The constraints.** T565's line: the runners' wrap, the leak pin inside, a fallback, the tests that failed under it fixed. FR-008's bar for
   `make test-times` (`times.rs` `BAR`). The sizing rules of `scripts/container/builder-brief.md`: a new mechanism is two builders. Constitution XIV:
   a test fixed at its wrong assumption, not skipped.
3. **Where each comes from.** G: the GM's measure, time saved (T562's request, 2026-11-28). R: T563's record. O: T563's windows, the
   build half's wrap cost, this half's sweep and before-and-after runs.
4. **Do they describe the world here?** Yes: the wrap runs through the real `l7r-rust` runner. The build half proved it end to end
   (the audit test red wrapped, green with `L7R_TESTS_TMPFS=0`), and every crate of the workspace ran under it here, observed
   2026-11-28, method: the sweep's `make rust-test FRESH=1` a crate.
5. **The order.** After T563 (lever A, git's fsyncs off, kept: harmless under B). Before T569 (the hooks suites) and T568, which
   T569 makes moot.
6. **The exits.** Green: the rustc, guard and shared first tier, and every other crate's tests under the wrap. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** One redesign. The first build mounted a `tmpfs` subdirectory, and the TMPDIR's six extra characters
   turned the make-only test red on every wrapped run (T570). Mounting over the run's own directory fixed it.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/rustc rust/guard rust/guard/shared"` green, and the sweep
   green on every crate, observed 2026-11-28, method: those commands.
10. **Before moving a constant.** n/a: no research claim. `SIZE` and `CALIBRATE` are new GUESS knobs, labeled at their definitions.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing on a map. The two fixed tests were wrong outcomes under a tmpfs (constitution XIV): each assumed
    the disk's directory order.

**Found and left?**
- `tests/hooks/hookrun.sh` sets the hooks suites' TMPDIR and runs its own leak pin from outside, so they stay on the disk, untrialled
  by T563. The task's line names it. Not fixed here: a fourth runner in shell with its own leak pin, a job past this brief's one.
  Filed as T569; lands before T568.
- The make-only guard refuses a scratch write of a guard file's name in a statement past 120 characters, because
  `shared::tree`'s `Target.segment` is cut at 120 and `make_only_hooks::scratch_hits_placed` pairs against the cut. Its test failed
  for every TMPDIR of 49 characters or more, on the disk too, measured 2026-11-28 by hand (44-48 pass, 49-59 fail).
  Not fixed here: a guard defect outside the runners, its own job. Filed as T570; lands before T569.

**Performance work?** yes, a `[perf]` task (451 FR-013): it makes the checks' and the landings' test phases faster. It is no
engine-speed task, so the checklist is answered for the record only.

### T565 Performance checklist (docs/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** IO waits in the test phases: T562 measured `land suite` at 1,077 s of its window, measured 2026-11-28 (T562's `phases.txt`), and git in the tests' TMPDIRs at 67% of the IO-wait time.
2. **Removes work, or only moves it?** Moves it into memory: the tests' writes and fsyncs land on a tmpfs, not the journal.
3. **What do you expect it to save, and why?** About 40% of the four suites' time at load, T563's B arm, measured 2026-11-28 (`runs.tsv`).
4. **How does the work grow with the settlement?** n/a: not engine work.
5. **What did the before and after show, and under what conditions?** Off 20.5 s, on 15.2 s (-26%), the four suites' summed median test time, three runs an arm interleaved, one copy, load 13-28, measured 2026-11-28 (`dev/measurements/2026-11-28/t565-tmpfs-wrap/ab-runs.tsv`).
6. **Did any map move, and does it still keep the research?** n/a: no engine code.


<!-- plan-archive: archived 2026-11-28 -->
### T568 (462 T563's record left the hook suites untrialled: `tests/hooks/hookrun.sh` set each suite's TMPDIR but not git's `core.fsync=none`, which T563 gave the Rust test runners; hooks-test was 155 s of T562's 25-minute window's test phases, measured 2026-11-28 (T562's `phases.txt`))

- **Approach**: the runner gives every suite git's `core.fsync=none`, and the change was measured on a small sample. The record
  is `dev/measurements/2026-11-28/t568-hooks-fsync/results.md`, measured 2026-11-28 16:55-17:09 UTC (`t568-trial.sh`).
  - **Built.** `tests/hooks/hookrun.sh`, the one place every suite's job passes through, builds its entries -
    `GIT_CONFIG_COUNT=<n+1>`, `GIT_CONFIG_KEY_<n>=core.fsync`, `GIT_CONFIG_VALUE_<n>=none`, where n is the run's own
    `GIT_CONFIG_COUNT` (none, or no number: 0) - and passes them to the suite's process on both of its command lines, the read
    recorder's and the plain one. They are APPENDED after any entries the run already carries, never in their place, so a
    caller's entries and a nesting runner's stay (test-parts runs this runner inside itself).
  - **Not exported.** The entries reach the suite alone. The runner's own later writes into the common git directory (the
    stamps, the kept renderings) keep git's default fsync: those are read after a crash.
  - **No suite sets `GIT_CONFIG_COUNT` itself**, observed 2026-11-28, method: `grep -rln GIT_CONFIG tests/ scripts/ Makefile`,
    which names `tests/hooks/test-sync-with-main.sh` alone, for `GIT_CONFIG_GLOBAL=/dev/null` on two calls - a different
    variable, which the appended entries pass over; that suite ran green with the entries set, six runs (`runs.tsv`, the `on`
    rows). The archive crate's `store.rs` drops every `GIT_CONFIG_*` and writes its own, as before.
  - **Red first.** `tests/hooks/test-parts.2.sh` gained cases: a fixture suite asks git itself (`git config --get-all
    core.fsync`) under the plain line, with an entry of the run's own before it, with a `GIT_CONFIG_COUNT` that is no number,
    and under the read recorder; the last pins that the runner exports none of them. On the old runner 44 passed and 4 failed;
    after, 48 passed, also when the shard itself runs with the entries already set, observed 2026-11-28, method: the shard run
    by hand against each runner.
  - **Measured: no gain this sample can show.** Four git-heavy suites (sync-with-main, review-gate, clone-sync-hooks,
    land-tooling), each alone, three rounds alternating off and on after a warm-up, at load 16.2-40.3: 309.3 s summed with git's
    default against 305.6 s with the entries, 1.2% apart, measured 2026-11-28 (`runs.tsv`). Two suites came out faster and two
    slower, and one suite's runs in one arm spread wider than the arms' gap (review-gate off 17.7-66.2 s), measured 2026-11-28
    (`runs.tsv`). The journal's commits requested: 930 off, 956 on, measured 2026-11-28 (`runs.tsv`, jbd2 `requested` deltas).
  - **Why it is built on a null result.** The brief allows it: T563's 8% on the Rust suites was about the noise's size at 16
    runs an arm, and three runs an arm cannot see that, measured 2026-11-28 (T563's `runs.tsv`). The change removes work (the fsyncs of repositories nobody reads after a
    crash; T562's 40-fixture loop forced 26-32 journal commits against 2-3, measured 2026-11-28 (T562's record)) and costs nothing.
  - **Not counted.** The fsync calls themselves: `strace` cannot attach in this container, observed 2026-11-28, method: `strace
    true` (`PTRACE_TRACEME: Operation not permitted`).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the hook suites' runner gives each suite git's `core.fsync=none`, appended; the sampled suites timed off and on | n/a: tooling, no map | n/a: tooling | none | n/a |

### T568 Approach (checklist part A)

1. **The goal, in the world.** The hook suites' throwaway git repositories cost the disk no fsyncs, as the Rust tests' do since T563.
2. **The constraints.** T568's line. The brief: the one place the suites all pass through; append, do not clobber; a small
   sample, not the whole of `make hooks-test`; one build at a time. T569 (the suites' TMPDIR on a tmpfs) is not this task.
3. **Where each comes from.** G: the GM's measure, time saved (T562's request.md, 2026-11-28). R: git's `core.fsync` (`none`
   means no fsync) and its `GIT_CONFIG_COUNT` / `GIT_CONFIG_KEY_<n>` / `GIT_CONFIG_VALUE_<n>` environment entries. O: T563's
   record and this task's `runs.tsv`.
4. **Do they describe the world here?** Yes: the suites timed are four of the run's own, started as the runner starts them (a
   fresh TMPDIR, an empty stdin), beside the other sessions' load, measured 2026-11-28 (`runs.tsv`).
5. **The order.** After T563. Before T569, whose tmpfs would make these entries free of effect, as AB was against B in T563's trial.
6. **The exits.** Green: test-parts.2's new cases and the sampled suites green with the entries set. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** One case was rewritten: the fixture suite first folded its stderr into its answer, and under the read
   recorder's stand-in shim the loader's warning landed there; it now drops stderr.
8. **The budget.** One landing.
9. **Done, measured.** test-parts.2: 48 passed, 0 failed, and all 24 measured suite runs exited 0, observed 2026-11-28, method: the shard run by hand and `runs.tsv`'s exit column.
10. **Before moving a constant.** n/a: no constant moved.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing on a map. No defect: no wrong outcome (constitution XIV), a speed lever whose gain this sample does not show.

**Found and left?** none

**Performance work?** yes, a `[perf]` task (451 FR-013): it takes fsyncs out of the hook suites' part of the checks and the landings. It is no engine-speed task, so the checklist is answered for the record only.

### T568 Performance checklist (docs/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** hooks-test was 155 s of T562's 25-minute window's test phases, measured 2026-11-28 (T562's `phases.txt`); within a suite, not in fsyncs at this load, by this sample.
2. **Removes work, or only moves it?** Removes it: the fsyncs of fixture repositories nobody reads after a crash.
3. **What do you expect it to save, and why?** Little: T563's trial showed about 8% on the Rust suites, near the noise, measured 2026-11-28 (T563's `runs.tsv`).
4. **How does the work grow with the settlement?** n/a: not engine work.
5. **What did the before and after show, and under what conditions?** 309.3 s off against 305.6 s on over twelve runs an arm of four suites, load 16.2-40.3, IO pressure 6.4-56.3, measured 2026-11-28 (`runs.tsv`): no difference outside the runs' spread.
6. **Did any map move, and does it still keep the research?** n/a: no engine code.


<!-- plan-archive: archived 2026-11-28 -->
### T573 (the GM 2026-11-28, his twenty-third message: a hook's call waited out its whole limit on a guard build longer than the limit and then ran the old binary, the limit a kill limit whose meaning 451 T452 changed and nobody re-derived)

- **Approach**: a hook's call that has a good binary to run no longer waits for a guard build. The wrapper, its launcher and their suite change, and no crate:
  - **The wrapper** (`scripts/hooks/l7r-guard.sh`, `build`): a call marked a hook's (`L7R_GUARD_HOOK=1`), with a good binary, with
    `L7R_GUARD_BUILD_SECS` unset and not a print-fresh call, waits `L7R_GUARD_STALE_SECS` - **0 s, a GUESS knob** - then runs the last
    good binary as before, the build left detached under `guard.lock` (451 T452's path, untouched) and the notice in `build.log` kept
    ("passed this call's 0 s limit; it carries on detached (pid ...)"). The next call after the build ends runs what it built.
  - **A hook's call with NO good binary keeps its wait, and the wait is now measured against its build.** His two answers were a
    really short wait or one long enough for the build to end; here the long one is right, because this call's other answer is no
    guards at all, where the stale call's was the last good ones. Is `L7R_GUARD_BUILD_SECS`'s default long enough? A guard build from
    nothing - an empty target, every dependency compiled, through the wrapper - took 36.7 s, the load average 1.9 at its start and 9.9
    at its end (observed 2026-11-28, method: `L7R_GUARD_TARGET` a scratch directory, one call timed, `cold.tsv`). That is this
    case's own state: no binary ever built means a fresh container's or a fresh mirror's first hook call, before any builder runs. So
    the default covers it there and the first call is guarded. It does not cover a cold build on a loaded machine (451 T286 saw one
    pass it), where the call goes through unguarded, said and logged, the build finishing detached, as today. A longer wait is not
    taken here: every hook entry but PreToolUse's is killed by the harness soon after the default, and a call killed there says and
    logs nothing (449 T004), so a longer wait needs the settings' timeouts raised for every session, and when this call happens
    under load at all is not measured. That loaded tail is still his "worst of both worlds" and is NOT closed by this task: it is
    the first item of Found and left, T577. This task's own line scopes it so ("where none was ever built, keep the wait").
  - **Kept as it was, being no hook's call or asking its own wait**: `L7R_GUARD_COLD_SECS` (451 T286) is untouched, a caller that
    sets `L7R_GUARD_BUILD_SECS` waits that (the Makefile's hooks-test, `scripts/land-tooling.sh`, `builder_tree.rs`'s handout, the
    suite's real-build case), and so do a print-fresh call and every call no hook made.
  - **Who is a hook: the launcher says so** (`scripts/hooks/l7r-hook`, `export L7R_GUARD_HOOK=1`), the one door every hook entry of the
    settings comes through (the suite's section 8 holds each entry to it). A deviation from the brief's sketch ("where a good binary
    exists, a hook call waits at most a short time"), which a default in the wrapper alone would have met: 61 suites and 22 Makefile
    lines name the wrapper (observed 2026-11-28, method: `grep -l 'l7r-guard.sh' tests/hooks/*.sh` and `grep -c` over the Makefile), and
    `tests/hooks/test-context-cap-hooks.sh` calls it with a bare `PreToolUse`, so neither a short default nor the event's name tells a
    hook from a suite run by hand after a guard edit - which would then be handed the OLD binary without a word and pass or fail on
    it. The wrapper reads the mark and unsets it before it runs the binary, so a watchdog or an idle-tests suite the guard starts does
    not inherit it. Cost: a session's hooks take the change when the `l7r-hook` of its project directory has it (the mirror's
    fast-forward, or a clone's next sync-in), since the mirror's wrapper alone, called unmarked by an older launcher, waits as before.
  - **The number, from its measurements** (`dev/measurements/2026-11-28/t573-guard-wait/results.md`; observed 2026-11-28, method:
    the wrapper timed in the pool tree `diagram-backlog-t271`, 22 cores, load average 28 to 37):

| what was built | n | seconds | label |
|---|---|---|---|
| a warm build after ONE comment line (`warm.tsv`) | 6 | 0.9 to 7.0, median 4.9 (the binary's `main.rs` 0.9; a guard file 3.1, 3.2; a shared-crate file 6.6, 7.0, 7.0) | observed 2026-11-28, method: `warm.sh`, load 28 to 30 |
| the same shared-crate line again (`after.tsv`) | 6 | 6.2 to 17.3 | observed 2026-11-28, method: `after.sh`, load 29 to 37 |
| four files restored at once | 1 | 24.6 | observed 2026-11-28, method: `warm.sh`'s last row |
| the mirror's last guard build, the one hook's build on record (`last-builds.tsv`) | 1 | 67.7 | observed 2026-11-28, method: `guard.started`'s time against `tool/l7r-guard`'s |
| five other trees' last guard builds - their own make steps' and handouts', no hook's (`last-builds.tsv`) | 5 | 17.5 to 49.7 | observed 2026-11-28, method: the same two file times |

    The brief's rule was "under what most finish in if that is a few seconds, or none if even warm builds are long". Three grounds
    for none. Even a one-line warm build is not a few seconds at this load: the twelve ran 0.9 to 17.3 s, median 7.0, so a 3 s wait
    would have caught 1 of the 12 and an 8 s wait 8 of 12 (observed 2026-11-28, method: the table's first two rows). A hook runs the
    MIRROR's wrapper, whose build follows a fast-forward of main, a landing's files and more than one line: the one such build on
    record took 67.7 s, and the other trees' real builds 17.5 s or more, past either wait (observed 2026-11-28, method: the table's
    last two rows). And the wait buys one thing only, the new guards on the call that STARTED the build rather than the next: every
    other call made while a build runs already skips the lock and runs the last good binary. So the wait is none, and the knob says
    what would raise it (most of a hook's builds ending inside it).
  - **After** (`after.tsv`, observed 2026-11-28, method: one comment line, then one call, three a side interleaved): a hook's call
    returned in 0.20, 0.09 and 0.03 s with its build ending 17.3, 14.7 and 6.2 s later, and an unmarked call waited 10.82, 15.37 and 6.97 s.
  - **RED FIRST** (observed 2026-11-28, method: the new suite beside HEAD's wrapper and launcher in a scratch copy): `tests/hooks/test-l7r-guard.sh`
    126 passed, 5 failed - the hook's call answered by the new build after waiting, no notice with the hook's wait, the mark handed on
    to the binary, the launcher's two marks; after, 131 passed, 0 failed, six runs in a row at load 6 to 18. The new cases are judged
    by WHICH binary answers and by the number in the notice (read from the wrapper), never by the clock.
  - **The suite's timing dependence, fixed here in two forms** (the brief's question; the wrapper change itself touches neither: those
    cases have no good binary, or set the limit).
    The count race: 'slow: one build tried: wanted [1], got [0]' and the slow heal's count read the fake cargo's call count as soon
    as a call returned at its short test limit, before the detached build's bash had reached its cargo under load; a new
    `await_calls <n>` waits, bounded, for the n-th call before each such count - the brief's slow case and slow heal, and T557's case.
    The clock race: 'slow: the call returns at its limit ... got [waited 2.88696]' failed once in this task's runs (observed 2026-11-28,
    method: the suite run at load 17, the 4th of 7 runs before this fix) - "the call did not wait for its build" was judged by a fixed
    elapsed bound against a fake build's fixed sleep. In the slow case, the cold case and the slow heal the fake build now ends on an
    event (`HOLD`, a file the test writes), and the judgment is read from the lock: the build still holds `guard.lock` when the call
    has returned.
    What is left, unchanged and not seen failing: the elapsed bounds of the cases that hold cargo's lock of `tool/`, the
    calibrated bound of 'past the limit', and that case's fake build still ending on a sleep (the far end of T557's mid-build window).

Built here: T557 - its case 'past the limit, a second call mid-build' failed the same way ('fast:0': the count read before the detached build reached its cargo); `await_calls 1` before the second call pins the window's start to an event, the build's reaching its cargo (the window's end is still the fake build's sleep, never seen outrun).

### T573 Approach (checklist part A)

1. **The goal, in the world.** A prompt, a tool call or a stop is not held while the guards rebuild: the last good guards answer at once
   and the new ones take over on the first call after their build ends.
2. **The constraints.** 449 D7 (the last good binary; none ever built goes through said and logged); 451 T452 (a build is never cut,
   it finishes detached under the lock); 451 T286 (a never-built guard before a make step waits its own bound); 449 T005 (each entry's
   timeout above the longest wait, `L7R_GUARD_BUILD_SECS`'s unchanged default, still checked by the suite); no caller that waits on purpose loses its wait.
3. **Where each comes from.** G: his twenty-third message (`specs/449-rust-codebase/port-talk-gm-goal.md`): "we should either have a
   really short timeout if we're not going to bother to wait for compilation to complete, or we should have a longer timeout so that
   the compilation can complete". O: the table above. O: the callers read (`Makefile`, `scripts/land-tooling.sh`,
   `rust/gate/crates/task/src/builder_tree.rs`, `tests/hooks/guard-shim.sh`).
4. **Do they describe the world here?** measured 2026-11-28 in this tree and read from every target's file times (the table); the
   mirror's build, the table's longest, is the one the GM's prompt waited on.
5. **The order.** After 451 T452 (landed); before T568 (the hooks suites' git, which runs this suite).
6. **The exits.** Green: the suite red on the old code in the five new cases and green three times after. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** A hook's call beside a stale good binary returns in 0.03 to 0.20 s where an unmarked one waited 7 to 15 s on
   the same builds (observed 2026-11-28, method: `after.sh`, three a side).
10. **Before moving a constant.** No research claim: `L7R_GUARD_STALE_SECS` is a new GUESS knob (0 s) with its measurement beside it, and
    `L7R_GUARD_BUILD_SECS`'s default stays for the calls it still bounds.
11. **Before fitting things into room.** n/a
12. **Before any fix.** A session's reader sees a prompt or a tool call answered at once after a landing that touched the guards, where
    it hung for the whole of the old limit, and for the length of that build the calls are judged by the previous guards, as every call but the first already was.

**Found and left?**
- A hook's call with NO good binary, on a loaded machine, waits out the whole default and then goes through unguarded: the wait buys
  nothing there (451 T286's cold build passed it; the one cold build timed here, on a quiet machine, did not), a first prompt or tool
  call held for the length of the default and then unguarded. Not fixed here: its two fixes are a wait long enough, which raises
  every hook entry's timeout in the settings, or no wait, which leaves a fresh tree's first calls unguarded on a quiet machine too -
  a choice that needs the measurement of when the call happens under load, and this task's line keeps the wait. Filed as T577; lands before T568.
- `rust/guard/src/guards/make_only_hooks.rs` refused a read-only loop that only named a guard binary's path (`[ -e $b ] && stat -c %.Y $b`,
  `b` a `tool/l7r-guard` under the cargo targets) as "a Rust binary run directly": a refusal on correct work, observed 2026-11-28,
  method: this task's reading of the targets' file times, one refusal. Not fixed here: it is the guard crate's command parser, another
  job than the wrapper's wait. Filed as T576; lands before T568.

**Performance work?** yes - a `[perf]` task (451 FR-013): it takes the wait for a guard build off the hook calls that start one, and is not an engine-speed task.

<!-- plan-archive: archived 2026-11-28 -->
### T567 (the lane-drop test went red at load in 462 T563's trial and red the lane's batch 461-13 on 2026-11-28, ejecting 461 T107, a change outside the task crate: a `flock` let go by its file's close, which a copy of the descriptor in a forked child outlives)

- **Approach**: the lane's lock is let go by `flock -u`, never by the close alone, in the two probes and the one test that still closed. The files named below change, and no wait, sleep or retry is added.
  - **The cause.** A `flock` belongs to the open file, and the close of a descriptor frees it only when every copy of that
    descriptor is closed. The test binary's other tests spawn `git` on their own threads all the while, and each child holds a
    copy of every descriptor of the process from its fork to its `exec`. The time between the two grows with the load: that is
    the whole dependence on timing. 461 T14 found the same thing in the lane crate and fixed its `runner::free` and
    `runner::release`, and `l7r_shared::lane_wake::runner_lives`; the task crate's and the tree crate's copies of the probe were
    left closing.
  - **The two panic lines, one cause each side.** Line 309 (now 313): the test let its stand-in runner's lock go by
    `std::mem::drop(held)`, a forked child still held a copy, and the next drop read "the lane's runner lives" where it should
    have read the open batch. Line 326 (now 330): the drop at 308 probed with a bare `flock -n` and closed, so the PROBE's own
    lock stayed behind a child's copy, and the next drop read a runner. Both logs on record carry that message at 326
    (`dev/measurements/2026-11-28/t563-fsync-tmpfs/default-task-red.log`; the lane's `attempts/461-13-1.log`).
  - **The code** (`rust/gate/crates/task/src/builder_tree.rs`, `lane_busy`; `rust/gate/crates/tree/src/state.rs`,
    `runner_started`): each asks `l7r_shared::lane_wake::runner_lives(common)`, the shared probe that lets go by `flock -u`, in
    place of its own `File::open` and `flock -n`. One copy of the probe where there were three (FR-003).
  - **The test** (`rust/gate/crates/task/src/builder_tree/tests/lane.rs`): it keeps a copy of the stand-in runner's descriptor
    (`held.try_clone()`) to the test's end, which is what a forked child holds, on every run and not only at load; and it ends
    the runner by `flock -u` before the drop, as the lane's `runner::release` does. The event waited on is the unlock itself,
    which has happened when `flock -u` returns.
  - **Production has the same defect, and it is fixed here, not only the test.** An unreleased probe leaves the lock held from
    its close until the forked child's `exec`, so a `make builder-tree-drop` or the tree state's lane rule asked in that moment
    reads a runner that is not there. It needs another thread of the probing process to fork during the probe, so outside a
    test binary it is rare: no instance is on record. The runner's own end already used `release`, so a runner that has exited
    is not seen alive for that reason.
  - **RED FIRST** (observed 2026-11-28, method: the test with the copy kept and the old `drop` release, one run,
    `dev/measurements/2026-11-28/t567-lane-drop-flake/red-first-copy-held.log`): 0 passed, 1 failed, at the open-batch
    assertion; with the `flock -u` release and the two probes changed, 1 passed, and the crate's 175. This is the test side's
    red, on every run. The probe side has no red on every run: its descriptor is opened inside `runner_lives`, where a test can
    keep no copy, and the lane crate's `a_probe_and_an_ended_runner_leave_no_lock_behind_a_copy_of_their_descriptor` pins the
    same rule on `runner::free`.
  - **At load** (observed 2026-11-28, method: `make under-load CMD='make rust-test CRATE=rust/gate/crates/task ONLY="tests"'
    COPIES=6 LOOPS=10 MAX_MINUTES=4`, the logs in `dev/measurements/2026-11-28/t567-lane-drop-flake/`):

| code | burners | runs | red | 1-minute load, start to peak | wall s |
|---|---|---|---|---|---|
| before, `ONLY="builder_tree"`, 4 copies x 8 loops | 0 | 32 | 0 | 25.7 to 28.1 | 25 |
| before | 20 | 60 | 1 (line 309) | 24.7 to 187.0 | 204 |
| after | 20 | 60 | 0 | 25.1 to 31.1 | 21 |
| after | 60 | 60 | 0 | 21.6 to 47.9 | 32 |

    The after runs are NOT at the before run's load: its peak of 187 came from other sessions' work beside it (a landing's gate
    ran then), and the tool caps copies and burners at 66 on this machine. So 0 of 120 after against 1 of 60 before does not by
    itself show the fix; the red on every run above and the mechanism do.

### T567 Approach (checklist part A)

1. **The goal, in the world.** A landing's gate is not red, and no task is ejected, for a lock a forked child's copy kept; a drop of the lane's tree and the tree state read a runner only where one holds the lock.
2. **The constraints.** T567's line: remove the dependence on timing by waiting on the event, never a longer sleep or a retry. FR-003: one copy of a rule. Constitution XIV: the defect is fixed in every copy that lives.
3. **Where each comes from.** O: 462 T563's trial and the lane's batch 461-13. R: none. G: none beyond the task's `[bugfix]` standing.
4. **Do they describe the world here?** Yes: the test with a copy kept is red on every run on the old release, and the whole suite at load was red 1 run of 60, measured 2026-11-28 (the table above's second row, `make under-load`).
5. **The order.** After 461 T14, whose shared probe it reuses; before nothing.
6. **The exits.** Green: the test passes with a copy of the descriptor held, and `make builder-checks` on the task and tree crates. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one cause, already named by 461 T14.
8. **The budget.** One landing.
9. **Done, measured.** The test green with the copy held (175 of 175 in the task crate, 65 of 65 in the tree crate), and 0 red of 120 runs at load 21.6 to 47.9, measured 2026-11-28 (`make builder-checks` on both crates, and the table above's last two rows).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No map changes. The wrong outcome: `make builder-tree-drop` refusing the lane's tree for a runner that does not live, and a red gate with no defect in the change it judged.

**Found and left?** none

**Performance work?** no


<!-- plan-archive: T568 to T568 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-11-28 -->
### T579 (the GM's two questions of 2026-11-28 in request.md - one compile for the test build and the lint, or lint at a later stage - measured: build neither now)

- **Approach**: a MEASUREMENT (a trial); no source file changes. The record is
  `dev/measurements/2026-11-28/t579-lint-placement/results.md`. Part 1 reads the day's `Phase` lines (2026-11-28T00:00Z to
  18:50Z, the four pool trees) from the clone's event log; part 2 is a trial on `rust/gate/crates/lane` in a `git archive` copy
  of HEAD with a scratch target, at load 17 to 33, measured 2026-11-28 (`t579-trial.log`'s load column).
  - The session's figures hold: the builders' lint was 407 lines, 96 red, 122.1 min and their check's format 357 lines, 91 red, 4.5 min, measured 2026-11-28 (`t579-runs.py` over the Phase lines).
  - 18.5 of the lint's 122.1 min are slot waits inside a lint line, measured 2026-11-28 (`t579-runs.py`, time overlap by tree): filed as T582.
  - 31 of 58 builder tasks had a lint red, in 59 of 226 check runs and 39 streaks, measured 2026-11-28 (`t579-runs.py`, `t579-streaks.py`).
  - Each lint-red run cost one rerun, 59 reruns and 63.1 min wall, 26 of them (20.5 min) after a run whose only red was lint, measured 2026-11-28 (`t579-runs.py`).
  - The builders fixed a streak in 41 s at the median and 40.1 min in all, measured 2026-11-28 (`t579-streaks.py`: first red to green, less the reruns' wall).
  - The structural share is 3 of 39 streaks by a fixing time of 200 s or more and at most 11 of 39 by the widest mark, measured 2026-11-28 (`t579-streaks.py`): a proxy, for no line keeps which lint fired - filed as T580.
  - Lint out of the builder would save about 134 check min a day and cost 390 to 620 min at the develop-to-main tier, measured 2026-11-28 (results.md, "The move, priced": about 23 of the day's 34 batches lint-red, each a fix-up builder and one more gate of 405 s at the median): NOT NOW, break-even at 5 to 8 lint-red batches a day.
  - Clippy's driver as the test build's compiler saved 0.5 CPU s of 6.8 on a body edit of `lane`, 2.9 of 21.7 on its dependency's and nothing on `task`'s own test target, measured 2026-11-28 (`t579-cycle.sh`, three rounds, the order rotating): inside the runs' spread, so the workspace was not tried.
  - A finding under the wrapper is a failed build with no test binary unless lints are capped to warnings, and capped it reports the same 4 messages as clippy and replays them from a fresh unit, measured 2026-11-28 (`t579-step.sh`, two lints injected in the scratch copy).
  - A wrapped and a plain build do not re-key each other (0 units rebuilt) and keep two sets of artifacts, 628 MB more for 14 crates, while a change of `CLIPPY_ARGS` rebuilt all 14, measured 2026-11-28 (`t579-trial.log`).
  - The coverage build cannot carry it: `rustc/cover.rs` already sets `RUSTC_WORKSPACE_WRAPPER` and compiles `cfg(coverage)`, observed 2026-11-28, method: reading `cover.rs`'s `workspace_only`.
  - The shared compile is DECLINED: its bound is about 40 min a day in the builders' trees and under 87 at the landing tier, measured 2026-11-28 (results.md, part 3), against findings collected from build JSON, a keyed `CLIPPY_ARGS`, a second artifact set and a wrapped pre-warm.
  - The landing tier's own lint was 173.2 min, 828 lines, 0 red, 826 of them compiling a crate, measured 2026-11-28 (the Phase lines of `make land`, step lint): the larger lever, filed as T581.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the three things measured and written up; the trial on a scratch copy with a scratch target, both removed | n/a: a measurement, no source changed | n/a: tooling | none | n/a |

### T579 Approach (checklist part A)

1. **The goal, in the world.** The GM and the session know what lint costs the builders, what moving it to the develop-to-main tier would cost there, and whether one compile can serve the test build and the lint - each with the day's minutes, so the tier knob is set on figures.
2. **The constraints.** T579's line and its FIRST QUESTION; 461 FR-004 and FR-012 (the fix-up builder, the three tiers) and 461 T120 as open; the brief's limits (no source change, one crate, a scratch target, no workspace-wide build unless the one-crate result earns it).
3. **Where each comes from.** G: the GM's two messages of 2026-11-28 (request.md, "lint and the test build - one compile, or lint at a later stage (T579)"). R: `rust/gate/crates/rustc/src/rustc/lint.rs` (the passes), `cover.rs` (the coverage wrapper), `scripts/container/builder-brief.md` (a fresh builder's re-reading after a handoff, its own figure). O: the Phase lines and the trial above.
4. **Do they describe the world here?** Yes for part 1: it is the day's own record, every builder's check run in the four pool trees. Part 2 is one crate at load 17 to 33, measured 2026-11-28 (`t579-trial.log`), three runs a case, compared by CPU seconds because wall moved with the load.
5. **The order.** After 451 T355 and T411 (the lint's lanes and keys, which the figures include). Before T580, T581 and T582, which it files, and before any move of lint between tiers, which waits on 461 T120.
6. **The exits.** Green: the record with the three answers and each lever priced and filed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** Two regroupings of part 1. The first split of runs, by a gap alone, merged a red run with its quick rerun and left 6 of the streaks open, where splitting at each restart of the step order closed all 39, observed 2026-11-28, method: `t579-streaks.py` run on both splits. Task ids alone merged 461 and 462's T107 and T146; the key is feature and task. The Edit lines alone showed no write in 55 of 67 red crates, the builders writing by shell, so the `PostToolUse` lines' `writes` were added, observed 2026-11-28, method: the event log's Edit lines between each red and its green.
8. **The budget.** One landing.
9. **Done, measured.** `results.md` answers (1), (2) and (3) with its tables, observed 2026-11-28, method: the scripts named beside each.
10. **Before moving a constant.** n/a: no constant moved.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing on a map; no defect is fixed in a measurement. The levers found are filed below.

**Found and left?**
- A red lint keeps no text: its Phase line holds the exit code alone, so which lint fired on 2026-11-28 is named in 4 of the day's 10 handoffs and known by proxy for the rest, observed 2026-11-28, method: `grep -rlaI 'clippy::'` over the clone's git directory and its worktrees'; not a defect (constitution XIV): no wrong outcome, a measurement the record cannot make (its task is in the Approach above).
- The landing tier's lint ran 173.2 min for 0 red of 828 lines, observed 2026-11-28, method: the Phase lines of `make land`, step lint; not a defect (constitution XIV): slower landings, no wrong outcome - a speed lever (its task is in the Approach above).
- 18.5 of the builders' 122.1 lint minutes are slot waits, observed 2026-11-28, method: `t579-runs.py`'s overlap of slot-wait and lint lines; not a defect (constitution XIV): slower checks, no wrong outcome - a speed lever (its task is in the Approach above).

**Performance work?** yes, a `[perf]` measurement (451 FR-013): it measures where the builders' and the landing tier's lint time goes and prices two levers. It is no engine-speed task.


<!-- plan-archive: archived 2026-11-28 -->
### T575 (T572's measurement: a guard test and the browser crate's coverage run each went red once under load and green beside it, and the second red a landing's gate the same day, 461 T101's, on `rust-checks: cover FAILED on rust/browser` with no test named)

- **Approach**: two clocks a busy machine outlasts become waits on the thing waited for. `rust/browser/src/cdp.rs` changes, and the guard's test files that tried the lock against a clock; no guard's code does.
  - **(b), the cause as read from the kept output.** No test failed and none timed out. T572's kept output of its red run
    (`dev/measurements/2026-11-28/t575-load-flakes/t572-red-run.txt`) shows the browser crate's tests passing and the REPORT step
    failing: lines of `invalid instrumentation profile data (file header is corrupt)`, each naming a `.profraw` of a different
    process, then `error: no profile can be merged`. The tests' Chromium is this test binary started again (`testkit.rs`), so
    under coverage each fake writes a profile of its own as it exits. `Cdp::close` gave a browser that had answered its close
    the test build's short `CLOSE_WAIT` to exit and then KILLED it. A fake still writing its profile when that wait ended was
    killed mid-write, the file left short, and `llvm-profdata merge` refuses the whole merge for a short file. What makes so
    small a write outlast the wait is the disk, not the processor: the kernel holds a writer back while other work dirties
    pages faster than the disk takes them.
  - **(b) reproduced, and by which load.** The coverage build's test binary was run directly with `LLVM_PROFILE_FILE` in a
    directory a run, then `llvm-profdata show` asked of every profile it left (`t575-prof.sh`, `t575-io.sh` in the measurement
    directory, their output beside them); `make rust-cover` in a loop would reuse its green result after the first run and
    count nothing.

| code | beside | runs | tests red | runs with a cut profile | 1-minute load, start to end | label |
|---|---|---|---|---|---|---|
| before | 44 busy loops | 6 | 0 | 0 | 20.7 to 51.0 | observed 2026-11-28, method: `t575-prof.sh`, 44 burners |
| before | 3 loops writing 1.5 GB files to the same disk | 8 | 0 | 2 (3 and 4 profiles of 20: six cut at 68,072 of 70,376 bytes, one empty) | 46.1 to 30.5 | observed 2026-11-28, method: `t575-io.sh`, 3 writers, `before-kept-profiles.txt` |
| after | 3 loops writing 1.5 GB files to the same disk | 16 | 0 | 0 | 17.8 to 17.0 | observed 2026-11-28, method: `t575-io.sh`, 3 writers, `b-after-writers.log` |

    Disk pressure was the same both times: 48.1 before and 48.6 after (observed 2026-11-28, method: `/proc/pressure/io`, its `some avg10`, read at each set's end).
    Processor load alone did not cut one profile; disk writes beside the run did, with every test green - the red runs' own shape.
    The landing's red run kept no output (its log holds the later green run). Its `cover-run` line in the event log is 14.1 s
    with code 1 and T572's red run's is 14.5 s with code 1 (observed 2026-11-28, method: the Phase lines of
    `l7r-events/462-efficiency-backlog.jsonl`, step `cover-run`, crate `rust/browser`), so that it is the same failure is
    inferred, not read.
  - **(b), the code** (`rust/browser/src/cdp.rs`): the test build's `CLOSE_WAIT` is a minute, as `lit.rs`'s `READY_WAIT` is
    since 451 T70, and the wait ends at the browser's exit. `close` waits on the reader thread's hang-up (the browser's end of
    the pipe closes when the process ends) where it slept a fraction of the wait a step, then reaps, asking each `REAP_STEP` for
    the instant between the pipe's end and the process being there to reap. A browser that exits pays none of the ceiling, and
    no test sits the minute out: the crate's 34 tests ran in 2.15 s (observed 2026-11-28, method: `make rust-test
    CRATE=rust/browser`, the load average 25), the end-to-end test's real Chromium, closed twice, among them - so its exit
    does end its pipe, and no helper process of its own holds the pipe open past it. A browser that never exits is killed at the wait's end as before, and the tests
    of one set a short wait of their own. The shipped wait is unchanged: a real Chromium killed while it exits loses nothing
    the crate reads. A minute is a ceiling and still a clock; how long a held-back writer can take was not measured, so it is
    a GUESS knob with no claim behind it, set where `READY_WAIT` is.
  - **(a), the cause.** `disk/low/tests.rs` took the sweep's lock by a run of `flock -n` tries with no wait between. The lock is
    a `flock`, which belongs to the open file: the eviction the test has just run lets it go by closing, and a child another
    test's thread forked meanwhile holds a copy of that descriptor until its `exec` (462 T567's mechanism, and the reason
    `locked_by` itself waits before it refuses). The tries were a clock: 500 `flock -n` took 641 ms (observed 2026-11-28,
    method: a shell loop timed, the load average 25). Beside a busy disk an `exec` waits on its program's pages longer than that.
  - **(a), the code**: the try is `flock -w60`, which sleeps in the kernel until the lock is free and is woken by its release - a
    wait on the lock, under a ceiling (a GUESS knob, a minute as the browser's) that a free lock pays none of and that fails
    the test by name where a lock held for good would hang the run. The same line stood in more tests than the one named and
    is changed in each: `scratch_sweep_hooks/tests.rs`, `scratch_sweep_hooks/disk/tests.rs`, `stall_watchdog_hooks/tests.rs`
    (observed 2026-11-28, method: `grep -rn '0\.\.500' rust/`, which also names the pages crate's wait for a detached child's
    file, a sleep a try and so already a wait, left as it is). Letting the lock go by `flock -u` in the guards themselves,
    T567's fix for the lane, is not taken: a guard's process forks on no other thread and ends at once, so outside a test
    binary no wrong outcome is on record or expected, and the tests' wait covers the test binary.
  - **(a) at load, not reproduced.** On the old code 0 of 24 runs were red beside 30 busy loops at load 23.6 to 32.1, and 0 of 32
    beside the same and the three disk writers at load 26.9 to 71.9 (observed 2026-11-28, method: `make under-load CMD='make
    rust-test CRATE=rust/guard ONLY="guards::scratch_sweep_hooks"' COPIES=4 MAX_MINUTES=4 BURNERS=30`, `a-before-burners.log`,
    `a-before-burners-writers.log`). T572's red was a run of the guard's whole suite under coverage, which these were not. So
    this fix rests on the mechanism in the code, not on a before and after.
  - **RED FIRST.** With the new tests on the old code, 6 passed and 1 failed (observed 2026-11-28, method: `make rust-test
    CRATE=rust/browser ONLY="cdp::tests"`, `b-red-first.log`):
    `a_closing_browser_is_waited_for_by_its_exit_under_a_ceiling_no_load_reaches`, at its assertion that a launched browser's
    wait is the minute. After, all 7 passed (observed 2026-11-28, method: the same command). It holds the constant by its value
    because a test the old kill reaches must outlast the old wait, well past FR-008's bar for a test; its browser also answers
    its close, lingers and leaves a file, which `close` must find. `a_browser_that_shuts_its_pipe_and_lives_on_is_killed` covers
    the reaping loop's step on every run, which a fake's exit reaches only by timing. (a) has no red on every run: the copy is
    held by another test's child. That second test first waits for the pipe's end, then closes: closed at once, the script's
    start raced its short wait and the step was reached only when the script won.
  - **Does 462 T565's tmpfs bear on (b)?** No. The profiles are written to the crate's `view/` directory under the build cache
    (`cover.rs`, `LLVM_PROFILE_FILE`), on the host's disk, not to the tests' `TMPDIR`, and the landing's red came after T565
    landed. Moving `view/` to the tmpfs would take the profiles off the held-back disk, and is not needed once no fake is killed.

### T575 Approach (checklist part A)

1. **The goal, in the world.** A coverage run of the browser crate or the guard is red only for a failing test or an unreached line, whatever else the machine is doing; no landing's gate is red for a profile a kill cut or a lock tried against a clock.
2. **The constraints.** T575's line and its brief: wait on the event, never a longer sleep or a retry loop; a real time bound said where it is one. FR-008: a test's time bar. Constitution XIV: fixed in every copy that lives.
3. **Where each comes from.** O: T572's measurement and the landing gate of 461 T101. R: none. G: none beyond the task's `[bugfix]` standing.
4. **Do they describe the world here?** Yes for (b): 2 of 8 runs left cut profiles beside disk writers on the old code, measured 2026-11-28 (`t575-io.sh`, the table above). For (a) the red was not reproduced, 0 of 56 runs, measured 2026-11-28 (`make under-load`, the two logs above), and the mechanism is 462 T567's, read in the code.
5. **The order.** After 462 T565 and T567; before T584, which makes the gate say which step failed.
6. **The exits.** Green: no cut profile beside the disk writers, the new test green, `make builder-checks` on both crates and a coverage run of rust/browser. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: (b) was read from the kept output and reproduced; (a) has one mechanism, already on record.
8. **The budget.** One landing.
9. **Done, measured.** 0 of 16 runs left a cut profile beside the three disk writers, against 2 of 8 before, measured 2026-11-28 (`t575-io.sh`, the table above). The browser crate's 34 tests and the guard's 651 were green, lint and format clean, measured 2026-11-28 (`make builder-checks CRATE="rust/browser rust/guard"`). A coverage run of rust/browser was clean, its tests 1.7 s and its report 0.3 s, measured 2026-11-28 (`make crate-checks CRATE=rust/browser`).
10. **Before moving a constant.** The test build's `CLOSE_WAIT`, from 300 ms to 60 s: a GUESS no claim states, a ceiling and never a target. `REAP_STEP`, 1 ms, new: a GUESS, the same.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No map changes. The wrong outcome: a landing's gate red, and its batch held, with every test green and no line unreached.

**Found and left?**
- The gate says "fix what it names (a failing test)" for a failed coverage REPORT too, and the landing's output kept only `lines no test reaches: 0`: its visible effect, a red gate that names nothing to fix (this task's (b) took the kept output of another run to read). Not fixed here: it is the gate's `rustc` crate, outside this task's crates and its brief's job. Filed as T584; lands before T579.

**Performance work?** no

<!-- plan-archive: archived 2026-11-28 -->
### T584 (462 T575's finding: a landing's gate went red on `rust-checks: cover FAILED on rust/browser` and `lines no test reaches: 0` with every test green, because one line stood for every failure of a coverage run and the report's own failure was not kept)

- **Approach**: a red coverage run says which of its steps failed, with that step's own words and fix, in the check's verdict beside the crate's `FAILED` line, and keeps its whole output in a file the line names. `rust/gate/crates/rustc/src/rustc/cover.rs` and a new `cover/red.rs` change, and `rustc.rs` where it calls them; the lane's crate does not.
  - **The cause, read in the code.** `run_one` handed back the tests' result or the report's alike, and `missed` printed `the coverage run failed on <crate> - fix what it names (a failing test)` for either, for a failed build, and for a green run the leak pin turned red. It printed the output's tail (`tail`): in T572's kept red run (`dev/measurements/2026-11-28/t575-load-flakes/t572-red-run.txt`) that is the report's `warning:` lines, a profile each, with its `error:` lines last, so the cause was there but under a head that said a test had failed.
  - **Was the output lost to the channel?** No. The line was written straight to the gate's stderr, and that does reach the lane's attempt logs: 35 of the clone's 78 attempt logs hold a `rust-checks: cover tests` or `cover report` line, which goes the same way (observed 2026-11-28, method: `grep -l` over `.git/l7r-lane/attempts/*.log`). T575's section already says how the landing's was lost: its log held the later green run. So two things are built: the words go into the check's verdict, under `cover FAILED on <crate>` and the `<dir> - lines no test reaches: 0` line (both unchanged, the lane reads them), and the red run's whole output goes to a file a later run of another crate does not overwrite.
  - **The step is tagged where it is known** (`Step`: `Build`, `Tests`, `Report`, `Left`), never guessed from the output's text: `run_once` answers `Tests` where the tests are red and `Report` otherwise, `run_job` answers `Build` for a crate with no test binary and `Left` for a run green at its report that `leak_checked` made red, and `missed` reads a report that exited 0 and left nothing readable as the report's failure.
  - **What each says** (`red::said`; every wording pinned by a test, whole):
    - `the coverage BUILD failed on <crate> - no test ran and no line is judged; fix what the compiler names, then ask again`, the build's last output below.
    - `the coverage run's TESTS failed on <crate> - failing: <tests> - fix what fails there (make rust-test CRATE=<dir> ONLY=<test> runs one alone), then ask again`, the tests named from libtest's `---- <test> stdout ----` lines, the first `NAMED` and the rest counted; cargo's own lines stay below it, the `thread '...' panicked at` lines the lane reads among them. A red run that names none (killed at its ceiling, or a crash) says so.
    - `the coverage REPORT failed on <crate> - every test passed; cargo llvm-cov report itself failed, so no line is judged and no test is to fix`, then the report's last `error` lines (`NAMED` of them at most; its last lines where it wrote no `error` line), then the profiles it refused by file name with their count, or `it exited 0 and wrote no report this check can read`, and the fix for each.
    - `the coverage run on <crate> passed its tests and wrote its report, then failed on what the tests left behind`, the leak pin's own lines, which carry their fix, below.
    - Each ends `the red run's whole output: <family's cover directory>/red-<crate>.log`. The file is written at every red run of the crate and removed at its next green one, so it never describes a run that passed. It stands beside `lcov-<crate>.info`, one a crate, so the landing's attempt log and `make crate-checks` both show its path in the line.
    - The closing line, `N crate(s) failed cover - test the lines llvm-cov names, from the crate's tests`, now ends `; a crate whose build, tests or report failed says its own fix on its line above`.
  - **A report that refuses a cut profile: is one re-run of the report, the cut profile dropped, sound? No, and the crate's coverage is run again once instead.** A cut profile loses its process's counts. A report over the profiles left can never pass a crate falsely, but a line only that process reached would be listed as unreached: a red naming lines a test does reach, the same misleading red in another form. So where every test passed, the report failed and its stderr names a `.profraw` it refused (`llvm-profdata`'s `warning: <path>.profraw: <why>`), `run_one` runs the crate's tests and report once more and says so on the timing lines, green or red after it: `rust-checks: cover report <crate> failed with every test green: it refused N profile(s) cut short or empty (<names>) - the crate's coverage, tests and report, is run again once (462 T584)`. Red again, the REPORT line says it was run again and failed the same way, and names the fix T575 found: wait for a started process's exit where a clock kills it. The second run is inside the one `cover-run` span and the one leak pin, so the event log holds one line a crate with the code it ended at; a red line beside a crate that passed would be a red unit the lane places (`attribute.rs`). Label: guess - once, not twice, is a knob no measurement sets; T575 saw 2 of 8 runs cut beside three disk writers (observed 2026-11-28, method: `t575-io.sh`). A report that fails any other way is not run again. The first run's whole output is not kept where the second is green: the timing line carries its count and names.
  - **The callers.** `covered_each` answers each crate's lines and its red run's words; `check` and the together-run (`owed_coverage`) put them in the verdict's stderr through `cover_ran`. `uncovered_each`, kept for `uncovered --crate` (JSON on stdout, no verdict to carry words) and the tests, writes them to stderr as before. Each cause is printed once.
  - **RED FIRST.** The three new tests on the old code, beside the module's three old ones: 3 passed, 3 failed (observed 2026-11-28, method: `make rust-test CRATE=rust/gate/crates/rustc ONLY="rustc::tests::cover"`, `dev/measurements/2026-11-28/t584-cover-step/red-first.log`); after, 6 passed (`after-cover-tests.log`). The fake report's stderr is T572's kept red run's, two of its profile lines and its two errors, with one empty profile's line from T575's `before-kept-profiles.txt`.

### T584 Approach (checklist part A)

1. **The goal, in the world.** A red coverage run tells its reader which step failed and what to do: a test to fix and its name, the report's own error and the profiles it refused, the compiler's words, or what the tests left. A report that fails on a profile a busy disk cut costs one more run of that crate's tests, not a red gate.
2. **The constraints.** T584's line and its brief: tests, report or unreached lines told apart; the report's own last error lines, kept; the line forms the landing lane reads (`cover FAILED on <crate>`, `<path> - lines no test reaches: N`) unchanged, the new words beside them; the lane crate's `run/` files another builder's. "Tips live in error output": the wording pinned by a test. Constitution XIV.
3. **Where each comes from.** O: 462 T575's finding and T572's kept red run. G: none beyond the task's `[bugfix]` standing. R: none.
4. **Do they describe the world here?** Yes: the old line and its one head for every failure were read in `cover.rs` (`missed`), and the kept red run shows 32 tests passing and then the report's `no profile can be merged`, measured 2026-11-28 (`t572-red-run.txt`, read). That stderr reaches attempt logs was measured 2026-11-28 (35 of 78 logs, `grep -l`).
5. **The order.** After 462 T575, which removed the browser crate's cause; before T579.
6. **The exits.** Green: the three new tests green after being red on the old code, and `make builder-checks CRATE="rust/gate/crates/rustc"`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one design, built once; the tests were green on its first run.
8. **The budget.** One landing.
9. **Done, measured.** The crate's 183 tests green, lint and format clean, measured 2026-11-28 (`make builder-checks CRATE="rust/gate/crates/rustc"`, `after-builder-checks.log`); the three new tests 0 of 3 green before and 3 of 3 after, measured 2026-11-28 (`red-first.log`, `after-cover-tests.log`). No coverage run was made in the builder's tree (the first tier); the new lines are each reached by a new test, by reading.
10. **Before moving a constant.** None moved. New: a single re-run of a crate's coverage on a cut profile, and `NAMED`, how many names or error lines a line shows before it counts the rest. Each a GUESS knob no claim states.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No map changes. The wrong outcome: a red gate whose line tells its reader to fix a failing test where none failed, the report's error unkept - half an hour of a builder's time on 2026-11-28 to find the step.

**Found and left?** none

**Performance work?** no


<!-- plan-archive: archived 2026-11-28 -->
### T580 (462 T579's structural share of the lint reds was a proxy, 3 to 11 of 39 streaks, because a red lint's Phase line kept an exit code alone)

- **Approach**: a red `lint` Phase line now carries `lints`, each clippy lint its red pass named with its count
  (`{"must_use_candidate": 2, "similar_names": 1}`), written by `phase::wrote_lint` from `lint::named` over the red pass's
  stderr in `stepped` (`rust/gate/crates/rustc/src/rustc.rs`, `rustc/lint.rs`, `rustc/phase.rs`). A green line carries no
  `lints`; a red pass that named no clippy lint carries an empty one, so a reader tells it from a line written before the field.
  What the lint prints to the builder is unchanged, and so are the clippy calls and the passes' keys.
  - The pass has no JSON diagnostics to read: under its `--message-format=json-render-diagnostics` cargo's stdout held one `build-finished` line and no `compiler-message`, observed 2026-11-28, method: clippy 0.1.87 with `--quiet --all-targets` and `-D warnings` on a scratch crate of 12 denied diagnostics.
  - The names are read from the rendered stderr's `= help: for further information visit .../index.html#<lint>` line, which was on all 10 clippy diagnostics of the 12, where the `-D clippy::<lint> implied by` note was on a lint's first diagnostic alone (8 of the 10), observed 2026-11-28, method: the same run's stderr, counted by `grep -c`.
  - DECLINED, the task line's source (JSON diagnostics, by asking plain `--message-format=json`): it names every diagnostic, the compiler's own lints too, but cargo then renders none, so the gate would print the builder's diagnostics in cargo's place and drop the copies itself - 20 messages for the 12 diagnostics, observed 2026-11-28, method: the same crate under `--message-format=json`, its `compiler-message` lines counted. The brief rules out changing what the builder reads; the gate's own rendering of the 12 was equal to cargo's byte for byte on that one crate, which is one run and no proof. What would reopen it: a need to count the compiler's own lints.
  - WHAT THE CHOSEN SOURCE COSTS: a lint of the compiler's own (`unused_variables`, `unused_comparisons`: 2 of the 12) and a compile error carry no link and are not named, and the names hang on clippy's wording of that one line (pinned by the test's fixture, the real stderr cut down). The lints a fix-up is sized by (`similar_names`, `too_many_lines`, `type_complexity`) are all clippy's.
  - The names are bare, as clippy's pages spell them (`similar_names`, no `clippy::` before it): a CONVENTION of the line, the field being clippy's lints alone.
  - The reader (`make task-time` counting reds by lint) is not a few lines - the measure crate reads no per-step field but `compiled`, observed 2026-11-28, method: `grep -rln compiled rust --include=*.rs` outside the rustc crate naming `where_time/columns/ran.rs` and its tests alone - and is filed as T585.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the `lints` field on a red `lint` line, its test red first | n/a: no lane or key changed | n/a: tooling | none | n/a |

### T580 Approach (checklist part A)

1. **The goal, in the world.** A red lint's line in the event log says which clippy lints fired and how many times each, so 462 T583's fix-ups are sized by kind from the record and not by how long a fix took.
2. **The constraints.** T580's line; the brief's limits (what the lint prints to the builder stays, `cover.rs` is 462 T584's and is not touched, the reader only if a few lines); the Phase lines' form (451 T05, plan D4) and the `compiled` field's (451 T528), whose writers keep their signatures.
3. **Where each comes from.** G: the GM's words on T579's verdict, 2026-11-28, in T583's line ("any amount of time that we spend fixing lint errors in the builders affects our task throughput"), which T580 lands before. R: `rust/gate/crates/rustc/src/rustc/lint.rs` and `phase.rs`. O: the scratch crate's two runs above; T579's record (`dev/measurements/2026-11-28/t579-lint-placement/results.md`: 96 red lint lines of 407, measured 2026-11-28 (`t579-runs.py` over the day's Phase lines)).
4. **Do they describe the world here?** Yes: a pass's stderr reaches `stepped` whole in both lanes (`cargo` and `cargo_small` both end in `run_in`, which captures it), observed 2026-11-28, method: reading `rustc/run.rs`; and the lint stops at its first red pass, so the stderr read is that pass's alone.
5. **The order.** After 462 T579, which filed it. Before 462 T583 (lint out of the builder's tier) and T585 (the reader).
6. **The exits.** Green: the new test red on the old code and green after, the crate's first-tier checks green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none: one source was measured against the other on one scratch crate and the choice made on what a builder reads.
8. **The budget.** One landing.
9. **Done, measured.** `a_red_lints_line_names_each_clippy_lint_that_fired_with_its_count` was 0 passed, 1 failed on the old code (the line's `lints` absent) and passes after, and `make builder-checks CRATE="rust/gate/crates/rustc"` is green at 181 tests, observed 2026-11-28, method: `make rust-test ONLY=` before the change and the first tier after.
10. **Before moving a constant.** n/a: no constant moved.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing on a map. It breaks no check: T579's measurement could not tell a mechanical red from a structural one, and the line now says.

**Found and left?** none

**Performance work?** yes, a `[perf]` task (451 FR-013): it measures where the builders' lint fixing goes, by lint. It is no engine-speed task.


<!-- plan-archive: archived 2026-12-01 -->
### T379 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T379 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

### T379 Performance checklist (docs/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** <the stage and the loop: its counted operations, `make work-budget` (a hamlet stage) or `make budget-sheets` (a Mode A stage)>
2. **Removes work, or only moves it?** <fewer candidates, a screen, a kept result, an index, an early stop, a better algorithm,
   a loop into C - or an inlining, a merge, a builtin written out: never the goal, only where the time evidence shows a gain>
3. **What do you expect it to save, and why?** <a share of the stage's profiled time>
4. **How does the work grow with the settlement?** <the growth exponent between sizes, and whether this bends it>
5. **What did the before and after show, and under what conditions?** <the counted operations before and after, and any wall
   time with the host's load - evidence, not a pass>
6. **Did any map move, and does it still keep the research?** <`make maps-moved`, the cohort>


### T572 (measured 2026-11-28 and NOT built: its mechanism saves nothing the measurement can see, and 273.5 of the cover-run minutes that filed it are one hung run)

- **Approach**: nothing changes in the code. The task asked that a dependency-only move of a crate's kept coverage key (`rust/gate/crates/rustc/src/rustc/kept.rs`, 449 T93) re-run the crate's tests and keep its last clean coverage. Three things were established first, each on 2026-11-28, and together they say not to build it.
  - **The premise.** The lane tree's landings that day (`/diagram/.clones/diagram-backlog-land`, `make=land`, the `Phase` lines of the clone's `.git/l7r-events/*.jsonl`, spans summed; read with `grep -a`, the files hold NUL bytes): cover-run 397 runs, 322.4 min, of which ONE run is 273.5 min - `rust/gate/crates/lane`, started 06:59:28Z, 16,413 s, code 143, the never-ending test 461 T107 already files. Without it cover-run is 396 runs and 48.9 min (7.4 s a run), against cover-build 64 runs and 76.6 min, lint 385 runs and 96.6 min, build 18.2 min, slot-wait 19.0 min. The compiles, not the instrumented runs, are where a gate's static step goes.
  - **Is it sound?** Not strictly. A crate's own line can be reached only on a path a dependency's return value chooses (`if dep::f() { A } else { B }`), so a dependency's edit can leave line B unreached while every test still passes. What can be bounded: the test list (an unchanged own key - the crate's files, the files they compile in, the workspace's manifests, the compiler, its declared reads - is the same test sources, and neither `rust/guard/shared` nor `rust/gate/crates/core` exports a macro, observed 2026-11-28, method: `grep -rn macro_export` over both `src/`); the tests' result (they are run again); and the lapse's life (to the crate's next own edit or a `FRESH` run). The residue is a line going unreached unseen for that long - a lapse of the 100% rule, never a wrong result. It would be accepted only for a real saving.
  - **Is there a saving?** Measured in `/diagram/.clones/diagram-backlog-t269` at de37144f06, the machine at a load of 25 to 40 (a landing and two builders beside it), one code line appended to `rust/guard/shared/src/sha256.rs` before each run (a dead const, a new value each time), wall time of one step, both build targets warm unless said:

    | run | step | wall | builds | runs |
    |---|---|---|---|---|
    | A | `rust cover` | 326.4 s | 5 cover-builds, 190.5 s | 34 cover-runs, 95.7 s wall (442.8 s summed, 5 at a time) |
    | D | `rust cover` | 300.9 s | 5 cover-builds, 163.7 s | 34 cover-runs, 107.6 s wall |
    | E | `rust cover`, after a body edit of `lane_wake::runner_lives` | 351.3 s | 5 cover-builds, 173.3 s | 34 cover-runs, 91.1 s wall |
    | B | `rust test`, the plain target cold | 835.3 s | 34 builds, 671.6 s, slot-wait 113.2 s | 32 test runs, 250.6 s summed |
    | C | `rust test`, the plain target warm | 300.3 s | 34 builds one crate at a time, 240 s wall (186.9 s in cargo) | 8 test runs, 60 s wall (26 binaries unchanged ran nothing; 60 s of it is `land`'s one run, 5 s at its median) |

    "Re-run the tests, keep the coverage" is run C in place of A or D: 300 s against 301 to 326 s, as the existing test path runs it. A version built for the purpose could at best save the run phase (91 to 108 s of wall) less the plain runs, and it buys that with a second build target the gate does not keep today (a unit-tests-only crate's plain test binary is never built in a landing, 449 T111, 451 T57) - 835 s when cold, run B. Median spans over 2026-11-27/28, every clone, green runs: 164.3 s of instrumented runs summed over 35 crates against 70.3 s plain.
  - **What does save the runs, soundly** (T574): the coverage build has to run either way, and after run E's body edit 29 of the 35 instrumented test binaries were byte for byte what they were after run D (method: sha256 of each crate's newest test binary under `cover-*/target/debug/deps`; the six that moved: `l7r_shared`, `l7r_guard`, `l7r_gate`, `l7r_gate_lane`, `l7r_gate_plan`, `l7r_gate_rustc`), yet all 34 owed crates ran and reported again. A coverage result kept by its instrumented binary, as a plain test run is by its own, runs none of those 29 and accepts no lapse. One edit, chosen in a function two crates call: T574's first step is the hit rate over real batches.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T572 Approach (checklist part A)

1. **The goal, in the world.** A landing's gate spends no minutes re-covering crates whose coverage cannot have moved.
2. **The constraints.** 100% of a crate's lines by its own tests (449 T92); a kept result never stands over a tree its check would fail on (449 T93); FR-013, performance work first.
3. **Where each comes from.** O: the task's own figures (317 of 520 landing minutes) and this section's, 2026-11-28.
4. **Do they describe the world here?** No: 273.5 of those minutes are one hung run (461 T107), and the mechanism the task names measured 300 s against 301 to 326 s (the table above).
5. **The order.** After 461 T107, which removes the hang; T574 takes the place of this task's build.
6. **The exits.** Green: not reached. Red: what failed recorded here - no saving the measurement can see, a lapse of the coverage rule accepted for nothing - and the task set down; the session rules whether it is withdrawn in favor of T574.
7. **The search smell.** none: one measurement, five runs.
8. **The budget.** One landing.
9. **Done, measured.** n/a: not built.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing a map's reader sees; no check is broken. The finding is a cost, and the cost was misread: not a defect in the kept key.

**Found and left?**
- The cover-run of every owed crate whose instrumented test binary did not move: 29 of 34 crates, 91.1 s wall of a 351.3 s cover step (run E). Not fixed here: it is another mechanism than this task's line names, sized as a builder of its own. Filed as T574; lands before T572.

**Performance work?** yes (a `[perf]` task, 451 FR-013: a measurement of where the gate's coverage time goes).


<!-- plan-archive: T573 to T573 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
### T571 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T571 Approach (checklist part A)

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

### T566 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T566 Approach (checklist part A)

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

### T566 Performance checklist (docs/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** <the stage and the loop: its counted operations, `make work-budget` (a hamlet stage) or `make budget-sheets` (a Mode A stage)>
2. **Removes work, or only moves it?** <fewer candidates, a screen, a kept result, an index, an early stop, a better algorithm,
   a loop into C - or an inlining, a merge, a builtin written out: never the goal, only where the time evidence shows a gain>
3. **What do you expect it to save, and why?** <a share of the stage's profiled time>
4. **How does the work grow with the settlement?** <the growth exponent between sizes, and whether this bends it>
5. **What did the before and after show, and under what conditions?** <the counted operations before and after, and any wall
   time with the host's load - evidence, not a pass>
6. **Did any map move, and does it still keep the research?** <`make maps-moved`, the cohort>

### T564 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T564 Approach (checklist part A)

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

### T564 Performance checklist (docs/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** <the stage and the loop: its counted operations, `make work-budget` (a hamlet stage) or `make budget-sheets` (a Mode A stage)>
2. **Removes work, or only moves it?** <fewer candidates, a screen, a kept result, an index, an early stop, a better algorithm,
   a loop into C - or an inlining, a merge, a builtin written out: never the goal, only where the time evidence shows a gain>
3. **What do you expect it to save, and why?** <a share of the stage's profiled time>
4. **How does the work grow with the settlement?** <the growth exponent between sizes, and whether this bends it>
5. **What did the before and after show, and under what conditions?** <the counted operations before and after, and any wall
   time with the host's load - evidence, not a pass>
6. **Did any map move, and does it still keep the research?** <`make maps-moved`, the cohort>

### T574 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T574 Approach (checklist part A)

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

### T574 Performance checklist (docs/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** <the stage and the loop: its counted operations, `make work-budget` (a hamlet stage) or `make budget-sheets` (a Mode A stage)>
2. **Removes work, or only moves it?** <fewer candidates, a screen, a kept result, an index, an early stop, a better algorithm,
   a loop into C - or an inlining, a merge, a builtin written out: never the goal, only where the time evidence shows a gain>
3. **What do you expect it to save, and why?** <a share of the stage's profiled time>
4. **How does the work grow with the settlement?** <the growth exponent between sizes, and whether this bends it>
5. **What did the before and after show, and under what conditions?** <the counted operations before and after, and any wall
   time with the host's load - evidence, not a pass>
6. **Did any map move, and does it still keep the research?** <`make maps-moved`, the cohort>


<!-- plan-archive: T575 to T575 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
### T570 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T570 Approach (checklist part A)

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

### T581 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T581 Approach (checklist part A)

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


### T582 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T582 Approach (checklist part A)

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


### T583 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T583 Approach (checklist part A)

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


<!-- plan-archive: T584 to T584 moved to plan-done.md, 2026-11-28 (feature 375 FR-044) -->
### T586 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T586 Approach (checklist part A)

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


### T585 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T585 Approach (checklist part A)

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

### T585 Performance checklist (docs/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** <the stage and the loop: its counted operations, `make work-budget` (a hamlet stage) or `make budget-sheets` (a Mode A stage)>
2. **Removes work, or only moves it?** <fewer candidates, a screen, a kept result, an index, an early stop, a better algorithm,
   a loop into C - or an inlining, a merge, a builtin written out: never the goal, only where the time evidence shows a gain>
3. **What do you expect it to save, and why?** <a share of the stage's profiled time>
4. **How does the work grow with the settlement?** <the growth exponent between sizes, and whether this bends it>
5. **What did the before and after show, and under what conditions?** <the counted operations before and after, and any wall
   time with the host's load - evidence, not a pass>
6. **Did any map move, and does it still keep the research?** <`make maps-moved`, the cohort>

### T587 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T587 Approach (checklist part A)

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


### T588 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T588 Approach (checklist part A)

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

### T588 Performance checklist (docs/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** <the stage and the loop: its counted operations, `make work-budget` (a hamlet stage) or `make budget-sheets` (a Mode A stage)>
2. **Removes work, or only moves it?** <fewer candidates, a screen, a kept result, an index, an early stop, a better algorithm,
   a loop into C - or an inlining, a merge, a builtin written out: never the goal, only where the time evidence shows a gain>
3. **What do you expect it to save, and why?** <a share of the stage's profiled time>
4. **How does the work grow with the settlement?** <the growth exponent between sizes, and whether this bends it>
5. **What did the before and after show, and under what conditions?** <the counted operations before and after, and any wall
   time with the host's load - evidence, not a pass>
6. **Did any map move, and does it still keep the research?** <`make maps-moved`, the cohort>


### T589 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T589 Approach (checklist part A)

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


### T590 (<why: the finding or measurement that files it>)

### T590 Approach (checklist part A)

### T591 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T591 Approach (checklist part A)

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


### T592 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T592 Approach (checklist part A)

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


### T594 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T594 Approach (checklist part A)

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


### T595 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T595 Approach (checklist part A)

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


### T596 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T596 Approach (checklist part A)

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



### T598 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T598 Approach (checklist part A)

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


### T599 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T599 Approach (checklist part A)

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


### T600 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T600 Approach (checklist part A)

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


### T601 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T601 Approach (checklist part A)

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


### T602 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T602 Approach (checklist part A)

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


### T603 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T603 Approach (checklist part A)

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


### T604 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T604 Approach (checklist part A)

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


### T605 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T605 Approach (checklist part A)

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

### T605 Performance checklist (docs/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** <the stage and the loop: its counted operations, `make work-budget` (a hamlet stage) or `make budget-sheets` (a Mode A stage)>
2. **Removes work, or only moves it?** <fewer candidates, a screen, a kept result, an index, an early stop, a better algorithm,
   a loop into C - or an inlining, a merge, a builtin written out: never the goal, only where the time evidence shows a gain>
3. **What do you expect it to save, and why?** <a share of the stage's profiled time>
4. **How does the work grow with the settlement?** <the growth exponent between sizes, and whether this bends it>
5. **What did the before and after show, and under what conditions?** <the counted operations before and after, and any wall
   time with the host's load - evidence, not a pass>
6. **Did any map move, and does it still keep the research?** <`make maps-moved`, the cohort>

### T608 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T608 Approach (checklist part A)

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

### T609 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T609 Approach (checklist part A)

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

### T610 (<why: the finding or measurement that files it>)
- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.
| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T610 Approach (checklist part A)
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

### T611 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T611 Approach (checklist part A)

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

### T612 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T612 Approach (checklist part A)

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


### T613 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T613 Approach (checklist part A)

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

### T617 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T617 Approach (checklist part A)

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

### T619 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T619 Approach (checklist part A)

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


### T620 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T620 Approach (checklist part A)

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

### T621 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T621 Approach (checklist part A)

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

### T624 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T624 Approach (checklist part A)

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


### T626 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T626 Approach (checklist part A)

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


<!-- plan-archive: archived 2026-12-01 -->
### T628 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T628 Approach (checklist part A)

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


<!-- plan-archive: archived 2026-12-01 -->
### T629 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T629 Approach (checklist part A)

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


<!-- plan-archive: archived 2026-12-01 -->
### T627 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T627 Approach (checklist part A)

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


<!-- plan-archive: T628 to T628 moved to plan-done.md, 2026-12-01 (feature 375 FR-044) -->
<!-- plan-archive: T629 to T629 moved to plan-done.md, 2026-12-01 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-01 -->
### T635 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T635 Approach (checklist part A)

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


<!-- plan-archive: archived 2026-12-01 -->
### T638 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T638 Approach (checklist part A)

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


<!-- plan-archive: archived 2026-12-01 -->
### T636 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T636 Approach (checklist part A)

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

<!-- plan-archive: archived 2026-12-01 -->
### T630 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T630 Approach (checklist part A)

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

<!-- plan-archive: archived 2026-12-01 -->
### T607 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T607 Approach (checklist part A)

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

<!-- plan-archive: T608 to T613 moved to plan-done.md, 2026-12-01 (feature 375 FR-044) -->
<!-- plan-archive: T617 to T617 moved to plan-done.md, 2026-12-01 (feature 375 FR-044) -->
<!-- plan-archive: T619 to T621 moved to plan-done.md, 2026-12-01 (feature 375 FR-044) -->
<!-- plan-archive: T624 to T624 moved to plan-done.md, 2026-12-01 (feature 375 FR-044) -->
<!-- plan-archive: T626 to T626 moved to plan-done.md, 2026-12-01 (feature 375 FR-044) -->
<!-- plan-archive: T627 to T627 moved to plan-done.md, 2026-12-01 (feature 375 FR-044) -->

<!-- plan-archive: T630 to T630 moved to plan-done.md, 2026-12-01 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-01 -->
### T631 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T631 Approach (checklist part A)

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




<!-- plan-archive: T635 to T635 moved to plan-done.md, 2026-12-01 (feature 375 FR-044) -->
<!-- plan-archive: T636 to T636 moved to plan-done.md, 2026-12-01 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-01 -->
### T641 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T641 Approach (checklist part A)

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

<!-- plan-archive: archived 2026-12-01 -->
### T640 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T640 Approach (checklist part A)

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

<!-- plan-archive: T641 to T641 moved to plan-done.md, 2026-12-01 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-01 -->
### T639 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T639 Approach (checklist part A)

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


<!-- plan-archive: T640 to T640 moved to plan-done.md, 2026-12-01 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-01 -->
### T645 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T645 Approach (checklist part A)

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

<!-- plan-archive: archived 2026-12-01 -->
### T637 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T637 Approach (checklist part A)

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


<!-- plan-archive: T638 to T638 moved to plan-done.md, 2026-12-01 (feature 375 FR-044) -->
<!-- plan-archive: T639 to T639 moved to plan-done.md, 2026-12-01 (feature 375 FR-044) -->
<!-- plan-archive: T645 to T645 moved to plan-done.md, 2026-12-01 (feature 375 FR-044) -->
### T641 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T641 Approach (checklist part A)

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

<!-- plan-archive: archived 2026-12-01 -->
### T648 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T648 Approach (checklist part A)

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

<!-- plan-archive: archived 2026-12-02 -->
### T647 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T647 Approach (checklist part A)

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

<!-- plan-archive: T641 to T641 moved to plan-done.md, 2026-12-01 (feature 375 FR-044) -->
<!-- plan-archive: T648 to T648 moved to plan-done.md, 2026-12-01 (feature 375 FR-044) -->

<!-- plan-archive: archived 2026-12-02 -->
### T650 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T650 Approach (checklist part A)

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

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-02 -->
### T649 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T649 Approach (checklist part A)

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

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>


<!-- plan-archive: T650 to T650 moved to plan-done.md, 2026-12-02 (feature 375 FR-044) -->

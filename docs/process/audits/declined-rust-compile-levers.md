---
kind: declined
title: Rust compile levers - workspace opt-level 1, a move to the latest stable toolchain, build.rs rerun directives
for: the options - each was among the external build suggestions the GM passed along (489 request.md, 2026-12-16) to cut compile minutes in builder-checks and the gate
measured: 2026-12-16
measurement: docs/records/measurements/2026-12-16/rust-compile-time/results.md - over l7r_shared, l7r_guard and l7r_gate_reviews, -j 2, dependencies at opt-level 2; opt-level 1 cut the crates' unit time 3% (1,784 s to 1,731 s); stable 1.100.1 built and tested within noise of 1.87 (incremental 10.4/20.7 s against 8.6/24.9 s, tests 28.1 s against 31.0 s) and raised 1,308 clippy warnings, all errors under the workspace's deny; no workspace crate has a build script (the two build.rs are modules); workspace opt-level 0 (-64% clean build, tests about 2x) is not decided here and is left to its trial (477 T655's filed follow-up)
command: docs/records/measurements/2026-12-16/rust-compile-time/bench.sh <config> <1.87.0|stable> <0|1|2> nr-set inc-set run-set clippy-set
falsifier: what would reopen each - a stable toolchain whose clean build of the set is faster beyond the load's noise, or the lints fixed so the move costs only the lld path line; a workspace crate that gains a build script
threshold: a lever is adopted only where its saving is beyond the measured noise and outweighs its cost (the GM's pre-approval, 2026-11-25)
cost: none: not built
last-audited: 2026-12-16
cadence-days: 30
---

<!-- PROCESS: CRATE_SPLIT_BY_ITS_USERS.saving_outweighs_cut -->
<!-- PROCESS: CRATE_SPLIT_BY_ITS_USERS.users_not_lines -->
Measured by 477 T655 on a shared machine, at load 11 to 79, under a 10 GB memory cap. Memguard killed rustc twice, so the
trials ran at `-j 2` and `-j 1` over three crates, not the whole workspace. The whole-workspace baseline (a 506 s clean build at
`-j 12`, 711 s more for its test build) and the critical path are in the record.

Workspace opt-level 0, left to its trial above, was measured by 477 T661 over the lane, land and task crates
(`docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-16/rust-opt-level-0/results.md`, 2026-12-16, `-j 3`, dependencies at 2). Their clean
test build fell from 792 s to 159 s, and the crates' unit time from 1,975 s to 304 s. Their suites ran no slower: serial sums at 0 against 2
were 1.02 (lane), 1.02 (land) and 1.09 (task), and the parallel medians were within the load's noise. A warm rebuild after a
signature edit of `l7r_shared` was no faster (75 and 46 s against 54 and 58 s). It is not declined: the move, with the map crates
kept at 2, is made by 477 T691 (`rust/Cargo.toml`'s `[profile.dev]`).

Peak memory, measured by 477 T664 (`docs/records/measurements/2026-12-16/477-t664-crate-peak-rss/results.md`): each crate's
test-harness rustc at `-j 1` peaks at about 0.22 GB + 11.8 MB per 1,000 lines (r² 0.975 over 35 crates). The four over 1 GB
are l7r_shared 1.46, l7r_gate_lane 1.23, l7r_gate_measure 1.14 and l7r_guard 1.06. Opt-level 0 lowers a peak by 3-10% only, so
it is a time lever, not a memory one. The memory lever is the crate split, which is filed open, not decided here.

The first split, measured by 477 T740 (`docs/records/measurements/2026-12-17/477-t740-measure-split-rss/results.md`): 477 T703
cut l7r_gate_measure into measure (33.3k lines) and measure_time (34.8k). At opt-level 0 their harnesses peak at 0.60-0.63 and
0.65 GB against the whole crate's 1.05, 38% lower, 4-10% over the fit's projection; an incremental rebuild peaks at 0.40-0.41.

The next two splits, measured before any change by 494 T16 (`docs/records/measurements/2026-12-18/494-t16-shared-guard-split/results.md`,
2026-12-18): at the tree's own profile l7r_shared's harness peaks at 1.45 GB and l7r_guard's at 1.05-1.09. 27 of l7r_shared's 76
modules, 83% of its lines, are one import cycle, opened by moving constants and small helpers down. Split into five crates it is
projected to peak at 0.63 GB, and a commit to compile 27.8 crates against 32.0, so the split is for memory, not rebuilds. Two halves
would save 0.15 GB and no rebuild. l7r_guard parts by family, projected at 0.70 GB. The splits are filed as 494 T39, T40 and T41.

That split, measured after by 494 T40 (`docs/records/measurements/2026-12-18/494-t40-after-split/results.md`, 2026-12-18): the largest of
the five harnesses peaks at 0.66 GB against 1.45. One body edit of the queue recompiles 25 workspace units against 36. A commit
compiles 27.9 crates on average against 32.

The guard's split, measured after by 494 T41 (`docs/records/measurements/2026-12-19/494-t41-after-split/results.md`, 2026-12-19):
the largest of the four harnesses peaks at 0.66 GB against 1.05-1.09. One body edit of a `session` guard rebuilds the guard's tests in 25 s
against 112-115. A commit compiles 42.4k of the guard's 84.2k lines on average.

The lane's and measure's splits, measured by 494 T35 (`docs/records/measurements/2026-12-18/494-t35-lane-measure-split/results.md`,
2026-12-18): l7r_gate_lane (87.5k lines) into seven crates and l7r_gate_measure (33.2k) into three, cut by their module graphs. The
largest test build peaks at 0.59 GB against 1.20, and measure's at 0.38 against 0.64. A commit recompiles 51.9k lines of them on
average against 83.5k. The `l7r_gate` binary's own peak stays at 0.69 GB.

The land's and task's splits, measured by 497 T92 (`docs/records/measurements/2026-12-20/497-t92-land-task-split/results.md`,
2026-12-20): l7r_gate_land (59.0k lines) and l7r_gate_task (57.4k) into six crates each, cut by their module graphs. Over 242 commits of
a week, a commit's own crates recompile 26.1k lines on average against 72.2k, and with the lane and the binary built on them 133.8k
against 186.9k. Compile memory and seconds were not measured.

The queue's event log taken out, measured by 497 T93 (`docs/records/measurements/2026-12-21/497-t93-queue-split/results.md`,
2026-12-21): `l7r_queue` (37.3k lines), ranked first of the six tool crates over 20k by a replay of the week's commits, gave its event
log's guard and the agent readers it books by to `l7r_event_log` (7.9k), the one module outside the queue's knot of cycles. Over 39
commits a queue commit rebuilds 530.6k lines with what is built on it against 636.0k, as 9 of its 42 dependents no longer build on
it. The queue stays at 29.4k, its further cut filed as 499 T90. Compile memory and seconds were not measured.

The process checks taken out, measured by 499 T91 (`docs/records/measurements/2026-12-21/499-t91-checks-split/results.md`,
2026-12-21): `l7r_gate_checks` (37.7k lines), next in 497 T93's ranking, gave its four process checks to `l7r_gate_process_checks`
(20.7k), keeping 16.9k; the shared `Outcome` and git readers went down to `tree`. Over 86 commits of a week a checks commit's own crates
recompile 21.1k lines against 37.7k, and with what is built on them 153.9k against 189.5k. The other four crates are filed as 499 T97.
Compile memory and seconds were not measured.

The records crate cut in three, measured by 499 T97 (`docs/records/measurements/2026-12-21/499-t97-records-split/results.md`,
2026-12-21): `l7r_records` (40.9k lines) gave the walk of a command with the parked stages it reads to `l7r_tree_walk` (14.8k) and the
record checks' rounds to `l7r_check_rounds` (11.2k), keeping 14.9k. Over 27 commits of a week a records commit's own crates recompile
18.1k lines against 40.9k, but with what is built on them 728.8k against 747.0k: `l7r_hooks` and `l7r_lane` build on the new crates,
so 65 to 67 crates still build on each. The other three crates of 499 T97's line are filed as their own task. Compile memory and seconds
were not measured.

The lane's batch crate cut in two, measured by 499 T99 (`docs/records/measurements/2026-12-21/499-t99-lane-batch-split/results.md`,
2026-12-21): `l7r_gate_lane_batch` (37.4k lines) gave the batch step, its resume and the develop-to-main tier's snapshot batch to
`l7r_gate_lane_snapshot` (15.3k), keeping the run they drive (22.2k, over the 20k aim: what more would come out is under the run's own
knot of mutual calls). Over 66 commits of a week a batch commit's own crates recompile 29.2k lines against 37.4k, and with what is built
on them 52.4k against 57.4k; most commits touched both halves. The other two crates are filed as their own task. Compile memory and
seconds were not measured.

The guard's `run_state` family cut in three, measured by 501 T46 (`docs/records/measurements/2026-12-21/501-t46-run-state-split/results.md`,
2026-12-21): `l7r_guard_run_state` (43.3k lines) gave the guards on the call itself to `l7r_guard_command_rules` (16.3k) and the sweeps,
the tree's base and the idle tests to `l7r_guard_upkeep` (12.2k), keeping 14.7k. Over 45 commits of a week a commit's own crates
recompile 20.7k lines against 43.3k, and with what is built on them 38.7k against 76.1k, because `l7r_guard_session` (28.7k) builds on
`run_state` alone. The last crate, `l7r_gate_measure_time`, is filed as its own task. Compile memory and seconds were not measured.

The last crate, `l7r_gate_measure_time` (41.1k lines), cut in four by who uses each part, built by 501 T56
(`docs/records/measurements/2026-12-23/501-t56-measure-time-split/results.md`, 2026-12-23): `measure_where` (12.9k), `measure_time` (16.9k),
`measure_usage` (5.0k) and `measure_sampler` (6.6k). The hand-in and the sessions' reports build on neither the task times nor the sampler.
1.32M lines a week not recompiled; a commit to the four rebuilds 18.4k of their lines against 41.1k. Declined: the event lines as a fifth
crate (0.10M lines more). Compile memory and seconds were not measured.

Four crates no split list named, measured by 501 T90
(`docs/records/measurements/2026-12-22/501-t90-four-crate-splits/results.md`, 2026-12-22): the 694 commits to `rust/` since 2026-12-15 replayed
over candidate cuts, nothing compiled. Decided: `l7r_gate_reviews` (32.5k lines) gives `wait_reply` to a crate above it (8.94M lines a week
not recompiled); `l7r_gate_plan` (28.0k) gives its procedures' verbs to one above it (6.23M); `l7r_guard_session` (29.1k) is cut in three by
its guards (1.35M, but its builders wait 3,840 s a day on its own builds, the most of the four). Declined: a split of `l7r_gate_rustc`
(35.7k), whose modules are one knot; three names the lane reads move below it instead, so 2 crates build on it, not 11 (6.50M).
501 T98 moved them, with the manifest readers they
call, to `l7r_gate_rustc_base` (`docs/records/measurements/2026-12-22/501-t98-rustc-base/results.md`: an edit of `rustc` rebuilds 36.7k lines,
not 150.6k).
What would reopen it: a week in which `rustc`'s own builds cost its builders more than `session`'s. Compile seconds and memory after a
cut are modeled.

The `reviews` cut is built (501 T93, 2026-12-22): `wait_reply` is its own crate, and the command line `reviews <verb>` went to the
program that serves it (`rust/gate/programs/reviews`), not to the new crate, so a verb's arm rebuilds nothing of the lane. T90's `replay.py`
run again on the day's develop (`60b880cf9e`, 699 commits, 73 of them to `reviews`) still names the cut: 9.15M lines a week not recompiled,
a commit to either crate rebuilding 240.4k lines against 404.0k. Declined: parting `tier_review`,
what a delta owes and the ledger from `reviews` as well (0.89M lines more). Compile seconds after the cut were not measured.

The guard's `session` family cut in three, weighed again and built by 501 T94
(`docs/records/measurements/2026-12-22/501-t94-session-split/results.md`, 2026-12-22): `l7r_guard_session` (29.2k lines) gave the builders' and
the pool's guards to `l7r_guard_builders` (11.0k) and the questions to `l7r_guard_questions` (7.7k), keeping 10.5k. None of the three builds on
another, where 501 T90's cut had the questions build on `session` (1.48M lines a week not recompiled, against 1.35M). Over 48 commits a
commit's own crates recompile 13.7k lines against 29.2k. Compile memory and seconds were not measured.

527 T60 (`docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-25/527-t60-five-crates/results.md`, 2026-12-25) built `reviews`' cut
in three: `review_owed` and `review_ledger` out, 0.64% of the modeled hours saved. Declined, 0.02% saved or less: `rustc`, `l7r_queue`,
`lane_dispatch`, `lane_batch`. Reopened by a week's replay where a cut of one saves over 0.45%.

The cuts of the shared crates and of `l7r_gate_core` by who uses which item (519 T23, T35) are in
[`shared-crate-cuts.md`](shared-crate-cuts.md). 519 T35 built core's (`l7r_gate_comments`) and declined the queue's idle handout
(`docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-24/519-t35-two-crate-cuts/results.md`, 2026-12-24).

Built by 519 T36 (`docs/records/measurements/2026-12-24/519-t36-lane-facts/results.md`): what few-item users read of `l7r_lane` moved
below it, 57 crates above the lane, not 66.

The `plan` cut is built (501 T96, 2026-12-22): `procedure-close`, `procedure-take` and `procedure-apply` are the crate
`plan_procedure` (4.2k lines), above `plan` (24.2k). It answers `l7r-gate plan <verb>` for its three verbs and hands every other to
`plan`'s own command line. T90's `replay.py` run again on `7694d380ca` (707 commits, 89 of them to `plan`; its cut of `reviews`, by
then built, left out) still names the cut: 6.26M lines a week not recompiled, a commit to either crate rebuilding 243.1k lines against
286.1k. Declined: parting the bundle, the record and the approach gate from `plan` as well (1.11M lines more, with 13 references to
mend). Run once more at `97db32cab0` before the hand-in, the replay still names it: 6.03M lines over the 821 commits since 2026-12-16 18:00
-0500, 73 of them to `plan`, and 1.02M more for the further parting (measured 2026-12-23, replay.py). Compile seconds after the cut were not measured.

The tests that are their own code's compute, measured by 477 T735 (`docs/records/measurements/2026-12-17/477-t735-opt-level-cpu-crates/results.md`,
2026-12-17, configs o0/o1/o2, HEAD and HEAD with `l7r_shared` at 2): at opt-level 0 `l7r_shared`'s tests take about 3x the user CPU
(58-63 s against 19-22 s) and `l7r_guard`'s, the guard itself at 2, 36-43 s against 18 s with `l7r_shared` at 2;
`l7r_gate_checks`' are 11-16 s at every level. Opt-level 1 bought little over 2: tests the same, clean build 1,158 s against
1,336 s (13% less, 3.3x opt-level 0's). `l7r_shared` kept at 2 by its own package entry is filed as its own task, not made here.

l7r-gate split into one program per area (lane, land, task, checks, measure, reviews, the rest), measured by 499 T31
(`docs/records/measurements/2026-12-20/499-t31-gate-split/results.md`, 2026-12-20, the day's 116 l7r-gate asks of the tool store from
12:16Z to 21:27Z replayed over today's crate graph). Of 61 builds compiling for 10,380 s, a split with the task and hand-in verbs'
calls into the lane cut saves 2,060 to 3,726 s. As those verbs are wired today it saves 1,135 to 2,134 s. That is 107 to 190 s per
builder task. Only 2 of 26 known builder builds would have been served whole: every area's closure holds 25% to 89% of the binary.
The shared copy's builds get 71 to 143 s slower, one link per program. Not decided: the split is filed only if the GM approves (499 T31's
line), and the link it assumes (6 s) is measured by 499 T32.

The link 499 T31 assumed was measured by 499 T32 (`docs/records/measurements/2026-12-20/499-t32-gate-link/results.md`, 2026-12-20,
`-j 4`, load 21 to 65): the whole binary and the land and checks programs alone, each in its own target, built three times after a
one-line body edit of core, checks and land_hand_in. The binary's unit (`main.rs` and the link) took a median 1.12 s (whole), 1.13 s
(land) and 0.71 s (checks), not 6 s. T31's line-scaled program seconds held within 1% summed over the edits (land 51.0 s measured
against 50.6 s, checks 23.8 s against 23.9 s). Its day re-priced at the measured link: 2,191 to 3,868 s saved (`cut`), 1,314 to
2,317 s (`wired`), the shared copy no longer slower. 499 T37 and T38 stand. The gap between a one-line rebuild (5.2 to 56.4 s) and
the builder trees' median 172 s is filed as 499 T50.

Where a builder tree's l7r-gate build seconds go was measured by 499 T50
(`docs/records/measurements/2026-12-20/499-t50-gate-build-seconds/results.md`, 2026-12-20). It read every builder-tree `l7r-gate`
tool-build Phase line of the day and a one-hour compiler census.

- **The day.** 208 builds took 44,208 s of cargo, median 173 s, plus 20,749 s of slot waits.
- **The crates rebuilt.** Estimated from the trees' reflogs and the tasks' diffs, they cost 9,239 s at 499 T32's one-line `-j 4`
  rate: the edit 7,666 s, the base move 1,573 s.
- **Crowding.** The 8 builds that ran alone came in at 1.14 times that rate. The 200 that ran beside other compiles (a median 4.4)
  came in at 3.5 to 4.8 times. The census saw a build hold a mean 2.9 jobs.
- **Manifest edits.** In 4 of the census's 9 builds, cargo compiled 6 to 25 crates outside the changed files' closure, each after
  a manifest edit.
- **Served binaries.** Only 5 builds followed one, 1,212 s.

Nothing is decided here. The levers are filed: 499 T55 (the recompiled crates and the tokens held, logged on the Phase line), T56
(the handout's pre-warm builds the tool profile too, 6,661 s a day at most), T57 (a trial giving a builder's gate build the pool's
tokens first, 33,675 s a day at most, moved from other compiles) and T58 (why a manifest edit rebuilds crates outside its
closure).

499 T58 answered that (`docs/records/measurements/2026-12-20/499-t58-manifest-rebuilds/results.md`, 2026-12-20). No manifest
caused it.
- **The census's builds.** All 60 crates past the content in the census's builds were crates whose files the tree's checkouts had
  rewritten since its previous build. Each build ran inside a hand-in, which checks the task out laid on `staging`'s tip.
- **Probed with cargo's fingerprint log.** A comment or a `[package.metadata]` edit to a crate's `Cargo.toml` recompiled no crate.
  A `touch` of the manifests built nothing.
- **T50's base-move figures are wrong.** Its `builds.py` read UTC times as local, five hours late, so the base move went unseen.
  They are owed 499 T69's re-run.

Nothing is decided here. The lever is the base move's, T56 and its price after T69.

499 T69 re-ran T50's scripts with the times read as UTC (`docs/records/measurements/2026-12-20/499-t69-base-move-utc/results.md`,
2026-12-20), on T50's 208 builds.
- **The base move.** 113 builds found over a quarter of the binary to rebuild for it, not 69. Only 49 ran on an unchanged base,
  not 107.
- **Its price.** T56's lever comes to 11,625 s a day (194 min), not 6,661 s. The modeled 10,567 s splits into 7,688 s of edits
  and 2,879 s of base move.
- **Crowding.** T57's price is 33,453 s, not 33,675 s.

Nothing is decided here. T65's before is now 113 builds and 11,625 s, read by T69's scripts.

499 T68 read T57's trial (`docs/records/measurements/2026-12-21/499-t68-gate-first-trial/results.md`, 2026-12-21) 15 minutes after
it landed, with no builder gate build under it yet. 499 T72 read its day
(`docs/records/measurements/2026-12-25/499-t72-gate-first-day/results.md`, 2026-12-25) and kept the rule: the gate builds' mean wait
fell from 131 s to 14, and nothing beside them was measurably slower.

**The guard crates' tests at opt-level 0, declined 2026-12-23** (rust/Cargo.toml keeps the eight at 2; the change stands at 3420751df6, `refs/l7r/keep/guard-profile`). In processor seconds, one run at 2 (load 30-50) against two at 0 (load 48-102): the test build from nothing 899 against 171 and 203; after a line in `shared/base` 50 against 40; after a line in `run_state` 18 against 27; the eight suites 190 against 278 and 346. A tree keeps its build, so the usual round is an edit and the suites, where 0 costs about 80 to 145 s more; a build from nothing saves about 700 s. What would reopen it: guard crates built from nothing more often than about once in five to nine full suite runs.

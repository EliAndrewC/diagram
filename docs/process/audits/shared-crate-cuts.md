---
kind: declined
title: Cuts of the crates under nearly every other - the shared crates split by module, the idle handout out of the queue
for: the candidate cuts - 519 T23 and T35 (RN-251), to have an edit of a much-read crate recompile fewer of the crates above it
measured: 2026-12-24
measurement: docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-24/519-t35-two-crate-cuts/results.md - over the 773 commits to rust/ since 2026-12-20, modeled, nothing compiled, the core cut saves 0.47% of the seconds and 38 crate builds, and the idle handout's saves 0.22% and adds 197 builds; docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-23/519-t23-shared-crate-cuts/results.md - every module of the three shared crates a crate saves 5.0% of the lines, three smaller changes 5.9%
command: python3 docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-24/519-t35-two-crate-cuts/cuts.py . . <rev> "<since>"
falsifier: what would reopen each - the replay over a later week showing a module edited often with few crates above it, or more commits that edit the handout and nothing else of the queue
threshold: a cut is built only where the replay shows a saving that outweighs the lines moved and the crate added
cost: none: the declined cuts are not built
last-audited: 2026-12-24
cadence-days: 30
---

<!-- PROCESS: CRATE_SPLIT_BY_ITS_USERS.saving_outweighs_cut -->
<!-- PROCESS: CRATE_SPLIT_BY_ITS_USERS.users_not_lines -->
What to move out of the three shared crates under nearly every other, measured by 519 T23
(`docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-23/519-t23-shared-crate-cuts/results.md`, 2026-12-23): the 541 commits to `rust/` since 2026-12-20
replayed over candidate cuts, nothing compiled. Declined: a split of `shared/base`, `shared/lane` or `shared/queue` into modules. With
every module of the three a crate, 5.0% of the lines recompiled are saved, since the crates in the middle name the modules edited most.
Decided, 5.9% together: six crates stop naming `shared/queue`, so 27 stand above it, not 46 (4.99M lines, T26); the list of knobs in
`tiers.rs` becomes a settings file (4.38M, T27); `coordinator`, `behind` and `guard_files` make one small crate (1.59M, T28; built 2026-12-23 as `l7r_paths`). What would
reopen it: `modules.txt` rerun over a later week, showing a module edited often with few crates above it. Compile hours are modeled.
Built since: `memory` out of the base (519 T34, `docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-24/519-t34-base-users/results.md`).

Two more cuts by who uses which item, weighed by 519 T35 with the same replay
(`docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-24/519-t35-two-crate-cuts/results.md`, 2026-12-24): 773 commits, nothing
compiled. Built:
`comment_form`, `ident_scope` and `test_files` out of `l7r_gate_core` into `l7r_gate_comments`, with 34 crates above it where 63 stood
(1.82M lines and 0.45% of the modeled seconds saved, replayed on the moved tree). Declined: the idle handout out of `l7r_queue`. Its saving
is small (0.22%), and it adds 197 crate builds, since only 3 of the 16 commits that edit it leave the rest of the queue alone. What
would reopen it: `cuts.py` rerun over a later week, showing more commits that edit the handout and nothing else of the queue.

The eight shared crates builders compile again most, weighed by S157 (`docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-25/standalone-s157-eight-crates/results.md`,
2026-12-25) over 9,395 of the builders' own builds, 6,859 minutes from 2026-12-22 to 2026-12-25, nothing compiled. Built, as S164:
`l7r_base` in three, by what `l7r_tree_walk` and `l7r_records` need of it (1.74% of those minutes; 0.57% of the modeled seconds over 1,101
commits), with one constant out of `l7r_lane_facts` (1.91% together;
2.07% replayed on the moved tree, `docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-25/standalone-s164-base-in-three/results.md`). Declined: a cut of `l7r_check_rounds`, `l7r_records`, `l7r_hooks`, `l7r_tree_walk`,
`l7r_lane`, `l7r_lane_facts` or `l7r_event_log`. The best found for each spares 0 to 7 minutes, 0.1% at most. What would reopen one:
`search.py`, beside that record, run over a later week, showing a cut that spares more than 0.45% of the build minutes.

A guard family, `l7r_guard_command_rules`, weighed by S2263 (`docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-28/standalone-s2263-command-rules/results.md`, 2026-12-28) and declined:
`gate_hooks`, `guard_file_hooks`, `make_only_hooks` and `shell_check_hooks` apart from its other five guards. Only `l7r_guard` builds on it and uses all of it, and the two
halves' tests need nearly the same crates. Modeled, the cut spares 17.5 minutes in the 41 hours since the crate's tests are compiled unoptimized (S1594),
0.42% of the builders' compile minutes. What would reopen it: a crate that uses one half alone, or a half whose tests alone need many other crates.

The guard's `l7r_guard_run_state`, weighed by S2264 (`docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-28/standalone-s2264-run-state/results.md`,
2026-12-28), nothing compiled for the replay. Declined: the six guards that `l7r_guard` alone uses, out of it. It spares 10.7 of 3,938 builders'
compile minutes since 2026-12-26 12:37Z, 0.27%, where the hours before, at a dearer optimization, had made it 0.52%. What would reopen it:
`replay.py`, beside that record, run over a later week, showing more than 0.45%.

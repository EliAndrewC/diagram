---
kind: adopted
title: compiling cargo calls take a machine-wide build slot
for: the number of builders at once is not capped by the chance that their compiles and a landing's gate coincide, because at most L7R_BUILD_SLOTS compiling cargo calls of the checks run at once on the machine, whatever tree starts them
measured: 2026-11-26
measurement: the three-builder run's samples joined with the checks' Phase lines (2,602 s, 292 samples, 380 phase lines) - all twelve of the highest memory samples (5.9-6.4 GiB anonymous of the container's 10) and seven of the eight highest rustc counts (39-46) fell where all three trees were in a coverage build at once; the machine ran three compiling steps at once for 1,396 s, two for 509 s, one for 631 s; coverage builds were 57.9 of the window's phase minutes, lint 33.2, test builds 6.2, cargo fmt 1.1; one tree's own closing checks never ran two compiling cargo calls at once (its five at once are coverage runs, tests, not compiles); for the small lane (451 T347), docs/process/COMPILER_PLACES_SHARED/measurements/2026-11-26/small-build-memory/results.md (a test build of one crate alone 0.19-0.64 GiB anonymous after a body edit, 1.42 GiB at the most, two rustc at once, sampled from /proc every 20 ms) and lane-results.md beside it (both wide slots held by flock for 60 s: a body-edit test build of rust/gate/crates/reviews waited 59.98 and 59.97 s before the lane and 1-2 ms in it, three runs; the telling 4-7 ms); for the lint in the lane (451 T355), docs/process/COMPILER_PLACES_SHARED/measurements/2026-11-27/lint-memory/results.md (a clippy pass of one crate alone 0.08-0.37 GiB anonymous after a body edit, 0.66 GiB at the most, one to three clippy-driver at once and no link, sampled the same way by pass; both wide slots held by flock for 60 s: the lint of rust/gate/crates/reviews in make builder-checks waited 55.5 and 49.9 s before and 1-2 ms for the lane after, three runs; the telling 5-10 ms a pass); for every lint pass in the lane (461 T258), docs/process/COMPILER_PLACES_SHARED/measurements/2026-11-30/build-slots/ (holders.txt: lint passes told wide held 125.7 of 789 wide-held minutes (846 before 461 T259 removed the coverage runs, which hold no slot) in 2026-11-30 04:43Z-11:43Z, 628 holds, median 6.6 s, 90th 30.5, max 119.6; runs.txt: a pass told wide after a core edit 1.2 threads mean, 1 median, 3 max, 2 clippy-driver at once, 0.30 GiB anonymous at most)
command: python3 docs/process/MEASURED_MAX_BUILDERS/measurements/2026-11-26/builder-count/slot-coincide.py (the join; a later run's samples as its second argument, and its last line counts the slot waits); make rust-test CRATE=rust/gate/crates/rustc (rustc::tests::slot); make task-time (the category waiting on a build slot beside compile); for the small lane, OUT=<a scratch directory> docs/process/COMPILER_PLACES_SHARED/measurements/2026-11-26/small-build-memory/lane-wait.sh <label> (its slot-tell, slot-wait and slot-small lines; lane-pair.sh <label> lane beside it for one real build queued behind a held lane - two runs of one tree take turns on the run lock and never meet in the lane) and make rust-test CRATE=rust/gate/crates/rustc (rustc::tests::alone); for the lint, OUT=<a scratch directory> docs/process/COMPILER_PLACES_SHARED/measurements/2026-11-27/lint-memory/lint-wait.sh <label> (make builder-checks' slot lines) and rustc::tests::lint
falsifier: the slot's waiting minutes exceeding the compile minutes it saves by make task-time (three builders' compile and waiting-on-a-build-slot minutes summed, against the same builders' compile minutes with L7R_BUILD_SLOTS=0), closing checks at three builders no faster with the slot than without, a memory sample past 6.4 GiB anonymous with the slot on, or a cargo call that ran without a slot at the ceiling; for the small lane (451 T347, its section below): an OOM kill or anonymous memory over the 7 GiB margin with a slot-small build running, a slot-small build seen with more than two rustc (a lint pass: more clippy-driver than the crate has targets, three at the most in this workspace), or lane waits past the wide waits the lane saved; for every lint pass in the lane (461 T258): a lint pass told wide seen over 1.42 GiB anonymous (a cold one is unmeasured), or lint's lane waits (slot-small spans inside lint lines) summing past the wide waits lint owned before (257 of the 769 waits in 461 T249's window)
threshold: one re-measured three-builder run in which slot waits plus compile exceed the compile minutes of the unslotted run, or one ceiling line (rust-checks: waited ... on a build slot, the ceiling) in a week (either reopens the count; the first also reopens the slot); for the small lane, one OOM kill or one sample over 7 GiB anonymous while a slot-small build runs, or one slot-small build seen with more than two rustc - for a lint pass, more clippy-driver than its crate's targets, three at the most (either reopens the telling and the lane's width, two since 489 T57), or 18% or more of a day's lane takers finding both places held (reopens the width upward; 162 of 905 found the one place held on 2026-12-17..18, 13 would have found two; it replaces 472 T15's condition on the wide holders' p90s)
cost: a wait where compiles coincide, booked as its own category; one `flock(2)` a slot at each look and no program started since 491 T45 (every half second while waiting, once where a slot is free); a hook suite's guard build takes no slot; the wrapper's own tool build takes a wide one since 461 T207 (measured at most 2.6 GiB and 13 rustc where no phase ran), and was the largest holder of 2026-11-30 (247.8 of 789 held minutes, 461 T249 as corrected by 461 T259); a test run kept its slot while its binaries run (133.0 of the 789, filed 461 T252; T249's 184 counted 51.2 coverage-run minutes that hold no slot); since 461 T258 every lint pass shares the lane (one wide until 489 T57, two since) with the test builds told alone, so a lint told wide can queue a small test build behind it (at most its 119.6 s max hold of 461 T249) where it queued a wide build before
last-audited: 2026-12-03
cadence-days: 30
covers: rust/gate/crates/rustc/src/rustc/slot.rs
covers: DEFAULT
covers: CEILING_S
covers: POLL
covers: SMALL_DEFAULT
covers: SHORT
covers: rust/gate/crates/rustc/src/rustc/once.rs
covers: EXTRA_DEFAULT
covers: rust/gate/crates/rustc/src/rustc/kept/alone.rs
covers: rust/gate/crates/rustc/src/rustc/lint.rs
covers: ROTATE_BYTES
covers: BASE_S
covers: SHORTEST_S
covers: rust/gate/crates/rustc/src/rustc/slot/pool.rs
covers: rust/gate/crates/rustc/src/rustc/slot/orphan.rs
covers: TOKENS_DEFAULT
covers: TOKENS
covers: rust/guard/shared/lane/src/compiler_places.rs
covers: compiler-places
covers: RESERVED_DEFAULT
covers: KEPT
covers: rust/gate/crates/rustc/src/rustc/slot/policy.rs
covers: OPEN_DEFAULT
covers: SAID_S
covers: LOOK_S
covers: UNSEEN_S
---
<!-- PROCESS: COMPILER_PLACES_SHARED.one_pool -->
<!-- PROCESS: COMPILER_PLACES_SHARED.slots_hold_nothing_back -->

451 T284 (`rust/gate/crates/rustc/src/rustc/slot.rs`; the readers' category in
`rust/gate/crates/measure_where/src/measure/where_time/columns.rs`). The GM, 2026-11-26, `F451/request.md`, "2026-11-26: a build slot instead of a builder cap (451 T284)". Each cargo call of `l7r-gate rust` that compiles - a
coverage build, a test build, a `cargo test`, clippy, a stage's `cargo run` - holds the `flock` of one of `L7R_BUILD_SLOTS` files
under `~/.cache/l7r-build-slots/` for its length; a builder's checks and a landing's gate run the same code, so they take the same
slots. A dead holder's slot is free at once (the lock is its open file's); the cargo a holder starts carries
`L7R_BUILD_SLOT_HELD`, so a gate run inside it takes none; `L7R_BUILD_SLOTS=0` is no slot; and a slot that cannot be taken (no
directory, a file that cannot be locked, the ceiling passed) is said and the call runs.

**The count is 2, a GUESS knob.** Three compiles at once is the peak the slot is there to stop: load median 42 on 22 cores says
the third added no throughput, and each of the three ran about 15 rustc at the peaks, so two fill the cores. Cargo's own `-j` is
left at a job a core: it bounds one call's rustc, not how many calls coincide. One slot was not measured. The ceiling (900 s) and
the poll (0.5 s) are GUESS knobs too.

**Reopened 2026-11-30 (461 T249; `docs/process/COMPILER_PLACES_SHARED/measurements/2026-11-30/build-slots/results.md`).** The falsifier fired: `make task-time`
2026-11-30 04:43Z-12:00Z booked 289.4 min waiting on a build slot against 284.4 compiling. What binds two builds is the CPU,
not memory. A warm wide build is not one serial rustc: a test or coverage build runs one to three rustc at 1-2 threads and
bursts to all 22 cores (cargo's `-j` 22) for 10-15 s at a binary's codegen and link, a mean of 7.3-7.4 cores; a wide lint pass
is serial (1.2). rustc was 9.6 of the 11.2 cores seen in live processes; the container's cores used, with both wide slots
held and a tree waiting, median about 20 of 22, and 26% of those seconds had 8 or more idle (the holders between bursts).
Memory: anonymous peak 7.11 GiB of the container's 10 in the window (2.87 of it a `python3`, no compile), a wide compile
0.3-0.94 GiB measured and 2.54 at most (the tool build); host MemAvailable 1.78 GiB at its lowest (12:45:39Z, this container at 0.78 GiB anonymous: another container's use). **Was the rust-analyzer
running when two was set?** No: the 2026-11-26 run's anonymous floor was 0.58-0.81 GiB; the analyzer appears from 2026-11-28
14:11Z and is gone from 2026-11-29 19:53Z, none today - its 3 GiB never shaped the count, which the load set (42 on 22 cores
under three coverage builds). **The memory budget is SHARED** (the coordinator, 2026-11-30, from the laptop's memwatch and memguard): the 10.0 GB cap this
cgroup's memory.max reads is shared by every Claude container - at 12:45Z 9.8 of 10.0 GB in use, character-sheet 8.3,
gm-assistant 0.2, diagram 1.2, and memguard killed our `l7r-guard PreToolUse` at the cap - not the 15 GiB host and not a 10 GiB
of diagram's own. So no fixed count is safe: diagram's compiles get what the other containers leave, which must be read live;
the sampler's own reading of the others (461 T230, host-diag) saw 0.28 + 0.73 + 0.01 GiB at 12:46:02Z, blind to the 8.3 GB
(461 T256). **Recommended: two as the floor, a third wide slot taken only while the shared cap's live headroom fits one more wide
build (2.54 GiB at the most) plus a margin; `-j` 22; never four** (four ask 30 cores of 22). The CPU would use a third (its mean
7 cores fills the idle seconds). Filed as a trial behind the reading's fix (461 T251, T256), not changed here: the count is a
source constant a measurement brief may not change, and no live A/B at 3 or 4 slots was run - the containers were near the cap,
so the figures are the recorded data and one tree's own builds at the standing count. Two holds that
compile nothing are filed beside it: a test run keeps its wide slot while its binaries run (133.0 of 789 held
minutes, 461 T252; T249 booked 133.0 + 51.2 of 846, the coverage runs' 51.2 holding no slot - 461 T259), and a build held one 24 s of 63 blocked on its own tree's cargo lock behind the pre-warm (461 T253).
The tool build now takes a wide slot (461 T207) and was the largest holder, 247.8 minutes.

**Waiters are served in arrival order, among builds that may start on the same tokens** (`slot/ticket.rs`; the shell's tool builds,
`build-slot.sh`, in the same line since 511 T81). Each waiter still looks every half second, and takes a token only while no older ticket
file of its kind is held. Before, whoever looked first took it. Measured by
502 T47 over the two days to 2026-12-23 13:00Z
(`docs/process/CHECK_OUTLIVES_ITS_CALL/measurements/2026-12-23/502-t47-cut-waits/results.md`): 24 waits of builder
trees ran over 30 minutes, the longest 5,540 s, a median of 13 later-come waits of other trees served before each. The order moves
waiting between builders and takes none off the total.
**Measured after** by S1276 over the two days to 2026-12-26 00:00Z
(`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-26/standalone-s1276-arrival-order-after/results.md`): 8 such waits, the longest 2,726 s, a median of 9
served before each, and 291,613 s of waiting in all against 314,870 s. The order stays. 19 of the 76 builds served before those 8 had begun under
another count of places, which was a line of its own until S1862; for 47 no log says which line they stood in (S1860), so whether a later build
of the same kind still goes first was open. Since S1860 a wait for a token says it on its `slot-wait` line: `line` (`first`, `critical`, `short`,
`ordinary` or `gate`), `places`, the count it began under, `ticket`, which is the same for two builds only where they stood in one line,
`ticket_end` where the settings moved it, `line_since`, when it joined the line, and `left_line` where another build held its directory (`l7r_gate_rustc_base::line`). `passers.py`
beside those results sorts the passes by them. Reopens where it shows one IN THE SAME LINE passing a wait over 30 minutes.

**What a step's span holds.** A coverage build's slot is taken before its phase's clock starts. A lint's, a test build's and a
test run's phase lines span their wait, and the readers take the `slot-wait` line out first (`PHASE_COLUMNS`' order), so
`make task-time` and `make where-time` book the wait once, as waiting; a script reading raw `Phase` lines subtracts the
`slot-wait` lines of the same tree.

Weighed and not taken: cargo's job limit alone (`-j` or `CARGO_BUILD_JOBS` lowered in every tree: it slows a lone builder for
all of its run to bound a coincidence that held 1,396 of 2,602 s, and bounds rustc, not the linkers and test binaries beside
them); a slot a tree holds for its whole checks run (the coverage runs and tests would queue too, which were not at the peaks);
a daemon or a jobserver shared across trees (a process to keep alive, against a lock a dead holder frees by itself); a slot
around the wrapper's tool build in `scripts/gates/l7r-gate.sh` (shell, no `Phase` line to book its wait by, and not at the
peaks - a candidate once the re-measurement shows it coinciding).

## Parts

This file is split by its own headings into 8 parts, each within the 20,000-byte bar (484 T05); a section is read in the part that holds it:

- [part-1.md](build-slot/part-1.md): The small lane (451 T347)
- [part-2.md](build-slot/part-2.md): Every lint pass in the lane (461 T258); The slot's -j (477 T628)
- [part-3.md](build-slot/part-3.md): The hold's start mark (470 T49); The token pool (477 T700); The tier's tool builds on the critical slot, and the pre-warm's yield (477 T706); The builders' tool builds (489 T62, measured 2026-12-18); The lane two wide (489 T57); Idle trees, and shortest first by a predicted length (489 T56, measured 2026-12-18)
- [part-4.md](build-slot/part-4.md): The fourth wide place, on trial (489 T74); Fewer under a lowered memory limit (489 T76); A repair promotion waits for, on the critical slot (494 T58); Develop's tool refresh, on the critical slot (497 T11); The express lane: short builds told, and a token of their own (489 T47); A check's builds joined in one cargo call: declined (494 T92)
- [part-5.md](build-slot/part-5.md): The coordinator's tree waits for no tool build (497 T30); A token nobody builds on is taken back (497 T12); Every real cargo in the one pool (497 T54); No places, and the idle tokens lent (494 T22); A critical build grows first (497 T91); A ninth token, for short builds alone (497 T96)
- [part-6.md](build-slot/part-6.md): The dependents' tests in one run, their builds joined (497 T67); The dependents' compiles joined too (497 T76); A lane build gives up no token yet (497 T94); One build of a tool for every tree that needs it (497 T90); A fix-up on the critical slot, its lint fix joined (497 T98); An outside crate any build of the family compiled, measured after (497 T51); The kept tool build after a day (497 T17); An older develop build of the same own code (499 T78); Staging's tools built as its tip moves (501 T73); A promotion's test builds joined (502 T51); A promotion behind an older tip's tools (502 T67); The critical path's two places are not lent (511 T14)
- [part-7.md](build-slot/part-7.md): A builder's plan commands look at the kept builds once, at staging too (516 T26); What a promotion does before its first test (516 T51); A third wide slot: none to add, and the tokens stay at eight (501 T18); No cap on the linkers at once (502 T29); The tool store keeps by last use (501 T19); A prioritized task's build, on the gate-first mark (511 T22); A request's builds in one wait (2026-12-23)
- [part-8.md](build-slot/part-8.md): The compiler places are a recorded setting; A builder's tree runs kept tools; Staging's tools are built when a tree runs one; A tool is compared by the files it is compiled from (526 T12); One idle place is lent as a first (2026-12-24); One copy for every tree; A build waits for its target directory before a token (519 T13); The critical slot, measured after a week (494 T06)

---
kind: adopted
title: compiling cargo calls take a machine-wide build slot
for: the number of builders at once is not capped by the chance that their compiles and a landing's gate coincide, because at most L7R_BUILD_SLOTS compiling cargo calls of the checks run at once on the machine, whatever tree starts them
measured: 2026-11-26
measurement: the three-builder run's samples joined with the checks' Phase lines (2,602 s, 292 samples, 380 phase lines) - all twelve of the highest memory samples (5.9-6.4 GiB anonymous of the container's 10) and seven of the eight highest rustc counts (39-46) fell where all three trees were in a coverage build at once; the machine ran three compiling steps at once for 1,396 s, two for 509 s, one for 631 s; coverage builds were 57.9 of the window's phase minutes, lint 33.2, test builds 6.2, cargo fmt 1.1; one tree's own closing checks never ran two compiling cargo calls at once (its five at once are coverage runs, tests, not compiles); for the small lane (451 T347), docs/records/measurements/2026-11-26/small-build-memory/results.md (a test build of one crate alone 0.19-0.64 GiB anonymous after a body edit, 1.42 GiB at the most, two rustc at once, sampled from /proc every 20 ms) and lane-results.md beside it (both wide slots held by flock for 60 s: a body-edit test build of rust/gate/crates/reviews waited 59.98 and 59.97 s before the lane and 1-2 ms in it, three runs; the telling 4-7 ms); for the lint in the lane (451 T355), docs/records/measurements/2026-11-27/lint-memory/results.md (a clippy pass of one crate alone 0.08-0.37 GiB anonymous after a body edit, 0.66 GiB at the most, one to three clippy-driver at once and no link, sampled the same way by pass; both wide slots held by flock for 60 s: the lint of rust/gate/crates/reviews in make builder-checks waited 55.5 and 49.9 s before and 1-2 ms for the lane after, three runs; the telling 5-10 ms a pass); for every lint pass in the lane (461 T258), docs/records/measurements/2026-11-30/build-slots/ (holders.txt: lint passes told wide held 125.7 of 789 wide-held minutes (846 before 461 T259 removed the coverage runs, which hold no slot) in 2026-11-30 04:43Z-11:43Z, 628 holds, median 6.6 s, 90th 30.5, max 119.6; runs.txt: a pass told wide after a core edit 1.2 threads mean, 1 median, 3 max, 2 clippy-driver at once, 0.30 GiB anonymous at most)
command: python3 docs/records/measurements/2026-11-26/builder-count/slot-coincide.py (the join; a later run's samples as its second argument, and its last line counts the slot waits); make rust-test CRATE=rust/gate/crates/rustc (rustc::tests::slot); make task-time (the category waiting on a build slot beside compile); for the small lane, OUT=<a scratch directory> docs/records/measurements/2026-11-26/small-build-memory/lane-wait.sh <label> (its slot-tell, slot-wait and slot-small lines; lane-pair.sh <label> lane beside it for one real build queued behind a held lane - two runs of one tree take turns on the run lock and never meet in the lane) and make rust-test CRATE=rust/gate/crates/rustc (rustc::tests::alone); for the lint, OUT=<a scratch directory> docs/records/measurements/2026-11-27/lint-memory/lint-wait.sh <label> (make builder-checks' slot lines) and rustc::tests::lint
falsifier: the slot's waiting minutes exceeding the compile minutes it saves by make task-time (three builders' compile and waiting-on-a-build-slot minutes summed, against the same builders' compile minutes with L7R_BUILD_SLOTS=0), closing checks at three builders no faster with the slot than without, a memory sample past 6.4 GiB anonymous with the slot on, or a cargo call that ran without a slot at the ceiling; for the small lane (451 T347, its section below): an OOM kill or anonymous memory over the 7 GiB margin with a slot-small build running, a slot-small build seen with more than two rustc (a lint pass: more clippy-driver than the crate has targets, three at the most in this workspace), or lane waits past the wide waits the lane saved; for every lint pass in the lane (461 T258): a lint pass told wide seen over 1.42 GiB anonymous (a cold one is unmeasured), or lint's lane waits (slot-small spans inside lint lines) summing past the wide waits lint owned before (257 of the 769 waits in 461 T249's window)
threshold: one re-measured three-builder run in which slot waits plus compile exceed the compile minutes of the unslotted run, or one ceiling line (rust-checks: waited ... on a build slot, the ceiling) in a week (either reopens the count; the first also reopens the slot); for the small lane, one OOM kill or one sample over 7 GiB anonymous while a slot-small build runs, or one slot-small build seen with more than two rustc - for a lint pass, more clippy-driver than its crate's targets, three at the most (either reopens the telling and the lane's width of one), or a make holder-peaks 24 h in which every wide holder kind's NO-WIDE p90 is under 1.76 GiB (two wide at 1.76 and two lane places at 0.64 fill 470 T45's 4.8 GiB of room) and the lane's waits (slot-wait lines followed by a slot-small line) pass 60 s a task landed (reopens the width; restated by 472 T15 from a lane-wait sum past 2026-11-26's 221.1 s of wide waits, which 472 T03 and T15 read fired at 379.8 s and 12,261.8 s with no room for a second place)
cost: a wait where compiles coincide, booked as its own category; one flock program started a slot at each look (every half second while waiting, once where a slot is free); a hook suite's guard build takes no slot; the wrapper's own tool build takes a wide one since 461 T207 (measured at most 2.6 GiB and 13 rustc where no phase ran), and was the largest holder of 2026-11-30 (247.8 of 789 held minutes, 461 T249 as corrected by 461 T259); a test run kept its slot while its binaries run (133.0 of the 789, filed 461 T252; T249's 184 counted 51.2 coverage-run minutes that hold no slot); since 461 T258 every lint pass shares the one-wide lane with the test builds told alone, so a lint told wide can queue a small test build behind it (at most its 119.6 s max hold of 461 T249) where it queued a wide build before
last-audited: 2026-12-03
cadence-days: 30
covers: rust/gate/crates/rustc/src/rustc/slot.rs
covers: DEFAULT
covers: CEILING_S
covers: POLL
covers: SMALL_DEFAULT
covers: rust/gate/crates/rustc/src/rustc/kept/alone.rs
covers: rust/gate/crates/rustc/src/rustc/lint.rs
covers: ROTATE_BYTES
covers: BASE_S
covers: SHORTEST_S
---

451 T284 (`rust/gate/crates/rustc/src/rustc/slot.rs`; the readers' category in
`rust/gate/crates/measure/src/measure/where_time/columns.rs`). The GM, 2026-11-26: "wouldn't it be better to address that with some
synchronization rather than pre-emptively limiting builders just in case?" Each cargo call of `l7r-gate rust` that compiles - a
coverage build, a test build, a `cargo test`, clippy, a stage's `cargo run` - holds the `flock` of one of `L7R_BUILD_SLOTS` files
under `~/.cache/l7r-build-slots/` for its length; a builder's checks and a landing's gate run the same code, so they take the same
slots. A dead holder's slot is free at once (the lock is its open file's); the cargo a holder starts carries
`L7R_BUILD_SLOT_HELD`, so a gate run inside it takes none; `L7R_BUILD_SLOTS=0` is no slot; and a slot that cannot be taken (no
directory, no `flock`, the ceiling passed) is said and the call runs.

**The count is 2, a GUESS knob.** Three compiles at once is the peak the slot is there to stop: load median 42 on 22 cores says
the third added no throughput, and each of the three ran about 15 rustc at the peaks, so two fill the cores. Cargo's own `-j` is
left at a job a core: it bounds one call's rustc, not how many calls coincide. One slot was not measured. The ceiling (900 s) and
the poll (0.5 s) are GUESS knobs too.

**Reopened 2026-11-30 (461 T249; `docs/records/measurements/2026-11-30/build-slots/results.md`).** The falsifier fired: `make task-time`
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

**Waiters are not served in arrival order.** Each looks every half second, and a tree that lets a slot go takes one again the
instant its next compile starts, so under sustained load one waiter can wait long, to the ceiling at worst, with no holder hung.
Not measured; the re-measurement's `slot-wait` lines by tree are what would show it (one tree's waits far above the others'),
and a queue (a waiter's ticket file, lowest first) is the fix that was not built.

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

## The small lane (451 T347)

A builder's test build of one crate waited its turn behind coverage builds: four runs of `rust/gate/crates/reviews` after a body
edit waited 57.3, 18.2, 2.5 and 34.9 s for a wide slot for compiles of 2.3 to 4.0 s. Measured 2026-11-26
(`docs/records/measurements/2026-11-26/small-build-memory/results.md`): a test build that compiles ONE crate alone, its dependencies
fresh, is 0.19-0.64 GiB anonymous after a body edit and 1.42 GiB at the most (every source of `rust/mode_a`), two rustc at
once; a wide slot's own kind of build is 2.0 GiB a tree at three at once and a dozen rustc.

**A lane one wide, not a skip.** A build told to be of that class (below) takes one of `L7R_BUILD_SLOTS_SMALL` places - files
`small-<i>` beside the `slot-<i>` - and never a wide slot, so it waits only behind another of its kind. The width is 1, a GUESS
knob (`SMALL_DEFAULT`): the budget is 1.4 GiB of sessions and two wide builds at 2.0 against a 7 GiB margin (itself a GUESS
knob, `L7R_MEM_MARGIN_GIB`), which leaves 1.6 - one build at the class's ceiling, not two (2.8). A lane also bounds a WRONG
telling, as no slot at all would not: at the worst three large builds at once, 3 x 2.0 + 1.4 = 7.4 GiB of the container's 10.
`L7R_BUILD_SLOTS_SMALL=0` is no lane (such a build takes a wide slot, as before the lane); with no wide slots
(`L7R_BUILD_SLOTS=0`, a run under a holder) there is no lane either.

**The telling** (`rust/gate/crates/rustc/src/rustc/kept/alone.rs`), asked once a crate a run beside the binary key's build:
a KEY - the content ids of every file of the crates it builds from by path and of the files those compile in, the workspace's
manifests, lockfile and `.cargo/config.toml`, its own `Cargo.toml`, the compiler, the build's words and the `RUSTFLAGS` and
`CARGO_ENCODED_RUSTFLAGS` it inherits; not its own sources - kept in the target directory the build writes
(`<target>/l7r-alone/<crate>-<check>`), TOGETHER WITH the times: every such file older than the key's file, whose time is the
start of the build that kept it. Content alone is not enough: cargo judges a path crate by its files' times (a dependency's
file put back by `git checkout` at its committed content recompiled it, the record's run `w`). The same answer stands at both
slotted calls of a test run: the binary key's build (`kept.rs`) and a red build's second asking (`stepped`, through
`stale.rs`); a heal's second build is a wide one. A build told alone that fails leaves its key (no dependency moved), so the
run after a red build is told alone again; a wide build keeps its key only where it passes. Not told, so wide: the first build
in a target directory, a fresh run (`FRESH=1`), a run outside a repository, `test-no-counters`, the pre-warm's builds, the
doctests' `cargo test --doc`, `make test-times`.

**What is counted.** `slot-tell`: one `Phase` line a telling, its span the telling's cost, its code 0 where the build was told
alone and 1 where not. `slot-small`: one line a build that took the lane, its span its wait for the lane, its code 1 where it
ran without (no `flock`, the ceiling). A wait in the lane is a `slot-wait` line like a wide wait - so `make task-time` books it
as `waiting on a build slot` - and is told from one by the `slot-small` line of the same span and tree that follows it. The
readers book `slot-tell` and `slot-small` to no category.

**Measured in the built tool, 2026-11-26** (pool tree `diagram-backlog-t269`, a scratch slot directory through
`L7R_BUILD_SLOT_DIR` so no other tree's builds were held; both wide slots held by `flock <slot file> sleep 60`, nothing
compiling; a body edit of `rust/gate/crates/reviews/src/reviews/census.rs`, then `make rust-test
CRATE=rust/gate/crates/reviews`): with the lane off (the tool before the change, twice, and `L7R_BUILD_SLOTS_SMALL=0` after it) the build waited 59.98, 59.97
and 60.00 s for a wide slot and the run took 63.9, 64.5 and 63.9 s; with the lane, three runs waited on no wide slot and 1 to 2
ms for the lane and took 3.99, 7.13 and 3.88 s. The telling cost 4 to 7 ms a crate (sixteen tellings; `reviews` builds from
three crates, about 220 key lines). One negative on the real graph: a body edit of `rust/gate/crates/core/src/difflib.rs` was NOT
told alone (`slot-tell` code 1) and waited 56.4 s for a wide slot; the file put back by `git checkout` (its time moved, its
content as committed) was not told alone either, and the run after that wide build was. The record:
`docs/records/measurements/2026-11-26/small-build-memory/lane-results.md`.

**Falsifier** (any one reopens the lane or its telling): an OOM kill, or a sample of anonymous memory over the 7 GiB margin,
with a `slot-small` build running (`make sampler-report` over the window of the `slot-small` lines); a `slot-small` build seen
with more than two rustc at once, or a lint pass with more `clippy-driver` than its crate has targets - its library, its
tests, a binary: three at the most in this workspace, counted 2026-11-27 (a wrong telling); lane waits (`slot-small` spans) summing past the wide waits the lane saved
in a `make task-time` window (the lane too narrow: widen it only with the wide holders measured under 1.76 GiB each at their NO-WIDE p90s, 472 T15's restatement on 470 T45's room).

**The lint in the lane (451 T355, `rust/gate/crates/rustc/src/rustc/lint.rs`).** Until 2026-11-27 every clippy pass took a wide
slot whatever it compiled. Measured that day (`docs/records/measurements/2026-11-27/lint-memory/results.md`, T347's sampler with
`clippy-driver` counted and each pass read from the live `cargo clippy`'s words): a pass that compiles one crate alone is 0.08
to 0.37 GiB anonymous after a body edit (1 to 8 s) and 0.66 GiB at the most (every source of `rust/mode_a`, 17 s), one to three
`clippy-driver` at once - the library, then its tests and its binary - and no link: under the test build's class at every
point, so it takes the SAME lane under the same budget, in a test build's place and never beside one (the lane is one wide).
The telling is the test build's kind and not the test build's own: after a dependency's body edit and a green test build, whose
key then stood, the lint compiled the dependency again (clippy's check units have their own fingerprints), and the `--lib` pass
compiled the dependencies again straight after the `--all-targets` pass had. So EACH PASS keeps a key of its own, named by its
words (`<crate>-lint--all-targets`, `...--all-targets--all-features`, `...--lib`) and holding them with `-D warnings`, and is
told alone only by what that pass last built; a pass told alone leaves its key, red or green, and a wide pass keeps its key
only where it passes. A fresh run's lint is told like any other (cargo's fingerprints know nothing of `FRESH=1`); outside a
repository nothing is told. Its `slot-tell` and `slot-small` lines are the test build's steps, told from them by the span they
lie in: the crate's `lint` line, where a test build's lie in its `build` line. In the built tool, both wide slots held for 60 s,
`make builder-checks CRATE=rust/gate/crates/reviews` after a body edit: the lint waited 55.5 and 49.9 s before (the runs 65.8
and 63.9 s) and 1 to 2 ms for the lane after, three runs (8.9, 7.7 and 7.9 s); a telling costs 5 to 10 ms a pass; a body edit
of `core` with one of `reviews` was told wide at both passes, wide again once the file was put back, and alone on the run after.
Still told wide: the first lint of a crate in a target directory - so a builder's first after a handout, since the pre-warm runs no
lint (451 T367) - and the lint after a dependency's edit, a put-back or a red wide pass; since 461 T258 those take the lane too
(below).

## Every lint pass in the lane (461 T258)

The lint passes told wide were the fourth largest wide holder of 2026-11-30 04:43Z-11:43Z: 125.7 of 789 wide-held minutes (461 T259's correction of T249's 846), 628
holds, median 6.6 s, 90th 30.5 s, max 119.6 s, and the owner of 257 of the window's 769 slot waits
(`docs/records/measurements/2026-11-30/build-slots/holders.txt`, 461 T249). A pass told wide is serial whatever it compiles: after a
`core` edit, 1.2 threads running mean, 1 median, 3 at most, 2 `clippy-driver` at once, 0.30 GiB anonymous at most (`runs.txt`)
- in a slot whose own builds burst to 22 cores. So every pass now takes the lane (`Told::lane_with`, `lint.rs`), told alone or
not: its telling decides only whether its key is kept, and its `slot-tell` line still counts the passes told alone. With the
lane held it takes a wide slot free at that instant, never a place in the wide queue (451 T425's overflow, its `slot-small`
line code 2). Red first: `rustc::tests::lint::a_lint_told_wide_takes_the_lane_and_never_a_wide_slot` failed on the code
before (`slot-wait 1` at each pass, both wide slots held) and passes after.

**Every slot taker by the same rule** (threads running mean, under 2 moves to the lane; `runs.txt`): a test build 7.4, a
coverage build 7.3, a test run 4.1, a lint pass 1.2 - the lint alone (a coverage run, 2.8, takes no slot: `cover.rs`, 461 T259). The gate tool's own build
(`scripts/hooks/lib/build-slot.sh`, 247.8 of the 789 minutes) was not measured for threads; it reached 11 rustc and 2.54 GiB
(461 T207), past the lane's 1.42 GiB class, so it stays wide (its `L7R_TOOL_BUILD_SLOT=small` knob as it was). The pre-warm's
lint passes take a wide slot only while another is spare and are no holder the measurement counted; left as they are.

**Memory.** A pass told wide compiles its moved dependencies' check units too. The one measured figure, 0.30 GiB after a `core`
edit, is under the 0.66 GiB at the most of a pass alone and the lane's 1.42 GiB class, so the lane's width (1) and budget stand.
A COLD pass (a target directory with no check units, which a pool tree's pre-warm normally fills first) was measured by 461 T261
(`docs/records/measurements/2026-11-30/lint-cold/results.md`, one run each, an empty target directory, the lane taken with no wait): 0.58
GiB anonymous at the most for `rust/guard` and 0.38 for `rust/gate` (all 31 of its workspace crates checked), 11-12 compilers at
once, about 45 s - under the 1.42 GiB class, so the lane stands for it too. What would move it: a pass told wide seen over 1.42
GiB anonymous (the falsifier above), answered by a job limit on a pass told wide or by sending a cold one wide again.

**Owed:** `make task-time`'s `waiting on a build slot` minutes and the wide-held minutes by step over a window like 461 T249's,
with lint's lane waits (the `slot-small` lines inside `lint` lines) beside the 257 wide waits lint owned there.

**The lane's first day, read (451 T380 as 472 T03, 2026-12-01).** Read-only from the clone's event logs (every feature's, a
line in two logs counted once) by `python3 -I docs/records/measurements/2026-12-01/slot-lane-day/day.py <since> <until> -v` (its output
`before.txt` and `after.txt` beside it), and `make task-time SINCE= UNTIL=` at develop 839d9f42bc. The day after is the 24 h from
451 T347's landing, 2026-11-26T23:30:25Z.

| | 24 h to 2026-11-26 21:19Z | 24 h from 2026-11-26 23:30:25Z |
|---|---|---|
| tasks landed | 45 | 189 |
| `slot-wait` lines, wide | 13, 221.1 s (12 in pool trees, 195.9 s; one a landing's, 25.2 s) | 85, 888.1 s |
| `slot-wait` lines, the lane's (a `slot-small` line of the same tree and start follows) | 0 | 38, 379.8 s (`rust-test` 191.9, `builder-checks` 186.9, `land` 1.0) |
| `slot-wait` lines, scratch (451 T355's holds, booked to no category) | 0 | 4, 221.9 s |
| `make task-time`, waiting on a build slot, minutes (blocking) | tasks' 3.3 (0.8) + landings' 0.4 (0.0) = 3.7 | tasks' 15.9 (0.3) + landings' 5.2 (3.5) = 21.1 |
| `slot-tell`, code 0 (told alone) / code 1 (wide) | none (the lane not yet built) | 2,386 / 6,914 |
| `slot-small`, code 0 / 1 (ran without) / 2 (overflow to a free wide slot, 451 T425) | none | 1,938 / 0 / 172 |

**Why the 1.0 minutes was under the day's waits: no reader drops one now.** Today's `make task-time` books every real wait: both
days' categories sum to their lines' seconds (3.7 min = 221.1 s; 21.1 min = 888.1 + 379.8 s), the scratch ones in its footnote. The
1.0 was the tool as it stood at 2026-11-26 21:19Z (29d115e5fd, rebuilt from `git archive` and run on the same window: 1.0 (0.7) in
its landed tasks' table, the second tier 0.4, the rest of the window 0.1 - 1.5 of 3.7 min). What it left out, about 133 s, were
the waits of pool trees whose `Phase` lines named the tree's LAST `task-start` row instead of the task that held it: t269's five
lines tagged T285 at 19:10Z (20.3 s, the tree held by T316) and 20:45-20:47Z (113.0 s, T315's four, the 112.9 s of the task line),
after T285 had landed at 15:40Z, so they fell outside every span of the task they named. Fixed before this reading by 451 T332/T344
(e8e9ab809a: the writer names the holder from the pool's registry) and 451 T391 (023f3639ef: the readers book a pool tree's lines
by the pool's log); 451 T426 (274e0b0945) added the runs table's column. Nothing is owed in `where_time/columns.rs`.

**The width's threshold FIRED.** The lane's waits, 379.8 s, passed the before-day's 221.1 s (195.9 s in the twelve pool-tree lines):
the frontmatter's threshold reopens the width. The day is not like for like (189 tasks landed against 45: per task, 2.0 s of lane
wait against 4.9 s of wide wait before), and since then every lint pass takes the lane (461 T258) and an overflow sends a build to a
free wide slot (451 T425). Filed as 472 T15: read a current window per task and rule the width against the memory budget above,
a measurement first. Still not measured: two compiling small builds of two trees queued on the lane (one tree's two runs take
turns on the run lock first; `lane-results.md`).

Weighed and not taken: no slot at all for the class (no ceiling on a wrong telling); cargo's `--unit-graph` or build plan
(unstable flags the pinned toolchain refuses); reading cargo's fingerprints (an internal format); the verdict key itself (one
hash, which also holds what the tests read at run time).

**The width ruled (472 T15, 2026-12-03): it stays 1.** Read the same way over 2026-12-02T06:00Z to 2026-12-03T06:00Z (190 tasks
landed; `docs/records/measurements/2026-12-03/472-t15-lane-width/results.md`, its `day.py` taking the common git dir `/diagram/.git`):
the lane's waits 436 lines, 12,261.8 s (64.5 s a task landed against 2.0 on the first day; median 14.3 s, 90th 66.1, max 823.9;
`done` 4,514.4, `check-tier` 2,145.6, `builder-checks` 2,098.4, `rust-test` 1,791.2) beside the wide waits' 3,167 lines,
103,131.0 s (542.8 s a task) - the lane 10.6% of the day's slot waits. 190 of the 436 ended on a free wide slot (the overflow):
a lane wait is a moment the lane and both wide slots are held, a fourth compile asking to run. The lane's holders (holds.jsonl,
19:13Z-06:00Z): 1,110 lint passes and 331 test builds. Memory (`make holder-peaks`): no holder killed, 4 samples at or past
9.3 GiB, each with a coverage build live; NO-WIDE p90s of the wide holders up to 3.29 GiB (the workspace coverage build) and 3.23
(the `l7r-gate` tool build); the pool held handouts past its memory line for 1,708.1 blocking minutes (`make task-time`, 25.7% of
the tasks' blocking). So a second place does not fit: on 470 T45's 4.8 GiB of room, two wide builds at their p90s leave 1.0 at
the most - one lane build after a body edit (0.64), not two (1.28); 451 T425's 11.3 GiB at every ceiling stands. The threshold as
written fired on any busy day with no lever the memory allows, so it is restated (frontmatter): the width reopens only where
the room exists - every wide holder kind's NO-WIDE p90 under 1.76 GiB in a `make holder-peaks` 24 h - with the lane's waits past
60 s a task landed. Weighed and not taken: a second place for lint passes alone (77% of the lane's holds, 0.66 GiB at the most):
4.5 + 2 x 1.90 + 0.64 + 0.66 = 9.6 GiB, past the 9.3 kill at the p90s; the same restated threshold reopens it with 0.66 for the
second 0.64. The day's waits are the wide slots' and the memory's, not the lane's width.

## The hold's start mark (470 T49)

Each slot taken writes one line to `holds.jsonl` beside the slot files at its take (`rust/gate/crates/rustc/src/rustc/slot/mark.rs`,
`scripts/hooks/lib/build-slot.sh`), so a holder the memguard kills, which writes no `Phase` line, is still there to join: at the
2026-12-02 01:40:20Z kill, 12 to 19 rustc and 7.33-8.00 GiB had only a one-crate lint recorded
(`docs/records/measurements/2026-12-02/470-t45-holder-peaks/results.md`). `ROTATE_BYTES` (GUESS, 4 MiB): about 20,000 marks of about 200 bytes,
five days at 2026-12-01's 4,000 holds, moved aside once to `holds.1.jsonl`; it costs disk, not time - one append a hold. What would
move it: a census wanting a longer window than the two files hold.

`make holder-peaks` (470 T50, `rust/gate/crates/measure/src/measure/holders/report.rs`) is T45's `holders.py` made a measure
subcommand, the census that reads each holder kind's memory against this entry's slots. Its `SHORTEST_S` (20 s: a holder shorter is
left out, two samples at the most at the sampler's 10 s) and `BASE_S` (30 s: a holder's base is the lowest sample in that many seconds
before it starts) are the script's own cut-offs, GUESS knobs of a measurement, not of the slots: they cost nothing at run time. What
would move them: a sampler interval other than 10 s.

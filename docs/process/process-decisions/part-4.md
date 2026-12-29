# How we work, and why: the process decisions with their reasoning and numbers - part 4 of 11

Part 4 of [process-decisions.md](../process-decisions.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T32).

## Decided (continued)

### Two code builders at once, in reused worktrees; three or four only for work that compiles nothing (decided 2026-11-26)

**Question.** How many builders run at once, each in its own worktree, landings still one at a time through main (the talk's
items 1-5 and 7)?

**Decided, and to be re-measured** - two code builders at once is what was measured to shorten total time, in worktrees
that are REUSED so their build caches are warm. The reuse is now the tooling's (451 T285): `make builder-tree` hands a builder a tree of the standing pool (`/karo/.worktrees/b<N>` since 463's cutover; the session clone's, history), `make land` frees it with its cache in place, and a guard refuses a hand-made worktree and the removal of a pool tree or its cache. Two is NOT a memory cap (three fit; below) and not the conclusion: the GM,
2026-11-26, asking whether synchronization would serve better than limiting builders in advance (`F451/request.md`, "2026-11-26: a build slot instead of a builder cap (451 T284)") - so the count is re-measured at three and four once the warm pool (451 T285) and the build slot (451 T284) are in,
and the number recorded then is the largest that still shortens total time. Both halves of the
pre-approval's condition are measured: total time (below) and peak memory under a margin (the memory paragraph below). Three or four
at once only for batches that compile nothing (comment and doc edits, page work) is the arrangement beside it. The session
first recorded that second rule as outside the pre-approval; the GM, 2026-11-26, `F503/rulings-2026-11-26/part-2.md`, "The parallel builders the measurements support are pre-approved (2026-11-26)". So the
arrangement is covered too, as far as the measurements support it - and for three or four they support it only weakly: on
2026-11-26 the comment batches ran three and four at once for 52 wall minutes with nothing failing and 2.44 tasks landed per
wall hour (three and four together, against 2.02 at two), on work not comparable to code tasks, with memory unsampled. It
stands on that, with its own falsifier below. Items 2-5 and 7 (a landing,
a claims round, a page session or a plan review beside the next build) were run this way through the night and are covered
by the same default; none has a measurement of its own. The GM, 2026-11-25, `F503/rulings-2026-11-25.md`, "The builders' report has a fixed format (2026-11-25)" (items 1-5 and
7 as pre-approved: the standard count is the largest that the 1-4 test shows still shortens total time with peak memory under
a margin).

**Reasoning.** Two is the largest count the data supports, and only weakly: tasks landed per wall hour rose from 1.71 with one
builder to 2.02 with two (1.18x), while pace per builder was between level and 1.6x depending on the measure. Most of what a
builder lost at two was not the second builder but its fresh worktree - 21 of 22 code builders at two ran in a new, cold tree
against 1 of 16 at one - and contention itself was about 1.2x on a later closing-checks run. So the lever beside the count is
the warm tree. Three and four were not tested on comparable work (52 wall minutes, 8 of 10 builders on comment or doc edits),
so they are allowed only where nothing compiles. Memory is the unmeasured half of the pre-approval's condition: the container's
limit is 10 GiB with no swap (cgroup `memory.max`; `free` shows the host's 15 GB), `memory.peak` has touched it at some time in
30 hours with no OOM kill, and the peak during the 3- and 4-at-once runs was not recorded. Alternatives weighed: one at a time
(the queue is the cost: 385 of a day's minutes waiting on builders, the agenda's context) and three code builders as the
standard (untested, and unsafe to adopt blind against a 10 GiB limit).

**How it was measured.** 2026-11-26, read-only, over this session's builder dispatches from 2026-11-25 12:00 to 2026-11-26
06:10 UTC, each builder's concurrency taken from the other builders alive across its life, with the make targets' spans from the
guard's event log: `python3 docs/process/MEASURED_MAX_BUILDERS/measurements/2026-11-26/builder-count/m1-concurrency.py -v` (the table and caveats:
`m1-results.md` beside it). Under load at two: hook suites 1.67x, rust lint 2.3x, rust test and coverage runs 1.27x; a
builder worktree's first closing-checks run 142 s against 62 s (one builder) and 76 s (two) for a later run. Caveats: small
groups; tasks differ in size; the one-builder baseline is 8 landings; both code builders at three ran a different model from
every builder at one; one builder alone in a fresh tree against one in a warm tree (the control that separates cold cache from
contention) was not run.

Memory, measured 2026-11-26 12:39-13:19 UTC with two code builders compiling and testing the guard crate (451 T268 and
T272) and a landing's gate beside them for part of it, sampled every 10 s from the container's cgroup (236 samples,
`docs/process/MEASURED_MAX_BUILDERS/measurements/2026-11-26/builder-count/mem-samples-two-builders.log`): anonymous memory median 1.9 GiB, 95th percentile
5.7, peak 6.3 GiB against the 10 GiB limit - no sample over the 7 GiB margin, no OOM kill, 4.4 s of memory stall in 40
minutes; `memory.current` reached 9.5 GiB, which is page cache and is given back. Load median 32 and peak 67 on 22 cores. Three
code builders were then run the same day (13:37-14:27 UTC; 451 T269, T270 and T271, each cold-compiling in a fresh worktree,
two landings' gates beside them; 292 samples, `mem-samples-three-builders.log` beside the other): anonymous memory median 2.5
GiB, peak 6.4 GiB - the same peak as two, no sample over 7, no OOM kill, 6.1 s of memory stall. The session had first
concluded, without running it, that a third builder would pass the margin; the run says otherwise: the peak follows how many
heavy compiles coincide, not the number of builders. Checked 2026-11-26 from `memory.stat` that anonymous is the in-use figure
here: shmem 0 (`/tmp` is on disk), unreclaimable slab 0; the rest of `memory.current` is page cache, which is given back.
What three builders do cost is PROCESSOR: load median 42 and peak 94 on 22 cores, up to 46 compilers at once, and a first
closing-checks run of 14 to 30 minutes in those cold trees (about a minute warm and alone).

ROUND ONE, three builders in WARM pool trees, one tier of checking, no build slot (2026-11-26, 451 T281, T284 and T295;
`mem-samples-round1-three-warm.log` beside the others, one sample every 10 s, 317 samples 15:43-16:36 UTC): over the 190
samples to 16:15, while all three builders were alive, anonymous memory median 1.1 GiB and peak 3.9 GiB, load median 16.0 and
peak 52.2, at most 22 compilers at once, no OOM kill, 15 s of memory stall; over the whole file the load median is 13.8 and
the anonymous median 1.0. A builder's first closing-checks run took 191 to 531 s and its final one 55 to 74 s. Against the
cold run above, warm trees roughly halved memory and load.

The build slot (451 T284, 2026-11-26; audited as `docs/process/audits/build-slot.md`). What coincides at those peaks was then read from
the same samples joined with the checks' `Phase` lines (`docs/process/MEASURED_MAX_BUILDERS/measurements/2026-11-26/builder-count/slot-coincide.py`): all
twelve of the highest memory samples and seven of the eight highest compiler counts fell where all three trees were in a
COVERAGE BUILD at once, the machine ran three compiling steps at once for 1,396 of the run's 2,602 s, and one tree's own closing
checks never ran two compiling cargo calls at once. So each cargo call of the checks that compiles (a coverage build, a test
build, a `cargo test`, clippy, a stage's `cargo run`; not `cargo fmt`) now holds one of `KARO_BUILD_SLOTS` machine-wide slots
(`rust/gate/crates/rustc/src/rustc/slot.rs`: a `flock` under `~/.cache/karo-build-slots/`, freed when its holder dies, no
daemon), a builder's checks and a landing's gate alike, and a wait is booked by `make task-time` as `waiting on a build slot`.
The count is 2, a GUESS: the third coinciding compile is the measured peak and added load, not throughput, on 22 cores. Chosen by
the building session under the GM's words above; not yet measured is whether it shortens three builders' closing checks, which
is the re-measurement this entry owes at three and four builders (falsifier: slot waits plus compile exceeding the unslotted
compile minutes, or closing checks at three builders no faster with it than at `KARO_BUILD_SLOTS=0`). Not covered: the wrapper's
own tool build and a hook suite's guard build, which were not at the peaks (at most 2.6 GiB and 13 compilers where no check's
phase ran).

The small lane (451 T347, 2026-11-26; the same audit). A test build the checks can tell compiles its crate alone - its
dependencies' files and their times unmoved since the same build last passed in that target directory - takes a lane of its
own, `KARO_BUILD_SLOTS_SMALL` wide (1, a GUESS: 0.19 to 1.42 GiB a build against the 1.6 GiB left beside two wide builds; 2 since
489 T57, 2026-12-18, on the GM's go-ahead, the audit's part 2), and
never a wide slot: with both wide slots held it waited 60 s before and 1 to 2 ms after
(`docs/process/COMPILER_PLACES_SHARED/measurements/2026-11-26/small-build-memory/lane-results.md`). Chosen by the building session; the day's `waiting on a
build slot` minutes with the lane live are not yet read.

The token pool (477 T700, 2026-12-17; the same audit, part 2). The GM asked why compilers were limited per builder when the total at
once is what is throttled: since 477 T628 each slot's cargo had a fixed -j, so a lone build took 3 of 22 cores. Every slot-taking
cargo now joins one machine-wide pool of `KARO_BUILD_TOKENS` (8) tokens through a jobserver fifo of its own, a lone build taking
all 8, `KARO_BUILD_TOKENS_RESERVED` (2) kept for the tier's and the lane gate's builds; the slots stay as the bound on calls.
Chosen by the building session under his words; its after-measurement is owed.

**What followed.** `docs/instructions/builder-brief.md`'s SIZING paragraph names the count; the frictions of running several
were fixed by 451 T245-T247 and T252-T257, with T271 (shared scratch and plan-review bundle directory) open. 451 T274 keeps the sampler as
tooling (the first run was a hand-started loop): every `make builder-tree` starts the repository's one sampler (its pid file in the git common directory) where none runs, and
`make sampler-report` gives a window's figures by the count of pool trees held (`docs/process/audits/memory-sampler.md`). The audit entry is
`docs/process/audits/parallel-builder-count.md`. **Falsifiers:** down to one - over the next 20 code tasks at two in warm trees, tasks
landed per wall hour at or under 1.71, or a later closing-checks run over 1.5x its one-builder median; up to three - a planned
run of six or more compile tasks at three landing more per wall hour than at two, pace per 10k output tokens within 15% of the
pace at two, and anonymous memory's peak at or under 7 GiB of the 10; three or four on non-compiling work - the next such
batch, sampled (451 T274), passing 7 GiB anonymous or landing no more per wall hour than two at once.

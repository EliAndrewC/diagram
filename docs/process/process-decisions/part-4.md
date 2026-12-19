# How we work, and why: the process decisions with their reasoning and numbers - part 4 of 10

Part 4 of [process-decisions.md](../process-decisions.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T32).

## Decided (continued)

### Two code builders at once, in reused worktrees; three or four only for work that compiles nothing (decided 2026-11-26)

**Question.** How many builders run at once, each in its own worktree, landings still one at a time through main (the talk's
items 1-5 and 7)?

**Decided, and to be re-measured** - two code builders at once is what was measured to shorten total time, in worktrees
that are REUSED so their build caches are warm. The reuse is now the tooling's (451 T285): `make builder-tree` hands a builder a tree of the standing pool (`/diagram/.worktrees/b<N>` since 463's cutover; the session clone's, history), `make land` frees it with its cache in place, and a guard refuses a hand-made worktree and the removal of a pool tree or its cache. Two is NOT a memory cap (three fit; below) and not the conclusion: the GM,
2026-11-26, asking whether synchronization would serve better than limiting builders in advance (`specs/451-time-retro-and-efficiency/request.md`, "2026-11-26: a build slot instead of a builder cap (451 T284)") - so the count is re-measured at three and four once the warm pool (451 T285) and the build slot (451 T284) are in,
and the number recorded then is the largest that still shortens total time. Both halves of the
pre-approval's condition are measured: total time (below) and peak memory under a margin (the memory paragraph below). Three or four
at once only for batches that compile nothing (comment and doc edits, page work) is the arrangement beside it. The session
first recorded that second rule as outside the pre-approval; the GM, 2026-11-26, `docs/gm-rulings.md`, "The parallel builders the measurements support are pre-approved (2026-11-26)". So the
arrangement is covered too, as far as the measurements support it - and for three or four they support it only weakly: on
2026-11-26 the comment batches ran three and four at once for 52 wall minutes with nothing failing and 2.44 tasks landed per
wall hour (three and four together, against 2.02 at two), on work not comparable to code tasks, with memory unsampled. It
stands on that, with its own falsifier below. Items 2-5 and 7 (a landing,
a claims round, a page session or a plan review beside the next build) were run this way through the night and are covered
by the same default; none has a measurement of its own. The GM, 2026-11-25, `docs/gm-rulings.md`, "The builders' report has a fixed format (2026-11-25)" (items 1-5 and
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
guard's event log: `python3 docs/records/measurements/2026-11-26/builder-count/m1-concurrency.py -v` (the table and caveats:
`m1-results.md` beside it). Under load at two: hook suites 1.67x, rust lint 2.3x, rust test and coverage runs 1.27x; a
builder worktree's first closing-checks run 142 s against 62 s (one builder) and 76 s (two) for a later run. Caveats: small
groups; tasks differ in size; the one-builder baseline is 8 landings; both code builders at three ran a different model from
every builder at one; one builder alone in a fresh tree against one in a warm tree (the control that separates cold cache from
contention) was not run.

Memory, measured 2026-11-26 12:39-13:19 UTC with two code builders compiling and testing the guard crate (451 T268 and
T272) and a landing's gate beside them for part of it, sampled every 10 s from the container's cgroup (236 samples,
`docs/records/measurements/2026-11-26/builder-count/mem-samples-two-builders.log`): anonymous memory median 1.9 GiB, 95th percentile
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
the same samples joined with the checks' `Phase` lines (`docs/records/measurements/2026-11-26/builder-count/slot-coincide.py`): all
twelve of the highest memory samples and seven of the eight highest compiler counts fell where all three trees were in a
COVERAGE BUILD at once, the machine ran three compiling steps at once for 1,396 of the run's 2,602 s, and one tree's own closing
checks never ran two compiling cargo calls at once. So each cargo call of the checks that compiles (a coverage build, a test
build, a `cargo test`, clippy, a stage's `cargo run`; not `cargo fmt`) now holds one of `L7R_BUILD_SLOTS` machine-wide slots
(`rust/gate/crates/rustc/src/rustc/slot.rs`: a `flock` under `~/.cache/l7r-build-slots/`, freed when its holder dies, no
daemon), a builder's checks and a landing's gate alike, and a wait is booked by `make task-time` as `waiting on a build slot`.
The count is 2, a GUESS: the third coinciding compile is the measured peak and added load, not throughput, on 22 cores. Chosen by
the building session under the GM's words above; not yet measured is whether it shortens three builders' closing checks, which
is the re-measurement this entry owes at three and four builders (falsifier: slot waits plus compile exceeding the unslotted
compile minutes, or closing checks at three builders no faster with it than at `L7R_BUILD_SLOTS=0`). Not covered: the wrapper's
own tool build and a hook suite's guard build, which were not at the peaks (at most 2.6 GiB and 13 compilers where no check's
phase ran).

The small lane (451 T347, 2026-11-26; the same audit). A test build the checks can tell compiles its crate alone - its
dependencies' files and their times unmoved since the same build last passed in that target directory - takes a lane of its
own, `L7R_BUILD_SLOTS_SMALL` wide (1, a GUESS: 0.19 to 1.42 GiB a build against the 1.6 GiB left beside two wide builds; 2 since
489 T57, 2026-12-18, on the GM's go-ahead, the audit's part 2), and
never a wide slot: with both wide slots held it waited 60 s before and 1 to 2 ms after
(`docs/records/measurements/2026-11-26/small-build-memory/lane-results.md`). Chosen by the building session; the day's `waiting on a
build slot` minutes with the lane live are not yet read.

The token pool (477 T700, 2026-12-17; the same audit, part 2). The GM asked why compilers were limited per builder when the total at
once is what is throttled: since 477 T628 each slot's cargo had a fixed -j, so a lone build took 3 of 22 cores. Every slot-taking
cargo now joins one machine-wide pool of `L7R_BUILD_TOKENS` (8) tokens through a jobserver fifo of its own, a lone build taking
all 8, `L7R_BUILD_TOKENS_RESERVED` (2) kept for the tier's and the lane gate's builds; the slots stay as the bound on calls.
Chosen by the building session under his words; its after-measurement is owed.

**What followed.** `scripts/container/builder-brief.md`'s SIZING paragraph names the count; the frictions of running several
were fixed by 451 T245-T247 and T252-T257, with T271 (shared scratch and plan-review bundle directory) open. 451 T274 keeps the sampler as
tooling (the first run was a hand-started loop): every `make builder-tree` starts the repository's one sampler (its pid file in the git common directory) where none runs, and
`make sampler-report` gives a window's figures by the count of pool trees held (`docs/process/audits/memory-sampler.md`). The audit entry is
`docs/process/audits/parallel-builder-count.md`. **Falsifiers:** down to one - over the next 20 code tasks at two in warm trees, tasks
landed per wall hour at or under 1.71, or a later closing-checks run over 1.5x its one-builder median; up to three - a planned
run of six or more compile tasks at three landing more per wall hour than at two, pace per 10k output tokens within 15% of the
pace at two, and anonymous memory's peak at or under 7 GiB of the 10; three or four on non-compiling work - the next such
batch, sampled (451 T274), passing 7 GiB anonymous or landing no more per wall hour than two at once.

### A free pool tree is not left idle: the builders' queue is a file code reads, and a Stop over a free tree and a READY task is refused (decided 2026-11-27)

**Question.** The session kept three builders rolling by hand, a freed tree handed straight to the next task from a prose
queue (`queue.md`). Should the tooling keep the pool full, and how, when a Stop-time nudge of exactly this kind was retired
four days earlier (451 T183)?

**Decided** - built as 451 T313 with T395 and the first half of T297 (audited as `docs/process/audits/pool-idle-queue.md`). The GM,
2026-11-26, `specs/451-time-retro-and-efficiency/request.md`, "2026-11-26: the tooling keeps the builder pool full (451 T313)". The queue is `specs/<feature>/queue.txt`, one dispatch a line, each
state computed and never typed (`rust/guard/shared/queue/src/builder_queue.rs`); `make queue` lists it, `make builder-next` and
`make builder-done`'s first step name the next READY entry (the scheduling policy's pick, `docs/settings/builder-policy.txt`, 461 T82, FR-011: a `SCHED_OK: <the pick's name> <ground>` line passes it over, and `make builder-brief` refuses a departure from it) whose crates and files overlap no task holding a tree, with its
`make builder-brief` command; and the coordinating session's Stop is refused while a pool tree stands free, fewer than
`L7R_BUILDERS` trees are held and such an entry exists (`rust/guard/session/src/guards/pool_idle_hooks.rs`), its escape a line of the
final message that starts `POOL_IDLE_OK: <reason>`.

**Measurement** (2026-11-27, read-only over the session's transcript and the 451 event log;
`docs/records/measurements/2026-11-27/tree-idle/results.md`, `tree-idle.py` the method): from 2026-11-26T17:00Z to 2026-11-27T01:00Z
the three warm pool trees stood idle 336 of 1,440 tree-minutes (23%) with the queue never short - 170 with the session in
its own turn, 105 with a landing running, 46 with the session stopped, its turn ended. This is the BEFORE figure only: the
mechanism is not measured running, and the same table over a like window is 451 T401's.

**This reverses a retirement, and why the later words govern.** 451 T88's rolling-dispatch Stop block ("a builder slot is
free") was retired by 451 T183 (D10) on the GM's 2026-11-23 question whether such hooks were the right approach against a
check that does nothing and adds nothing to the context while the session is active (`specs/451-time-retro-and-efficiency/request.md`, "2026-11-23, Stop hooks that keep the session busy, and a timer in their place"), after 23 of the session's turns since 14:42
that day were spent only answering such blocks. The GM's words on T313 are three days later and ask for the enforcement by
name. What is different this time: T88's block read the transcript and fired whenever a slot was free and a task was open,
which under a ruling that held new work was every Stop; this one fires only where a tree is free AND the written queue holds
an entry that is READY (waiting on no task, no carry and not on the GM - a held queue is written `waits=GM`, once, in the
file) AND that entry overlaps nothing in flight, and it names the one command that ends the block. Where the session means
the tree to stay free it says so in one line, recorded.

**Deliberately thin.** The GM is weighing whether the primary session becomes a pure orchestrator. The guard therefore holds
no state and reads nothing of its own: all it judges is one function of the queue module, which the gate's commands read too,
so where the coordination moves the rule moves with the queue.

**The count.** `L7R_BUILDERS` defaults to 3, the three warm trees the session ran on 2026-11-26 - a GUESS knob, not a ruling
on "Two code builders at once" above, which stands as decided and "to be re-measured" at three and four. The guard keeps
whatever count is set; it settles none.

**Accepted limitations**, chosen by T313's builders (the audit entry has each with its cost): an entry is told built by the
`make builder-done` line that NAMES it (`ENTRY=` from `make builder-next`, logged by `make builder-brief`), a done line naming
none counted as before - T416's misfires, built here after the plan review's first round; the next entry is an open performance
task's first (FR-013), then the queue's order; a carry finished by hand
reads as waiting until the next `make builder-done`; a held tree whose task the queue does not list is named and holds
nothing back. Unbuilt of T313's line: the second tier's gate proposed at trial 458's threshold (451 T415), and the overlap
named at a handout made by hand (451 T408).

**Falsifiers** (GUESS knobs, both; either reopens it): the tree-idle table over a like window still showing the three warm
trees idle more than 15%; or `POOL_IDLE_OK` written on more than 1 in 5 of the coordinating session's Stops of a day
(`make guard-log GUARD=pool-idle` against the day's Stops) - the sign that the block is being answered and not acted on,
which is what retired T88's. A decision that the primary session only orchestrates reopens where the rule lives, not the queue.

### make task-time's lane booking reads its tagged lines once (adopted 2026-12-02, 472 T26)

472 T10's callgrind profile of `make task-time` put 14.2 G of its 50.5 G instructions in one collect: `book::lane::book` scanned
every line of the read-back for each lane run, twice a report (366 calls, 52.5 M SipHash lookups). Indexing the tagged lines by
their tag once (`rust/gate/crates/measure_time/src/measure/task_time/book/lane.rs`) cut the whole run from 52,352,442,951 to
38,061,343,508 instructions (-27.3%), `hash_one` from 12.20 G to 2.51 G and `gathered::booked` from 23.35 G to 8.94 G, with
`lane::book` gone from the top 40 (`make callgrind CMD="measure task-time --root . --since 2026-11-27T02:00Z --until
2026-11-27T05:00Z --back 6h"`, REF 20d3dbf69d then the change, back to back, 2026-12-02;
docs/records/measurements/2026-12-02/callgrind-472-t26-task-time/). The two reports differ only in the pool's settled builder count (4,
then 5), a live setting another session changed between the runs. The other levers T26's line named - a cheaper hasher (FxHash) on
the events' maps - were not taken: with this scan gone, `hash_one` is 6.6% of the run, and the largest share left is the
transcripts' reading (`read_subagents`, 10.97 G in the change's own profile,
`docs/records/measurements/2026-12-02/callgrind-472-t26-task-time/4270dd7143/inclusive.txt`). Reopens if a later profile shows the hashing back above a fifth of the run.

### make task-time's batch listings and pool holds are read once (adopted 2026-12-02, 472 T29)

472 T26's profile of `make task-time` put 3.74 G of its 38.06 G instructions in `book::tier::Batch::listed`, called from
`Ix::tiered` for every run and agent over every batch's tasks, and 2.90 G in `held::retask`, which scanned every pool hold, with a
`format!` per hold of the line's tree, for each `Phase` line. Indexing the batches' listings by (feature number, task) once
(`tier::listings`, kept on `Ix`) and the holds by tree once (`rust/gate/crates/measure_time/src/measure/task_time/held.rs`) cut the
whole run from 38,218,154,101 to 32,536,909,175 instructions (-14.9%): `Ix::tiered` from 3.92 G to 0.13 G inclusive, `retask`
from 2.95 G to 1.04 G, the listings' build 2.3 M; the two reports are byte-identical (output sha256 21985e537d...)
(`make callgrind CMD="measure task-time --root . --since 2026-11-27T02:00Z --until 2026-11-27T05:00Z --back 6h"`, REF 66981284ad
then the change as an unreferenced commit object db1ef7eb18, back to back, JOBS=2, 2026-12-02;
docs/records/measurements/2026-12-02/callgrind-472-t29-task-time/). `Batch::listed` stays for its other callers (`top.rs`,
`progress.rs`), each a scan per landed task, not per run. Reopens if a later profile shows `retask` (now mostly its per-line
`clone` and `t0` reads) above a tenth of the run.

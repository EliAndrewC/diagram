# How we work, and why: the process decisions with their reasoning and numbers - part 11 of 11

Part 11 of [process-decisions.md](../process-decisions.md), which lists every part; the end of part 4's "Decided (continued)", moved here whole when part 4 neared the 20,000-byte bar (500 T10), and read after part 4.

## Decided (continued)

### A free pool tree is not left idle: the builders' queue is a file code reads, and a Stop over a free tree and a READY task is refused (decided 2026-11-27)

**Question.** The session kept three builders rolling by hand, a freed tree handed straight to the next task from a prose
queue (`queue.md`). Should the tooling keep the pool full, and how, when a Stop-time nudge of exactly this kind was retired
four days earlier (451 T183)?

**Decided** - built as 451 T313 with T395 and the first half of T297 (audited as `docs/process/audits/pool-idle-queue.md`). The GM,
2026-11-26, `F451/request.md`, "2026-11-26: the tooling keeps the builder pool full (451 T313)". The queue was `specs/open/features/<feature>/queue.txt` (until S1872, 2026-12-26: the open tasks are ranked themselves), one dispatch a line, each
state computed and never typed (`rust/guard/shared/queue/src/builder_queue.rs`); `make queue` lists it, `make builder-next` and
`make builder-done`'s first step name the next READY entry (the scheduling policy's pick, `docs/settings/builder-policy.txt`, 461 T82, FR-011: a `SCHED_OK: <the pick's name> <ground>` line passes it over, and `make builder-brief` refuses a departure from it) whose crates and files overlap no task holding a tree, with its
`make builder-brief` command; and the coordinating session's Stop is refused while a pool tree stands free, fewer than
`L7R_BUILDERS` trees are held and such an entry exists (`rust/guard/builders/src/guards/pool_idle_hooks.rs`), its escape a line of the
final message that starts `POOL_IDLE_OK: <reason>`.

**Measurement** (2026-11-27, read-only over the session's transcript and the 451 event log;
`docs/records/measurements/2026-11-27/tree-idle/results.md`, `tree-idle.py` the method): from 2026-11-26T17:00Z to 2026-11-27T01:00Z
the three warm pool trees stood idle 336 of 1,440 tree-minutes (23%) with the queue never short - 170 with the session in
its own turn, 105 with a landing running, 46 with the session stopped, its turn ended. This is the BEFORE figure only: the
mechanism is not measured running, and the same table over a like window is 451 T401's.

**This reverses a retirement, and why the later words govern.** 451 T88's rolling-dispatch Stop block ("a builder slot is
free") was retired by 451 T183 (D10) on the GM's 2026-11-23 question whether such hooks were the right approach against a
check that does nothing and adds nothing to the context while the session is active (`F451/request.md`, "2026-11-23, Stop hooks that keep the session busy, and a timer in their place"), after 23 of the session's turns since 14:42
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
`make builder-done` line that NAMES it (`ENTRY=` from `make builder-next`, logged by `make builder-brief`; the option went with S1893, 2026-12-26, no queue file being read since S1872), a done line naming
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
(`tier::listings`, kept on `Ix`) and the holds by tree once (`rust/gate/crates/measure_where/src/measure/shared/held.rs`) cut the
whole run from 38,218,154,101 to 32,536,909,175 instructions (-14.9%): `Ix::tiered` from 3.92 G to 0.13 G inclusive, `retask`
from 2.95 G to 1.04 G, the listings' build 2.3 M; the two reports are byte-identical (output sha256 21985e537d...)
(`make callgrind CMD="measure task-time --root . --since 2026-11-27T02:00Z --until 2026-11-27T05:00Z --back 6h"`, REF 66981284ad
then the change as an unreferenced commit object db1ef7eb18, back to back, JOBS=2, 2026-12-02;
docs/records/measurements/2026-12-02/callgrind-472-t29-task-time/). `Batch::listed` stays for its other callers (`top.rs`,
`progress.rs`), each a scan per landed task, not per run. Reopens if a later profile shows `retask` (now mostly its per-line
`clone` and `t0` reads) above a tenth of the run.

### A builder's plan is reviewed while it builds, not after (decided by the GM, 2026-12-23, RN-243)

**Question.** The review of a builder's plan section came after the work and its checks: of 67 dispatched in the 24 h to 2026-12-23
16:00Z, 61 came after a `make builder-checks` of the tree and 6 had one beside them, and in the 29 followed whole the builder sat in
the wait for 75% of the span, a median of 1.0 min each (from the transcripts and the Phase lines; a session's scripts, not kept).
**Decided** - the GM (`F516/request.md`, "2026-12-23: the plan review beside the work"): the section
is written and sent first and the work goes on beside its review (`docs/instructions/builder/fix.md`, THE PLAN IS REVIEWED WHILE YOU
BUILD; the closing half's file likewise). Nothing stood against it: the reviewer reads the section and never the code, so code
written meanwhile reopens nothing; only a decision changed in the section owes that block another review. The review stays in the
builder when validation is on again: 13% of 631 passes were BLOCKED, three quarters of those followed changing source or filing a
task (`docs/process/PLAN_REVIEWED_BEFORE_TICK/measurements/2026-12-18/489-t82-task-reviews/results.md`).
**Reopens** if second reviews of a changed section cost more than the early verdicts save: 516 T28 compares both.

### Every task is a file of its own, and general improvements are standalone tasks (decided by the GM, 2026-12-19, F498)

**Question.** General improvements were filed in features with no end of their own, each with a spec, a task cap and successors, and every
task was a line of its feature's shared `tasks.md`. One file a task was declined on 2026-11-26 ([part-1.md](part-1.md), "Declined so far")
as a matter of layout and not of conflicts. Should the layout change?
**Decided** - the GM (`F498/request.md`, "2026-12-19: one backlog for general improvements, a file a task" and "2026-12-19: a feature's
task is a file of its own too"): each task is one file, a standalone one's and a feature's, named by its id alone, so that "there's no
overhead and it doesn't matter how large the backlog gets". General improvements are `standalone tasks`, his name for them. `specs/` is split
into `open/` and `closed/`; closing moves the file, so features and tasks are referred to by id and never by path. A filing that only adds
files goes onto `develop` at once; any other change of a feature goes through `staging`.
**Numbers** (2026-12-19, counted on the coordinator's tree, copied from the proposal in `F498/request.md`): 413 features, 39 of them open;
308 to 311 open tasks to move; about 18,500 mentions of a feature's path outside `specs/`, 10,817 of them in `docs/records`, and 13,145
inside; about 170 Rust files that look spec folders up, and 189 that name `tasks.md`, tests apart.
**Weighed**: the title in the file's name, refused by the GM since a changed title would break every reference; `ticket` as the name, refused
since it could mean a feature or a task; subfolders in `closed/standalone-tasks/`, not made, since he was not worried about its size.
**Followed**: the rules a session and a builder follow are in `docs/process/feature-work/part-1.md`, "A standalone task or a feature". The
one move of `specs/` is F498.T13; until it runs, tasks filed as lines are still worked as lines.
**The day of the move** (F498.T20, 2026-12-25; its steps and the figures are in T20's plan section): `make specs-move QUIET=1` says whether it
may begin, `PUT=1` puts its commit onto `staging` and `develop` at once and refuses at any other time, and `UNDO=1` takes the folders back
with every task left as it stands, until F498.T14 takes the reading of the old layout out. Builders are not waited for: work begun in the
old layout is turned as it lands.
**Reopens** if builders come to run on several machines, since ids are given under one clone's lock; if others join the
project; or if filings still meet conflicts often once each only adds a file.

### The time after a failed promotion is measured, and two fixes are filed from it (525 T06, measured by its builder, 2026-12-25)

**Decided**: of the causes that take 5% or more of the time from a failed test to the next promotion, two get a task (F525.T07, asking
`staging`'s tip; F525.T08, reading a run's red lines), two are F525.T05's already, and the largest, the next batch's own run, gets none.
**Why**: `docs/records/measurements/2026-12-25/525-t06-after-a-failure/results.md`: 66 failures of 521 batches, 1,365 minutes, every minute placed.
**Weighed**: letting unrelated changes pass a change that waits for a repair, which was 19.2 of the 23.8 minutes of the gap the GM named. Such waits
are 1.7% of the whole, so it is left, and `DEPENDENT_WAITS_FOR_REPAIR.nothing_passes_it` stands.
**Reopens** if such waits pass 5% of that time.

### A failed run's red lines are read from the logs written since it began (525 T08, measured by its builder, 2026-12-26)

**Decided**: after a failed run of promotion's, the event logs not written since the run began are not opened, and a line that ended before it
is not parsed (`rust/gate/crates/lane_tier/src/snapshot/red/red_lines.rs`).
**Why**: `docs/records/measurements/2026-12-26/525-t08-red-lines-read/results.md`: 0.5 to 3.5 s where every log read whole took 16.2 to 33.9, and the same lines for all 110 failed runs since 2026-12-21. The runner
reads them once for each failure and again for each red part.
**Weighed**: reading a log from its end and stopping at older lines, turned down because late lines stand out of order.
**Reopens** if a red line that a log holds was not read, or if a run's end to its `attribute` row is a median over 5 seconds (GUESS) once 20 more
runs have failed. It is looked at then, or on 2027-01-26.

### Promotion starts no builder in its own step (525 T09, measured by its builder, 2026-12-26)

**Decided**: a repair promotion files is written on the lane's log at once, and its builder is briefed by a thread beside promotion's step
(`rust/gate/crates/lane_dispatch/src/dispatch/builder/tier.rs`). The search for the repairs of ejected changes asks for each once a reading.
**Why**: `docs/records/measurements/2026-12-26/525-t09-repair-beside/results.md`: 39 repairs held promotion 44.4 minutes in 4.5 days, a median 35 s and once 619; the search took
219 s on check-3923's logs and takes 3.1 s, with the same answers.
**Weighed**: a process of its own for each brief, turned down because its line would be lost with the runner; the thread that briefs the
pool's builders, turned down because a repair would wait behind their briefs.
**Followed**: a repair the thread has started no builder for in 15 minutes wakes the session (`COORDINATOR_KEPT_AWAKE.unheld_repair_said`).
**Reopens** if that wakes the session at all, or if a repair's filing to its owed line is a median over 2 seconds (GUESS) once 20 more are filed.
It is looked at then, or on 2027-01-26.

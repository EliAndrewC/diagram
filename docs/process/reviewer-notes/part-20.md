# Process reviewer notes, part 20 (the GM's notes of 2026-12-23 on, RN-241 on)

<!-- item: RN-241 -->
The GM's words: `specs/511-lane-builder-followups-10/request.md`, "2026-12-23: throughput is the goal, not fewer stalls (RN-241)", from "Minimizing stalls isn't the goal".

Slots, launch bars and limits are judged by throughput, the work finished in an hour before and after, never by stalls, waits or memory alone.
A stall is a cost only through the work it delays; a machine with no stalls may be one with too little to do. What a session measured first on 2026-12-23 was the stall by memory in use, and on it alone it lowered the bar at which builders start from 7.5 to 6.5 GiB and proposed fewer documentation builders; the GM stopped the second. A change that takes work away needs the figures of what was finished on both sides: tasks landed, research pages filed, builder and session turns an hour, at like kinds of work, with what else changed in the time named. Work lost to a kill at the memory cap counts against the higher setting.
Raising the count is done the same way: not before the fixes expected to carry it are live, then by small steps, each with its measurement.
The reviewer's look: every process decision that sets a count, a cap or a bar - what was measured when it was set, whether throughput was, and which of them were tightened on a proxy and never loosened.

<!-- item: RN-242 -->
The GM's words: `specs/516-lane-builder-followups-11/request.md`, "2026-12-23: a step added to every builder for a fault seen once; the checklist it must pass (RN-242)", from "A thing which keeps happening with our builders".

The pattern: a real fault is seen, a step is added to every builder or hand-in so that it cannot recur, and the step's cost, paid every time, is never weighed against the fault's. RN-210 (coverage) and RN-213 (a check moved earlier because validation found the fault) are earlier cases; both notes stood uncovered, so no check asked their questions when the next steps were added.
The case measured on 2026-12-23: 501 T91 (2026-12-22) made hand-ins wait in a line, to cure lost swaps. Its audit entry gave its cost as "three flock processes and one more commit a hand-in" and named no waiting; over the 24 h to 10 AM ET the waits in that line summed to about 55 hours (`base:turn` Phase lines of `l7r-events/`), and all of `make builder-done` to about 140 hours. 495 T16 (2026-12-19) had each hand-in that touches the checks' linked crates build its own checks program: 58 min over three hours of the same morning.
For the reviewer: who weighed each step a builder pays for, on what figures, and whether its real cost was read afterward; whether the steps that stand were each asked if promotion or validation could do them once for all; and whether an author's own statement of a step's cost was ever checked by another.

<!-- item: RN-243 -->
The GM's words: `specs/516-lane-builder-followups-11/request.md`, "2026-12-23: are plan reviews in builders worth it, and blocking against parallel time in every report and checklist (RN-243)", from "this is not the first time this has come up".

RN-036 (2026-11-28) said it first: minutes a task waits on and minutes that run beside it are not one sum. `make task-time` splits them. On 2026-12-23 an audit of every builder step gave one figure a step, waits and overlaps in it, and on it the session told the GM that plan reviews cost 10 to 14 hours a day and proposed moving them out of builders.
What the logs then said: of 67 reviews dispatched in 24 h, 61 came after the builder's checks had run once and 6 had a check beside them. In the 29 that could be followed whole the builder sat in the wait for about 75% of the span, a median of 1.0 min each. So this review's time DOES block, and it is small; most of the hours were `make decide` and `make plan-delta`, whose 632 calls took half a minute and more each, 10.4 hours in all.
For the reviewer: every report, audit and checklist that states a cost in minutes says of each figure whether the work waits on it (blocking), it runs beside the work (parallel), or that was not measured, and never adds the kinds; a step proposed for a cut on its time shows the time is blocking; a parallel step is judged on its memory, its processor time, its tokens and what it catches. Which reports, checklists and past decisions fail this, and why a note that had stood since November did not stop it. And which steps are believed to run beside the work and do not: the GM thought the build began while the plan was reviewed.

<!-- item: RN-244 -->
The GM's words: `specs/516-lane-builder-followups-11/request.md`, "2026-12-23: replaying the changes a bug slipped through, to try a review's prompts (RN-244)", from "an open question that we should hand off to the process reviewer".

**Not now, by his word**: the session is in the middle of other work, and the project is not yet in the state for it (the last point below). The plan review keeps its present job: it compares a plan with what was asked, and is told not to judge whether the plan is good.
**The question.** Of the bugs and follow-up tasks found later, how many would a plan review have caught that asked, before the work, whether these are all the places to change and which edge cases or neighboring code need something too?
**The trial he describes**, a standing part of how the reviewer weighs a change to any adversarial review's prompt or checklist:
1. From git history, take changes a bug slipped through (code changed in some places and not others, an edge case not considered): a sample of five, twenty, or three from each of several kinds.
2. Set a tree at the point where the builder was working, the circumstances as they were.
3. Run each version of the reviewer there three times, each in its own copy.
4. Compare what share each version catches, its time and its tokens; take up the prompts that find the most for their cost.
5. After the change is made, watch whether the ratio of new bugs to tasks closed falls (RN-240).
**His caution on age.** A case from before the process decisions' rewrite is finished may not answer to the same prompts: the documented rules and their references through the code are meant to carry the knowledge of what else must change. A prompt that works under one regime may not under the other, so cases are drawn from after the rewrite.
**It extends RN-041** (past failures as test cases, and its caution about fitting a process to the named cases).
**The session's additions, not his words**: a worktree shares the repository's objects, so a reviewer in one could read the later fix, and a clone cut at that commit cannot; changes with no known bug belong in the sample too, or a prompt that raises an alarm at everything scores best; and some cases are kept back from the prompts' design, to judge them by.

<!-- item: RN-245 -->
The GM's words: `specs/516-lane-builder-followups-11/request.md`, "2026-12-23: small fixes must be quick enough to make, and small representative tasks test that (RN-245)", from "fixes that are small and should be easy".

What he answered: the session had listed fourteen tasks to withdraw, twelve of them real faults that an audit had ruled "not worth doing" because a fix costs a builder's time.
**His ruling.** Skipping small fixes because any fix is so costly is a sign that the process is broken, and leaving them is not the cure. The twelve are recorded whole in [small-fixes.md](small-fixes.md) and **all must be fixed**, in a way that shows such fixes need not be avoided. The two others are closed for good: 502 T89 (already fixed) and 499 T02 (its need did not appear when measured).
**The target he names for a one-word fix.** The builder is done in about ten seconds, under a minute at the very most, and that already seems excessive to him; the fix is then queued and promoted with the rest, cheap in tokens, CPU and everything else.
**Small representative tasks as a standing test of the system**, a core job of the reviewer: change a word in a help message, update a label in a report, and the like. Where one takes long or is costly in time, turns, tokens, RAM, CPU or disk writes, something in the procedures is broken, and the reviewer has it fixed.
**It extends RN-042 to RN-044** (twenty minutes as the floor of a tiny change is unacceptable).
**The session's reading, not his words**: 511 T57 (one word in a usage line) and 511 T51 (a label) are the plainest of the twelve for a first test. 511 T44 is not: the obvious fix would refuse good programs. An audit's "not worth doing" is itself a reading of the process's cost, and is counted as one.
**He had said it before**, the same day (04:56Z), when the session proposed that faults it finds go on a notes list and not become tasks: "Faults you find should definitely become tasks. Your proposal goes way too far in the other direction and basically requires us to not fix known bugs, even if they are critical things that would stop us from moving forward." The session proposed nearly the same again hours later, a list of faults "noticed" and not queued; it stands withdrawn.
**The three-week figure** (RN-068), a count of all kinds together and so no verdict (RN-246): tooling tasks filed per closed 0.82 on 2026-12-02 (seven hours), 1.45 in the week to 12-16, 1.74 in the week to 12-23 (1,149 filed, 659 closed). It says nothing of brittleness (RN-240). The 0.7 bar is the note's reading of his words, not a number he gave.

<!-- item: RN-246 -->
The GM's words: `specs/516-lane-builder-followups-11/request.md`, "2026-12-23: filed against closed is not the measure; follow-up work per task worked is (RN-246)", from "I also need to remind you, not for the first time, that it is not inherently a problem if we are filing more tasks than we are".

He had said it before (RN-240), and the session still reported the plain count of tasks filed per closed (1.74) to him as a bad sign: the sense of it was in a note and in no tool's output, so the next reader of the number made the same mistake.
**Not a problem in itself**: more tasks filed than closed. It can be a sign of health, a large undertaking broken into the tasks it needs. By that count the code-comment work, which finds faults months old, would look an abject failure, and it is not.
**The problem**: follow-up work made by the work itself. For every ten tasks worked, how many more had to be filed to make those ten do what they were meant to: a bug one brought in, an edge case it missed, a part left undone. One in ten is very good, and the effort to go under it is probably out of proportion. Nearly as many as the tasks worked is the trouble; more than one for each and the project cannot recover.
**The kinds to be told apart wherever tasks are counted**: new work decided on; a long-standing fault found (by an audit, a reader); a fault that a recent task brought in; a task found left half-finished. The last two alone are follow-up work, and each names the task it follows.
**Where it must stand, by his word**: in the checklists, in the tooling, and in the way tasks opened and closed are tracked. No report gives filed per closed as a verdict; one that gives the count gives the kinds beside it.
**It corrects RN-068's reading** (part 11: 0.7 filed per closed "the extremely bad sign"), which counts every kind alike. His words there, "nearly as many tasks as we're closing", are to be read by this note.
**To start from**: `make task-add` takes a task's kind, `REGRESSES=` and `FOLD_INTO=`; `make pre-review-figures` counts a landed change's follow-ups by kind. Tasks before today carry no origin, so git gives it afterwards, as RN-240 says.

<!-- item: RN-247 -->
The GM's words: `specs/511-lane-builder-followups-10/request.md`, "2026-12-23: the scheduler starts builders as part of promotion, not validation (RN-247)", from "Now, as for the automated scheduler doing its starting".

The scheduler that starts the next builder belongs to the runner that always runs. It had been written into validation's runner, so with validation held off for a day it started nobody, and a session's private script did its work unseen.
**The reviewer's look**: every standing duty that lives inside a part which can be switched off (restarts, watches, starts, cleanups) - what does it when that part is off, and does anything say so.

<!-- item: RN-248 -->
The GM's words: `specs/516-lane-builder-followups-11/request.md`, "2026-12-23: small, easy fixes are expedited, by size and never by what they affect; whether that becomes a documented procedure (RN-248)", from "But if you're just saying".

**What decides whether a fix is expedited is its size**: the lines of code and the testing it needs. What it affects decides only how closely the next promotion is watched. "A small tweak with a big impact" is a reason to expedite; dozens of tests to rewrite is a builder's work.
**The aim comes first**: builders so efficient that expediting has no use. Every expedited fix is therefore also evidence: what in the builder's route would have made it slow, set beside RN-245's question whether a small fix is quick enough to make.
**To be weighed**: whether an expedited route should still stand as a documented procedure, for the day the ordinary route itself is what is broken. If it should: who may call it, the size bar, what may be left out, and how a mended fault is recorded.
**What it was on 2026-12-23**, to weigh it by: no plan review and no hand-in line; the change written by the coordinating session or a fresh agent; only the tests that cover it; filed on staging, promoted like any other. Its own costs: tests of three changes shared one tree and one compile directory and waited on each other; one agent stopped at its context cap; the coordinating session ran suites one after another, one of which left two builds running that held half the ordinary compile places for twenty minutes.
**The figures it needs**: for each fix expedited that day, the minutes from the decision to staging and to develop, and the faults found in it afterwards, beside builders' tasks of like size.

<!-- item: RN-249 -->
The GM's words: `specs/519-lane-builder-followups-12/request.md`, "2026-12-23: the size of a task's change stands beside its time (RN-249)", from "I suppose number of lines of code modified".

A task's minutes, turns and tokens are read beside the size of its change: test and non-test lines, test and non-test files, and crates. A two-hour task of ten lines and one of a thousand are different findings.
**What stood on 2026-12-23**: `make task-time` printed lines added and removed (test, non-test, prose) for a landed task (`rust/gate/crates/measure_time/src/measure/task_time/sized.rs`), and no files or crates. That code prints them raw, with no ratio, so that size is never aimed at.
**The reviewer's look**: whether every timing report states size; which tasks took far longer than others of their size, and why; whether hand fixes (RN-248) and builders' tasks are compared at like size; whether size is ever used as a target, which would spoil it.

<!-- item: RN-250 -->
The GM's words: `specs/519-lane-builder-followups-12/request.md`, "2026-12-23: how often a builder asks for a compile, beside how many compiler runs that made (RN-250)", from "So, like, let's take a look at 516 task 19.".

A builder's compiles are two numbers: how often it asked ("compile everything that is not compiled"), and how many compiler runs those requests made. Beside them stand the crates rebuilt and the crates its change called for. Many requests are the builder's way of working; many runs a request are our tooling's.
**What stood on 2026-12-23**: 516 T19 asked 5 times and that made 32 runs; 516 T03 5 and 28, of which 21 came from one request. Each run waited for a compiler place again. No tool of ours printed either count beside the task, or crates against crates expected; the table was put together by hand.
**The reviewer's look**: whether the standing table gives both numbers; which tasks ask far more often than others of their size, and why; whether runs a request is falling toward one; whether crates rebuilt stay near those expected, which is what splitting the crates was for.

<!-- item: RN-251 -->
The GM's words: `specs/519-lane-builder-followups-12/request.md`, "2026-12-23: a crate is split by who uses its parts, not by its lines (RN-251)", from "So crate zero is currently used by crates one through 20.".

A crate is worth splitting where its parts have different users: halves used by separate crates, or a few items only a few crates use. That holds even for a small crate. Where the same crates use everything in it, a split saves little, and its size in lines is no reason for one.
**What stood on 2026-12-23**: 519 T23 looked at three crates (`base`, `lane`, `queue`), mostly by whole module, and found little to gain. Who uses which item had not been asked of the other crates.
**The reviewer's look**: whether a proposed split names the separate groups of users, or only a line count; whether edits fall in the part some crates do not use, without which nothing is saved; whether a crate in the middle still ties the groups together; whether builds after a split got shorter as predicted.

<!-- item: RN-252 -->
The GM's words: `specs/519-lane-builder-followups-12/request.md`, "2026-12-23: more builders than compiler places, so that waiting for one costs little (RN-252)", from "Okay, but the thing that's pegging the processor is the number".

The builder count is judged by the work finished in an hour, never by the wait for a compiler place. The places cap the compiles; a builder beyond them reads, writes and reviews while another compiles, so a longer average wait is no fault while more tasks finish.
**What stood on 2026-12-23**: the session held the count at 7 because the processor averaged 78% and a crate took 11 s in place of 7, though tasks finished per builder-hour had gone from 1.3 to 2.2 (5 tasks in 20 minutes, a small sample) and 22 of 51 compile steps waited at all.
**The reviewer's look**: whether tasks finished per hour rose after each step up; whether the places are full all the time, past which one more builder only lengthens the line; what else uses the processor beside compiles (tests, hooks); whether memory, or more hand-ins sent back for conflicts, became the limit.

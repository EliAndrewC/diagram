# The question list for a slow run

Load this file when: `make watchdog` flagged a promotion check, a batch or a builder's check, or you are about to say why one was slow.

Written on 2026-12-25 at the GM's word (S1639); he has not gone through it. No task carries it: it is for the session a flag wakes.

<!-- PROCESS: COORDINATOR_KEPT_AWAKE.slow_run_answered -->

`make slow-run RUN=<the run>` prints a figure for each question. Read all six before you name a cause. "It was a big change" is an
answer only where question 2 says that no crate was compiled twice and question 3 names the change.

1. **What should it take, and what did it?** The crates it compiled, at the last day's usual seconds a crate, beside what its builds took.
   - **DEEPER WHEN**: it took more than twice what it should (GUESS). Then one of the next four says where the rest went.
2. **Was anything compiled twice?** The crates, the minutes, and the library whose features differ.
   - **DEEPER WHEN**: any was. Find the crate that asks the library for another set of features; the cause is `compiled-twice`, or `mixed`
     where the change was large too.
3. **Which change made the rest compile, and how far does it reach?** The changed crate that most others are built on.
   - **DEEPER WHEN**: it reaches few crates and many were compiled. Then the change does not explain the run.
4. **Have the last runs in this tree been so too?** The five before it, with the minutes each compiled twice.
   - **DEEPER WHEN**: two or more were. It is no one-off, whatever this run's change was.
5. **Did it fail or wait in place of working?** Its first red, and its waits for a compiler place.
   - **DEEPER WHEN**: the waits are half its time or more: `make slot-tell` names who held the places.
6. **Which task mends it, or why is none owed?** `TASK=` names an open task, filed now if there is none; `NO_TASK=` says why none is.

Then answer, or the watchdog says the flag again every 10 minutes (GUESS):

    make slow-run RUN=<the run> CAUSE=<compiled-twice|big-change|mixed|waited|failed|other> WHY="<what the figures show>" TASK=<id>

# Making it stricter or looser

Once you know whether a flag was right, mark it: `make slow-run RUN=<the run> MARK=<right|false-alarm|miss> WHY="<how it was seen>"`. A
**false alarm** is a flag where nothing was amiss. A **miss** is a run that no flag told of, or whose answer was wrong. `make
watchdog-report` counts both.

The counts are read at the tenth flag, which the watchdog says, and then at the dates in `docs/process/audits/slow-run-flags.md`. More
false alarms than misses ask for a higher bar (`LANE_WATCHDOG_TWICE_S`, five minutes, a GUESS) or a question fewer. More misses ask for a
lower bar, or for the question that would have caught them.

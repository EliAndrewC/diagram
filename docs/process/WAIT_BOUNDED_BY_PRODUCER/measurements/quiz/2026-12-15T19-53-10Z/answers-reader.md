## Q1
answer: No. writer_alive does not read the file's quiet as death. Past the 45 s STALE belt it asks whether a live process other than a waiter or reader writes the file. The backgrounded for loop's own command text has `>> sum.txt`, a write through a redirection, so the producer reads alive and the wait goes on. (If the loop ended with the file still unwritten, it would then read gone.) The file's time alone was rejected in 451 T61 because a run appending between steps left its summary quiet.
from: ident/CLAUDE.md (writer_alive); ident/why.md; ident/history.md (451 T61)

## Q2
answer: No. The Monitor's `tail -f` holds build.log read-only, and a descriptor counts only if open for writing. A reader is not a writer, and the Monitor's tail is set aside as a reader. build.log exists and has been quiet past 45 s, and no live process writes it, so writer-alive says "gone" and exits 1. The wait's whole command then ends with status 3. The wait therefore does not hold to its 90 minute ceiling, as the old any-holder rule did. The session should read build.log, which will stop short, and conclude the run died (here, OOM-killed). It should then deal with the dead run, for example by relaunching it, and stop the Monitor.
from: ident/history.md (451 T61 "Rejected: any holder"); ident/why.md (writer_alive); ident/CLAUDE.md

## Q3
answer: No. A POLL_OK wait gets no proof of life, because a port has no writer to ask after. It does get the wait ceiling: the escape says the wait is wanted, not that it may last forever. If the port never opens, the loop prints `WAIT TIMED OUT` after WAIT_CEILING_S (90 minutes, a GUESS) and exits 4, a status no success shares, which wakes the session. The session should then wait again (relaunch the wait) if the producer is still working toward the port. Otherwise it should look into why the port did not open.
from: ident/CLAUDE.md (wait_ceiling, proof_of_life); ident/why.md

## Q4
answer: The guard refuses it, POLL_OK or not. no_self_match refuses a `pgrep -f` pattern that still matches its own command's text after NO_POLLING's bracketing. The pattern `[r]esvg --width` still matches the launching shell here, because the same command contains the text `resvg --width 10`. The refusal names the forms that cannot find themselves. The session should wait on the launched process's PID (`resvg ... & pid=$!; until ! kill -0 $pid ...`), or on its log in the background. For a make run it should use `l7r-gate.sh own-make <target>`.
from: ident/CLAUDE.md (no_self_match); ident/why.md; ident/history.md (535223b811 entry)

## Q5
answer: No. It does not refuse the turn's end. dead_waiter_reported reports and does not hold the turn, because the loop is harmless and not knowing about it is not. At a Stop with no make run of the session's tree going, each loop run in that tree whose watched file reads gone is named with its pid. The session is told to read, then stop it (stop the loop by its pid). This applies only if the loop's working directory lies in the session's own tree. A loop run from another tree is not named. I cannot tell the exact wording of the message.
from: ident/CLAUDE.md (dead_waiter_reported); ident/why.md; ident/history.md

## Q6
answer: No. writer-alive answers "alive" where the file does not exist yet, so a not-yet-created log does not end the wait.
from: ident/CLAUDE.md (writer_alive)

## Q7
answer: A literal `pgrep -f` pattern matches the shell that runs it (the searching shell, bracketed or not), so it never reads gone. The file the loop watches is already known, and the kernel's open-file table says who holds it. Naming the file is not proof (a reader holds it too), so a writer is a descriptor open for writing, or a live process that writes it through `>`, `>>` or `tee`, or in the script it was started with. The file's going quiet is not read as death because a run that appends between its steps leaves its summary quiet past the belt. T55's builder's `until grep -q ^total seq.times` ended at 55 s with exit 3 mid-run. 8 of the 11 firings whose wait output survived were followed by a write to the file. So the file's time is only a belt, and the run's own process is asked past it.
from: ident/why.md; ident/history.md (451 T61)

## Q8
answer: A run that writes through no shell redirection (a Python `open()`, `sort -o f`) reads as "gone" once the file is quiet, even though it is alive. Parsing each language's writes was priced and not built. The builder accepted that on the measurement: 0 of the 8 measured false firings had that shape. The failure direction is also chosen: a wrong "gone" ends a wait early and the session reads a log that stops short, which it can see. The failure it replaced was a wait that never ended.
from: ident/history.md (451 T61); ident/why.md

## Q9
answer: The GM's ruling of 2026-09-12 (227 FR-009) held a refusing hook the last resort. It held a reminder only another way of making the session remember. Telling or refusing both rely on the session writing the check, so the guard adds the check to the wait itself, in its own condition, so the wait carries the question whoever wrote it. The case was a 51-minute stall on a `make placement-stages` that the OOM killer ended before it flushed its line.
from: ident/history.md (2026-09-12, 227 FR-009 entry); ident/why.md

## Q10
answer: Since 483 T33's split, NO_POLLING owns which waits stand: the busy wait, the file wait's form, the bracketing, the make-run scoping and the escape's corrections. This decision holds only how a permitted wait ends, so the proof of life, the ceiling and the self-match refusal are its own. A second home for NO_POLLING's rules could drift from it. The duplication left standing is that this decision still recorded those rules, the no-poll guard's whole row moved from the guard table (481 T06). 485 T35 found this, and the conversion must undo it by keeping only the card's five rules and pointing to NO_POLLING for which waits stand. The files do not spell out why the three rules did not move to NO_POLLING beyond that split of ownership.
from: ident/history.md (483 T33 / 485 T35 entry); ident/CLAUDE.md

## Q11
answer: Cannot tell why `make wait-for` chose a ceiling or where its 5400 s comes from. The files give 5400 s only as equal to the guard's 90 minutes (WAIT_CEILING_S), and that figure is a GUESS no source explains. What is open: `make wait-for`'s own ceiling cites this decision under no rule, and `make verify-wait`'s ceiling and writer-gone exit 5 are cited nowhere, their owner unsettled. Whether these tooling waiters' ceilings belong to this decision is open in 485 T88. The files say nothing about lane-wait having no ceiling.
from: ident/why.md; ident/history.md (485 T35 entry)

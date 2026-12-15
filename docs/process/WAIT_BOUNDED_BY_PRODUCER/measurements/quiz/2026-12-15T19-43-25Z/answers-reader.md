## Q1
answer: No, the proof of life does not end the wait. writer_alive answers alive when a live process other than a waiter or reader writes the file. Writes are recognized by a `>`, `>>` or `tee` into it in the process's command, or in the text of a script it was started with. The backgrounded `for` loop's command has `>> sum.txt`, so it counts as the writer while step b runs. The file's going quiet past the 45 s STALE belt is not read as death. This was changed in 451 T61, because a run that appends between its steps leaves its summary quiet.
from: ident/why.md, ident/history.md (451 T61 entry), ident/CLAUDE.md

## Q2
answer: No. The Monitor's `tail -f build.log | grep DONE` holds the file open read-only, and a descriptor counts only when it is open for writing, so a reader is not a writer. The run is dead and nothing writes build.log. Once the file has been quiet past 45 s, writer-alive says "gone" and exits 1. The guard's clause then ends the whole wait command with status 3. Without this the wait would run to its 90-minute ceiling. The session should then read build.log. By the guard's design it stops short, where the run died, and the session works out why (here the OOM kill). The documents do not say what to do about the Monitor itself.
from: ident/why.md, ident/history.md (451 T61 entry), ident/CLAUDE.md

## Q3
answer: No, it does not run unbounded. The POLL_OK reason says the wait is wanted, not that it may last for ever. A port is not a file, so the wait gets no proof of life (no file writer to ask after). It still gets the wait ceiling of WAIT_CEILING_S, 90 minutes, a GUESS, written into its own condition. If the port never opens, the loop prints `WAIT TIMED OUT` and exits 4, a status no success shares, and that exit wakes the session. The session should check whether the thing it waits for is still coming, meaning the producer is still working. If so, it launches the wait again, since a longer wait is launched again. If not, it investigates why the port never opened.
from: ident/why.md, ident/CLAUDE.md

## Q4
answer: The guard refuses the command (no_self_match), and POLL_OK does not exempt it. The pattern `[r]esvg --width` still matches the command's own text, which contains `resvg --width 10 ...` from the nohup launch in the same command. So it matches the launching shell and the wait could never end. The guard does not rewrite it. The session should wait by a form that cannot find itself. The refusal names these. One is the PID of the launched process (`kill -0 $pid`, with the pid from `$!`). Another is the process's log, waited on in the background. For a make run it is `l7r-gate.sh own-make <target>`.
from: ident/CLAUDE.md, ident/why.md, ident/history.md

## Q5
answer: No, the Stop hook does not refuse the turn's end. dead_waiter_reported reports and does not hold the turn, because the loop is harmless and not knowing about it is not. At a Stop with no make run of the session's tree going, it names each loop run in the session's tree that holds a `sleep` and whose watched file (out.log) reads gone by writer_alive. The report gives the loop's pid. The session is told to read the log, then stop the loop by its pid. If the old loop's working directory is in another tree, it is not named, since it is not this session's to stop. The documents do not give the hook's exact wording.
from: ident/CLAUDE.md, ident/why.md, ident/history.md

## Q6
answer: No. writer-alive answers alive where the file does not exist yet, so the wait goes on until the run creates the file.
from: ident/CLAUDE.md

## Q7
answer: A literal `pgrep -f` pattern matches the shell that runs it, so it never reads gone. The file the loop watches is already known, and the kernel's open-file table says who holds it. A pattern can name the searching shell, but the file names one thing. Since 451 T61 the file's time alone is no longer death. A run appending between its steps left its summary quiet past the belt. T55's builder's wait ended at 55 s with exit 3, mid-run, and 8 of 11 firings were followed by a write to the file. So a quiet file is not read as death. The run is asked instead, through the writes in its command or script text.
from: ident/why.md, ident/history.md

## Q8
answer: The case is a live run whose quiet file is written by a script larger than SCRIPT_BYTES (256 KiB) or by a binary. Those are not read, so the file reads gone. The related limit is a file only the session's own later calls write. It was accepted because the failure direction was chosen. A wrong "gone" ends a wait early, and the session reads a log that stops short, which it can see. The failure it replaced was a wait that never ended. Building a way to read these was not justified. The largest script in the repository was 48,086 bytes, and the 2 remaining false "gone"s were filed separately as 451 T71.
from: ident/why.md, ident/history.md

## Q9
answer: The GM's ruling of 2026-09-12 (227 FR-009) held a refusing hook the last resort. It held a reminder only another way of making the session remember. The case was a 51-minute stall on a `make placement-stages` that the OOM killer ended. So the guard writes the check into the wait's own condition, and the wait carries the question whoever wrote it.
from: ident/history.md, ident/why.md

## Q10
answer: Since 483 T33's split, NO_POLLING owns which waits stand (the busy wait, the file wait's form, the bracketing, the make-run scoping and the escape's corrections). WAIT_BOUNDED_BY_PRODUCER holds how a permitted wait ends. The proof of life, ceiling and self-match refusal are about that, so they stayed. The duplication is that this decision still recorded NO_POLLING's rules, having carried the guard's whole row since it was moved from the guard table (481 T06). 485 T35 found it, and a second home could drift. The conversion undoes it by taking this card's five rules alone and pointing to NO_POLLING.
from: ident/history.md, ident/CLAUDE.md

## Q11
answer: cannot tell why `make wait-for` was given a ceiling, because the bundle holds nothing on it or on lane-wait. 5400 s equals 90 minutes, the same as WAIT_CEILING_S. That size is a GUESS: no source gives it. What is open is whether that size is right. The decision reopens when a wait times out whose producer was still working toward its line.
from: ident/CLAUDE.md, ident/ident.json, ident/history.md

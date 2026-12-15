## Q1
answer: No. The file exists, and a live process other than a waiter or reader counts as its writer. The backgrounded for loop's command text contains `>> sum.txt`, a write form, so writer-alive.sh reads it alive even though nothing holds sum.txt open and it is past the 45 s STALE window. This is the case why.md describes: a run appending a line between its steps holds its summary only for each write. The wait goes on, and only the 90-minute ceiling (exit 4) bounds it.
from: ident/why.md (writer_alive), ident/CLAUDE.md

## Q2
answer: No. The Monitor's `tail -f build.log | grep DONE` is a reader. A descriptor counts only when open for writing, and a reader or a waiter is set aside. build.log exists, is older than 45 s, and has no live writer, so writer-alive.sh reads it gone, says so, and exits 1. The proof-of-life clause then exits 3 and ends the whole waiting command. The session should read build.log, which will stop short, take the run as dead (OOM-killed), and deal with that. It should not wait again on the same line. The Monitor's own tail is a reader that stays open and is not the wait.
from: ident/why.md (writer_alive, proof_of_life), ident/CLAUDE.md

## Q3
answer: No. A POLL_OK wait gets no proof of life, because a port has no writer to ask after. The escape says the wait is wanted, not that it may last for ever, so it still gets the ceiling of WAIT_CEILING_S (90 minutes, a GUESS) in its own condition. If the port never opens, the loop prints `WAIT TIMED OUT` at the ceiling and exits 4, which wakes the session. The session should then check whether the staging service is still being brought up. If it is, it launches the wait again. If not, it deals with why the port is not opening.
from: ident/CLAUDE.md (wait_ceiling), ident/why.md

## Q4
answer: The guard refuses it, whether POLL_OK is there or not (no_self_match). The pattern `[r]esvg --width` still matches the command's own text (`resvg --width 10` in the nohup part), so it matches its own shell. A pgrep wait on it can never end. POLL_OK and the bracketing do not save it. The session should wait by a form that cannot find itself: the PID of the launched process (`kill -0 $pid`), the log with the run in the background, or `l7r-gate.sh own-make <target>` for a make run.
from: ident/CLAUDE.md (no_self_match), ident/why.md

## Q5
answer: No. The Stop hook does not hold the turn, because the loop is harmless and not knowing about it is not. It reports (a reminder) and lets the turn end. With no make run of the tree going, the Stop names each loop run in the session's own tree (cwd inside its nearest enclosing .git) that holds a `sleep` and whose watched file (out.log) writer_alive reads gone, with its pid. The session is told to read it, then stop it by that pid. A loop run from another tree is not named, since it is not this session's to stop. So whether this loop is named depends on its working directory being in the session's tree. If it is, it is named.
from: ident/CLAUDE.md (dead_waiter_reported), ident/why.md

## Q6
answer: No. writer-alive.sh answers alive where the file does not exist yet, so the proof of life does not end the wait. The wait goes on until the file appears and is tested the normal way, with the ceiling still bounding it.
from: ident/CLAUDE.md (writer_alive)

## Q7
answer: A literal `pgrep -f` pattern matches the shell that runs it, so it never reads gone, and a pattern can name the searching shell. The file the loop watches is already known, and the kernel's open-file table says who holds it for writing. Naming a file proves nothing, since a reader or the harness's `bash -c` names it too, so only write forms count. Since 451 T61 quiet is not read as death because a producer may open and close the file per write, or append a line between its steps, and hold the file only for each write. So a quiet file is not the producer's death. After the 45 s STALE window the run's own process is asked whether it writes the file (a `>`, `>>` or `tee` into it, or in the text of a script it was started with), and only when no live process does is it gone.
from: ident/why.md (writer_alive), ident/CLAUDE.md

## Q8
answer: The bundle names two limits, both left reading as "gone". One is a file only the waiting session's own later calls write, which has no live process between those calls. The other is a script larger than SCRIPT_BYTES (256 KiB) or a binary, which is not read, so a quiet file it writes reads gone. The T61 measurement is of the script size, so the large-script or binary case is most likely the one weighed. It was accepted rather than built because the failure direction was chosen. A wrong "gone" ends a wait early and the session reads a log that stops short, which it can see. The failure it replaced was a wait that never ended. The files do not say outright which case T61 weighed.
from: ident/why.md (writer_alive), ident/measurements.jsonl

## Q9
answer: A wait is wanted to end whoever wrote it. If the guard writes the clause into the loop's own condition, the wait carries the question every time, and no session has to remember to write it. A rule asking sessions to write their own producer checks would rely on each session getting it right, and the obvious hand-written check (`pgrep -f` on the producer) matches its own shell and never ends. Only part of this is stated in the files, which say the guard that permits a wait also makes it end, so the wait carries the question whoever wrote it.
from: ident/why.md (opening and proof_of_life)

## Q10
answer: cannot tell
from: ident/why.md and ident/CLAUDE.md do not settle it. They say only that which waits stand and how they are corrected are NO_POLLING's.

## Q11
answer: Only in part. The 5400 s equals 90 minutes, the same as this decision's WAIT_CEILING_S. This decision's files say that value is a GUESS and that no source gives its size, and that a wait must end because the stalled-run checks run only at a turn's end. The files say nothing of `make wait-for` or lane-wait or why the ceiling was chosen there, or whether the number was taken from here. What is open under this decision is the size of the ceiling, 90 minutes, which is an unsourced GUESS.
from: ident/ident.json, ident/why.md (wait_ceiling)

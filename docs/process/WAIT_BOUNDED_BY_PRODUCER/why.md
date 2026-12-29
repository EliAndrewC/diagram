A wait watches for something another process is to produce: a line in its log, a file appearing. When that process dies
first - a detached `make` killed by the kernel's OOM killer, which has fired in this container, before it flushes the line -
a wait that asks only for the line waits for ever, and a session idle on it never reaches the turn end where a stall is
looked for. So the guard that permits a wait also makes it end: it asks after the writer, it caps the wait, it refuses a
wait that can only find itself, and a waiter already spinning is named.

- **`proof_of_life`: the guard writes the check into the wait itself.** The clause is written into the loop's own condition, so
  the wait carries the question whoever wrote it. It is ORed into an `until` head as a false that exits 3 and ANDed into a
  `while` one, since the two loop while opposite things hold; either way a gone writer ends the whole command, not the loop
  alone, so no step after the loop runs. The file is a
  variable where the loop names it so (`$S/gate.log`, `$G`), read when the loop runs; of several files, why the last the
  condition reads is asked and not each is unexplained. It stops at a `file_waits` loop: only a file has a writer to ask after,
  and a `POLL_OK` wait on a port or a remote queue has none, so `wait_ceiling` alone bounds it. A loop that already asks (`!
  pgrep -f ...`, `! kill -0 $PID`, the helper itself) keeps its question and is given the ceiling alone; the guard's own clause
  is read as such, so a rewrite fed back is not proofed again. A liveness part only ends a loop sooner: beside a network call,
  or alone, it is no file wait (`NO_POLLING.file_waits`).
- **`writer_alive`: the file names one thing; a pattern can name the searching shell.** A literal `pgrep -f` matches the shell
  that runs it, so it never reads gone; the file the loop watches is already known and the kernel's open-file table says who
  holds it. A descriptor counts only open for writing: a reader holds the file too (the Monitor tool's `tail -f f | grep`).
  `STALE`, 45 s, a GUESS whose size no source explains, is the belt for a producer that opens and closes the file per write
  (`cmd1 > log; cmd2 >> log`). Past it the run's own process is asked: a run appending a line between its steps holds its
  summary only for each write. Naming the file is no proof, since the harness's `bash -c` around a reader or a file-test wait
  (`until [ -s f ]`) names it too; a write is: a `>`, `>>` or `tee` into it, read through an assignment the command opens with
  (the harness runs a command as `eval '<command>'`, so `B=<dir>; ... | tee -a $B/x` writes through `B`), or in the text of a
  script the process was started with. A waiter and its children are set aside, so two waiters on one dead log do not keep each
  other alive. Its limit: a file only the waiting session's own later calls write has no live process between those calls and
  reads gone there, so such a file is read after the call that writes it, not waited on; and a script larger than `SCRIPT_BYTES` (256 KiB, a GUESS: about five times the repository's largest script,
  48,086 bytes, measured 2026-11-21) or a binary is not read, so a quiet file it writes reads gone, as does one a run writes through
  no shell redirection (a Python `open()`, `sort -o f`). Its failure direction is
  chosen: a wrong "gone" ends a wait early and the session reads a log that stops short, which it can see, where the failure it
  replaced was a wait that never ended.
- **`wait_ceiling`: whatever a wait watches, it ends, and its exit is what wakes the session.** A wait on a line that never
  comes, or on a writer the proof cannot see, holds until something ends it; the checks for a stalled run run only at a turn's
  end. So the loop's own condition carries a deadline, and past it the loop says what it waited for never came, to wait again if
  the producer is still working, and exits 4, a status no success shares. `WAIT_CEILING_S`, 90 minutes, is a GUESS: no source
  gives its size. The elapsed time is counted in POSIX shell from the first test, so the clause runs under `sh` as under bash; a
  `for` loop's header holds no test, so its ceiling is its body's first statement. A
  `POLL_OK` wait is given one too: the escape says the wait is wanted, not that it may last for ever. The
  rule covers only the clause the guard adds: `make wait-for`'s own ceiling is `COORDINATOR_KEPT_AWAKE.wait_for_conditions`'s, and
  `make verify-wait`'s is `verify_wait_ends`'s.
- **`verify_wait_ends`: a gate that is killed writes no verdict, and a wait for one would never end.** So the wait watches the log's
  writer, not its lines; the gate's preflight prints a verdict of its own long before the gate's, too. A gate that died has an exit
  apart from a red one's, since its log's end must be read for the cause. The 90 minutes are a GUESS: no source gives their size.
- **`clause_escaped`: the guard's rewrite must not break the command it bounds.** Both clauses hold a `"`, which would close the
  string the loop stands in, and the ceiling's `$` would be read by the outer shell, before the loop runs. Inside single quotes
  nothing is escaped, since no clause holds a single quote. Each shell on the way to the loop takes one level of escaping off, so
  the levels are counted, each string read as the shell it is handed to reads it. The outer shell
  expands the body of `bash <<E` too, so a clause left plain there compares a constant 0 and never fires; a `"` is plain text in
  that body, and a backslash before it would stay. The watched path is copied as the command
  writes it: in `bash -c "until [ -s $F ] ..."` the outer shell expands `$F`, and the inner one may have no such variable.
- **`no_self_match`: a wait that matches its own command can never end, and no rewrite fixes it.** A pattern whose text stands
  in its own command matches that command's shell, bracketed or not, so a `pgrep` wait never ends and a `pkill` kills its own
  shell. So a pattern still matching its command after `NO_POLLING`'s bracketing and scoping is refused, the escaped path as
  well, and the refusal names the forms that cannot find themselves: the PID of the launched process (`kill -0 $pid`), its log
  run in the background, or `karo-gate.sh own-make <target>` for a make run. Why it is refused rather than rewritten to one of
  them is unexplained.
- **`dead_waiter_reported`: a spinning loop is invisible to a look by hand.** At any instant the visible process is the loop's
  own `sleep`, so a census by process age misses the loop and one by name sees only `sleep`; so every process's command line is
  asked whether it is a loop holding a `sleep`, and each existing file it waits on is put to `writer_alive`: one its condition
  names, or its body where the condition is always true. A file named beside the loop may be finished long since, a loop ended by a
  process or a clock waits on no file, the kernel's files have no writer, and an executable is run, not watched. The loop is reported
  on the first file that reads gone. The
  guard's own process and its ancestors are set aside by pid, not by pattern, since the command that searches for `until grep`
  holds those words. It reports and does not hold the turn: the loop is harmless, not knowing about it is not. The Stop names only
  loops whose working directory lies in the session's own tree (its nearest enclosing `.git`), whatever file they watch and
  wherever it lies, in that tree or out (a path that does not exist is passed over), and no loop run from another tree, even on this tree's file: the line is drawn at the loop, since the remedy is to stop the loop by its pid and another
  session's loop is not this one's to stop. Where a make run of the tree is still going, no waiter is
  named; why is unexplained. A loop is named once, since the added context that
  the model reads keeps the turn going, and one named at every Stop would never let it end. The idle check takes the
  census over every tree and keeps the session's own background shells, those whose stdout or stderr is its `<session>/tasks/<id>.output`
  (`SESSION_SET_DOWN_CHECKED`); why the line is drawn there is unexplained.

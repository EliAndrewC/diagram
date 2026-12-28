Every wait the no-poll guard lets through ends: with its writer gone, at its ceiling, and never on its own shell

- `proof_of_life`: a `NO_POLLING.file_waits` loop with no liveness part (`pgrep`, `kill -0`, `ps -p`, `writer-alive.sh`) gets
  `writer-alive.sh "<the last file its condition reads>" || exit 3`, ORed into an `until` head, ANDed into a `while` one: a
  gone writer ends the whole command with status 3. A loop with a liveness part keeps its own. A `POLL_OK` wait gets none.
- `writer_alive`: `writer-alive.sh <file>` answers alive where the file does not exist yet, a process holds it open for
  writing, it was written within `STALE` (45 s, a GUESS), or a live process other than a waiter or a reader writes it (the
  forms of a write: why.md); else gone: it says so and exits 1. It never asks a process pattern.
- `wait_ceiling`: every loop the guard lets through - a file wait, a `POLL_OK` wait, a bracketed process wait - gets a ceiling
  of `WAIT_CEILING_S` (90 minutes, a GUESS) in its own condition, a `for` loop's in its body: past it the loop prints `WAIT
  TIMED OUT` and exits 4. A command already holding `WAIT TIMED OUT` is left alone; a longer wait is launched
  again. A here-document's body gets one only where a shell runs it: any other is a file's or a message's text, never changed.
- `clause_escaped`: a proof-of-life or ceiling clause put into a loop inside double quotes (`bash -c "until ..."`) has its own
  `"`, `$` and `\` escaped once for each double-quoted string round the loop, so the command still parses, and one in a
  here-document whose word is unquoted (`bash <<E`) its `$` and `\`; outside these, inside single quotes or a quoted word's body
  alone, or in a `$(...)`, it is added as it stands. The watched path keeps the command's own escaping.
- `no_self_match`: a `pgrep -f` or `pkill -f` pattern that still matches its own command's text after `NO_POLLING`'s
  corrections is refused, `POLL_OK` or not, naming the PID and log forms to wait by instead.
- `dead_waiter_reported`: a loop holding a `sleep`, one of the files that end it read gone by `writer_alive`, is named with its pid,
  to read, then stop: at a Stop with no make run of the session's tree going, each loop run in that tree, said once for each
  loop as added context; at the idle check,
  each among the shells writing into its `tasks/<id>.output`, whatever tree it runs in.
- `verify_wait_ends`: `make verify-wait` ends when no process holds the gate's log open: exit 0 green, 1 not green, 5 where the log holds
  no verdict. At 90 minutes (`VERIFY_WAIT_S`, 5,400 s, a GUESS) it prints `WAIT TIMED OUT` and exits 4.

**Escapes**: none. Which waits stand and how they are corrected are `NO_POLLING`'s (`docs/process/NO_POLLING/`).

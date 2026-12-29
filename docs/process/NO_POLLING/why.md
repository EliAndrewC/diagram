A Bash call run with `run_in_background` tells the session when it ends. A loop that sleeps and checks on such work spends a
model turn on every check, finds out late, and can wait on a pattern that never comes. So what the harness tracks is never
polled: the work is put in the background, and the turn goes to the next thing.

- **`untracked_runs`: a run the harness cannot see end cannot notify anyone.** A make or cargo job behind a lone `&`, under
  `nohup` or `setsid`, or disowned returns the call while it runs. A job a `wait` covers passes: the `wait` in the same shell
  and list, unconditional, not itself backgrounded, and bare, `wait $!` with no other `&` between, or `wait %N` naming it,
  since the call then returns only when the run ends. A `wait $P` on a saved pid is not followed and is refused: write
  `wait $!`, or, where the command cannot, carry `DETACH_OK`, the escape for a run the call does wait on in a form the guard
  does not follow. Any `disown` after the job refuses, whichever job it names. It is judged before every escape, because a `&` inside a
  backgrounded call still returns before its job ends. `nohup`, `setsid` and `disown` are read at a command position alone,
  so an argument word (`echo nohup`, a `for` list) passes.
  - Its limit: it reads make and cargo alone, the runs the census it was drawn from found left untracked; another program
    detached the same way passes.
- **`periodic_reports`: a schedule needs something that outlives the session's idle time.** A cron fires by itself. It is read
  on a backgrounded call alone, the shape of the incident history.md records; why a foreground one is not read is
  unexplained. It is read from a `POLL_OK` reason naming a period or a report, or a loop that ends on elapsed time or never;
  a loop with a file or event among its endings is a wait, not a report, even where elapsed time also ends it.
  Do instead: the `CronCreate` call the refusal prints. A wait for an event, a file or a finished queue, stays a backgrounded
  watcher; `CRON_OK` is for such a wait the reading takes for a report. `CRON_OK` passes this rule alone: the
  call goes on to the others, so a loop it covers whose body sleeps is still refused as a `busy_waits` loop unless it also
  carries `POLL_OK` or is a `file_waits` loop.
- **`leaking_waits`: nothing ends the `tail`.** With no `--pid` and no `timeout` it runs on after its command, and a loop leaves
  one more at each pass. It is judged with `untracked_runs`. Do instead: give the `tail` a `--pid` or a `timeout`, or run the wait
  as a `file_waits` loop. The pause that leaves nothing, `read -t 5 <> <(:)`, is held to `sleep`'s rules, or naming it would give a
  way past them. `DETACH_OK` is for a `tail` meant to stay, such as one that keeps a container up, the one case its tests give.
  - Its limits: the case it was made from was a process substitution. Why a pipe and a background job are read too is
    unexplained, as is why a `tail -f` of another file, or a `tail -f /dev/null` alone in the foreground, passes this rule.
- **`busy_waits` and `disguised_sleeps`: the sleep is the poll.** A loop whose body runs `sleep` (a number or a variable)
  checks on a clock, not on an event; a `sleep` outside every loop is no poll and passes, but one `review_waited_by_reply`
  refuses. A `command sleep`, `env sleep` or `/bin/sleep` is the foreground `sleep` the harness blocks on purpose, so it is
  refused even alone. Do instead: run the work as a Bash call with `run_in_background` and act on its notification.
  `POLL_OK="<what, two words or more>"` is for state the harness cannot see, a port or a remote queue; a lone disguised sleep
  has no case beyond such a wait: a pause is backed off with `run_in_background` instead.
- **`file_waits`: a file is the one state a backgrounded wait cannot get from the harness.** A run detached with `setsid
  --fork`, or another session's, writes a file and notifies nobody. The condition is read in a closed form so the permit is no
  general bypass. It is normalized in five steps (`karo_base::wait::file_watching_loop`): a substitution is looked for in the
  raw condition, so a quoted `"$(curl ...)"` still fails; the `|`, `<`, `>`, `;` and `&` inside each quoted string are
  dropped, so a regex's alternation bar is no pipeline; `2>/dev/null` is dropped; the condition is split on `&&` and `||`; and
  only then are the card's parts read, each part on its own, one that holds a pipeline or an output redirect being neither
  kind. A liveness test (`! pgrep -f ...`, `! kill -0 $p`) may stand beside a file read as the wait's proof of life
  (`WAIT_BOUNDED_BY_PRODUCER`), but alone it is no file wait. Its `>/dev/null` is forgiven, and a file read's is not, so
  `until grep -q x /tmp/a.log >/dev/null` is refused. A foreground loop of that shape is returned with `run_in_background`
  set, not refused: the wait was right, only its place was not. `POLL_OK` is read before this correction, so an escaped file
  wait stays where it was run, a ceiling added: no case for that is stated, the order alone makes it; drop `POLL_OK` to have
  the loop backgrounded.
- **`waiter_backgrounded`: the waiter's exit is what wakes the session.** `make wait-for` blocks until its condition holds;
  in the foreground it would hold the turn until the call's timeout killed it, the wake lost. So the call is backgrounded and
  told, as a foreground file wait is. `make owe` returns at once and is left alone.
- **`patterns_bracketed` and `make_waits_scoped`: the fix is known, so the guard makes it.** A literal `pgrep -f "make done"`
  matches the shell that searches, so its wait never ends; `[m]ake done` does not. A make target's words are the same in every
  tree, so a bracketed wait on one still finds another session's run; `own-make` counts only runs whose working directory is
  in the asking tree and whose first argument is make, since the shell that launched a run names it too. Scoping stops at
  make, the program of both incidents history.md records; why another program is only bracketed is unexplained, as is why no
  wait on another tree's run is provided; `file_waits` waits on another session's run by the file it writes. Bracketing runs
  after the refusals: run first, it rewrites the busy wait it should refuse and lets it through. `pkill` is bracketed and
  never scoped, since a kill is not a wait.
- **`escape_still_corrects`: `POLL_OK` says the wait is wanted, not that its pattern is right.** An escaped wait with a literal
  pattern finds its own shell as surely as any other. The reason's floor, two words and eight characters, is
  `GUARD_ESCAPE_STATES_REASON`'s for every guard's escape, a ruling and not measured. A `POLL_OK`, or a backgrounded call's
  `CRON_OK`, is held to it even where the call needs no escape; the other tokens are where their rule fires.
- **`review_waited_by_reply`: the reply is the event, and a fixed sleep outlasts it.** A builder waits on its plan review
  inside its own turn. A sleep of a guessed length runs on after the verdict is in, and the builder stands idle for the rest
  of it. `make wait-reply` reads the reply every 2 s (a GUESS) and ends when the verdict lands, or at 160 s (a GUESS) with
  exit 3, to be run again; the refusal gives it with the launch's own output file. The review is unanswered until its
  notification stands in the builder's transcript, so a reply already written but not yet notified still refuses the sleep,
  and `make wait-reply` then returns at once.
  - It reads a call that does nothing but sleep (`sleep <n>`, `tail -f /dev/null`, `tail --pid=$$`), in a loop or not, with or
    without `timeout`, `cd`, `echo`, `printf`, `true`, `:` or `date` beside it. A call that does more passes, and so does
    `tail --pid=<n>` on a numbered pid: that waits on a process, such as a check the harness moved to the background. It holds
    a pool builder and its plan review alone, the wait that was measured.
  - `REVIEW_SLEEP_OK="<reason>"` is for a sleep that waits on something else while the review is out, such as a lock held elsewhere.
- **`workflow_waited_in_turn`: the notice comes too late for a headless session.** Its first final message ends it, so it cannot
  put the workflow down and be woken, as the main session can: it has to wait inside its turn. The close-out procedure told it to
  loop there under `POLL_OK`, and that one line made 1,001 of the 1,897 `POLL_OK` escapes of 2026-12-21 to 2026-12-28, an escape
  prescribed to every builder of a kind. `make wait-reply` is the same wait as one command, up to 160 s a call. A command such a
  session needs the end of is run in the foreground, `timeout 170 make ...` where it is followed (`CHECK_OUTLIVES_ITS_CALL`), so
  a workflow, which has no foreground, is the one case left. The guard does not refuse the loop.
- **`slow_waits`: the main session's wait is on an agent, and an agent gone idle is found only at the next check.** A sleep of
  minutes between checks leaves it unseen that long; `POLL_CHECK_S`, 60 s, a GUESS to be retuned from the main session's
  recorded waits, bounds the longest `sleep` in the loop; a `sleep $N` whose value the command sets is read at that value,
  one set nowhere, an arithmetic or a substitution judged endless. It holds the two
  permitted paths, `POLL_OK` and `file_waits`, and the main session alone (a payload with no `agent_id`): a builder's waits
  are on its own runs, which notify it. Do instead: the same loop with every `sleep` at the knob, the form the refusal prints.
  `SLOW_POLL_OK` is for a main-session wait on something other than an agent, where a slower check leaves no agent unseen.
- **`every_session`: a poll costs a subagent's turns as it does the main session's.** The command is judged as it runs: heredoc
  bodies and quoted strings are blanked first, so a spec or a commit message that names a loop is not refused; a string a
  shell runs from `-c` is the command, and is read.
- **`producer_elsewhere`: what may be waited on and how long a wait may last are separate questions.** This rule says which
  waits stand; `WAIT_BOUNDED_BY_PRODUCER` says that each one ends, with its writer or its ceiling, though the same guard does
  both. A proof of life checks the writer of the file a loop's condition reads, so only a `file_waits` wait is given one; a
  `POLL_OK` wait on a port or a remote queue has no writer to check and is bounded by its ceiling alone: `WAIT_CEILING_S`,
  90 minutes, a GUESS as that decision records it, past which the loop prints `WAIT TIMED OUT` and exits 4.

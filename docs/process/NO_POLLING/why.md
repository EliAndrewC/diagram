A Bash call run with `run_in_background` tells the session when it ends. A loop that sleeps and checks on such work spends a
model turn on every check, finds out late, and can wait on a pattern that never comes. So what the harness tracks is never
polled: the work is put in the background, and the turn goes to the next thing.

- **`untracked_runs`: a run the harness cannot see end cannot notify anyone.** A make or cargo job behind a lone `&`, under
  `nohup` or `setsid`, or disowned returns the call while it runs. A job a `wait` covers passes: the `wait` in the same shell
  and list, unconditional, not itself backgrounded, and bare, `wait $!` with no other `&` between, or `wait %N` naming it,
  since the call then returns only when the run ends. A `wait $P` on a saved pid is not followed and is refused: write
  `wait $!`, or, where the command cannot, carry `DETACH_OK`, the escape for a run the call does wait on in a form the guard
  does not follow. Any `disown` after the job refuses, whichever job it names. It is judged before every escape, because a `&` inside a
  backgrounded call still returns before its job ends.
  - Its limit: it reads make and cargo alone, the runs the census it was drawn from found left untracked; another program
    detached the same way passes.
- **`periodic_reports`: a schedule needs something that outlives the session's idle time.** A cron fires by itself. It is read
  on a backgrounded call alone, from a `POLL_OK` reason naming a period or a report, or a loop that ends on elapsed time or
  never. Do instead: the `CronCreate` call the refusal prints. A wait for an event, a file or a finished queue, stays a
  backgrounded watcher; `CRON_OK` is for such a wait the reading takes for a report. `CRON_OK` passes this rule alone: the
  call goes on to the others, so a loop it covers whose body sleeps is still refused as a `busy_waits` loop unless it also
  carries `POLL_OK` or is a `file_waits` loop.
- **`busy_waits` and `disguised_sleeps`: the sleep is the poll.** A loop whose body runs `sleep` (a number or a variable)
  checks on a clock, not on an event; a `sleep` outside every loop is no poll and passes. A `command sleep`, `env sleep` or
  `/bin/sleep` is the foreground `sleep` the harness blocks on purpose, so it is refused even alone. Do instead: run the work
  as a Bash call with `run_in_background` and act on its notification. `POLL_OK="<what, two words or more>"` is for state the
  harness cannot see, a port or a remote queue.
- **`file_waits`: a file is the one state a backgrounded wait cannot get from the harness.** A run detached with `setsid
  --fork`, or another session's, writes a file and notifies nobody. The condition is read in a closed form so the permit is no
  general bypass. It is normalized in five steps (212 FR-004, `shared::wait::file_watching_loop`): a substitution is looked
  for in the raw condition, so a quoted `"$(curl ...)"` still fails; the `|`, `<`, `>`, `;` and `&` inside each quoted string
  are dropped, so a regex's alternation bar is no pipeline; `2>/dev/null` is dropped; the condition is split on `&&` and
  `||`; and only then are the card's parts read, each part on its own. A foreground loop of that shape is returned with
  `run_in_background` set, not refused: the wait was right, only its place was not. `POLL_OK` is read before this
  correction, so an escaped file wait stays where it was run, a ceiling added; a file wait needs no `POLL_OK`, so drop it to
  have the loop backgrounded.
- **`patterns_bracketed` and `make_waits_scoped`: the fix is known, so the guard makes it.** A literal `pgrep -f "make done"`
  matches the shell that searches, so its wait never ends; `[m]ake done` does not. A make target's words are the same in every
  tree, so a bracketed wait on one still finds another session's run; `own-make` counts only runs whose working directory is
  in the asking tree and whose first argument is make, since the shell that launched a run names it too.
  Bracketing runs after the refusals: run first, it rewrites the busy wait it should refuse and lets it through. `pkill` is bracketed and never scoped, since a kill is not a wait.
- **`escape_still_corrects`: `POLL_OK` says the wait is wanted, not that its pattern is right.** An escaped wait with a literal
  pattern finds its own shell as surely as any other.
- **`slow_waits`: the main session's wait is on an agent, and an agent gone idle is found only at the next check.** A sleep of
  minutes between checks leaves it unseen that long; `POLL_CHECK_S` bounds the longest `sleep` in the loop, and a length that
  cannot be read is judged endless. It holds the two permitted paths, `POLL_OK` and `file_waits`, and the main session alone
  (a payload with no `agent_id`): a builder's waits are on its own runs, which notify it. Do instead: the same loop with every
  `sleep` at the knob, the form the refusal prints. `SLOW_POLL_OK` is for a main-session wait on something other than an agent,
  where a slower check leaves no agent unseen.
- **`every_session`: a poll costs a subagent's turns as it does the main session's.** The command is judged as it runs: heredoc
  bodies and quoted strings are blanked first, so a spec or a commit message that names a loop is not refused.
- **`producer_elsewhere`: what may be waited on and how long a wait may last are separate questions.** This rule says which
  waits stand; `WAIT_BOUNDED_BY_PRODUCER` says that each one ends, with its writer or its ceiling, though the same guard does
  both. A proof of life checks the writer of the file a loop's condition reads, so only a `file_waits` wait is given one; a
  `POLL_OK` wait on a port or a remote queue has no writer to check and is bounded by its ceiling alone.

The expensive tests cost the GM the time he waits for them. Run while a session has nothing to do, they cost him none, and a
regression is named while its commit is still the last one: with the tripwire seeds unrun for two days, four regressions came to
light together and took a 20-minute bisect to tell apart.

- `arming_off`: the GM switched the runs off to make the tests themselves cheap first; he may turn them on again when the tests
  have become long beyond help. A slow gate is answered by cheaper tests, never by proposing the idle run. The machinery is kept
  whole, so turning it on is the one constant, `DEF_ARM`; the prompt's half stays live so that a timer armed before the switch is
  not stranded. The switch is read before any look at the tree, since a Stop hook runs at every turn's end.
- `stop_arms`: the end of a turn is the only sign the harness gives that a round of work is finished. A second Stop leaves the
  living timer alone, so its wait is not begun again.
- `wait_staggered`: opening the laptop must not start every session's tests at once. The band is the GM's. The hash (POSIX
  `cksum`, modulo 61) keeps one session's wait the same each time; two sessions meet only where their names hash alike.
- `suspend_restarts`: a session idle through a suspend is past its wait the moment the laptop wakes, and the GM asked for a
  further wait there. The timer counts its own sleeps, of 60 seconds each (a GUESS), and compares them with the wall clock, which
  needs no signal from the operating system. The 5 minutes is a GUESS: above the scheduler's jitter, below a nap. The whole wait
  begins again, and not what was left of it, because the stagger is the point. In a wait for the lock it is that wait that begins
  again.
- `one_runner`: the stagger makes two runs at once unlikely and the lock makes them impossible. It covers the timers alone: no
  `make` a session starts takes it, so sessions at work are never put in a line, the condition the GM approved it on. The 5 to 15
  minutes (from the same hash) and the 6 hours are GUESSES: a loser should still run later the same night. Past the 6 hours the
  arming lapses, with no run and no record; the next Stop arms afresh.
- `make_waited_out`: a gate or a sweep the session left running must not be slowed or upset. Only a `make` whose working
  directory is inside the tree counts, since the rule guards that tree's own work.
- `whole_gate`: the GM wanted more than the reference map's tests, and keeps the FULL sweep for AWS. The gate runs with
  `INCREMENTAL=0`, so that all of it runs and not the part a change selects; no source explains that setting.
- `own_record`: nobody watches an idle run, so it must not vouch for a push. `make` asks whether it descends from the process the
  timer's mark names, and whether that process's command line is the timer's. A session's shell never descends from it, so no
  variable or file a session writes gets the name. Where the question cannot be answered the name is `idle-done`, the one that
  vouches for nothing. The list of targets that make a push green leaves `idle-done` out. Run by hand,
  `make idle-tests` is an ordinary `done`: a session is there to see it.
- `once_an_idle`: one set of results is enough for one idle period. A red run too waits for the next Stop: the session is to mend
  it first.
- `unchanged_skipped`: the same content would give the same answer, and a red is to be mended before it is run again. Unchanged
  means the same commit and a clean tree, by this session's newest record. The code falls short of that in two ways, both faults: it
  passes over a new file git does not track, so a tree changed by such a file alone is skipped; and after a red run it runs again
  though nothing changed. An aborted run gave no answer, so the next arming runs.
- `prompt_ends_it`: nothing of the session's may wait on an idle run, the merge least of all. The run's process group is sent TERM,
  then KILL after 200 ms (a GUESS).
- `verdict_told`: the session has to act on a red, and its next prompt is where it reads. The line says clean, skipped, aborted, or
  failed with the names of the failures, up to 200 characters of them, or the log's path. It is said once: the record last told is
  remembered. What to do on a failed line is to fix the regression.
- `main_never`: the main checkout is no workspace.
- `coordinator_tree`: one idle period has one arming, which a prompt from any of the session's trees must be able to end; kept a tree
  each, a prompt in one would leave the other's timer running. The run's mark is kept in the common git directory, where `make`
  looks for it.
- `gone_session`: closing a terminal must leave no run behind. The session is looked up by its id in `~/.claude/sessions/` and by its
  process, at each tick. A Stop that gave no session id counts as a live session, since there is nothing to look up.
- `seams_fixture_only`: a setting that shortens the wait or replaces the command would let a session change what the live timer
  does. `IDLE_ROOT` alone is no such setting: the arming hands it to its own timer.

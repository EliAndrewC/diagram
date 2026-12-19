A session that ends its turn on "the gate is running" acts again only when something wakes it. A run the harness started wakes it;
a run detached from the session does not, and its result, a failure too, then sits unread until the GM asks. A report of a
finished run comes at the next prompt, when the time is already lost. So the question is put at the one moment it can still be
answered, the end of the turn: is a run going, and will anything wake the session for it?

- **`unwatched_refused`: only the shape that can go unread is held.** Three other shapes wake the session by themselves, so a refusal
  over them asks for something already done. With several runs going, one unwatched is enough to refuse, and the refusal lists the
  unwatched alone. It holds the Stop of a session, a headless builder's too, in that session's own tree; the stop of an agent a
  session dispatched is `BUILDER_STOPS_READY_TO_LAND`'s (`docs/process/BUILDER_STOPS_READY_TO_LAND/`). Why the line falls there is
  unexplained.
- **`runs_by_tree`: the kernel is asked, never a pattern.** A search of command lines for `make done` finds the shell that searches;
  a process's name and working directory cannot. Only make is read, since the ruling spoke of a makefile command: a long script run
  without make goes unseen. The nearest `.git` draws the tree because trees stand inside one another: by path prefix a session in
  the main checkout owned every tree's runs. A run is named in the refusal by its first target, past make's flags and their values.
  A run gone, or a zombie, by the time its ancestry has been read had no parents left to read and looked detached, so its state is
  asked last. A detached run the tooling itself leaves in a tree, as the main checkout's `render-sync`, is read as the session's: a
  fault, filed (history.md).
- **`once_per_root`: one refusal forces the decision, a second would trap the session.** A session answering the GM while a gate runs
  is doing right and must be able to close its turn; a Stop carries no command, so a token has nowhere to stand. A gate is several
  makes in turn, each a new process, so the mark is the root's, the live make with no live make above it. The marks are a set: one
  run ending does not bring back the refusal of another, while a new unwatched root refuses again and names every unwatched run,
  those told included. The set is kept in the tree's own git directory, since the runs it lists are that tree's, and is cleared at
  a Stop with no run going. The refusal said again word for word is cut to one line by a rule of its own, which no ident owns yet
  (history.md names the task).
- **`wait_named`: the remedy fits the run, so it can be copied as it stands.** The loop greps the run's own output for the gate's
  closing lines every 20 s, a figure no source explains. A verify gate has `make verify-wait`, which ends with the gate, where a loop
  on its log had matched an earlier line. A run with no output file is waited on by its pid (`while kill -0 <pid>`), since a grep of no file
  never ends. It says a background call needs no loop, so that none is built for an event the harness reports. The limit: neither
  `make verify-wait` nor a loop on a pid is a waiter `watched_passes` reads; the run was refused when it was named, so the turn closes
  by `once_per_root`. Why they are not read is unexplained.
- **`pass_silent`: a run that will wake the session asks nothing of it.** A line about it rode on every other hook's refusal, once a
  run. Its pass is still written to the guard log, under `tracked-run`, `builder-running`, `another-session` or `waiter-armed`, so what
  the guard let through can be counted.
- **`tracked_passes`: the harness tells the session when its own call ends.** The run has the `claude` process among its ancestors;
  a detached one has been handed to init. The harness is known by its process name or by the first word of its command line, since
  a background session's process is named by its version. The session's own foreground call cannot be going when its turn ends, so a
  run the harness holds is a background one, or an agent's.
- **`starter_waits`: a run is its starter's to wait on.** The run wakes the agent that started it, and that agent's own notice wakes the
  session. The starter is read, not guessed: the run's output names its background task, and the event log's line for that launch
  names the agent and the session. An agent is running by the reading the set-down Stop uses
  (`SESSION_SET_DOWN_CHECKED`, `docs/process/SESSION_SET_DOWN_CHECKED/`), an agent's last word being its latest by its record's own
  time, and a helper is followed up its dispatchers, at most four (`HOPS`, a convention: two is every case seen), past which it
  reads as stopped. A stopped builder is woken by nothing, so its run is refused or watched like a detached one. A run no launch line
  names is a call an agent is still in, whose line has not been written yet, and stays the harness's. A detached run writes to
  no background task's output and has no launch line, so nothing names its starter, and none is inferred from the time it began: a wrong match would close a turn over a
  run nothing watches.
- **`watched_passes`: a loop counts only where it names the run.** The loop's exit is what wakes the session, so it must watch what
  this run writes: its output, that of a shell above it, or a file one of their command lines names, whether it exists yet or not,
  since a chain's waiter watches the last file of the chain. Names are compared after the loop's own simple assignments are filled
  in, the quoted command the harness runs included, and relative paths are read from its working directory. A loop on another file
  is no wait on this run. How such a wait ends when its run dies is `WAIT_BOUNDED_BY_PRODUCER`'s
  (`docs/process/WAIT_BOUNDED_BY_PRODUCER/`).
- **`runner_set_aside`: the lane's runner waits on its own makes.** It runs detached, and briefs each builder by a make in the
  coordinator's tree, which had the shape of the session's own abandoned run. A make with a runner above it is set aside, read only
  up to the nearest harness: a headless builder the runner started is a session of its own, and its runs are judged as any
  other's. Every make without a harness cannot be set aside so, since that is the detached run the rule is for.

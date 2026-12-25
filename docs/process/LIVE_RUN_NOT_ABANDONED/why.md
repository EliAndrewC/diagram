A session that ends its turn on "the gate is running" acts again only when something wakes it. A run the harness started wakes it;
a run detached from the session does not, and its result, a failure too, then sits unread until the GM asks. So the question is
put at the one moment it can still be answered, the end of the turn: is a run going, and will anything wake the session for it?

- **`unwatched_refused`: only the shape that can go unread is held, and only where there is a verdict to read.** The gate and the
  tests and checks end green or red, and a red unread is the harm. A routine job, a filing or a launcher's brief, ends in nothing
  the session owes a report of: holding the turn for it buys a needless turn and a message to the GM, and running it in the
  background instead buys a turn at its end, so no quiet way to run it was left. The targets held stand once, by name, in
  `VERDICT_RUNS`; a make counts where any of its targets is listed. The limit: a target not listed passes, a new check until it is
  added and a wait such as `lane-wait` too, and a routine job's failure is not said by this rule. Three other shapes wake the
  session by themselves, so a refusal over them asks for something already done. With several runs going, one unwatched is enough
  to refuse, and the refusal lists the unwatched alone. It holds the Stop of a session, a headless builder's too, in that
  session's own tree; the stop of an agent a session dispatched is `BUILDER_STOPS_READY_TO_LAND`'s
  (`docs/process/BUILDER_STOPS_READY_TO_LAND/`). Why the line falls there is unexplained.
- **`runs_by_tree`: the kernel is asked, never a pattern.** A process's name and working directory, read from `/proc`, identify a
  run whatever other command lines say. Only make is read, since the ruling spoke of a makefile command: a long script run without
  make goes unseen. The nearest `.git` draws the tree because trees stand inside one another. A run is named in the refusal by its
  first target, past make's flags and their values. A run gone, or a zombie, by the time its ancestry has been read had no parents
  left to read and looked detached, so its state is asked last. A detached run the tooling itself leaves in a tree, as the main
  checkout's `render-sync`, is read as the session's: a fault, filed (history.md).
- **`once_per_root`: one refusal forces the decision, a second would trap the session.** A session answering the GM while a gate
  runs is doing right and must be able to close its turn. The mark is the root's, the live make with no live make above it, so one
  gate is one run. The marks are a set: one run ending does not bring back the refusal of another, while a new unwatched root
  refuses again and names every unwatched run, those told included. The set is kept in the tree's own git directory, since the
  runs it lists are that tree's, and is cleared at a Stop with no run going.
- **`wait_named`: the remedy fits the run, so it can be copied as it stands.** For the gate the loop greps the run's own output
  for its closing lines every 20 s, a figure no source explains. Another run need not print those lines, and a loop on them would
  then never end: it is waited on by its pid, and its output's end is then shown. A verify gate has `make verify-wait`, which ends
  with the gate. A run with no output file is waited on by its pid (`tail --pid=<pid>`, since `no-poll` refuses a loop
  that sleeps on a pid), the one thing of it that can be
  watched. It says a background call needs no loop, so that none is built for an event the harness reports. The limit: neither
  `make verify-wait` nor a wait on a pid is a waiter `watched_passes` reads; the run was refused when it was named, so the turn
  closes by `once_per_root`. Why they are not read is unexplained.
- **`pass_silent`: a run that will wake the session, or that ends in no verdict, asks nothing of it.** Its pass is still written
  to the guard log, under `tracked-run`, `builder-running`, `another-session`, `waiter-armed` or `no-verdict`, so what the guard
  let through can be counted.
- **`tracked_passes`: the harness tells the session when its own call ends.** The run has the `claude` process among its
  ancestors; a detached one has been handed to init. The harness is known by its process name or by the first word of its command
  line. A background call's shell the harness's daemon starts stands under init itself, and is known by its output, a harness
  task's `<session>/tasks/<id>.output`, its runs asked of their starter as a held shell's are. The session's own foreground call cannot be going when its turn ends, so a run the harness holds is a background one, or
  an agent's.
- **`starter_waits`: a run is its starter's to wait on.** The run wakes the agent that started it, and that agent's own notice
  wakes the session. The starter is read, not guessed: the run's output names its background task, and the event log's line for
  that launch names the agent and the session. An agent is running by the reading the set-down Stop uses
  (`SESSION_SET_DOWN_CHECKED`, `docs/process/SESSION_SET_DOWN_CHECKED/`), an agent's last word being its latest by its record's
  own time, and a helper is followed up its dispatchers, at most four (`HOPS`, a GUESS), past which it reads as stopped. A stopped
  builder is woken by nothing, so its run is refused or watched like a detached one. Another session is known by the session id in
  the launch line alone, and whether it still runs is not read: its run is left to it, since the run's end wakes the session that
  started it, and passes here after that session has ended too. Why an ended session is not told from a live one, as a stopped
  builder is, is unexplained. A run no launch line names is a call an agent is still in, whose line has not been written yet, and
  stays the harness's. A detached run writes to no background task's output and has no launch line, so nothing names its starter,
  and it is judged as the session's own.
- **`watched_passes`: a loop counts only where it names the run.** The loop's exit is what wakes the session, so it must watch
  what this run writes: its output, that of a shell above it, or a file one of their command lines names, whether it exists yet or
  not, since a chain's waiter watches the last file of the chain. Names are compared after the loop's own simple assignments are
  filled in, the quoted command the harness runs included, and relative paths are read from its working directory. A loop on
  another file is no wait on this run. A loop is known by its command line alone: the word `until` or `while`, the word `grep`
  after it on the same line, and `sleep` anywhere in the command. Why only this shape counts is unexplained. How such a wait ends
  when its run dies is `WAIT_BOUNDED_BY_PRODUCER`'s (`docs/process/WAIT_BOUNDED_BY_PRODUCER/`).
- **`runner_set_aside`: the lane's runner waits on its own makes.** It runs detached, and briefs each builder by a make in the
  coordinator's tree, which had the shape of the session's own abandoned run. A make with a runner above it is set aside, read
  only up to the nearest harness: a headless builder the runner started is a session of its own, and its runs are judged as any
  other's.

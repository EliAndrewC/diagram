A builder that gives its last steps back, a task to file or a plan review to ask, leaves them to the session, and a blocked review
to a fresh builder re-reading a handoff. It can do both itself, so it is held until they are done. A builder that stops on its own
running check costs twice more: the stop wakes the session for nothing, and the run's notification wakes the builder again.

- **`background_held`: the shell is looked up, not remembered.** The agent's transcript names each shell it launched, by a
  background call or by a foreground one the harness moved, and `/proc` says whether a live process still writes its output file.
  The wait named is
  `timeout 170 tail --pid=<pid> -f /dev/null`, repeated: the harness moves an agent's foreground call to the background at 180 s
  whatever its timeout (measured, 93 moves of 93), so `WAIT_S`, 170 s, keeps the wait itself from being moved. The `kill` names
  the shell's whole tree, since killing the shell alone leaves what hangs under it. It holds every agent, not builders alone,
  because any agent's hung command goes unseen once its agent has ended. A command that hangs while its agent is still at work
  is not this rule's but `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`'s. An agent it launched is no shell and is not held here;
  a plan review is `review_awaited`'s. It comes before the other hold; no source says why.
- **`not_ready_held`: the verdict store is read.** The gate
  answers for the one task (`karo-gate plan decided <root> <feature> <task>`). The deferral's form is `PLAN_LINTED_BEFORE_REVIEW`'s
  (`docs/process/PLAN_LINTED_BEFORE_REVIEW/`), asked again here so that a section decided under an escape is held until its
  deferral is filed. A builder is an agent of no defined type but `builder`, launched by the session itself, its brief naming a
  feature and task; a bundle's is judged on its first member, whose section is every member's. A defined checker passes because it
  is no builder: the spec defines a builder as an agent dispatched with a task's brief, not a defined review agent, and the plan's
  test, taken for this hold, tells the two apart by the agent's type. A builder's own helper and a brief naming no task pass too,
  as does a task never started or already ticked; no source says why the line falls at any of these. The plan's test does not
  explain the brief: for the context cap it counts an agent whose brief names no task as a builder.
  A task with no plan section passes as well; no source says why.
  A hand-in ticks its task in its own commit, but the box is read in the session's tree, which may stand behind that commit and
  still hold the task open with its unfilled stub. So a hand-in on record at or after the task's latest start is read as the tick,
  and the stop passes, recorded; a later start, a repair's, is work that hand-in never judged, and is held again. A hand-in that
  left the task open by a `Leaves open:` line ticked nothing, and its builder is held. Its commit's message says which, read as the
  tick reads it; where git cannot read the commit, the log's line decides. A build half's hand-in ticks nothing either, but its section
  is its closing half's to write, so the builder that made it stops. That builder is known by its launch, which came before the
  hand-in: the closing half's came after it, and is held though no new start is on record.
- **What neither hold reaches.** `background_held` and `not_ready_held` hold a `SubagentStop`. A headless builder, a
  `claude -p` process of its own, ends by its session's `Stop`, which is recorded and never held; no source says why.
- **`builder_tier_only`: past that tier nothing is owed.** The builder writes no plan section and runs no `make decide` there, its
  review being the tier's batched one, so the hold would ask for what its brief forbids. `BUILDER_PRE_REVIEW` sets the tier; a
  setting that cannot be read counts as `builder`, the stricter reading.
- **`review_replaced`: another judgment takes the review's place.** A procedure whose opening check says
  `replaces: plan review` is judged by its close-out, the session's dispatch after the hand-in, which the builder cannot run. A
  task landing no code answers a filing checklist when it is filed; that lifts the review alone, and a found-and-left deferral in
  its section is still held until filed. A tag naming no procedure file, or one that cannot be read,
  is held as any other task.
- **`review_awaited`: the wait costs nothing.** The builder has done its part, and the notification brings it back to a stop
  judged afresh. Only a `spec-fidelity` launch counts, the type of the plan review.
- **`gate_unanswered`: a gate that does not answer holds no one.** `ASK_LIMIT`, 40 s, is a GUESS set under the hook's own 60 s, with
  room for the gate to rebuild a changed crate. The stop passes, recorded; no source says why it
  passes and is not held.
- **`cap_passes`: past the cap the builder can do nothing else.** Every call but its handoff is refused, so it could neither wait
  nor ask for a review. The cap, 300,000 tokens, is `BUILDER_CONTEXT_CAP.cap`'s, measured there: on 2026-11-25, over 61,271
  builder turns, the time from 300k to 800k tokens was a wash (within 2.5 minutes), while a handoff took 33% fewer tokens at 300k
  and 62% fewer at 800k. The pass is recorded. A defined agent past 300,000 tokens is
  held over its running shell all the same: `BUILDER_CONTEXT_CAP.builders_only` caps builders alone, so it can still wait.
- **`escapes_apart`: a reason to leave a review undone is none to leave a run going.** `STOP_OK` is for a builder that truly
  cannot finish, its next step being someone else's; `BACKGROUND_STOP_OK` for an agent that must stop with its run going, as
  when it is told to stop. A builder that gives it is then judged by `not_ready_held`, and gives both where it can do neither. The two words and eight characters are `GUARD_ESCAPE_STATES_REASON`'s floor for every guard's escape.
  The GM asked that an escape state its reason (2026-08-30) and named no length; the floor is its spec's choice,
  reasoned from examples and not measured: it refuses a bare token and `GATE_OK: ok`, and admits "CI is down".
  A one-word reason holds the stop as an empty one does. Each use is recorded.

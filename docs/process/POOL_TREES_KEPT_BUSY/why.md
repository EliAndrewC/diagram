Over one eight-hour window the three warm pool trees stood idle 336 of 1,440 tree-minutes (23%) while the queue was never short,
46 of those minutes with the session stopped, its turn ended (`docs/records/measurements/2026-11-27/tree-idle/results.md`). The
queue was prose then, so no code could name the next task, and keeping trees busy rested on the session remembering to. So the
queue is a file code reads, and the tooling, not the session's memory, says when a free tree has work.

- **`queue_file`: a queue code reads can be judged.** An entry's state - landed, built, in flight, waiting on what, READY - is
  computed from the task boxes, the pool's log and its registry, never written. Two words have a place, the tasks and the kind
  `make builder-brief` takes; every other field is named, in any order, so a missing or misspelled one is refused by name and line.
  A line stays until its task lands, since removing it renames the entries after it. `make queue` lists it, saying how long each
  waiting line has held (by its line's last commit), and `make queue-add` appends a line read back through the same parser. It
  refuses, the line named: a second line of an entry already open; one whose tasks overlap an open entry of its kind (another
  kind of the same task, a closing half after its build half, is appended); a `waits=GM` no open GM question names; a
  `waits=lane:` naming no batch or repair; and a `PROCEDURE=` that differs from the procedure its task line names. These
  refusals have no escape: mend the line, or name the open entry's other kind.
- **`ready_entry`: two builders on the same files cannot land apart.** The second is held until the first lands, so an entry
  overlapping a task that holds a tree, by a shared crate or path or one under the other by whole path components, is not
  READY; `waits=` names what it waits on - a task (another feature's as `<feature>:T<n>`), the GM, a lane batch, the session -
  and adds to the wait clauses of its task line (`after T1`, `a full day after ...`, held through that day), never replacing them; `waits=alone` is READY only while no
  tree is held, and while it holds a tree no other entry is READY. A wait on a task ends at its tick, read on `develop` where
  hand-ins go to `staging`, since a box ticks on `staging` at the hand-in, before the correctness tier has passed the work; or
  once its done commit is in the tree a handout starts from, never at a carry alone. A box an ejected hand-in filed waits on
  that task until its repair is on `develop`: the ejection's revert takes back the code but keeps the record, and the record
  it keeps is held inert. A closing half is READY once its build half is done, before that commit's carry, since its handout builds on
  the done commit; a later entry waiting on the task still waits for the carry. A tree held for a task no queue line names is
  said `not checked` and holds nothing: its files are unknown. A tree handed out by hand over an overlap is noticed on stderr,
  naming the tasks it overlaps, never refused.
  An unlisted `[blocking]` or `[detection]` task is offered whatever its line's words overlap: those paths are a guess, wrong where the
  line only cites a file, and a clash guessed right costs a merge at the hand-in. A queue entry's paths, its author's, hold it.
- **`next_named`: one reading of the pick, wherever it is asked.** The command a builder's end prints and the one the watchdog's wake
  names are the same pick, the scheduling policy's, with the `make builder-brief` command to paste; an open task no queue line names is
  offered too, since tasks are briefed without a queue line, and a lane repair the policy ranks first is offered before them. A
  fix entry whose task line names a new mechanism (a command or a guard) stays READY but is flagged, in `make queue` and `make
  builder-next`, with the build-half command its brief takes, since `make builder-brief` refuses it as a fix. Before the pick
  `make builder-next` names each task whose builder stopped in the tree it still holds, with its brief again: the work begun there
  is nearer its hand-in than any new task's, and a tree with no builder is a place lost. That brief names the handoff the stopped
  builder left. One briefed again twice already is named as the session's to judge, with no command to run. Each task of the run list
  above the pick, or anywhere in the priority with no run list, that is not offered is named beside it with its reason: one left out
  unsaid is found only by someone who misses it.
  A builder the lane's runner started is named no pick where the runner briefs the freed tree itself: its session ends with the
  hand-in, and the ranking held it up for 8 to 26 seconds (2026-12-24).
- **`idle_pick`: a free tree with work is named, never demanded of each turn.** A pick stands while a builder's tree of the
  coordinator's pool (a role tree, such as `review`, is none) stands free and on disk, fewer than the builder count of trees are
  held (the setting `builders`, `MEASURED_MAX_BUILDERS`'s; the lane runner's fix-up and repair builders' trees and the coordinator's own
  tree are outside the count, and so is a tree held idle: its builder ended, the runner's or the session's own, no brief
  since and no live builder in it) and a pick is there - a READY entry, a lane repair or an open task no queue line names. A free
  tree belongs to no feature, so every queue of the coordinator's tree is read. A `queue.txt` in another form (the page
  sessions' queues) hides no other: the walk goes on past it, since a malformed line is `make queue`'s error. No Stop is held
  over a pick: the run list's picks are the lane's runner's (`runner_dispatches`) and any other wakes an idle session
  (`wake_elsewhere`), so a turn-end demand would only restate what those two already act on.
- **`decision_clears`: a pick is set aside by a decision, not a word.** Only a recorded decision sets aside a pick that
  stands: the line's `waits=`, `make pool-hold` for a pick held for the GM's go, recorded once with its reason, a
  process reviewer's note saying the task is held (read as a pool hold, named with its note), or a kept `SCHED_OK` pass naming
  the pick and why (its rules are `BUILDER_SCHEDULING_POLICY`'s). A `waits=GM` holds only while an open GM question names the task, and a
  `waits=lane:` only while the lane's log reads its batch or repair unlanded; past that the entry is READY and flagged. A hold
  ends when its task's box is ticked (at the next ranking), when a builder's tree is taken for the task (the go acted on), or at
  `make pool-hold CLEAR=1`. A lane repair is held by its id alone (`TASKS=r224`), never by its task's name: a repair is the
  batch's critical path, so only a hold naming it sets it aside, and one that does keeps it out of the repairs the count
  lets past. `make pool-hold`'s file that does not parse holds nothing: a hold
  only silences a wake, so failing open costs one wake naming the pick.
- **`no_handout_passes`: a wake over a pick no handout would serve forces a turn that decides nothing.** The walk asks each
  pick the one decision `make builder-tree` makes - the coordinator's own commits its hand-in's base lacks, then the builder
  count - and offers none where every pick would be refused. Two picks pass the count: an owed lane repair, the critical path of
  its batch, and the task that builds its feature's open round-arbiter tooling fix, since the feature's other hand-ins wait on
  it. So at the count the session's walk names those two alone, as the lane's runner's walk does, and no ordinary pick beside
  them: a wake naming one would be refused. No memory line bounds a handout: an instant reading says nothing of the next minutes' compiles, which
  wait on the build slots. A handout at `develop` asks nothing of main, so a main that merges onto neither `develop` nor
  `staging` refuses none: the correctness tier takes it and files its repair.
- **`pause_silences`: a run the GM stopped has no free tree to fill.** Under `make pool-pause` no pick is offered, and each task filed meanwhile is held as it is filed, so `make pool-resume`, which ends it, brings back
  no burst of picks. `make pool-hold FILINGS=on` holds each filing the same way while handouts still run, with no pause. A
  pause set for the weekly soft cap (`SOFT_CAP=1`) records its account and figure, and the first Stop after that account's cap
  is raised above it lifts it, said once; the GM's own pause never lifts itself (unexplained: the source names only the soft
  cap's pause). What the pause leaves holding is `COORDINATOR_KEPT_AWAKE.pause_holds_wake`'s.
- **`run_list`: a chosen set is worked in the GM's order without pausing the pool and briefing each task by hand.** While
  `make pool-run` stands, only its tasks are picks, in its order, a listed task's own lane repairs with them: a READY entry off
  the list is offered by no wake, and a listed task with no queue line is named. An owed lane repair is offered first whatever the list,
  its task listed or not: it is the lane's own work, never the list's to confine. Setting a list lifts a standing pause, kept
  with the run for `make pool-run CLEAR=1` to put back. Each task filed meanwhile is held as it is filed, but the session's own
  tooling or bug filing, which joins the list's end: a filed fix is worked at once by the GM's rule, while a builder's filing
  is a listed task's follow-up, which `FOLLOW`'s depth and cap govern, and any other filing waits for the GM's go, the list
  being his chosen set. `make prioritize` moves a task to the head, with what it waits on; its follow-ups join
  beside it, not at the end, and with no run standing the priority list stands alone and takes them the same way. With `make
  pool-run FOLLOW=1` a task filed by a listed task's builder joins the end instead of being held, while its parent's depth is
  above zero, inheriting it less one (`run-follow-depth`, 2, a task's own `:<n>` in the list over it), up to `run-follow-cap`,
  10 joined; both are the GM's defaults, unmeasured, GUESSes, and a task with a kind tag takes its kind's depth and cap,
  `BUILDER_SCHEDULING_POLICY`'s. Past the cap the next follow-up is held as
  any filing, said as past the cap, and the run goes on with its list: the cap limits which follow-ups are worked, never the
  list the GM named. A list whose every task is done hands out nothing else until a new list, `CLEAR=1` or `make pool-resume`;
  the runner says it twice, on `develop` as a wake asking for the next list and on main as information that wakes no one, and a
  list set again before it lands keeps that landing's saying owed.
- **`runner_dispatches`: a builder's finish need not wake the coordinator to fill its tree.** At the `staged` base the runner is
  promotion's, since validation can be held or off for days (the GM, 2026-12-23); elsewhere it is validation's. With no run list
  it works the ranking, no list having to be kept filled: it starts the builders of documents and measurements too, their
  scripts' memory capped (`dispatch/capped.rs`), leaves research to the places below, and hands no refused task to the session, but
  waits longer after each refusal past the third, ten minutes at most (GUESSes). None is started within 2,560 MiB of the container's limit or past a 10% stall (GUESSes, the settings
  `start-room-mib` and `start-stall-pct`). An end that owes something is left unread till there is room, since it is read once, and a red
  promotion's repair waits as the runner's own and is briefed first; one restarted for a joined ejection asks none. With the knob `run-dispatch` at
  `runner` (`make tiers SET=`, with its reason) the lane's runner briefs the run list's next task as a tree frees, and the
  run's lane repairs too, a refused repair held back by its own name, never its task's; the session's own walk passes those
  picks over while the runner lives, but a pick the runner gave back after a refusal under this list, which is the session's to
  brief, and names them again once no runner lives; a run list set with
  no runner alive would start nothing, so `make pool-run` starts the runner where the lane serves hand-ins. At `session`, the
  default (a missing or unreadable record reads it), the coordinator briefs them itself: the default is the rule before the
  knob, since a runner-started run-list builder is a kind of dispatch no live run had measured, and `runner` is set for a
  measured trial. The research places are filled in the same sweep, one session at a time (the GM, 2026-12-24, of research started by
  hand: "a thing that you have to remember to do"): a pages tree with unfiled work first, since only a session finishes it, then the open
  research tasks, on the logged-in account alone and within the same memory line; one piece of work gets two sessions (GUESS), then the
  coordinating session. A tree a live builder works takes no second launch, from the run list or a fix-up. A run builder's end wakes
  the session only where its report owes it something (a FOR THE SESSION item, no hand-in, no report), once; a report older
  than its builder's start counts as none, and a repair's second end with its entry still open wakes the session naming `make
  repair-moot`. A run builder that is finished, or whose output holds its final message with no report, and which
  lives on past the grace (`LANE_AGENT_REAP_S`, 900 s after the later of its report's write and its output's last, a GUESS knob) is
  ended by the runner, its end's line saying so. It is finished where its task was handed in from its tree since its dispatch, or
  its report says it stops and why, with its checks and its commit not left open: any other report is a draft, written by a builder
  still at work. A live `make` of its own holds that end until the `make` has run an hour and a half (`CHECKING_S`, 5,400 s, a GUESS
  from a week of the builders' checks: one of 1,638 ran longer); past that the builder is ended with its check, draft or not. Any builder the runner started whose final message stands in its transcript is
  ended half a minute on (`LANE_FINAL_REAP_S`, 30 s, a GUESS: three times the longest a Stop hook took to send one back to work),
  whatever its process still waits on, unless a hand-in runs under it; and the ends, with what follows a
  repair builder's, are read apart from the briefs and the batch's step, so none waits for either. A refused brief is held back a minute (`LANE_RUN_RETRY_S`, 60 s, a GUESS:
  twelve polls, well inside a builder's minutes, so a refusal for the count is asked again soon) or until `staging` or the coordinator's `HEAD` moves, the walk
  going on to the next listed task; only its first refusal under that list wakes the session. A run builder that stopped short
  with its work uncommitted in the tree its task still holds is briefed again there from its report or handoff, its end then
  waking no one, up to twice (`RESUMES`, 2, a GUESS: the stopped builders seen each needed one more).
  With a handoff left for the next builder that end stands in the log alone; with neither a handoff nor a report it wakes, saying so. A task the session briefed, or
  a repair, that stopped so is briefed again by the runner before the run list's next task, its earlier briefs counted. From the third stop on a
  fresh read-only agent, `restart-review`, decides each further restart from every attempt's report and handoff, the task line and
  the tree's change, with no fixed maximum: a count cannot tell a task nearly done from one going nowhere. It looks for evidence of
  progress, not for reasons to stop. On CONTINUE the runner briefs the task again with the review's notes; on SPLIT or STOP, or
  where the review fails, gives no verdict in its form or runs past `LANE_RESTART_REVIEW_S` (1,800 s, a GUESS: several times what
  reading a few reports and a diff should take), the tree stays held and the session is woken with the reasons. `make
  restart-override` restarts it all the same, the session's reason recorded, and `make restart-reviews` counts the verdicts and the
  overrides. A refused hand-in is never reviewed: what refused it is the session's to answer. A task under `make pool-hold` is
  never briefed again: the session set it aside. Its tree is freed at its builder's end where it holds no change, else stays held
  with its work. A hold stops no builder, so `make pool-hold` of a task that holds a tree names the tree and the command that does.
  `make run-stop` holds a task, ends its builder and frees
  its tree where it holds no change; the runner reads that end as the session's, wakes no one and counts no attempt, where a
  builder killed by hand reads as one that stopped short. A resume, a release of the tree, a hold and a stop of one task take the
  same lock, so no tree is freed under a builder being started in it.
- **`wake_elsewhere`: a pick reaches a stopped session by the watchdog, never by a held turn.** The watchdog asks the same walk
  of a session already stopped and idle, and wakes it naming the pick and its brief, so the pick is put to the session once it
  is idle rather than at every turn's end; a pick `decision_clears` sets aside, or any under `pause_silences`, wakes no one.
  When it wakes is `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`'s.

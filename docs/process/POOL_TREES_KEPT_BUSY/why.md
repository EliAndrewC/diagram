Over one eight-hour window the three warm pool trees stood idle 336 of 1,440 tree-minutes (23%) while the queue was never short,
46 of those minutes with the session stopped, its turn ended (`docs/process/POOL_TREES_KEPT_BUSY/measurements/2026-11-27/tree-idle/results.md`). The
queue was prose then, so no code could name the next task, and keeping trees busy rested on the session remembering to. So the
tooling ranks the open tasks, and it, not the session's memory, says when a free tree has work.

- **`queue_file`: a list beside the tasks is one more thing to keep true.** From 2026-11-26 a feature's `queue.txt` held a line a
  dispatch, so that code could name the next task. Every task's change then wrote one shared file, and a line outlived its task
  (`history.md`, 2026-12-26). The task's own line now says its kind, its paths and its wait, and the pool's and the lane's logs say
  what is in flight or handed in, so nothing is left for a list to hold. `make queue` prints what the ranking offers, in order.
- **`ready_entry`: two builders on the same files cannot land apart.** The second is held until the first lands, so a task overlapping a
  task that holds a tree (`overlap_by_crate`) is not offered. A wait on a task ends at its tick, read on `develop` where hand-ins go to
  `staging`, since a box ticks on `staging` at the hand-in, before the correctness tier has passed the work; or once its done commit is
  in the tree a handout starts from, never at a carry alone. A box an ejected hand-in filed waits on that task until its repair is on
  `develop`: the ejection's revert takes back the code but keeps the record, and the record it keeps is held inert. A closing half may
  start once its build half is done, before that commit's carry, since its handout builds on the done commit; a later task waiting on
  the same one still waits for the carry. A held tree is checked by the paths its task's line names, else the crates its brief
  named; with neither it holds nothing. A tree handed out by hand over an overlap is noticed on stderr, naming the tasks it
  overlaps, never refused. A `[blocking]` or `[detection]` task is offered whatever its line's words overlap: those paths are a guess,
  and a clash guessed wrong costs it hours, one guessed right a merge at the hand-in. Any other task is held by the same guess; why
  the line falls at these two classes is unexplained.
- **`overlap_by_crate`: what two builders break for each other in a crate is crate-wide**: a format, a lint, a compile break. A path
  under a crate's `src/` or `tests/`, or a Rust name of the line, stands for the crate; any other path overlaps the same path or one
  under it. A bare folder of crates is mostly evidence. How wide is open: the GM finds it too broad; the process reviewer rules.
- **`unread_wait_refused`: a clause no tool reads is taken as no wait**, so its task would start too early.
  Only one after the task's tags or ending its line is read; in the middle it is prose. A time already past is
  refused at the filing too. So is any time on a `[perf]` line: performance work goes first, and the line would put it off with no reason
  recorded. That wait goes on the hold, `make pool-hold UNTIL=`, which asks a `REASON=`. No escape: write a form the refusal prints.
- **`next_named`: one reading of the pick, wherever it is asked.** The command a builder's end prints and the one the watchdog's wake
  names are the same pick, the scheduling policy's, with the `make builder-brief` command to paste; a lane repair the policy ranks
  first is offered before the open tasks. A task whose line names a new mechanism (a command or a guard) is offered with
  the build-half command its brief takes, since `make builder-brief` refuses it as a fix. Before the pick
  `make builder-next` names each task whose builder stopped in the tree it still holds, with its brief again: the work begun there
  is nearer its hand-in than any new task's, and a tree with no builder is a place lost. That brief names the handoff the stopped
  builder left. One briefed again twice already is named as the session's to judge, with no command to run. Each task of the run list
  above the pick, or anywhere in the priority with no run list, that is not offered is named beside it with its reason: one left out
  unsaid is found only by someone who misses it.
  A builder the lane's runner started is named no pick where the runner briefs the freed tree itself: its session ends with the
  hand-in, which ranking the pick a second time only holds up.
- **`idle_pick`: a free tree with work is named, never demanded of each turn.** A pick stands while a builder's tree of the coordinator's
  pool (a role tree, such as `review`, is none) stands free and on disk, fewer than the builder count of trees are held (the setting
  `builders`; which held trees it leaves out is `MEASURED_MAX_BUILDERS`'s `idle_hold_uncounted` and `repair_tree_uncounted`, and the
  coordinator's own tree is no builder's) and a pick is there - a lane repair or an open task free to start. A free
  tree belongs to no feature, so every open feature's tasks are read. No Stop is held over a pick: `runner_dispatches`
  and `wake_elsewhere` already act on each.
- **`decision_clears`: a pick is set aside by a decision, not a word.** Only a recorded decision sets aside a pick that stands: the task's
  `waits-on`, `make pool-hold` for a pick held for the GM's go, recorded once with its reason, a process reviewer's note saying the task is
  held (read as a pool hold, named with its note), or a kept `SCHED_OK` pass naming the pick and why (its rules are
  `BUILDER_SCHEDULING_POLICY`'s). A hold on the GM (`ON="GM:..."`) stands only while that question is open, and one on the lane only while
  its log reads the batch or repair unlanded. A hold, of a task or a
  whole feature, stands outside git and names its end, or it outlasts what it was for with no one told; `ON=session` alone has none, for
  what no record shows ended. It ends at its `UNTIL=` time, once each condition of its `ON=` is met, when its task's box is ticked (at the next ranking), when a builder's tree is taken for the task (the go acted on), or at `make pool-hold
  CLEAR=1`. A lane repair is held by its id alone (`TASKS=r224`), never by its task's name: a repair is the batch's critical path, so only
  a hold naming it sets it aside, and one that does keeps it out of the repairs the count lets past. `make pool-hold`'s file that does not
  parse holds nothing: a hold only silences a wake, so failing open costs one wake naming the pick (the head of `pool_hold.rs`).
- **`no_handout_passes`: a wake over a pick no handout would serve forces a turn that decides nothing.** The walk asks each pick the one
  decision `make builder-tree` makes - the coordinator's own commits its hand-in's base lacks, then the builder count - and offers none
  where every pick would be refused. Two picks pass the count: an owed lane repair, the critical path of its batch, and the task that
  builds its feature's open round-arbiter tooling fix, since the feature's other hand-ins wait on it. So at the count the session's walk,
  as the runner's, names those two alone. No memory line bounds a handout: an instant reading says nothing of the next minutes' compiles,
  which wait on the build slots. A handout at `develop` asks nothing of main, so a main that merges onto neither `develop` nor `staging`
  refuses none: the correctness tier takes it and files its repair.
- **`unfiled_commits_hold_no_tree`: no unfiled commit reaches a tree that starts at `develop`'s or `staging`'s tip, nor its hand-in**, so
  refusing would stop all dispatch at each commit the coordinator makes. The handout has spec and coordinator files filed beside
  it and waits for none of it (`history.md`, 2026-12-25); a filing that stops wakes the session once a `HEAD`. Any other commit, named with
  its command, waits for `make file-staged`. Off a `develop` start the tree stands at the coordinator's `HEAD`, and the refusal stands.
- **`pause_silences`: a run the GM stopped has no free tree to fill.** Filings go back to the ranking at its end. `make pool-hold
  FILINGS=on` holds each filing the same way while handouts still run, with no pause. A pause set for the weekly soft cap
  (`SOFT_CAP=1`) records its account, figure and week's end, and lifts once the cap is above the figure or the week is over, said once at a Stop;
  the GM's own pause never lifts itself (unexplained: the source names only the soft cap's pause).
- **`soft_cap_starts_nothing`: the runner's builders are headless and read no usage of their own**, so nothing else holds them to the cap.
  It is 90% of the account's weekly usage unless `~/.claude/usage-cap/caps.json` gives the account another figure, or turns it off: a
  default of the GM's own usage hook, for which no source gives a basis. The GM set what goes on under it. The newest live reading of any
  session counts, the machine having one login. The pause is written once a week for a list, account and cap, so one the session lifted is
  not written again.
- **`designated_only`: with usage short, only what the GM named and what comes of it is worked.** Without it a chosen set meant
  "putting everything ELSE on hold" (2026-12-27), each hold to be lifted again by hand. The set follows waits and follow-ups because a named
  task cannot land without them, and ends at the reset because the shortage does. `GM=` is asked for a hold since the command cannot tell whose
  choice a name is.
- **`designated_for_a_goal`, `designated_short_said`: named from titles, a set missed ten tasks that served its goal, and empty places went
  unsaid** (2026-12-28). A task too many is left out with a word; one missed is never seen. Said once a set: a wake costs the usage being saved.
- **`run_list`: a chosen set is worked in the GM's order without pausing the pool and briefing each task by hand.** A listed
  task is named whatever the ranking puts first. An owed lane repair goes first, its task listed or not: it is the lane's own work, never the
  list's to confine. Setting a list lifts a standing pause, kept with the run for `make pool-run CLEAR=1` to put back. The session's own
  tooling or bug filing joins the list's end because a filed fix is worked at once by the GM's rule; a builder's filing is a listed
  task's follow-up, which `FOLLOW`'s depth and cap govern; any other waits for the list's end. A close-out's
  fix round is held though the session files it: on the list the runner could brief it first, and the close-out would stop at its own
  brief, which lifts the hold as it takes the tree (`history/03.md`). `make prioritize` moves a task to the head, with what it waits on; its
  follow-ups join beside it, not at the end, and with no run standing the priority list stands alone and takes them the same way. With `make
  pool-run FOLLOW=1` a task filed by a listed task's builder joins the end instead of being held, while its parent's depth is above zero,
  inheriting it less one (`run-follow-depth`, 2, a task's own `:<n>` in the list over it), up to `run-follow-cap`, 10 joined; both are the
  GM's defaults, unmeasured, GUESSes, and a task with a kind tag takes its kind's depth and cap, `BUILDER_SCHEDULING_POLICY`'s. Past the cap
  the next follow-up is held as any filing, said as past the cap, and the run goes on with its list: the cap limits which follow-ups are
  worked, never the list the GM named. A list whose every task is done hands out nothing else until a new list, `CLEAR=1` or `make
  pool-resume`; the runner says it twice, on `develop` as a wake asking for the next list and on main as information that wakes no one, and
  a list set again before it lands keeps that landing's saying owed.
- **`refused_task_carried`: a task refused for a passing want, such as memory, and left off the next list would never be briefed again.**
  Setting a list again is no choice to drop what was refused. That it is carried, not only named, is unmeasured.
- **`dry_list_said`: only the GM lifts his hold**, so the line comes while he may still be there to ask. A task held back after a refused
  brief counts as one to start, since its refusal clears by itself. Light tasks and light trees are
  left out, since neither has to do with a Rust tree standing free; nothing says the light set is dry.
- **`too_early_held_off`: briefed again at once, the next builder stops for the same reason.** Four hours is long beside the minutes
  between two briefs, short beside a day's wait. `already built` is no such stop.
  A task changed since the stop may have its reason mended, so it is offered again at once.
  A later builder's own end says what holds the task then, so the earlier one's word is spent.
  Built work that waits is the same case: the next builder can only wait too, in a builder's place, and uses up a try.
  A lane repair is never held off; no source gives its reason.
- **`oversized_set_aside`: left the pick, it is refused at every brief, and each task below it as a departure from it.** A `fix` whose
  line names a new mechanism is flagged instead (`next_named`), that test misreading lines.
  A designated one wakes the session because no other line would: designated work is never said to run dry.
- **`parked_batch_still_dispatches`: the builders are started in the runner's own process**, so one ended by a batch's error started none.
  The setting alone decides it, on validation's runner too where promotion's starts them. A move of either ref is likely to bring the fix:
  a choice, not a measurement. At `session` the error ends the runner.
- **`repair_one_dispatcher`: the line that marks a repair started is written only once its builder is**, so in between both paths could
  brief it into one tree. The sweep passes a held repair over; the filing path and a resume wait up to 120 s (`WAIT_S`, a GUESS; r621's two
  took 15 s and 12 s on 2026-12-18, `docs/process/audits/run-briefing-lock.md`), then go on, the launch still refusing a tree a builder
  works.
- **`runner_dispatches`: a builder's finish need not wake the coordinator to fill its tree.** At the `staged` base the runner is
  promotion's, since validation can be held or off for days (the GM, 2026-12-23); elsewhere it is validation's. With no run list it works
  the ranking, no list having to be kept filled: it starts the builders of documents and measurements too, their scripts' memory capped
  (`dispatch/capped.rs`: 2.5 GiB a script, 1 GiB a search, GUESSes), leaves research to the places below (`research-trees`, 3, a GUESS), and
  hands no refused task to the session, but waits longer after each refusal past the third, ten minutes at most (GUESSes). None is started
  within 2,560 MiB of the container's limit or past a 10% stall (GUESSes, the settings `start-room-mib` and `start-stall-pct`). An end that
  owes something is left unread till there is room, since it is read once, and a red promotion's repair waits as the runner's own and is
  briefed first; one restarted for a joined ejection asks none, taking the place of the builder just stopped (`history.md`, 2026-12-23).
  Several starts of a sweep go on at once, so a slow one holds no other tree empty; no number bounds them, the room asked for each does
  (`measurements/2026-12-27/sweep-starts/results.md`). The next pick waits till the last holds its tree, so the count and the overlaps are
  read with it in.
- **`named_started_together`: no gap serves a start.** Twelve briefs at once each took a median 39 s where one alone took 11 s, and all were
  done in 45 s; 30 s apart, the last would begin at 330 s (2026-12-27, `measurements/2026-12-27/start-gap/results.md`).
  With the knob `run-dispatch` at `runner` (`make tiers SET=`, with its reason) the lane's runner briefs the run list's next task as a tree
  frees, and the run's lane repairs too, a refused repair held back by its own name, never its task's; the session's own walk passes those
  picks over while the runner lives, but a pick the runner gave back after a refusal under this list, which is the session's to brief, and
  names them again once no runner lives; a run list set with no runner alive would start nothing, so `make pool-run` starts the runner where
  the lane serves hand-ins. At `session`, the default (a missing or unreadable record reads it), the coordinator briefs them itself: the
  rule before the knob, the one reason recorded (`history/02.md`). The research places are filled in the same sweep, one session at a time
  (the GM, 2026-12-24): a pages tree with unfiled work first, since only a session finishes it, then the open research tasks, on the
  logged-in account alone and within the same memory line; one piece of work gets two sessions (GUESS), then the coordinating session. A
  tree a live builder works takes no second launch, from the run list or a fix-up. A run builder's end wakes the session only where its
  report owes it something (a FOR THE SESSION item, no hand-in, no report), once; a report older than its builder's start counts as none,
  and a repair's second end with its entry still open wakes the session naming `make repair-moot`. The runner itself ends a builder that
  outlives its work or goes silent (`LANE_AGENT_ENDED_BY_RUNNER`), and the ends, with what follows a repair builder's, are read apart from
  the briefs and the batch's step, so none waits for either. A refused brief is held back a minute (`LANE_RUN_RETRY_S`, 60 s, a GUESS) or until `staging` or the coordinator's `HEAD` moves, the walk going on to the next listed
  task. A run builder that stopped short with its work uncommitted in the tree its
  task still holds is briefed again there from its report or handoff, its end then waking no one, up to twice (`RESUMES`, 2, a GUESS: the
  stopped builders seen each needed one more). With a handoff left for the next builder that end stands in the log alone; with neither a
  handoff nor a report it wakes, saying so. A task the session briefed, or a repair, that stopped so is briefed again by the runner before
  the run list's next task, its earlier briefs counted. From the third stop on a fresh read-only agent, `restart-review`, decides each
  further restart from every attempt's report and handoff, the task line and the tree's change, with no fixed maximum: a count cannot tell a
  task nearly done from one going nowhere. On CONTINUE the runner briefs it
  again with the review's notes; on SPLIT or STOP, or where the review fails, gives no verdict in its form or runs past
  `LANE_RESTART_REVIEW_S` (1,800 s, a GUESS), the tree stays held and the
  session is woken with the reasons. `make restart-override` restarts it all the same, its reason recorded, and `make
  restart-reviews` counts both. A refused hand-in is the session's to answer, never reviewed. A task under `make
  pool-hold` is never briefed again: the session set it aside. Its tree is freed at its builder's end where it holds no change, else stays
  held with its work. A hold stops no builder, so `make pool-hold` of a task that holds a tree names the tree and the command that does.
  `make run-stop` holds a task, ends its builder and frees its tree where it holds no change; the runner reads that end as the session's,
  wakes no one and counts no attempt, where a builder killed by hand reads as one that stopped short. A resume, a release of the tree, a
  hold and a stop of one task take the same lock, so no tree is freed under a builder being started in it.
- **`wake_elsewhere`: a pick reaches a stopped session by the watchdog, never by a held turn.** The watchdog asks the same walk
  of a session already stopped and idle, and wakes it naming the pick and its brief, so the pick is put to the session once it
  is idle rather than at every turn's end; a pick `decision_clears` sets aside, or any under `pause_silences`, wakes no one.
  When it wakes is `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`'s.

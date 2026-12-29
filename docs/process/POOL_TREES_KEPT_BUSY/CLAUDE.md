A free pool tree is not left idle while a task is ready: the lane's runner or the watchdog's wake fills it

- `queue_file`: no file lists the work, and no tool reads or writes a `queue.txt`: each open task reaches the ranking from its own line or
  file. What a task waits on is `waits-on` in its own file, where `make builder-done WAITS=` writes it on `staging`; a wait on the GM, a lane
  batch or the session is a hold (`make pool-hold ON=`).
- `ready_entry`: a task may be handed out where it waits on nothing and overlaps no task holding a tree. The overlap is read from its
  line's words, and a `[blocking]` or `[detection]` task's holds nothing.
- `overlap_by_crate`: two tasks overlap where both name one Rust crate, even in different files; any other path overlaps as written.
  A folder of crates named bare (`rust/gate`) is where a search ran and overlaps nothing.
- `unread_wait_refused`: a task line's `(waits: ...)` clause in no form the tools read is refused by `make task-add`, which prints the
  forms and writes nothing, and by spec-lint.
- `next_named`: `make builder-next` and `make builder-done` name the pick and its brief command, and `make builder-next` first each task
  whose builder stopped in the tree it holds, and each task of the run list or the priority left out, with why.
- `idle_pick`: a free tree's pick stands where a builder's tree is free or may be made (one may while the trees are fewer than the count), its set's count, Rust or light, is
  unreached (at it, only for a pick that passes it) and a pick stands; no Stop is held over it.
- `decision_clears`: a pick held by a recorded decision (`waits-on`, `make pool-hold`, a kept `SCHED_OK` pass) is offered by no wake until
  the decision's time (`UNTIL=`, or the task line's `(waits: <time>)`) or conditions (`ON=`) are met. Every hold names one: `make
  pool-hold` and `make run-stop` refuse none, a filing is held on what holds it, a close-out's fix round for a day (a GUESS). `make
  builder-next` says once each hold lifted so.
- `no_handout_passes`: where `make builder-tree` would refuse every pick, no pick is offered.
- `unfiled_commits_hold_no_tree`: a handout that starts from `develop` is not refused for the coordinator's commits `staging` lacks,
  nor waits while those it may file are filed.
- `pause_silences`: under `make pool-pause` no pick is offered and each filing is held until its end.
- `soft_cap_starts_nothing`: at the login's weekly soft cap the runner writes the pool's pause itself and briefs no new task; builders at
  work, their resumes, repairs, fix-ups and batches go on.
- `run_list`: under `make pool-run` only its tasks, in order (`BUILDER_SCHEDULING_POLICY.rank_order`), and any owed lane repair are picks. A filing is held until its end, a close-out's fix round
  too, since its own brief takes it; the session's other tooling or bug filings and `FOLLOW`'s joins go onto the list.
  Each change of the priority's names first logs the list before it; every change of a pool list holds one lock from its read to its write;
  and a task said to be put first is read back, refused where the list lacks it. It never stands beside `make designate`.
- `designated_only`: while `make designate` stands, the only picks are the work it names (tasks, whole features), what that waits on or needs
  (`make task-add OF=`), every repair, each new showstopper, each new bug of the status line and the follow-ups of these. No other work is held, only passed over; its
  stopped builder is not started again, and its tree keeps no member waiting. `LAST=` waits for the rest; the week's usage reset or `CLEAR=1` ends it.
  A task under way as its work is taken off finishes, started again where it stops short, until `DROP=` names it once more.
- `designated_for_a_goal`: `make designate GOAL=` prints every open task whose type, title or token line serves the goal, with whether it can
  start. Each is taken (`ADD=`) or left with a reason (`LEAVE=`), and what is neither stays in the listing, by name. One filed later is named to the
  session once.
- `designated_short_said`: where fewer designated tasks can start than there are builders, the session is woken once a set of names, with the
  tasks that serve the goal and are not taken. A task done, or come in by itself, makes no new set.
- `refused_task_carried`: a run list set over another takes onto its end each open task whose brief the runner was refused under the old
  one, and says so; set again without the task, it drops it.
- `dry_list_said`: a run list with fewer tasks the runner can start than free trees wakes the session once, with the count the GM's
  hold keeps back; under `make designate`, `designated_short_said` says it.
- `too_early_held_off`: a task whose builder stopped before building is passed over until the time or landings its report names (each on
  `develop`), or 4 hours (a GUESS) where it names none, or until its own line or file changes (a note folded into it aside), a later builder of it is briefed or
  `make pool-hold CLEAR=1` lifts it; never a lane repair. `make prioritize` lifts none and says each it leaves standing. So is built work whose report says
  `NOT met` and names one; it keeps its tree, and is briefed there first once the hold ends.
- `answered_taken_up`: a stopped builder's task whose question, or refused hand-in, the session answered in a handoff of the task is briefed
  again in its tree, once the answer has stood 5 minutes (a GUESS) and no hold or named wait stands. An answered refusal is no failed try.
- `oversized_set_aside`: a task whose own brief the sizing rule refuses is no pick, so the next one is briefed; a listed one is said once
  a list, with what mends it, and a designated one once a designation, waking the session. One refused as built
  already is no pick either, and is said the same way, a listed one waking too.
- `parked_batch_still_dispatches`: at `run-dispatch` = `runner` a batch whose step fails is parked and the runner lives on, until `make
  lane-start` or a move of the coordinator's `HEAD` or `staging` takes it up.
- `repair_one_dispatcher`: one lane repair is briefed by one path, the one that filed it or the runner's sweep, each holding the
  repair's lock from before its brief to after its log line.
- `runner_dispatches`: at `run-dispatch` = `runner` promotion's runner (validation's where hand-ins skip `staging`) briefs, while memory
  has room and several at once, promotion's red repairs, stopped tasks (looked for at each pick; one whose brief's runner was killed waits out
  no grace), then the run list, else the ranking, a pass's picks and notices from one ranking. Apart from the picks, once
  a minute, it says the landing and starts a session in each free research place, unfiled work first, then a reply to an issue. A brief refused for its task alone (closed, or refused whatever the time) stops no other start; any other refusal ends the pass.
- `named_started_together`: `make builders-start TASKS= REASON=` starts builders on the tasks the session names, the runner's own way, with no
  gap between two starts and as many under way as memory has room for; one refused is said and stops no other. The runner then ends and resumes them.
  Each line of the pool's log is written whole, in one call.
- `empty_place_logged`: a pass that leaves a Rust builder's place empty writes a `run-places` line on the lane's log, how many and why (no
  task to start, no tree, no memory, the refusal, a pause, a wind-down), with each task that overlaps one at work, that task and the path;
  once each time any of these changes; it wakes no one.
- `research_claimed`: every `make page-session` names its tasks in `TASKS=`, claimed for its tree, or `none: <reason>`; one a tree at work
  or with unfiled work has is refused. A `resume:` alone may name none and stands by its tree's claims.
- `wake_elsewhere`: a free tree's pick wakes the session by the watchdog alone, `COORDINATOR_KEPT_AWAKE`'s.

**Escape**: none - no turn is held. Instead: brief the pick, or record a decision of `decision_clears` or `pause_silences`;
`make watchdog-stop REASON=` where the session is rightly idle.

Owners: builder count `MEASURED_MAX_BUILDERS`; a pause's reach into the Stop's lane rules `COORDINATOR_KEPT_AWAKE.pause_holds_wake`;
builders on an API key `BUILDER_ACCOUNT_BY_KNOB.soft_cap_not_for_keys`; ranking, `SCHED_OK`, a priority's reach past the ranking
`BUILDER_SCHEDULING_POLICY`; lane hold `LANE_HOLD_RELEASED`; the runner's ending of an agent `LANE_AGENT_ENDED_BY_RUNNER`; the Stop's lane
wait, stall, owed dispatch and the watchdog `COORDINATOR_KEPT_AWAKE`; the handover note of a Stop `COORDINATOR_HANDOVER_NOTE`.

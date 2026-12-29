## 2026-12-29: What waits is the project's to say (F532.T90)

- **Weighed**: a first attempt at this: the check read the parked hamlet stages itself, so in another project it named the map project's ruling.
- **Taken**: `parked_unnamed`: the project's programs `parked` and `all-wait` say which tasks wait and by what ruling. The same tasks are passed over.
- **Rejected**: the check stopping where the program gives no answer: it would hide every other open task.
- **Reopens**: a block that names a task the project has wait, 1 at a look.

## A turn that ends quietly, or one held until the feature is set down (2026-10-18, 385 T70)

- **Weighed**: a check every ten minutes, a guard at each Stop, and a turn that ends on a question as a second way out.
- **Taken**: `open_work_told` and `read_error_passes`, by a guard at the Stop. None of 385 T70, D89 and D90 gives a reason for the
  Stop over a timer. The GM asked for the check in 385 amendment 8.
- **Rejected**: the question as a way out: the plan review of 385 T70 showed that it passes the quiet turn the guard exists for
  (`specs/385-approach-checklist/plan-review.json`, "T70-A2 question escape dropped").
- **Reopens**: a set-down given for a wait on the GM in more than 10 of the last 50 landed tasks (a GUESS).

## Launches and notices as two sets, or in order (2026-11-21, 451 T65)

- **Weighed**: launched and notified ids held as two sets; an interim notice that never ends anything; the agent's own transcript asked.
- **Taken**: `running_read_in_order`, with the agent's transcript asked after an interim notice.
- **Rejected**: the two sets, which read a builder resumed by a message as finished.
- **Rejected**: an interim notice that never ends anything: 8 of the 58 agents that gave one never notified again, and would have run for
  good.
- **Reopens**: a running agent read as finished, or an ended one that keeps the check silent.

## A task that waits, named as the next (2026-11-21, 451 T102)

- **Weighed**: every open task as a candidate, against a clause on its line that says what it waits on.
- **Taken**: `waiting_unnamed`. The Stop had named tasks that waited on a measured day or night.
- **Rejected**: a bare date as a wait: it would hide a task with no landing behind it and no reason recorded.
- **Reopens**: a waiting task named as the next, or one hidden whose wait was met.

## The same block again and again (2026-11-23, 451 T171)

- **Weighed**: the block in full at each Stop, against once in full and then as one line while its words are unchanged.
- **Taken**: `said_once`, for why.md's reason (about 550 and 150 messages in one session, 451 T171). Each repeat was then one line,
  `still: <its first 8 words> - unchanged since HH:MM`, and still a refusal; 451 T183 ended the line.
- **Reopens**: a session that lost the block by another way than those three and was not told again.

## A block at the Stop, or a check once idle (2026-11-23, 451 T183)

- **Weighed**: the block at each Stop, a cron, a notification hook, and a background Stop hook that can wake the session.
  For an unchanged block: 451 T171's one line, or silence.
- **Taken**: the forms by which `held_unnamed` tells a hold, matched against the 15 set-down rulings then on record (451 T183's plan section).
- **Taken**: `idle_check_says`, `active_silent` and `held_unnamed`. The GM proposed the shape and approved it (451 request.md, 2026-11-23).
  451 T183 measured 23 turns since 14:42 spent only answering Stop blocks.
- **Taken**: an unchanged block is not said again at all, `said_once`.
- **Rejected**: the block at the Stop: it fired while the session rightly waited, and under rulings that held new work.
- **Rejected**: a cron, which always submits a prompt, and a notification hook, which cannot reach the session. Both reasons are
  451 T183's plan section's, from the hooks reference (`specs/451-time-retro-and-efficiency/archive/plan-done/024-T165-T183.md`,
  "The idle-check mechanism and its evidence").
- **Rejected**: 451 T171's one line for an unchanged block. 451 T183 gives no reason for ending it.
- **Reopens**: a builder's slot that stands free while others run, found to cost more than the turns saved.

## A listed shell whose producer is dead: running, or not (2026-11-23, 451 T193)

- **Weighed**: every entry of the harness's list as running work, as 451 T183 had it, against setting aside a shell or monitor that
  waits on a dead producer.
- **Taken**: `active_silent`'s exception, for why.md's reason. 451 T193's line records a builder that waited about an hour on a page
  session that had already ended, while the idle check stayed silent because a tracked agent counted as running. The ruling
  carried out is the GM's of that day, on T193's line, that he saw no work happening, said of that wait. T193's plan section takes it
  from the agent to what the agent waited on, a shell or monitor whose writer had died, by the detector the Stop already used.
- **Rejected**: every entry as running: such a wait would keep the check silent with nothing at work behind it.
- **Reopens**: a wait read as dead whose producer was still at work.

## Which sessions are checked (2026-12-04, 468 T81 and 470 T110; 2026-12-21, 500 T29)

- **Weighed**: every session's Stop, against the coordinating session's alone.
- **Taken**: `coordinator_only`, in three steps: a session the lane's runner started (468 T81), a headless `claude -p`, held some 300 s
  after its last word by the check (470 T110), and a session another session started, read until then as the coordinator (500 T29).
  The ruling carried out is the GM's yes of 2026-11-23 to a check that speaks when the session is idle and is silent while it waits on
  an agent (451 request.md). That a session started by another is such an agent, and not the session meant, is the three tasks' reading:
  no words of his name one.
- **Reopens**: a coordinator run headless.

## An answered question that still held its tasks (2026-12-13, 477 T507)

- **Weighed**: a question to the GM as a hold until its row's status moves, against until the GM has reviewed it.
- **Taken**: `waiting_unnamed` ends once the GM has reviewed the question: tasks named in answered rows were being passed over.
- **Reopens**: a task started on an answer that did not settle it.

## The last start of one clone, or of the whole repository (2026-12-05, 463)

- **Weighed**: nothing on record. 385 D89 read the clone's last start, when each session worked in a clone of its own.
- **Taken**: the last start in any tree of the repository (`open_work_told`). The check has read the log in the shared git directory since
  385 T70; 463 put every session's trees in one repository, so that log became everyone's. No source gives a reason for the wider reach.
- **Reopens**: a session told of a feature that another session started.

## The runner's builders (2026-12-19, 494 T46)

- **Weighed**: what the session's transcript shows, against the lane's own record of its builders as well.
- **Taken**: `runner_counted`. The coordinator was told that nothing ran while five of the runner's builders held trees.
- **Reopens**: a dead builder whose tree and record keep the check silent.

## Silence on any read error, or on some (2026-11-21, 451 T102; 2026-11-23, 451 T183; 2026-11-28, 461 T104)

- **Weighed**: silence on any read error, as 385 D89 had it, against saying the block where the read that failed only chooses or holds
  back the task it names.
- **Taken**: `read_error_passes` as the card gives it, in three steps: a wait that cannot be read counts as no wait (451 T102), a ruling
  log (451 T183), and a policy pick (461 T104), each as why.md has it.
- **Taken**: a missing transcript as why.md's `read_error_passes` has it. 385 T70's own code did this beside D89's words.
- **Rejected**: an unreadable pick passed over in silence: 461 T104's plan review found that it turns the enforcement off exactly when
  the state is broken (`specs/461-landing-lane/archive/plan-review/013-T95-T104.json`, "T104 Decision 6").
- **Reopens**: a block said over an unreadable hold, wait or pick that sent a session to work it should not have started.

## What the card takes from the check's code (2026-12-24, 524 T53)

- **Weighed**: a rule here for all that the idle check does, against the rules this decision recorded.
- **Taken**: the recorded rules alone. The naming of a stalled builder, the block for parked stages, the repeated looks while
  work runs and the wake that ends them were never placed in a decision, and 524 T96 is filed to place them.
- **Reopens**: 524 T96 placing them here. 528 T67 placed all but the block for parked stages in `docs/process/AGENT_STALL_REPORTED/`,
  and S1410 placed that block here (the entry of 2026-12-25).
- **Measurements**: how often the check spoke
  - `2026-12-24T17-22-54Z`: the firings since 2026-11-23, by kind

## Where the code and the text disagreed at the close-out (524 T53, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `waits` in `readings.rs` (527 T14): `if let Some(at) = until_waits(title)` takes a clock time typed in the task's line as a wait, with no landing behind it.
- **Taken**: the text stands, as the 451 T102 entry decided, and the code is to follow, filed as 527 T14.
- **Rejected**: the text brought to the code: it would accept what the faults do: a task whose line only gives a time is passed over by the idle check and the policy's pick until then, with no landing or reason behind the wait.
- **Reopens**: a task held only by an outside clock time, such as a quota's reset, is named as the next and its start fails because that hour has not come (527 T14).

## 2026-12-25: where the block for parked stages belongs (S1410)

- **Weighed**: this decision, `FEATURE_RUN_UNATTENDED`, `BUILDER_SCHEDULING_POLICY` and an ident of its own.
- **Taken**: this one, as `parked_unnamed`. It is the same rule as `waiting_unnamed`: a task the session may not start is not named as
  the next, and where none is left the block asks for the set-down.
- **Rejected**: `FEATURE_RUN_UNATTENDED`: it rules on whether a set-down passes, and holds the parked stages' pass already, while this
  is what an idle session is told.
- **Rejected**: `BUILDER_SCHEDULING_POLICY`: it ranks the work that can start, and a parked stage's cannot.
- **Rejected**: an ident of its own, since a decision here fits. The refusal to start a parked stage's task is another concern, and
  no part of this check.
- **Reopens**: the GM resumes the parked stages, or `rust/parked/src/` is emptied.

## The set-down's reason held to the floor of every escape (2026-12-26, S29)

- **Weighed**: `open_work_told`'s own floor of two words, against `GUARD_ESCAPE_STATES_REASON.reason_floor`.
- **Taken**: `reason_floor`: a set-down quiets the check, as an escape does, and no source gives a basis for asking less.
- **Reopens**: a true reason to set work down refused for want of eight characters, once.

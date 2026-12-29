## 2026-07-22: a map's regions cropped and read together (commit 37c83d3ead)

- **Weighed**: looking at a drawn map one crop a turn, or cropping every region first.
- **Taken**: `regions_together` (`why.md`), about 2 turns of imagery for a review of 3 maps and not about 10. It stood in
  `docs/guidance/engine/diagnostics.md`; the sorting of 503 T44 joins it to this decision.
- **Reopens**: a tool that shows several regions of a sheet in one call.

## 2026-07-25: batching held by a guard (commit 8fd5e882c6)

- **Weighed**: the written advice alone, or a guard that refuses.
- **Taken**: `lookups_together` and `run_refused`, at first on 6 quick single calls in a row; `bare_read_counted`'s 2 s and 3 s; no
  escape (`why.md`).
- **Rejected**: the advice alone: five days old, it was followed in none of 139 calls.
- **Rejected**: sorting calls by guesswork: how far apart calls arrive and how long they take tell a batch from a run.
- **Reopens**: a refusal of a lookup that depended on the one before it in over 5 of the last 100 landed tasks (a GUESS).

## 2026-08-08: a rolling window in place of a streak (commits 7308a9b025, 84fb20dabe)

- **Weighed**: a streak any batched or slow turn resets, or a count over the last turns; and whether a background launch counts.
- **Taken**: `run_refused` at 3 of the last 6 turns, and `bare_read_counted` leaving out a background launch (`why.md`).
- **Rejected**: the streak: 15 batched turns scattered through 147 single-call ones each wiped it, and the guard fired twice.
- **Reopens**: a refusal of a session that had batched in the turn before, in over 10 of the last 100 landed tasks (a GUESS).

## 2026-08-10: only a lookup is refused, and the bar backs off (commit 61d60fc39b)

- **Weighed**: refusing any quick single call at the bar, or only one shaped like a lookup; and a fixed bar or one that rises.
- **Taken**: the shapes of `bare_read_counted`, and `bar_rearmed` (`why.md`).
- **Rejected**: refusing every shape: of 52 refusals in 752 turns, 21 fell on heredoc patch scripts and 28 on folded commands, and
  one led the session to pad with an empty turn.
- **Reopens**: a session refused more than once in over 10 of the last 100 landed tasks (a GUESS).

## 2026-08-26: an image is no lookup (commit cf6569dc0c)

- **Weighed**: whether reading an image counts as any other Read does.
- **Taken**: `bare_read_counted` leaves images out (`why.md`).
- **Reopens**: a run of one-image turns found in over 10 of the last 100 landed tasks that looked at a map (a GUESS).

## 2026-08-30: a notice one turn before the refusal (feature 164 FR-006)

- **Weighed**: the refusal alone, or its advice said first on a call that is allowed.
- **Taken**: `notice_first`, the refusal, window and back-off kept (`why.md`).
- **Rejected**: the refusal alone: at 127 firings this was the loudest guard.
- **Reopens**: a refusal following a notice as often as not over the last 100 landed tasks (a GUESS).

## 2026-09-14: the notice speaks on any single call (feature 249 FR-001)

- **Weighed**: the notice keeping the refusal's test of shape, or dropping it.
- **Taken**: `notice_first` on folded and background calls too; the refusal keeps its test (`why.md`).
- **Rejected**: the shared test: a session looking things up by folded commands reached the bar with no notice.
- **Reopens**: the GM ruling the notice too loud.

## 2026-09-19: the line in the reviewers' instructions (feature 255 FR-004)

- **Weighed**: telling a checking agent to send its known lookups in one message, or leaving its instructions as they were.
- **Taken**: `lookups_together` said in seven agent files (`why.md`): about a quarter less weight on a later review round
  (255 `research.md` R3).
- **Reopens**: a recorded finding missed in a run with the line and found in one without it.

## 2026-09-26: the notice on every turn at the bar or near it (commit fa462eb384)

- **Weighed**: the notice at exactly one turn below the bar, or there and at every turn above.
- **Taken**: `notice_first` from one below the bar up (`why.md`).
- **Rejected**: exactly one below: 29 of 42 refusals came 3 turns or more after the last notice.
- **Reopens**: the GM ruling the notice too loud.

## 2026-09-26: a folded command does not fill the window (commit f353e848a5)

- **Weighed**: counting any quick single call, or only a bare read. The GM ruled for the second, his option A; no feature or task
  records the ruling, that commit does.
- **Taken**: `bare_read_counted` leaves a folded, heredoc or test-run command out of the count as well as out of the refusal
  (`why.md`).
- **Rejected**: counting them: a session that folded as asked filled the window and had its next bare read refused.
- **Reopens**: runs of folded lookups that one message could have held, in over 10 of the last 100 landed tasks (a GUESS).

## 2026-12-24: how the decision is measured (519 T53)

- **Weighed**: no measure, as the decision stood, or the guard's own log of notices and refusals.
- **Taken**: the log, read by `make guard-log GUARD=batching`; a refusal judged wrong is read from its session.
- **Reopens**: the log no longer naming the turns a refusal counted.
- **Measurements**:
  - `measurements/results/2026-12-24T03-24-00Z/`: 2026-12-10 to 2026-12-24, 677 notices and 32 refusals; no refusal was read for a misfire.

## 2026-12-24: the guard's faults put to tasks (519 T59, T60, T83, T84, T91)

- **Weighed**: writing the guard's reading as the rule, or keeping the rule as decided and filing the code.
- **Taken**: the text kept and the code to follow. For `bare_read_counted` and `bar_rearmed` the faults are in `why.md`: the words
  looked for outside the command are filed as 519 T59, the turns of other tools the guard never sees as 519 T84; 519 T91, filed by
  the close-out's drift run, repeats 519 T84. `notice_first` is kept on single-call turns, the notice on a batch's first call
  filed as 519 T83. Whether an agent's reads get a window of their own under `window_per_session` is filed as 519 T60.
- **Rejected**: the reading as the rule: no ruling left out a lookup for the length of its output, and it would accept what the
  faults do (`why.md`).
- **Reopens**: what 519 T60 or 519 T83 decides; runs of single Bash greps with multi-line output, read in the transcripts, prove to
  be chains where each output named the next search, so none could have been sent together (519 T59); sessions are seen sending
  single reads they already knew they needed with a lone Edit or WebFetch between each, a serial habit that an aged window would
  leave unrefused (519 T84, T91).

## 2026-12-24: the bar falls by call (519 T53)

- **Weighed**: `bar_rearmed` lowering the bar by 1 for each turn that is no bare read, as the card said before, or for each call.

## 2026-12-24: the coordinating session's turns a wake join this decision (470 T60, 519 T61)

- **Weighed**: an ident of its own for the notice 470 T60 built, or a rule here; and, when it was built, a notice or a refusal, and a
  count read from the transcript or kept by the hook.
- **Taken**: by call, so a batch of three lowers a bar of 6 to 3 where a fall by turn would leave it at 5. No source explains the
  choice; it is a GUESS (`why.md`).
- **Reopens**: a source or a ruling that gives the fall to the turn.
- **Taken**: `wake_turns_noticed` and `wake_count_logged` here (`why.md`): what they ask for is `lookups_together`, at a wake.
- **Taken**: the count read from the transcript, which holds the asked call before the hook runs.
- **Rejected**: an ident of its own: it would state the rule and the reason of this one a second time.
- **Rejected**: a refusal past the bar: a long wake can be right, as for a question from the GM that needs reading, and a refusal
  costs a turn, the thing it counts.
- **Rejected**: a count kept by the hook across calls: it can drift from what happened.
- **Reopens**: a median above 4 turns a task-notification wake over the wakes of the last 100 landed tasks (a GUESS).
- **Measurements**:
  - `measurements/results/2026-12-24T05-30-00Z/`: 1,041 task-notification wakes of 2026-12-17 to 2026-12-24, median 2 turns, 247 past 4.

## 2026-12-27: a builder's turns counted by a target (S2220)

- **Weighed**: S2211's scripts run by hand at each look, or a make target.
- **Taken**: `make builder-turns SINCE=<ISO UTC>`: a fix builder's turns by phase, and the calls our guards refused. `lookups_together` is
  unchanged. The turns it showed to be needless went by `GUARD_EDIT_STATES_REASON.builders_source_at_hand_in` and
  `BUILDER_REPORT_FIXED_FORMAT.written_with_hand_in`.
- **Reopens**: its figures no longer agreeing with the transcripts read by hand.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-27/s2220-builder-turns/results.md`.

## 2026-12-27: the guard's effect on turns and tokens (S2167)

- **Weighed**: what the guard's notice changes in the turns after it, no session without the guard being on record (RN-012).
- **Taken**: `notice_first` and `run_refused` unchanged. After a notice the next turn sends several calls 66% of the time against 48% for like
  turns; over all notices the calls a turn do not rise measurably, and at best 0.3% of turns are saved.
  Answers RN-012 with `notice_first`.
- **Rejected**: a stricter guard: single bare lookups are 3.7% of tool turns.
- **Reopens**: a trial with the notice off for every other builder, the one way to its whole effect, which the transcripts kept cannot give.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-27/s2167-four-measurements/results.md`, section 1.

## 2026-12-28: the notice on a wake's turns is retired (S139)

- **Weighed**: `wake_turns_noticed` kept, its bar of 4 raised, or the notice retired.
- **Taken**: retired, with its setting `WAKE_CALLS_BAR`; `wake_count_logged` stands. The turn after the notice sent several calls 18.6%
  of the time, against 35.7% after any other notice. A task-notification wake takes 2 turns in the median, and 25 of the 325 of 2026-12-26
  to 2026-12-28 ran past 4.
- **Rejected**: a higher bar: nothing shows that the same words work better on a longer wake.
- **Reopens**: a median above 4 turns a task-notification wake over the wakes of the last 100 landed tasks (a GUESS).
- **Measurements**: F494's `measurements/2026-12-25/494-t15-hook-output-cost/results.md`; the wakes by the `coordinator-wake` lines of the
  event log.

## 2026-12-29: each agent has a window of its own (S1294)

- **Weighed**: the window kept under the session id alone, or an agent's id joined to it. This answers what 519 T60 asked, a first attempt.
- **Taken**: `window_per_session` with the agent's id joined. In the agent transcripts kept, 33 of the 34 refusals of an agent counted more
  single lookups than that agent had made in all its turns before; five of them had made no turn at all. The
  last had made two of the three counted in its last six turns.
- **Rejected**: the session id alone: an agent cannot batch lookups that another reader made, so the refusal asks what it cannot do.
- **Rejected**: agents left out of the guard: an agent's own run of single reads costs its round trips as a session's does.
- **Reopens**: a refusal of an agent that counts lookups it did not make.
- **Measurements**:
  - `measurements/results/2026-12-29T16-45-00Z/`: 34 refusals in agent transcripts, 33 of them, 2026-12-23 to 2026-12-25, counting others' lookups.

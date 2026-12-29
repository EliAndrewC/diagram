## A standstill is closed by `develop` moving alone (2026-12-28, S2497; the GM)

- **Measurements**: on 2026-12-28 `develop` took nothing from 08:46Z to 12:06Z and from 13:38Z. The alarm went to a helper four times, at
  60, 121 and 180 minutes and at 60, and each ended with `woke 0` (`watchdog.jsonl`): the GM saw it first. From 2026-12-21 to 2026-12-28
  promotion's moves stood 30 minutes or more apart 3 to 12 times a day, an hour or more 1 to 4 times; 6 of those 25 ended within 10 minutes
  of the hour, work waiting in all but two, when promotion was stopped (`lane.jsonl`).
- **Weighed**: a further attempt after 477 T617, 477 T744, 497 T01, 501 T07, 501 T34, S1251, S1844 and S2093, not enough because they settle
  when the alarm is said and to whom, not what ends it: a helper's word that a mend stood on `staging` did. S1251's `Reopens`, an alarm
  while promotion works, was not met.
- **Weighed**: S2460, of the same day and standstill, as the whole answer: it tells at once of a red that no later snapshot can end.
- **Rejected**: its line serves that one kind of red; the first standstill was four new faults one after another.
- **Weighed**: the helper told to stay on it, or the alarm itself going on.
- **Rejected**: the helper alone: its word is what failed. The program counts on.
- **Weighed**: a red of the standstill silenced from its start, or once a helper has the standstill.
- **Rejected**: from its start: work waits whenever promotion is red, so the alarm at 20 minutes would never come and nobody would have the red till 30.
- **Weighed**: a mend's answers judged by a program, or written down.
- **Rejected**: judged: no program can tell whether a mend acts. The command says which build judges and whether the mend changes the tools' own code,
  which the helper of 14:45Z and the session had missed of the cap on tests that start the real git.
- **Weighed**: a hand fix refused without its mend, or told of it.
- **Rejected**: refused: most fixes made while promotion is red mend something else.
- **Taken**: `standstill_owned` and `mend_owed_till_passed`; `progress_judged`, `lane_stall_said` and `desk_answers_first` as they now read.
- **Reopens**: a standstill of an hour with no word to the session, or more than one wake a day by it with `develop` moved within 10 minutes.

## A helper started for what was over within minutes (2026-12-28, S2555)

- **Measurements**: 90 helpers in the day to 2026-12-28T16:00Z, 5.0% of its price; 7 of 14 read by hand had nothing left to do (S2536). Of the 13
  times promotion went to a helper as idle, 2026-12-26 to 2026-12-28, its next snapshot began within 5 minutes in 9
  (`watchdog.jsonl`, `lane.jsonl`).
- **Measurements**: of 4 held trees with no builder given to a helper then, 1 had its next builder 9 seconds on, a gap S2199 holds; 3 needed the
  helper. Of 5 reds none was over within 5 minutes. Of 29 helpers on owed items some 4 had one the session closed itself.
- **Weighed**: a further attempt after 526 T20, not enough because other causes: it mended the idle clock where a hold or a repair ends. These
  stretches began at a check's end or a red's: most ended as the runner had restarted onto newer tools, or tested again.
- **Weighed**: 526 T20 rejected a second look: an alarm that is right would come later too. It does, by 5 minutes, for 4 of 13 idle stretches, 3
  of them holds on purpose. A needless alarm then cost a turn and now costs a helper's 250 k tokens of price; `standstill_owned` waits on none of this.
- **Weighed**: every stall waited on, promotion idle and held trees, or promotion idle alone.
- **Rejected**: every stall, and held trees: the GM said of S1780's plan that something valid must not wait, and most of those were valid.
- **Weighed**: an owed item held as long, or asked only as its helper starts.
- **Rejected**: held: 25 of 29 were valid.
- **Weighed**: a line of the lane's asked again too, over half of the helpers' starts.
- **Rejected**: it tells of an event, which no reading finds again; what a program could tell of it is S2566's.
- **Taken**: `desk_answers_first` as it now reads. What came to nothing is a `lapsed` line of `watchdog.jsonl`.
- **Reopens**: promotion idle or an owed item that stood and reached no helper, or no `lapsed` line in a week.

## A builder's end that asks nothing, told by the pool's log (2026-12-28, S2566)

- **Measurements**: from 2026-12-26 to 2026-12-28T17:20Z, 154 of 1,134 ends of run-list builders asked for a wake (`lane.jsonl`), 82 of them of a task
  handed in or withdrawn. In 4 the report asked nothing: 3 of a task so closed (S1784, S1976, S863), their STATE saying `STOP POINT met` with
  no `handed in`, and one with work not met, rightly told.
- **Measurements**: 20 helpers' reports on such ends that read as nothing left to do, read by hand. A program could have told 1, S1976. In 7 another hand had
  done it or was at it, in 3 an open task held the find, and in 9 the helper judged that nothing was owed.
- **Weighed**: a further attempt after 468 T129, 477 T486, T546, 526 T20, S1509 and S2555, not enough because a plain bug: the runner took a builder as
  done by the words of its STATE alone, and S2555 left these lines aside.
- **Weighed**: the ask dropped as its helper starts, where a task it names is closed or has a builder.
- **Rejected**: of the tasks the 20 name, none was closed as the helper started, and two had a builder. "Take S2352 early" was then done
  and "withdraw S2140" was not, so the name alone does not tell; the words would have to be read, which is the helper's work.
- **Taken**: `woken_only_to_act` as it stands: the pool's log says whether the task is closed, unless STATE names what is not met.
- **Reopens**: an ask or work not met that stood in a report whose end woke nobody, or half of 20 such helpers with a task they name closed at their start.

## A foreground call moved to the background is a job too (2026-12-28, S2508)

- **Measurements**: from 2026-12-25T20:48Z to 2026-12-28T20:40Z the session had 136 foreground calls moved to the background at the cap: 103 ended
  while the turn still ran, 33 opened a turn, 20 of those with no `WAKE_OK=` and 3 of the 20 sent in a turn of the session's own (its transcript).
- **Measurements**: replayed over those days, `one_wake_kept` refuses 78 of 220 jobs, 80 with every moved call counted, and 79 with only those whose
  end opened a turn: of the two more, one job came after a call that had woken the session, one after a call that had not. Both refusals made since S2442 landed were followed by a quiet job, none by the same command in the foreground.
- **Weighed**: a further attempt after S2442, not enough because the rule was too loose: a job was what is sent as one, not what becomes one.
- **Weighed**: the call ended at the cap where its result is not needed. **Rejected**: nobody can tell which that is, and a git write cut off half
  way leaves its lock.
- **Weighed**: only the calls whose end opens a turn counted. **Rejected**: that is known at the end alone, and it spares one refusal in three days for a record of each call's end.
- **Taken**: `one_wake_kept` as it now reads. A refused job sent again in the foreground is known by its command, its token left out.
- **Reopens**: a refused job reworded and sent in the foreground, its end opening a turn, more than once in a week (GUESS).

## One refused batch, three wakes (2026-12-28, S954, `ask:t572-followups`)

- **Measurements**: from 2026-12-12 to 12-18 the lane's log holds 10 lines of a batch waiting on `develop` that woke after the refusal's own: 3 of a
  tip that refused it too, 7 of a tip that answered it (`lane.jsonl`). lane-508's came at 13:33 and 13:52 on 2026-12-15; the session had acted at 13:27.
- **Weighed**: a further attempt after 468 T129, 477 T486, T546, T570, 526 T20, S1509, S1793, S2441 and S2566, not enough because too narrow: each
  marked the lines it had met, and 477 T570 left these by name.
- **Rejected**: a wake at the first tip that refuses it too: that tip may be any filing, so it says nothing of the session's own mend.
- **Taken**: `woken_only_to_act` as it stands: both lines are `info`, as the round arbiter ruled on 2026-12-15. A batch formed again already still
  wakes when a tip answers it, since only the session can end that one.
- **Reopens**: a batch left waiting past an hour because the session was not told again.

## The token kept the wakes of filings (2026-12-28, S2570)

- **Measurements**: `make screen-turns` gave 8.6 an hour at S2442's first look, 70 minutes after it landed, and 3.4 over the 6.2 hours to
  22:18Z. Of the 13 turns since that a job's or an agent's end opened, one came of a job sent in such a turn; in the three days before, 77 of 201.
- **Measurements**: from 2026-12-25T20:48Z to 12-28T21:58Z the end of a command with `WAKE_OK=` opened 103 turns. The hook, run over those commands,
  takes 19 as filings, 3 of them beside a `make designate`; read one by one, 18 only asked how the filing had gone, and one used its answer at once.
- **Weighed**: a further attempt after S1532, S2442 and S2442a, not enough because too loose: S1532 let the token keep any filing's wake, as S2442a did, and S2442
  refuses none in a turn of the GM's, where 10 of the 19 were sent. S2442 held the trouble it was for, one matter carried through job after job.
- **Weighed**: `one_wake_kept` in the GM's turns too. **Rejected**: most of those jobs are the answer to what they asked.
- **Weighed**: the 5 s cap raised, since 5 of the 13 were short reads or filings moved at it. **Rejected**: the GM's questions wait behind a call.
- **Taken**: `quiet_job` without the token for a filing, `make designate` beside one among the makes that leave it a filing.
- **Reopens**: a filing's result the session needed next and went without, or a number the GM asked for and was not told.

## A finding filed by hand and closed is not filed again (2026-12-28, S2707)

- **Measurements**: look S2211's finding was refused at 16:36Z, filed by hand as S2542 at 16:38Z, closed at 17:26Z and filed again as S2685
  at 20:58Z, a builder's session for nothing (git log of `specs/`, the task's line).
- **Weighed**: a further attempt after S1419 and S2049, not enough because too narrow: each settled when a refused filing is tried, and
  both left "already filed" meaning an open task.
- **Rejected**: the session taking the file out of `l7r-lane/to-file` by hand: one more step to forget. Any closed task of the header: a
  look or a step found again would never be filed.
- **Taken**: the kept file records when its finding was first kept; a closed task of its header, filed since, settles it (`watch-settled`).
- **Reopens**: a finding filed twice again, or one settled that no task holds.

## A tree held off as stopped early: said as an orphan, or waiting (2026-12-28, S2751)

- **Measurements**: 2 of the 55 trees said as orphans from 2026-12-21 to 2026-12-29 (UTC) stood under a `run-early` hold that named what it
  waited for (`l7r-lane/watchdog.jsonl` joined to the lane log); 532 T25's wake of 2026-12-29T02:34:38Z started a desk helper for nothing.
- **Weighed**: a first attempt: `on_hold` read `make pool-hold` alone, while the status line also read the named run-early holds.
- **Weighed**: passing over every run-early hold, or those alone that name a time or a landing.
- **Rejected**: every one: a hold for the bound alone names nothing to wait for, and the status line shows its tree empty.
- **Taken**: `watchdog_idle_wake` as it stands; the watchdog and the status line ask one function whether a held tree waits.
- **Reopens**: a tree under a named hold said as an orphan, or one whose hold ended left with no builder and not said.

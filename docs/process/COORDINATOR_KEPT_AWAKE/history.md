## The watchdog takes a new build by itself (2026-12-28, S2705)

- **Measurements**: S2556 landed at 17:15Z and the lane's runner served it from 17:17Z, but the watchdog of 16:31:54Z ran on its old build until
  it ended at 20:30Z: 57 session-desks, measure-readers and spec-fidelity runs, 5,210 k tokens, kept their cache an hour, and none after.
- **Weighed**: a further attempt after the entry of 2026-12-24 (`history/08.md`, `make watchdog-restart`), not enough because nothing enforced
  the rule: the command waits for someone who knows that a landed change is served by the watchdog. The cause: a process that outlives its build.
- **Weighed**: the new build taken at every move of it, or once the watch has stood 30 minutes (GUESS).
- **Rejected**: at every move: the kept tools change up to ten times an hour, and a start forgets what the watch holds in memory alone.
- **Rejected**: a line that tells the session to run the command: a wake for what a program does.
- **Taken**: `watchdog_guarded` as it now reads. `make watchdog-restart` stays, for a change wanted at once.
- **Reopens**: a watch over 40 minutes behind the kept tools' program, or something it should have said lost at a `took-build` line.

## Filings whose script a program wrote (2026-12-28, S2442a)

- **Measurements**: three wakes of 2026-12-28 (14:24:14Z, 14:29:29Z, 14:30:55Z), each answered `Done.`, were the ends of notes filed in S2451. Python
  made each script out of an earlier one in the same call, so the hook found no file to read; all three also held a `sleep` before the filing.
- **Weighed**: a further attempt after S1532, not enough because of a plain bug: what the hook could not read, or that slept, was left to wake.
- **Weighed**: such a script read as those it is made from, or every unreadable one run quiet. **Rejected**: the second: a wake needed is lost.
- **Taken**: `quiet_job` reads the scripts it is made from, and a `sleep` before a filing as a wait to file. What the program changed is judged as
  the job runs: a make that is no filing, or a `sleep` after the last one, wakes the session at the end.
- **Measurements**: over the session's 1,983 commands from 2026-12-25T20:48Z, 12 more are read as filings: the six notes of S2451, and six with
  `WAKE_OK=`, which keep their wake.
- **Reopens**: a filing's good end that woke the session with no `WAKE_OK=`, or a result it needed that it did not hear of.

## A stop on the GM's word, made again every two hours (2026-12-28, S2126)

- **Measurements**: on 2026-12-27 the GM had the scheduler off from 06:43:58Z; the waiter woke the session at 08:44:49Z, 10:44:59Z and
  12:45:58Z (`l7r-lane/watchdog-guard.jsonl`), and each time it only made the same stop again: 3 of 14 turns, 2.5 an hour where 1.9 was left.
- **Weighed**: a first attempt at these wakes, which the entry of 2026-12-24 (`history/08.md`) brought with its bound of 120 minutes.
- **Weighed**: a longer bound, or every stop quiet while the scheduler is off, or only one that carries the GM's words.
- **Rejected**: a longer bound: it is as long after the scheduler is on again. Every stop: one made to take up new code would be left standing, the
  fault of 2026-12-24.
- **Weighed**: work waiting read as any commit that `staging` has and `develop` lacks, or as work that has stood an hour (`LANE_HEARTBEAT_S`).
- **Rejected**: any commit: promotion that moves needs nobody, and a filing is such a commit.
- **Taken**: `watchdog_guarded` as it now reads.
- **Reopens**: a stop with the GM's words that stayed quiet with the scheduler on or work standing, or one with the scheduler off made again at
  the waiter's word with nothing waiting.

## A hand-briefed builder's tree given its moment after its end (2026-12-28, S2199)

- **Measurements**: 17 of the 54 trees said as orphans from 2026-12-21 to 2026-12-28 had a hand brief, or that builder's end, under 10 minutes
  before the wake (`l7r-lane/watchdog.jsonl` joined to `builder-pool.log`); 525 T05's wake of 2026-12-28T00:17:13Z came 4 s after its end.
- **Weighed**: a first attempt: 503 T101 gave the moment to run-list builders alone, whose end the lane's log holds.
- **Weighed**: the clock run from the builder's end alone, or from the hand brief too.
- **Rejected**: the end alone: a tree briefed again has no builder up for some seconds.
- **Taken**: `watchdog_idle_wake` as it stands, its 10 minutes counted from the later of the hand brief and the builder's end.
- **Reopens**: a hand-briefed tree left with no builder that was not said within 20 minutes of its end.

## Builders past a count lowered under them (2026-12-28, S1891)

- **Measurements**: of the 6 wakes over the builder count to 2026-12-28, 3 followed the count being lowered with no
  builder started since (2026-12-24T10:51Z, 2026-12-26T08:10Z and 12:10Z, `l7r-lane/watchdog.jsonl` beside `builder-pool.log`), which no
  act could mend. From 2026-12-20 to 2026-12-28, 99 in 100 waits from one compiling builder's release to the next were under 55 minutes.
- **Weighed**: a further attempt after 511 T21 (`history/07.md`), not enough because too loose: it compared the builders with the count now in
  force alone. The start past the count told by the number rising between two checks, or by the count each taken tree's line carries.
- **Rejected**: the number rising: a builder back in a tree it held raises it with no new task started.
- **Taken**: `watchdog_idle_wake` as it now reads. A wake for a builder started past the count stands at 10 minutes.
- **Reopens**: a builder started past the count and not said, or one hung under a lowered count found by hand first.

## A helper's scratch in a folder of its own (2026-12-28, S1959)

- **Weighed**: a further attempt after S1925, not enough because too loose: it let pass any path that opened `/tmp/desk-`, so on 2026-12-26 a
  helper's `rm -rf /tmp/desk-*` took about 20 files of other helpers' scratch (`watchdog.jsonl`, 14:28:40Z).
- **Weighed**: patterns refused alone, or a folder for each helper too, which the guard knows.
- **Rejected**: patterns alone: a helper could still delete another's file by its full name, a name two of them may both choose.
- **Rejected**: a pattern let by inside the helper's own folder: `rm -r` of the folder does as much, and one plain form is easier to keep to.
- **Taken**: `desk_deletes_nothing` as it now reads. The number is the time of the start, never given twice, as a count would be once a folder is
  gone. A helper started with no folder, by a watchdog that runs older code, may delete any scratch of the desk's written out in full.
- **Reopens**: a helper that deleted another's scratch, or one refused its own.

## The watchdog's own waiter ended by its hook's time limit (2026-12-28, S1993)

- **Measurements**: the lock taken at 2026-12-25T16:57:22Z was last seen held at 2026-12-26T16:57:19Z, the 24 hours of the entry's `timeout`. The
  finding (16:59:34Z) went to the desk, and at 17:02Z the lock stood free. The watchdog's longest run on its log is 5.8 hours.
- **Weighed**: a first attempt: the waiter replaced at every Stop, or only once old.
- **Rejected**: at every Stop: each new one counts its 3 minutes from its own start, so turns that end close together would hide an outage.
- **Weighed**: an old waiter that ends by itself, or only once another waits for its lock.
- **Rejected**: by itself: nothing would watch till the next turn's end.
- **Rejected**: a longer `timeout`: it moves the hour and mends nothing.
- **Taken**: `watchdog_guarded` as it now reads, and `desk_answers_first`: a waiter gone all the same wakes the session, whose turn's end starts one.
- **Reopens**: a `guard-gone` finding with no kill of the session's processes behind it, or more than one `aged` line a day.

## What asks nothing is kept, and news for the GM is told together (2026-12-28, S2441)

- **Measurements**: from 12:00Z to 14:00Z on 2026-12-28, 8 of the 21 turns that the GM did not start were the watchdog's: three of a process change's
  damage whose task was filed, one of its own waiter gone, three of news, the last with one matter told twice (`watchdog.jsonl`).
- **Weighed**: a further attempt after 468 T129, 477 T486, T546, T547 and T558, 524 T13, 526 T20, 531 T02, S1509, S1532, S1780, S1793, S1828,
  S1832, S1842, S1844, S1877, S1886, S1925, 529 T06 and S1993, not enough because too loose: each named what may skip the desk. 529 T06's
  Reopens was met, a wake that asked nothing. S1993's one was foretold: a guard begun before it landed ran out its 24 hours.
- **Weighed**: damage logged alone, or handed to a helper.
- **Rejected**: a helper: the task is filed before the damage is said, so it would find nothing to do.
- **Weighed**: the watchdog's waiter gone, logged or said after some hours.
- **Rejected**: logged alone: with no turn the watchdog could then die unseen. Said once it has been gone an hour.
- **Weighed**: which news waits: told by the helper's word, or by the kind of ask it had.
- **Rejected**: none, since the GM said of S1780 "it's bad to wait!" and S1844 had it that "a true finding would wait": both are of findings that
  somebody must act on, and those go at once still. Of news nothing is done while it waits. The GM was told that news would
  be given together, and has not approved the 4 hours: a question on them was cut by `escalation-check`, as a setting.
- **Rejected**: by the ask: one on a slow run may find a stopped lane.
- **Taken**: `asks_nothing_kept`, and `desk_answers_first` and `GM_ESCALATIONS_FILTERED.gm_news_kept` as they now read.
- **Reopens**: work that stood still told late since its helper wrote `GM:`, or a watchdog that died unseen with its waiter gone.

## One repair carried through a chain of the session's own jobs (2026-12-28, S2442; the GM)

- **Measurements**: 139 turns from 2026-12-25T20:48Z to 12-28T14:56Z were opened by the end of a command, 89 with `WAKE_OK=`, 50 without; 95 of those
  commands were sent in a turn that the GM had not opened (counted 2026-12-28, the session's transcript).
- **Weighed**: a further attempt after S1532, S1780, S1844 and S1877, not enough because too loose: S1532's `WAKE_OK=` had no bound, and S1780's
  `BY_HAND_OK` opens as many commands again and stood in each job of the stopped promotion; and other: S1844 took the wakes of the watchdog and
  left the session's own jobs with it, and S1877 mended the count, not the wakes.
- **Weighed**: every second `WAKE_OK=` in 30 minutes refused, or any further job in a turn that a job's end opened.
- **Rejected**: the token alone: half the wakes had none, 56 of the 125 refused stood in a turn of the GM's, and 3 of 6 sound uses were stopped.
- **Taken**: `one_wake_kept`, whatever the job runs. Replayed over those days it refuses 73 of 214 jobs, 18 of them without the token.
- **Weighed**: a job counted when sent, or once the call has passed. **Rejected**: when sent: a command mended after another guard's refusal
  would be the second.
- **Weighed**: the unfiled hold passing a file under two minutes old, or seeing the filing. **Rejected**: the age: a file truly left would pass its Stop.
  **Taken**: `wait_for_conditions` also sees a filing by the gate's own program, as the lane's runner files; the Reopens case of "The line
  `UNFILED_OK`, and what a running filing is" (2026-12-24).
- **Reopens**: a matter handed to the desk that came back undone in more than 1 of 10 (GUESS), or over 4 turns an hour that the GM did not start.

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

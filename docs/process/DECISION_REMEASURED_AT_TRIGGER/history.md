## Every decision names its trigger (2026-12-07, 479 request.md, "The GM's request"; 479 FR-011, 479 D12, 479 T05)

- **Weighed**: which kinds of trigger a tool reads: a day, a count of tasks landed, a figure crossing a line, or a case in words; and a
  figure's target run in `make quick`, or in `make process-owed` alone. Refusing what is due, against listing it, is weighed in no source.
- **Taken**: `trigger_says_when_owed` and `owed_not_refused`. Time and tasks landed are the GM's; the figure crossing a line is the
  session's, and the event is the plan's, for a decision waiting on its first case. `why.md` says what each kind is for, and why a
  figure waits for `make process-owed`. Answers RN-062 with `trigger_says_when_owed`. Answers RN-095 with `owed_not_refused`.
  Answers RN-136 with `trigger_says_when_owed`. Answers RN-224 with `trigger_says_when_owed`.
- **Reopens**: a decision found out of date by hand whose trigger could have been one a tool reads.

## The count starts at the last measurement's commit (2026-12-07, 479 T40)

- **Weighed**: a landings trigger counted from a day, or from the commit the last measurement was taken at.
- **Rejected**: the day: `REVIEWER_CALIBRATION`, measured again on the day its count began, could be cleared only by moving that day to the
  next, and the landings of the rest of the day fell in neither count.
- **Taken**: `counted_from_last_measurement`, the day kept as the start where no commit can be read.
- **Reopens**: a decision measured again that still reads as owed though its last line names a commit held here.

## A landing is read from the box (2026-12-21, 490 T14)

- **Weighed**: landings counted by the subjects of the commits that tick tasks, or by the ticked boxes themselves.
- **Rejected**: the subjects: only one was read, and the lane had stopped writing it. On 2026-12-16 a range held 22 commits with it against
  207 with the newer one, and no landings trigger had come due.
- **Taken**: `landing_is_a_ticked_box`. Two decisions came due at once, one with 877 tasks landed and one with 455 (490 T14's plan section).
- **Reopens**: a task that landed and is not counted.

## Counted on develop, and a task's own file counted (2026-12-24, 498 T23 and `8f44fde02c`)

- **Weighed**: landings counted on `origin/main`, as 479 D12 and 479 T40 had it, or on `develop`; and a task that is a file of its own,
  which has no box in a task list, left uncounted or read from its file's move.
- **Taken**: `landing_is_a_ticked_box` on `develop` (`8f44fde02c`, with every check that compared work with `origin/main`), and the move to
  the closed folder read as the tick (498 T23). `why.md` gives the reason for each. The two commits record no option refused.
- **Reopens**: a landing on `develop` that never reaches `main` and is still counted. Set here, no source giving a trigger.

## One change's check reads no landings (2026-12-23, 511 T09)

- **Weighed**: whether the check of one filing also reads what the landings owe.
- **Rejected**: reading them there: two runs took 13.3 seconds of processor time for lines a filing never prints (511 T09's plan section).
- **Taken**: `owed_not_refused` leaves them to `make quick` and `make process-owed`.
- **Reopens**: a due trigger that nobody saw because no run read it.

## An ident of its own (2026-12-25, 528 T77)

- **Weighed**: which decision owns these rules: `REVIEWER_CALIBRATION`, `MECHANISM_ARRIVES_WITH_AUDIT`, `DECISION_RECORDED_WHERE_MADE`, or
  an ident of its own.
- **Rejected**: `REVIEWER_CALIBRATION`: its `remeasured` is one decision's own trigger; these rules serve every decision.
- **Rejected**: `MECHANISM_ARRIVES_WITH_AUDIT`: it asks why a mechanism exists and dates its next audit by a cadence in the audit's entry,
  not by a decision's trigger.
- **Rejected**: `DECISION_RECORDED_WHERE_MADE`: it says when a decision is written down, not when it is measured again.
- **Taken**: this ident, the four rules together because each says when a decision is due; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T08-09-32Z/` - 188 live decisions, 184 of them with event triggers alone; two owed, for five triggers.
- **Reopens**: a rule on when a decision is measured again that this card does not hold.

## A measurement with no base is refused (2026-12-26, S12)

- **Weighed**: what to do with a last measurement that names no `base` under a landings trigger, which left the trigger owed in silence:
  refuse it; say so in the `owed` line alone; or ask a `base` of every decision's measurements.
- **Rejected**: the `owed` line alone: it is read only once the count is due, long after the measurement was written.
- **Rejected**: a `base` of every decision: only a landings trigger reads it, and one live decision has such a trigger (counted over every
  `ident.json`, 2026-12-26).
- **Taken**: `base_named_where_counted`, and `counted_from_last_measurement` now says in the `owed` line that a commit is not held here.
- **Reopens**: a measurement whose commit nobody can name.

## A process change is looked at after it lands (2026-12-26, 529 T06, 529 plan D8)

- **Weighed**: a first attempt at this. Who takes the looks: the lane's runner or the watchdog. What a miss does: undo the change, or file a
  task. How ongoing damage is said: by the lane's `owed` line, or as a finding of the watchdog's own.
- **Rejected**: the runner, which is not up on a quiet day; the undoing, since the GM asked for a task whose place follows the harm; the
  `owed` line, which goes to the desk's helper and need wake nobody (the plan review, round 1).
- **Taken**: `process_change_looked_at`, a fifth kind of trigger under `trigger_says_when_owed`. The changes of the night before were given theirs.
  Answers RN-015 with `process_change_looked_at`.
- **Reopens**: a process change found not to work by hand, though its looks had all passed.

## One agent a day asks what nobody measured (2026-12-26, 529 T07)

- **Weighed**: who asks what a change's own figures cannot show: an agent at every look, one a day over all of them, or nobody.
- **Rejected**: an agent at every look: 529 FR-014 asks one run a day. An agent's file of its own: 529 D8 found that `spec-fidelity`'s verdicts
  and tools fit. Any command the agent names: a tool's commands are seen by no guard, so only reading ones are run.
- **Taken**: `unmeasured_asked_daily`. A run that dies is not tried again the same day, and two such days running file a task (GUESS).
- **Reopens**: twenty changes asked about with no fault ever filed (`make process-looks COUNT=1`), or a harm found by hand that a day's page
  could have shown.

## A trigger names a rule its card has (2026-12-26, S2019)

- **Weighed**: a look's record in `measurements/looks.jsonl` names its rule bare, or `make process-idents` lets that one file name it in full;
  and a trigger whose rule left the card is refused when the card changes, or when the look is filed.
- **Rejected**: the file let off: the rule that a decision's own files write a rule bare lets off no live file but the generated `refs.json`.
- **Rejected**: at the filing: every look of that run is refused with it. No look had been kept since the looks began, on 2026-12-26, for these two causes.
- **Taken**: `trigger_says_when_owed` asks it of the trigger. S1572's had named `first_build_shared`, which S1947 replaced by `unchanged_from_cache`.
- **Reopens**: a look taken and refused at its filing.

## The looks failed where the caller had no SHELL (2026-12-27, S2174, `process_change_looked_at`)

- **Weighed**: a first attempt at this trouble, which 530 T23 brought: its line in the Makefile drops what make sets for itself, and
  that held `SHELL` wherever the caller's environment has none. The watchdog's has none, so every run it started failed with Error 127.
  Keeping `SHELL` for every caller, or giving the watchdog one.
- **Taken**: kept for every caller, in the Makefile. `tests/hooks/test-makefile-layout.sh` runs a target in a bare environment.
- **Rejected**: a `SHELL` given to the watchdog: two other processes beside it hold none, and any caller may lack it.
- **Reopens**: a make target that runs from a session's shell and fails from the watchdog's.

## What already stands is looked at every 30 days (2026-12-27, S2166)

- **Weighed**: a first attempt at this trouble (RN-025, RN-027, RN-054, RN-136, RN-160, RN-222, RN-242, RN-259): the questions reach new
  work alone. Where the look is held: a question in each list, an entry of the audit register, or a `date` here. This decision takes it,
  since what makes something due to be looked at again is its rule; `MECHANISM_ARRIVES_WITH_AUDIT` holds one of the seven kinds alone.
- **Taken**: `standing_things_looked_at`, next due 2027-01-27, 30 days being a GUESS.
- **Rejected**: a question in the lists: each is answered once a task, about that task. An audit entry: 178 of 246 stand overdue.
- **Measurements**: the first look.
  - `measurements/results/2026-12-28T04-30-00Z/` - the seven lists, each made whole; S2247, S2249, S2251, S2253, S2254, S2255 and S2256
    filed, ten structural decisions and most GUESS figures declined. The look is worth taking again.
- **Reopens**: a look whose tasks all end with nothing changed, or a standing fault found by hand that one of the seven lists held.

## The figures left to a person are read by an agent (2026-12-28, S2042, `process_change_looked_at`)

- **Weighed**: a further attempt after 529 T06, not enough because nothing enforced the rule: a trigger could leave a figure to a person,
  and no person was told. An agent that reads them; the day's question made to turn each into a command; or refusing a figure with no command.
- **Taken**: the agent, at the second and third look, and at the first where a miss goes on doing damage. It is an exception to 529 FR-013 and
  FR-014, which give no other agent a part in a look, for two kinds alone: a figure no command can give (529 FR-011), and those already left
  to a person. The GM wants looks measured "cheaply and largely mechanically", so the hand-in refuses a new trigger that leaves a figure to
  a person and does not say why no command could print it. It asks that of the task handed in alone, so no work already landed is held.
- **Rejected**: the day's question: its commands are git's and a few reports, and most of these figures are in the lane's logs and the
  transcripts. The refusal alone: many figures have no command, and it would leave the 260 changes already looked at unread.
- **Rejected**: every first look read: an hour after a landing most of these figures have nothing to count, and it adds half as many runs again.
- **Reopens**: most misses it files found on a second reading to be none, or `UNREAD` of `make process-looks COUNT=1` above 20 (GUESS).

## A time is judged with the machine's load beside it (2026-12-28, S2292, `time_judged_with_load`)

- **Weighed**: a further attempt after 440, S1435, not enough because the rule was too loose: both put right the time of one target,
  `make quick`, and every other time went on being judged bare. What to set beside a time: the processor time of each step, a step nobody
  changed as the yardstick, or the sampler's lines over the same minutes. Which decision takes it: this one, whose looks judge a change by
  such times; `GATE_TIME_ATTRIBUTED`, which books a time to its task; `TARGET_TIME_RATCHETED`, whose ceilings are of runs of a target.
- **Rejected**: processor time: 440 found that it doubles under load too, so a figure in processor seconds gets the load beside it as well.
- **Rejected**: a yardstick step timed at each look: the sampler's stall tells the same, as the four steps show, and costs no run.
- **Rejected**: the two other decisions: neither is about what a change is judged by, and neither would be weighed again with this.
- **Rejected**: a miss let off wherever the load had moved: one far past its line would go unfiled (the plan review). S1435's bound of 2.24
  is kept, past which a time put right came to anything from 3.7 to 36 s.
- **Rejected**: the load written into each Phase line, as S2204 has it for sleep: a sleep is one step's own, and a load is asked of any two
  spans, those before this landing too.
- **Rejected**: `make pace` holding each build against builds at a like load: a crate has few builds by others in a day, fewer at a like load.
- **Rejected**: a load counted as moved from 1.25 times on, as first built: it caught 7 of 24 false misses of steps nobody changed. From 1.1 on it
  caught 18, and excused 8 of 110 slowdowns of 2 (`past-cases.txt`).
- **Taken**: `time_judged_with_load`. A look judges by it, and so does the agent that reads the figures left to a person. Beside their own times say it `make pace`, `make task-time`, `make
  measure-compare`, `make how-sure`, `make builder-steps-cost`, the look at a setting's trial and the watchdog's slow run and climb. Every
  other report of `REPORTS` (`core`'s `measure/time_kind.rs`) says above it that `make sampler-report` prints the load. A trial and a climb
  are not judged by it: the load that a setting or a fuller promotion brings is part of what they show.
  `make measure-compare` also sets tokens a finished task beside each window (S1637). Answers RN-159 with `time_judged_with_load`.
- **Reopens**: a change called good or bad by a time that the load had moved, or three looks in a row that cannot tell.
- **Measurements**:
  - `measurements/2026-12-28/time-beside-load/` - of the 427 looks since 2026-12-26, 81 figures of a time; 5 of the 15 a tool judged come out
    as cannot tell, and 52 of the 66 read by hand stood under a load that had moved as far; and four steps' times by the load

## The processor's speed is said beside the load, and judges nothing yet (2026-12-28, S2306, `time_judged_with_load`)

- **Weighed**: a further attempt after S2292, not enough because no sample held the speed until S2300: the speed in the factor an unchanged
  step is judged by (1 + stall / 12, over the speed to some power), or the speed only said beside the load.
- **Taken**: it is said wherever the load is, with how many samples hold it where not all do, and a look's record keeps it. `make
  process-looks COUNT=1` counts as SPEEDLESS the times whose load holds none.
- **Rejected**: the speed in the factor, for now, since it cannot be told. On the first 23 minutes of samples the four unchanged steps together
  scattered less with it at three powers of the four tried, by ranges that end just under 1. The best power of the first half did
  not hold up surely in the second, and spans held against each other came out no surer. Four powers were tried on the same runs, so that is no proof. The test
  that will settle it was set before the runs it reads: S2330.
- **Reopens**: S2330's test met on a day of samples.
- **Measurements**:
  - `measurements/2026-12-28/speed-beside-load/` - the four steps' times against stall and speed: `speed.py` and what it printed, `speed.txt`

## A record that names its decision already is read as it stands (2026-12-28, S2039, `process_change_looked_at`)

- **Weighed**: a first attempt at a trouble S2019 brought: it put the decision before the rule of every record it read, and the records of
  the first hours held it already. None was known as its own, so 17 looks were taken a second time on 2026-12-26.
- **Taken**: such a rule is left alone when read. The old records were written again bare by S1436, S1450, S2092 and S1577, each for its
  own files. `make process-looks COUNT=1` counts as TWICE the looks on record more than once.
- **Rejected**: the second record of each of the 17 taken out: each is a true reading at its own time.
- **Reopens**: `TWICE` above 17.

## A figure's reader is told where its words are defined (2026-12-28, S2402, `process_change_looked_at`)

- **Weighed**: a further attempt after S2042, not enough because the rule was too loose: the page given to the agent held the figure's words
  and not what they mean. Look 2 at S1330 (`GUARD_EDIT_STATES_REASON.shell_route`) counted a write of `scripts/hooks/lib/build-slot.sh`
  as one of a guard file, which `files_held` does not list, and the task S2402 was filed on it. The card named on the page, or its text copied in.
- **Taken**: the card named, for each change, and to be read before counting. S1330's own figure says now which files it means. Four Python
  programs that did write guard files unasked were found in the transcripts since S1330 landed; each joined its paths from pieces or took
  them from another file, and each ran before S2099 reached `develop`. None was found after it.
- **Rejected**: the card's text in the page: eight cards at a time, for figures that mostly need a line of one.
- **Reopens**: another miss filed on a case that the card of its decision says is none.

## A figure with nothing to count is no miss (2026-12-28, S2400, `process_change_looked_at`)

- **Weighed**: a further attempt after S2042, not enough because other: its reader had no answer for a figure whose occasion never came.
  S1309's floor, one refusal at least of an edit its round never proposed, was read as 0 and filed as ongoing damage. No check of a page had
  run since it landed: research was off. Of the 16 figures filed as unread by then, 7 had nothing to count either.
- **Taken**: the answer `nothing`, neither good nor a miss, its log named; it is asked again at the next look, and at the third is filed with
  those nobody could read. `make process-looks COUNT=1` counts them as NOTHING.
- **Rejected**: S1309's line alone put right: any floor meets a quiet time. The answer `early` widened: it is for a time the figure names.
- **Reopens**: a figure settled as `nothing` though its occasion had come, or a miss filed for one that never came.

## A look counts what is so when it is taken (2026-12-28, S2440, `process_change_looked_at`)

- **Weighed**: a first attempt at this trouble. S2042 had an agent read the figures left to a person; six of them could only give an old number,
  whoever read them. F503.T75's counted the findings of one saved reading, so its first look filed S2426 for faults S2193 had put right.
- **Taken**: `process_change_looked_at` says that a figure counts what is so at the look, and question 4 of `docs/process/tooling-checklist.md`
  asks it of whoever writes one. The six are mended: F503.T75's and S2193's count the guides as they stand; S2215's, S2033's, S2045's and
  S1808's name scripts with fixed dates, and now say to move them.
- **Rejected**: more of the 1,144 figures left to a person mended. Left as they are: those whose script is given its times, or reads all there is; S1309's, which
  says to move its date; S2048's, whose `results.md` is named for its method (its second look counted 0, the file 6); 503 T71's, which holds
  the folder as it stands against a sorted list. S2211's and S2208's scripts begin at a fixed day and have no end: they show a new
  fault, among the days before the change too.
- **Rejected**: a check that refuses a figure naming a saved file: most that name one name a list or a method, and a wrong refusal stops a hand-in.
- **Rejected**: the scripts changed to take their dates: each is the record of how its own results were got.
- **Reopens**: a miss filed over what an old file says, or a seventh such figure.

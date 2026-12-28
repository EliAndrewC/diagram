## 2026-12-23: a list of every builder's steps, judged by another and read by the day (516 T08)

- **Weighed**: the checklists that stood, which ask a task about its approach and none about a builder's time; a new question on one of
  them; or a list of the steps themselves, compared with what the tree runs. Where to ask it: in the builder, at the hand-in, at
  promotion or at validation. Who answers: the author, or another reader.
- **Weighed**: two cases of a step's cost nobody had weighed. The line hand-ins wait in: 501 T91's audit entry stated
  "three flock processes and one more commit a hand-in" and named no waiting, and its waits summed to about 55 hours in a day (RN-242's case, `docs/process/reviewer-notes/part-20.md`).
  Lint: taken out by the GM's ruling in 462's `request.md` (2026-11-28), put back by 464 T123 on 2026-11-30, and taken out again by
  464 T153 (RN-063's case, `docs/process/reviewer-notes/part-10.md`).
- **Taken**: `row_judged`, `taken_out_stays_out`, `asked_at_promotion` and `day_told`, as the task line has them from the GM's message of
  2026-12-23 (516 `request.md`, RN-242). Why at promotion is in why.md's `asked_at_promotion`. Answers RN-042 with `row_judged`.
  Answers RN-042 with `day_told`. Answers RN-044 with `day_told`. Answers RN-063 with `taken_out_stays_out`.
  Answers RN-213 with `row_judged`. Answers RN-232 with `row_judged`. Answers RN-242 with `row_judged`.
  Answers RN-242 with `asked_at_promotion`. Answers RN-242 with `day_told`. Answers RN-242 with `taken_out_stays_out`.
- **Rejected**: a question alone, since the notes that said the same of coverage and of checks moved earlier (RN-210, RN-213) stood
  uncovered: no check asked their questions when the next steps were added. The check in a builder or its hand-in: it would be a
  step of the kind it weighs. Steps standing when the list was made judged one by one first: that would hold the list back, and the
  day's telling names the worst of them.
- **Reopens**: a step met in the builders that neither the check nor the day's telling named.
- **Measurements**:
  - `2026-12-23T15-55-40Z`: every step's minutes on 2026-12-22, the day most rows state, and on the part of 2026-12-23 then gone: the
    line hand-ins wait in had taken more than half of all their time that day.
  - `2026-12-23T17-39-32Z`: 2026-12-22 again, with the calls builders made of the other commands they are told to run: 13 took over
    5 minutes, `make rust-test` 1,046 and `make task-add` 729.

## 2026-12-23: minutes waited on and minutes beside the work are kept apart (516 T08)

- **Weighed**: one figure of minutes for every step, or the waited and the parallel apart.
- **Taken**: `waits_apart`, and `day_told` naming the kind of each step it tells of, from the GM's message of the same day (516's request,
  RN-243). Answers RN-243 with `waits_apart`.
- **Rejected**: leaving parallel steps out of the day's telling: their memory is a cost the task line has read back, and processor
  time one RN-243 has a parallel step judged on. Taking a step for parallel because it was built to run so: most plan reviews were
  dispatched with nothing left to do beside them.
- **Reopens**: a ruling of the GM's, or a day's figures that show a parallel step slowing the builders by its load.

## 2026-12-26: asked first at promotion, not last (525 T02)

- **Weighed**: the check left after the others, or placed by `GATE_PREFLIGHT_FIRST.promotion_cheap_first`.
- **Taken**: placed so, which puts it before anything compiles. `asked_at_promotion` stands: it is promotion's and no builder's.
- **Rejected**: last, where it stood to use the program the checks had built: it runs on `develop`'s kept tools since a209f79190.
- **Reopens**: the check needing a program that only the batch's own build gives.

## 2026-12-26: a file moved with its text is the same step (503 T58, repair r730)

- **Weighed**: the promotion that moves the builders' files building its own program for this check; every moved file's row judged
  again; or a file known by its name, whatever folder holds it.
- **Taken**: the last, in `row_judged`. A move adds nothing a builder pays for.
- **Rejected**: a build of the promotion's own: promotion runs `develop`'s kept tools on the GM's word of 2026-12-24 (a209f79190). Eight
  rows judged again for a changed path: the reader would weigh rules that did not change.
- **Reopens**: two files that builders read needing one name in two folders, which is refused.

## 2026-12-26: asked in the builder of a change that touches these files, refused by the reader (S1904)

- **Weighed**: `make builder-checks` asking this check where a change touches what builders are told, of that change's own steps alone;
  or promotion alone, as it stood.
- **Taken**: promotion alone. `builder-step-check` refused the step; `asked_at_promotion` stands.
- **Rejected**: the step in a builder. 13 batches were red in this check from 2026-12-24 to 2026-12-26, and 5 of the last 20 lane repairs
  were for it. Of those five it would have spared at most three (r719, r728, r729: 92 minutes from ejection to report). r715's fault was
  mended on `staging` 5 minutes after the red, and r730's tree edited the check itself, so its red would not have counted. The cost, by the
  reader's reckoning, is up to 29 minutes a day over every builder (1,907 runs on 2026-12-25), and a new step's author would also wait there
  for a verdict. Promotion asks it first, in seconds, before `develop` moves, so no other builder meets the fault.
  The dear part is the ejection, which S120 and S1303 spare where a mend already stands on `staging`.
- **Reopens**: S120 and S1303 landed and such repairs still coming, with a step that keeps its green, holds nobody for a verdict and is
  shown to tell a builder only of its own change.

## 2026-12-28: a page past its row told to the builder who grew it (S2208)

- **Weighed**: a further attempt after S1904, not enough because nothing was changed there: promotion alone went on asking, and its reopening
  case has come: S120 and S1303 landed, and repairs r738 and r740 were for a page past its row. The ways: the whole check in a builder;
  promotion passing such a red on to a repair; the row's bytes raised by hand each time; or a note in the size check.
- **Rejected**: the whole check in a builder, which S1904's reader refused. Promotion letting it through: every builder would read
  the longer page until someone cut it, and `row_judged` says a page is weighed before that.
- **Taken**: `own_page_told`, by S1904's three conditions: the green is kept, nobody waits for a verdict, and a change hears of its own
  growth alone. It starts no program and adds no step; the size check reads the list only where such a page changed. A command named in the
  brief and a new step of the hand-in are still met at promotion (S1958).
- **Reopens**: a promotion red over a page whose builder was told and went on, twice in a week: the note is not read.
- **Measurements**: `docs/process/BUILDER_STEP_WEIGHED/measurements/2026-12-28/s2208-promotion-reds/results.md`.

## 2026-12-27: an ask in a file the brief points to is a step (S1913)

- **Weighed**: a further attempt after 516 T08, not enough because nothing enforced the rule: it says that what a builder is told to read is
  a step, and the check read commands and known pages alone. The ways: the brief's commands alone, as it stood; the bytes of all the brief's strings; or the files it points to, each with its size.
- **Taken**: the last, in `row_judged`. On 2026-12-26 the reader refused 529 T01's step, its repair (r729, e0d970ce12) took the command's
  name out of the file the brief writes, and the check went green with the ask still made. Run on that commit, the old check is green
  and the new one red on `rule.rs`. The two files pointed to today stood before the check could see them, so the brief's row states their
  sizes with no new verdict.
- **Taken**: every verb the recipe of `make builder-checks` asks of the gate is a step, not `rust` and `check` alone. The check had also
  stopped seeing the verbs asked through the recipe's own function, since that function's body came to hold a `}`: eight listed steps were
  noted as run no longer, and a ninth added the same way would have passed.
- **Rejected**: all the brief's strings, most of which are refusals said to the session. The documents a procedure names: they reach the
  builders of that kind alone, in place of the default's steps.
- **Reopens**: an ask that reached builders by a file this does not see, or one made of more builders with no new words, which it cannot see.

## 2026-12-28: the steps that stood before the list are judged (S2256)

- **Weighed**: judging only rows whose `later` gave no reason, or all 58 never judged; leaving a refused step's row unjudged until it goes.
- **Taken**: all 58, by `row_judged`'s own reader: 31 kept, 27 refused. The refusal stands on the row while the step runs, naming the task
  that acts on it (S2274 to S2279, S2289). The brief, kept at first, was read again once S1913 put `points_to` on its row, and refused. `builder-done`'s own waits and builds, gone since 516 T01, now say `out`, so `taken_out_stays_out` holds
  them.
- **Rejected**: taking the refused steps out here: each loses something its reader names, which its own task weighs first.
- **Reopens**: a refused step found worth its cost by its task, whose row is then judged again.
- **Measurements**: `docs/process/BUILDER_STEP_WEIGHED/measurements/2026-12-28/s2256-standing-steps/results.md`.

## 2026-12-28: a new step, or an ask of the brief, told to the builder who added it (S1958)

- **Weighed**: a further attempt after S1904 and S2208, not enough because S1904 changed nothing and S2208 told of the pages alone and left
  the rest to this task. The ways: the whole check in a builder; a check of its own for these sources; or S2208's note, widened.
- **Taken**: the last, in `own_page_told`, by S1904's three conditions as S2208 met them. The size check compares the hand-in's sources, the
  brief's and the recipe of `make builder-checks` with the change's base, only where one of them or a document under `docs/` moved, and
  says what the change itself added that no row covers; a new page with no row is told too. A step whose knob a change turns on by default is still met at promotion alone.
- **Rejected**: the whole check in a builder, refused by S1904's reader; a check of its own, which would be a new step. Telling of a row
  that waits for its verdict: no promotion was red over one to 2026-12-28.
- **Reopens**: a promotion red over a step or an ask of the brief whose builder was told and went on, twice in a week. S2228's builder was told
  of a page (2026-12-28, repair r748) and handed it in all the same: the first such case, which counts toward S2208's own line.

## 2026-12-28: the brief sends a builder to its rule only where that may no longer fit (S2289)

- **Weighed**: a further attempt after S2256, not enough because it only judged: it refused the brief's row and left the mend to this task. After
  S1913, which made the file visible to `row_judged` and changed nothing of when it is written.
- **Weighed**: the file for every task that names a rule, as it stood; for any change since the filing; for a change of the named rule or a
  rule added near it; for the first of these two alone; or no file.
- **Rejected**: any change, history entries among them: refused by the reader, who found no work that the file had changed.
- **Taken**: the third, on the GM's words of 2026-12-25 that a rule be rechecked as its task starts. The files gone took 60 minutes a day.
- **Weighed**: the reader refused the fourth, and then the third with those words before it: they are tentative and weigh no cost, no work was
  found that the file changed, and `make decide` could say it. It would have this narrowing land all the same. So the row stays refused, and
  whether the file stays at the start is put to the GM.
- **Taken**: `minutes_day` left at the guess of 5, the row's `measured` giving the 26 measured: a refused row that states more minutes stops
  every promotion, and this step asks less than it did.
- **Reopens**: the GM's word on the recheck, or a week in which no builder names another rule by the file.
- **Measurements**: `docs/process/BUILDER_STEP_WEIGHED/measurements/2026-12-28/s2289-rule-file/results.md`.

## 2026-12-28: the brief's row, refused twice over its rule file, is adopted by the round arbiter (S2310)

- **Weighed**: a further attempt after S2289, not enough because other: it left the row refused, and its minutes at the old guess, for the
  GM's word. escalation-check settled without him that the recheck stays at the start.
- **Weighed**: a second reader refused the file: chances counted and no fault, `make decide` could tell it, and rules added near the named one
  take 14.0 of its 24.0 minutes. The arbiter was asked to choose between the row as it stands, the named rule's own change alone, or no file.
- **Taken**: the row as it stands, at the 26 minutes a day measured: 529 FR-005 names both kinds of change and puts the recheck before
  anything is built. S1918 moved to a rule added near its own, so that does happen, though the file did not show it.
- **Taken**: a confirmed change is not told again: `PROCESS_CHANGE_NAMES_ITS_RULE.confirmed_at_the_start`.
- **Reopens**: a week in which no builder names another rule by the file, by S2289's look. Weigh first then telling of the named rule's own
  change alone, with FR-005 amended to match.

## 2026-12-28: a new step says what it should take (S2296)

- **Weighed**: a further attempt after S2256, not enough because a question was missing: the checklist asked what a step costs and never what it should cost, so a step could be adopted at any multiple of need.
- **Taken**: `should_stated`, asked of rows added or moved. The four-hourly look holds finished tasks to the same figure
  (`TARGET_TIME_RATCHETED.steps_walked`).
- **Weighed**: 516 T08's `day_told` named `reach-pick` and `shared-build` as having no row, for each day from 2026-12-25 to 12-27 (the lane log's `builder-steps`
  lines), and no row came: it wakes the session with a list, nothing files what is left undone, and its fault is `nothing enforced the rule`. The walk
  asks of each by name and files the one with no answer. `day_told` stays: it sees the steps that no median task meets.
- **Rejected**: every row refused until it has a sum. The rows that stood before have none but two, and promotion would stop for all of them.
- **Rejected**: a closed `task` refused at promotion. It would turn a change red that touched no step; the look names it.
- **Reopens**: a new row whose sum its reader passed and a walk then found wrong.

## 2026-12-28: the steps that stood before say what they should take (S2311)

- **Weighed**: a further attempt after S2256 and S2296, not enough because other: S2256 judged the rows and wrote no sum, and S2296 asked one of new rows
  alone and left the 51 to this task.
- **Taken**: a sum on each row by `should_stated`, unchanged. What git says has changed is counted once a run, on one row, since one answer can serve every check.
- **Rejected**: a git status on each check's row. Every cheap check would then stand within its sum while the run asks the same thing seven times.
- **Rejected**: leaving `takes` out where only the clock is known. The row says which it is.
- **Reopens**: a walk that finds a sum wrong, or the processor seconds of the hand-in's steps, which their lines hold since S2298.
- **Measurements**: `docs/process/BUILDER_STEP_WEIGHED/measurements/2026-12-28/s2311-should/results.md`.

## 2026-12-28: the record of an apply is no carry (S2341)

- **Weighed**: a further attempt after S2311, not enough because a plain bug: it found that an apply writes a record under the name of the step `carry`, and
  left the two readers, `make builder-steps-cost` and the look's walk, to this task. Both knew a line by its command and step alone.
- **Taken**: both leave out the lines whose `src` is `overlap`; `should_stated` and `day_told` are unchanged. The row of `builder-done: carry` had been stated from the
  same count: 26.3 min and 6.8 GB-min over 304 runs on 2026-12-22, where it said 56.6 and 13.7 (`make builder-steps-cost`, before and after).
- **Rejected**: another step name for the record. The lines written so far would still be counted, and `where_time` reads them by that name.
- **Rejected**: only the lines whose `src` is `hand-in`. The steps of `make builder-checks` are written under other names, and a new one would go unseen.
- **Reopens**: another record written under a builder's command with the name of a step.

## 2026-12-28: a task's section is read from its own file alone (S2336)

- **Weighed**: a first attempt at `make plan-section`, whose row S2311 found 12 times above its sum. Taken apart, it read and parsed all 614 standalone task
  files, twice over, to print one. The launcher's look for the build that fits the tree, 0.5 of a processor second, was no part of it: its recipe names the
  kept build already. `make switches` did pay it.
- **Taken**: by `should_stated`, unchanged: the program holds the file of the task asked and no other, and a lookup of where one standalone task's file stands reads
  that file alone. `make switches` runs the kept build. Processor seconds, by hand, the middle of three: `make plan-section` 0.59 to 0.19, `make switches` 0.75 to 0.17.
- **Rejected**: every recipe that only reads sent to the kept build. A command that a tree adds is not in that build, and the launcher finds the tree's own only by the look it
  would skip; the gate's checks judge and must run it.
- **Rejected**: the same for `CITED=1`, which prints the sections a task's own names and so has to look in the others.
- **Reopens**: a section a builder needs that stands in another task's file, or a read of the kept build found stale.

## 2026-12-28: the first row added since the sum was asked, and its step made cheap first (S2352)

- **Weighed**: a further attempt after S2296 and S2311, not enough because other: S862's row for `check make-lists` was written beside them with no sum,
  and promotion was red on it. A sum for the step as it stood; or the step made to ask what the run holds already, then the sum.
- **Taken**: the second, by `should_stated`, unchanged. A reader had refused a sum of the first: the recipe's line asked the disk twice, and the check
  again for each file, what S2320 has the run read once. The line now takes 0.012 processor seconds for 0.12 (3 rounds of 20 runs each, at a load of 46),
  and the check 0.03 to 0.10 for 0.4 to 0.7 (by the load, 34 to 52). `check feature-sets` asked the disk in the same way, and is mended with it; its row's figures are S2311's.
- **Rejected**: a check that a step's code takes the tree read. One reader found it, and a grep names the two steps that were left.
- **Reopens**: a step of `make builder-checks` added after this that asks the disk what changed.

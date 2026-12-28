## 2026-12-28: the check of new ties to the map project has its row (F532.T06)

- **Weighed**: a first attempt: no step refused such a tie before. What it refuses and why is `MAP_DECISIONS_MARKED_APART.new_tie_refused`, with its figures.
- **Taken**: by `row_judged`, unchanged: the row of `check split-ties`, for 171 ties in a day (`measurements/2026-12-28/f532-split-ties/`), asked only where a
  file of code changed. Its minutes a tie are a guess and its time an estimate, both said so in the row; `builder-step-check` judges it as it lands.
- **Reopens**: the step above 0.5 s a run in a day's log.

## 2026-12-28: the format reads the tree only where it writes a file, and has one line a run (S2501)

- **Weighed**: a further attempt after S2274, not enough because other: its row counted from the first file's line, and its reader found 2.0 s a run before it. After
  S2361, which made each reading of the tree cheap and left both in every run. **The cause**: the format said its rewrite to the kept output (`own_writes`) whether it
  wrote or not.
- **Taken**: by `row_judged`, unchanged: the readings are made at the first write (`own_writes::Rewrite`), and one line spans the program whole, so what
  is done before the first file is in the row's minutes and its runs are runs. The whole went from 0.80 s at the median to about 0.31 (`measurements/2026-12-28/s2501-format-lead/`).
- **Rejected**: a line of its own for the lead. It would be a second row to judge, and the step's cost would stand in two places.
- **Rejected**: the step taken out, the test run parsing the changed files in its place. The lead could be cut, and 68 runs a day end there before they wait for a slot.
- **Reopens**: the format's whole above 0.6 s at the median over a day, or its row refused again.

## 2026-12-28: a hand-in writes no line of the usage log (S2537)

- **Weighed**: a further attempt after S2530, not enough because other: it gave the step its row and left the step where it was, and the reader refused it.
  It is a record, and catches no fault. **The cause**: the hand-in was the only place that knew a task had ended when the log was made, and a record put there
  is waited on by every builder.
- **Taken**: by `row_judged`, unchanged: the step is `out`. The memory sampler writes the line from the hand-in's row of the pool's log
  (`TASK_USAGE_LOGGED.logged_as_task_finishes`).
- **Rejected**: the row argued again with a count. No fault stands behind it to be counted.
- **Reopens**: a finished task with no line in the usage log, over 1 in 100 in a week.

## 2026-12-28: whether a change is of comments alone is told by the test run, and asked by no step (S2502)

- **Weighed**: a further attempt after S2256 and S2274, not enough because other: the first only judged the step, and the second asked it in fewer runs and kept it,
  since a start of the test run might compile the tree's own l7r-rust. **The cause**: the answer was wanted before a program that already reads the change could be started.
- **Taken**: by `row_judged`, unchanged: the step is `out`. `rust test --reaching` starts on the build there is, and ends before its pick, a lock or a slot where all
  that changed is comments. `L7R_GATE_RUN_AS_BUILT` asks that of the launcher for this program alone, so that its tests' own launchers are told nothing.
- **Taken**: the ask of `staging` goes without the answer. A change of comments that conflicts is refused before its checks, as its hand-in would refuse it.
- **Rejected**: the answer handed from the test run to `BUILDER_LINT=1` and `BUILDER_COVER=1`. Each asks for a compile by name.
- **Reopens**: a change of comments that compiled in a builder, or one of code that ended untested.

## 2026-12-28: a program weighs a step's figures, and a reader's refusal holds nobody (S2625)

- **Weighed**: a further attempt after S2460, not enough because the rule was too loose: a refusal still held promotion, on one reading that does not
  hold still (check-4554, the plan stub's line). After S2438 too, not enough because other: it asked the reader sooner and as openly. After S2310 and S2528,
  not enough because other: each settled one row whose readers disagreed. After S2535, not enough
  because other: it told a builder of a refused row sooner, and the refusal still held promotion. **The cause**: the reader was asked
  seven open questions that all had to hold, sums among them, with no line to rule by.
- **Weighed**: a program alone, which cannot tell a fault counted from an occasion counted; the same check on a dearer model, which split on five of eight steps
  itself; or a program for the sums and a reader for two facts.
- **Taken**: the third, `worth_weighed` added. 15 steps got one verdict each in all of 12 runs, on Sonnet and on Opus
  (`measurements/2026-12-28/s2625-steady-verdict/results.md`), so the reader stays on Sonnet.
- **Taken**: by `asked_at_promotion`, changed: a refusal is filed and stops nobody. This turns back what S2460 rejected: a refused step costs some 5 minutes a day until its
  task takes it out, and a red held 90 finished changes at check-4461.
- **Taken**: `should_stated`, changed: a new row's sum is given in parts that the program adds up, each with a number in its words. It was the reader's to judge since
  S2296, whose trouble was a step adopted at any multiple of need. What goes: nobody asks before the landing whether a size or a rate is right, or whether the sum is what the
  step takes now. The four-hourly look asks it of a step that takes ten times its sum or more (`TARGET_TIME_RATCHETED.steps_walked`), and an inflated sum hides from that.
- **Taken**: faults that came despite a step refuse it (`when`). The reader adopted `common-end.md` in 12 of 12 runs on such a count, which no words of the row showed.
- **Taken**: `reader_notes_filed` added: what a step repeats, and what is for few, is noted and filed, and moves no verdict. Such a thing was found in four pages
  the old check refused, the four its runs split on: the fact was steady, and whether it should refuse a whole page was not.
- **Rejected**: the page read before the two answers. Sonnet then argued from the page and refused `fix.md` in 6 of 6 runs, where Opus adopted it.
- **Rejected**: a second reading before a refusal holds promotion. It would keep a stop that costs more than the step.
- **Rejected**: figures asked of the rows that stood before. A row is asked as it next asks more.
- **Reopens**: a step whose verdict differs between two readings of the same answers, or one adopted that `day_told` then finds dearer than it saves.

## 2026-12-28: a command is given the time it ran, not the whole call that named it first (S2425)

- **Weighed**: a further attempt after S2084, not enough because a plain bug: it divided a day by the calls, and a call is no run. After S2416 too, which
  mended the same in the four-hourly look's walk alone. **The cause**: two programs each read the calls in their own way, so a mend of one left the other.
- **Taken**: one reading for both, `rust/guard/shared/lane_facts/src/call_time.rs`, by `day_told` and `should_stated`. On 2026-12-28 from 07:09Z to 15:45Z `make decide` goes
  from 186.2 minutes to 118.1, 97.0 of them inside its runs' own lines, and `make rust-test` from 593 calls to 445 runs, 155 s each and not 116.
- **Taken**: `takes` of the five rows read from whole calls is read again, from calls that name no other command: `measurements/2026-12-28/s2425-shared-calls/`.
- **Rejected**: those five by the runs' own lines. The lines began on 2026-12-28 at 07:08Z, and no call since has ended at a load under 22.
- **Weighed**: `minutes_day` and `runs_day` are whole calls of 2026-12-26 still. No whole day has the lines yet, and none of these commands is past `PAST` times its row by it. S2509 does it.
- **Reopens**: a reader of the event logs that gives a call to one command by a way of its own, or a command that `last-run.sh` holds and that writes no lines.

## 2026-12-28: the report's form is printed by a green of the checks, and its page goes (S2531)

- **Weighed**: a further attempt after S2256, S2279 and S2532, not enough because other: the first only judged, the next cut the page and put a small change's three lines first, which its builder
  still read whole, and the last moved two asks onto it. Its reader refused it (builder-step-check-2026-12-28T162403Z). **The cause**: a form that only the end of
  a task needs was a page read at its own cost, by every builder, beside a command each runs just before it.
- **Taken**: by `row_judged`, unchanged: no builder is sent to the page, and `builder-green.sh record` prints the form, the fields kept and their words cut. The brief names the
  headline, and the three fields of a builder with no green run; `common.md` says what a task that waits writes.
- **Rejected**: the form printed by `make builder-done`, as the reader named it: the report is written inside that command, so it would come a turn late.
- **Rejected**: a reader asked again on a reworded row. A builder asks none, and the page's cost stands whatever the words.
- **Taken**: in two landings. With the page deleted here, check-4595 was red: promotion judges with `develop`'s build of the check, which opened the page by its path.
  So this landing ends the check's naming of it and leaves a pointer of a few lines, the row still standing; the next deletes the page and marks the row `out`.
- **Rejected**: the tree's own build of the check at promotion: it held one 12 minutes.
- **Reopens**: the form printed to a builder more often than it saves over one read of the page, or a report that lacked a field.

## 2026-12-28: three refused steps that no open task acted on (S2507)

- **Weighed**: a further attempt after S2445, not enough because other: its command places only a task the row names, and these rows named a closed one or none.
  After S2256 too, not enough because nothing enforced the rule: S2274 and S2278 changed the steps and closed with the rows unread. **The cause**: a task
  that acts on a refused step may close with the refusal standing.
- **Taken**: by `refused_taken_out_next`, unchanged: `rust format` names S2501 and `rust comments` S2502, both refused again on S2274's answers.
- **Taken**: `make wait-reply` read again on what S2278 left, a single wait just before the hand-in. Its row states a busy day, 2026-12-26, from before S2278.
- **Rejected**: a check at the tick that a refused step's task leaves no refusal standing. `steps-refused-a-day-on` tells of such a step a day later.
- **Reopens**: a task closed with a refused row naming it, told of by that figure.

## 2026-12-28: a hand-in's step is read through whatever function writes its line (S2530)

- **Weighed**: a further attempt after S1913, not enough because the rule was too loose: it found the recipe's asking functions by what they do and left the
  hand-in's as three names. After S2403 too, a plain bug: it moved the `lane-start` line into a new function, `after_end`, so the check called
  `lane-start` idle while it ran, and said nothing of `usage`, written the same way. **The cause**: names written by hand of functions that
  stand in another crate. A fourth name, or the functions found by what they are.
- **Taken**: the second, by `row_judged`, unchanged: a function of the hand-in with a parameter `step: &str` writes a step's line. The next one needs no edit here.
- **Taken**: `usage` has a row, which waits for its reader.
- **Rejected**: rows for the parts of `tick` and `keep` that are timed through a closure or a loop: the rows of `tick` and `keep` hold their lines.
- **Reopens**: a listed step called idle whose lines the day's log holds, or a step of the hand-in that only the day's telling names.

## 2026-12-28: the repair's page goes, its three rules said where a repair's builder meets them (S2534)

- **Weighed**: a further attempt after S2279, not enough because other: it gave the repair's rules a page of their own, and its row had no count of a fault. A reader
  refused it (builder-step-check-2026-12-28T162403Z). **The cause**: a rule is written in a page when the command that could say it does not.
- **Taken**: by `row_judged`, unchanged: the page is `out`. `make decide` says where a ticked task's repair writes its section, and the brief's `REPAIR` line that a
  correctness-tier repair mends small things too (468 T91, the GM 2026-12-03). The `CHECKS` line named `make crate-checks` for a coverage red already.
- **Rejected**: a count of either fault, to have the page adopted. The lines cost less than the page and reach the builder at the moment they apply.
- **Reopens**: a repair's builder that writes in an archived section, or files a small thing its red named, twice in a week.

## 2026-12-28: the page of every builder's end is taken out (S2532)

- **Weighed**: a further attempt after S2279, not enough because other: it cut the page to 6,527 bytes and left on it what the commands say as they
  refuse. Its reader refused it again: the faults its row counts are told by `make builder-done` and `make task-add` in the builder's own run. **The cause**: a
  page kept whole for the few rules in it that no command prints. The page cut once more, or no page.
- **Taken**: no page, by `row_judged`, unchanged. The report written in the hand-in's own command and the path of the notes file stand in
  `builder-report-format.md`; a task built already on `staging` in `fix.md`; the `Built here:` line, `ALSO=` and when to file with
  `DETECTION=1` in `common.md`. None of the three pages grew past its row.
- **Rejected**: its passages on where a find is filed, `ONTO_STAGING=1`, a moot repair and `Rule unchanged:` moved to another page. The commands' own replies and
  `make builder-checks` say them, or `docs/process/feature-work/part-1.md` does.
- **Reopens**: builders that take a turn more for the hand-in and after it than on 2026-12-28, or a report that names a task built inside its own and left open.

## 2026-12-28: the fix builder's page keeps only what no command and no other page says (S2535)

- **Weighed**: a further attempt after S2256 and S2279, not enough because other: the first only judged, and the second took out the repairs' passages and
  left two rules that `common.md` or the brief say too, and a form that some fixes alone need. **The cause**: a rule was written into the
  page of a builder's kind each time, whether or not a command that the builder runs anyway could say it at the time.
- **Taken**: by `row_judged`, unchanged: the page goes from 4,512 bytes to 1,757. Said once now: the unseen fault's failing test and the wait for the
  review. The line on a task built already stays, since S2532 took out the page that said it too.
- **Taken**: the form of a small change's section is printed by `make builder-checks` beside the size, which such a builder runs before the section is
  written. `make decide` prints it too.
- **Taken**: what S2023 put in the page for a small change of our process goes too: `make builder-checks` names the entry, the citation and the trigger in one line.
- **Rejected**: the form in `make decide` alone, as the reader named it. It would cost those builders a second run of it, which is dearer than the reading.
- **Rejected**: the cause's three lines left to `make decide`. Its aims ask whether the cause goes, and not for the other sites that share it.
- **Taken**: the two counts the reader missed stand in the row. 7 of 242 changes under 100 lines had a review (`measurements/2026-12-28/s2535-small-sent-to-review/`).
- **Taken**: the page says "your checks", which the brief names, and not the command (repair r756): a refused row that names one more command than
  it did asks more, and promotion refused it (check-4485). Cut so, the row asks less in everything, and its refusal stands until a reader is asked again.
- **Taken**: by `own_page_told`, changed: such a row is told of in its builder's tree. Promotion's red was the first word of it.
- **Rejected**: a refusal that falls once the answers change. A refused row could then be reworded past its reader (S2438).
- **Reopens**: over 1 in 12 of the changes under the bound sent to a review, or a reader's refusal of the row as it stands now.

## 2026-12-28: the row of the tests says its runs again, on a sum that was measured (S2528)

- **Weighed**: a further attempt after S2084 and S2417, not enough because other: S2417's reader refused the row for its sum, a refused row that asks more
  stops promotion, so the row was put back whole to `develop`'s older words (33ea5f49df), and S2084's `runs_day` went with the sum. **The cause**: the 4.5
  had no size or rate behind it. S2424 was to measure that, and is built here.
- **Weighed**: `runs_day` alone put back. It would have ended the filing and left the figures of 2026-12-22, when builders still ran the tests of the crates built on theirs.
- **Taken**: by `row_judged` and `should_stated`, unchanged: the figures of 2026-12-26 and a sum of 5.2 processor seconds, from seven crates timed
  (`measurements/2026-12-28/s2528-tests-row/results.md`). The step stays a builder's: 251 red test lines in 99 tasks that day.
- **Rejected**: the 27 ms a test of the middle crate. What the cheapest crate's take, 17, is nearer to what a test should.
- **Reopens**: the row refused again, or put back to older words.

## 2026-12-28: the page of every builder holds only what every builder needs and nothing tells (S2533)

- **Weighed**: a further attempt after S2279, not enough because other: it took out the light tree's and the repair's rules and left four passages that only some
  builders need, beside rules a guard or the brief says. Its row counted guards' refusals, which are faults a command did tell. **The cause**: a rule was written
  into the one page all builders read each time, whether or not a command or a page nearer the work could say it.
- **Taken**: by `row_judged`, unchanged: the page goes from 9,801 bytes to 7,754. The flow test is told by `make builder-checks`, a guard's suite stands in the
  guards' guide, large scratch in `measurement.md`, and what each research label is in `map-data/CLAUDE.md`.
- **Taken**: the row counts what rests on the page alone, the wait for a check: `measurements/2026-12-28/s2533-waits-kept/`.
- **Rejected**: the passages in the folders' `CLAUDE.md` alone. Those come only with a file opened by `Read`, and many builders read by `cat`.
- **Rejected**: the labels in the brief of a task that draws, as the reader named it. Seven tests of the briefs went red with them, blocks past 2,000 characters.
- **Rejected**: the page taken out whole. Nothing refuses a wait asked in another way before it is cut.
- **Reopens**: a rule moved off the page and broken twice in a week, or a reader's refusal of the row as it stands now.

## 2026-12-28: the measurement builder's page is taken out (S2667)

- **Weighed**: a further attempt after S2279, not enough because other: it cut the page to 2,603 bytes, and the row still counted no fault, which
  `worth_weighed` asks. **The cause**: a rule was written into the page of a builder's kind, whether or not a line of the brief, a command or the
  question list could say it.
- **Weighed**: a count of faults given to the row. The faults it named are told now by the brief's `HAND IN` line and by the push.
- **Taken**: no page, by `row_judged`, unchanged. The rule on figures of time goes to question 3 of the measurement list, which its builder answers,
  and the place for large scratch to the brief's `Scratch` line.
- **Rejected**: in that line, git only in a `git clone --shared` and each copy deleted once read. The block passed 2,000 characters; the sweep takes
  what is left after 3 days.
- **Reopens**: a replay that fills `/tmp`, a git command of a builder that acts on `/diagram`'s own repository from the kept folder, or two
  measurement hand-ins in a week refused or repaired for what the page said.

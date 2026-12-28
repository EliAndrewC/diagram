## A repair rests on the citation its task's earlier commit holds (2026-12-28, S2040, `finished_change_recorded`)

- **Weighed**: a further attempt after 529 T05, not enough because a plain bug: the build half's files were read for the kind `closing-half`
  alone, and a lane's repair is briefed as a fix. r737 was asked for three rules its build half cites, r754 for one its first commit cites.
- **Taken**: the files of every earlier commit made for the task, whatever the kind. A commit is the task's where its subject names it before
  the colon; the file is read as it now stands, so a citation since taken out counts for nothing.
- **Rejected**: a repair briefed by the kind of the work it mends: a landed task's repair has none, and `make builder-checks` knows no kind.
- **Rejected**: a repair of pages alone held for its earlier commits: that work was let in once already.
- **Reopens**: a repair told of a citation that an earlier commit of its task holds, or a change let by on another task's commit.

## A changed rule says beforehand how many past cases it would have caught (2026-12-28, S2302)

- **Weighed**: a first attempt; 529 T02 asked for figures after the work and left what is known before it aside. The GM: "by looking at past
  things and then kind of measuring how many of the past mistakes would have been addressed by this". Only `hooks.md` (5) and `reviews.md` asked.
- **Weighed**: of 162 closed standalone tasks that add or change a rule, 21 hold a word of past cases (observed 2026-12-28, method: a search of
  their files for "past case", "would have caught", "stopped" or "refused", and "replay", not a reading).
- **Taken**: `past_cases_counted`, a seventh question held by the check that asks the six. The counts have one form, so that a tool reads them:
  they go on into the trigger, and each look's record shows them.
- **Taken**: few cases where an agent reads each, at the GM's word: "if we do that by running it on the last 100 tests, that seems pretty
  inefficient". A program's count costs no tokens and is not bounded.
- **Rejected**: asked of work that only serves a rule, of a hand fix, or of an `unsettled` filing: the first adds nothing to catch by, the second
  keeps the six it is judged on, and the third is told by `make decide`, where it asks for the rule.
- **Rejected**: a refusal where under half are caught or over one sound case in ten is stopped: both lines are a GUESS, and the reviewer reads them.
- **Weighed**: what others do, looked up 2026-12-28 in one search: Datadog runs a new detection rule over stored logs before it is switched on
  (datadoghq.com/blog/cloud-siem-historical-jobs), and writers on finance warn that a rule tuned over and over on the same past looks better than
  it is. Read from the search's own summary, not the pages, so fairly sure of the first and less of the second.
- **Reopens**: counts given that nothing lists, or a change whose looks fall far short of the share it named.

## The rule of a change of documents alone is judged once it has landed (2026-12-27, S2228)

- **Weighed**: a further attempt after S2212, not enough because the rule was too loose: it took the wait off a small change and left it on
  the filing checklist, the other form with no plan review that a builder meets often. **The cause**: the review of the rule stood before
  the hand-in for every form that skips the plan review; it goes for this one too.
- **Weighed**: 8 tasks with a filing checklist were judged so on 2026-12-26 and 27, in 12 rounds, 4 of the 8 blocked at first, each for an attempt
  left out and two for "no rule" as well (observed 2026-12-27, method: a script over the `rule_rounds` rows and the task files). S1321 waited 5.8 minutes.
- **Taken**: `small_change_judged_at_first_look` holds for a change with its checklist answered, in the same run and the same shared task.
  Given up: a wrong page may be followed until that look, as after a fix made by hand.
- **Taken**: two faults of S2212's reading, met here since 7 of the 8 were a feature's tasks: a task closed in a feature still open was never kept, and
  the hand-in that closes a feature kept all its closed tasks anew. A closed task is now known in either place, and kept by the commit that closed it.
- **Rejected**: the same for wording alone and for a procedure: neither was complained of, and neither was counted.
- **Reopens**: such a change on `develop` for over a day unjudged, or a page put right after its late look that agents had followed meanwhile.

## A small change's rule: judged before its hand-in, or once it has landed (2026-12-27, S2212)

- **Weighed**: a further attempt after S1836 and S1972, not enough because 529 T03 gave small changes a review of their rule beside the limit
  those two set; after S2037, S2095 and S2117, not enough because each took rounds off that review and left the first one waited for.
  **The cause**: the limit was set on the plan review alone, and the review of the rule is another.
- **Weighed**: 42 changes of 1 to 10 code lines handed in from 2026-12-26 17:07Z to 12-27 03:01Z: all 42 were reviewed, 2.0 minutes each at the mean,
  every one for its rule and none for its plan (observed 2026-12-27, method: a script over the usage log, the review record and git).
- **Rejected**: no judgment of a small change's rule: 55 of 127 were blocked at least once. Of 38 followed in the builders' transcripts 22 wrote no code
  before the CLEAR; the other 16 did, some of it citations and merges alone, so what the review is worth in the work is not known to be small.
- **Taken**: `small_change_judged_at_first_look`, in the run that judges the fixes made by hand. 529 FR-009 has every process change judged, and
  still does. Given up: a wrong small change stands on `develop` until its task is done, as a hand fix's does.
- **Weighed**: a further attempt after S1856, not enough because other: it kept the wait for larger changes, since 34% of their verdicts blocked,
  and a new builder takes 21.9 minutes over what a change's own mends in 3.1. Its count holds here where each late block is a task of its own.
- **Taken**: so a late block that lacks a name alone files nothing, and the rest share one open task. Of 19 small changes judged since S2117, 10 were
  blocked and 4 for an attempt that asks more of the work (observed 2026-12-27, method: the `rule_rounds` rows). A fifth was blocked for
  its reasons. At 60 changes a day the wait costs 120 to 216 minutes (2.0 of review, 3.6 with the mending); one builder a day for some 16 such
  blocks about 68 (GUESS: 21.9 and 3.1 for each further one).
- **Rejected**: the row written at the hand-in: a commit put onto another tip gets a new id, so it is read from `develop`.
- **Reopens**: a small change on `develop` for over a day unjudged, or one in ten of those judged there blocked for what should have changed the work, or their shared task
  taking a builder more than 200 minutes a day.

## The first twenty changes read (2026-12-27, 529 T08)

- **Weighed**: the first twenty by when they finished, or the first twenty whose cost and whose word on what changed were both kept. **Taken**: the
  second: the 45 that finished before had no cost to read.
- **Weighed**: a first question that asks for the right checklist. **Rejected**: "the wrong checklist" is the reason of none of the 84 given.
- **Weighed**: question 6 taken out, as it changed the work of none of the 45 tasks that say. **Rejected** here: a question is dropped on the GM's
  word alone, and the looks read its answer.
- **Weighed**: the reviewer loosened, tightened or left. Its 13 blocks on the twenty were all right and none asked for other code, at 1.4M tokens
  and 4.5 minutes each. The choice is the GM's; nothing is changed here.
- **Taken**: the same reading again once a hundred changes hold a cost, by the `figure` trigger on `make process-changes`. Its reader moves
  the line, or takes the trigger out.
- **Measurements**:
  - `2026-12-27T02-03-05Z`: the first twenty process changes: what the six questions cost, the repeats and their reasons, which answers changed the
    work, and each block of the reviewer's read.
- **Reopens**: a block that the reading at a hundred finds wrong, or a repeat that it finds let through.

## What the questions cost counts the work after a hand-in (2026-12-27, 529 T17)

- **Weighed**: a further attempt after 529 T15, not enough because a plain bug: the count took a usage line's `after` for `true`, where its writer
  puts a time, so a line written after the hand-in took the place of the task's own and the six printed as 0.0. Its test wrote `true` too.
- **Taken**: `after` asked for as there or not, as the log's other two readers do, and the test's lines in the writer's form. `changes_counted`
  stands as it was.
- **Reopens**: a share that `make process-changes` prints and the usage log's lines, added by hand, do not give.

## An attempt left out that asks nothing more is named, not judged again (2026-12-27, S2117)

- **Weighed**: a further attempt after S2037 and S2095, not enough because other: S2037 made the second round shorter and kept it, and S2095 tells
  the builder of the entries to read first, while most attempts that blocked stood elsewhere. **The cause**: a second reviewer was sent to
  see that a name had been added, which a tool can see.
- **Weighed**: 529 T08 left the choice to the GM. Of the 13 blocks it read 11 were for an attempt left out, and none asked for a change to the
  code. The GM, 2026-12-27, to our question: "yes that's fine".
- **Taken**: the reviewer says of each attempt whether it asks more of the work, and `make decide` clears the rule once answer 2 names those that
  do not: `judged_without_a_plan_review`, `rule_verdicts_kept`. Given up: nobody judges the words added.
- **Rejected**: the rule cleared whatever else changed in the answers: a new rule or figure would pass unread. Answers 2 and 3 alone may change.
- **Rejected**: an attempt named after `another trouble:` taken for named: that disputes the verdict, so a reviewer judges it.
- **Rejected**: a rule judged alone settled so, and a plan review not, built first: the GM's word has no such limit, and by the kept rows S2081,
  S1455 and 529 T15 were each blocked by a plan review for this alone. **Taken**: both, the rest of the section unchanged.
- **Weighed**: 489 T90, which rejected clearing more by tool since most edits after a CLEAR changed what a section says. Here such an edit is
  still judged: the reviewer has said beforehand what is to be added, and the tool passes that alone.
- **Reopens**: an attempt marked as asking nothing more that a later task or look shows should have changed the work.

## A figure called ongoing damage is marked in its trigger (2026-12-27, 529 T18)

- **Weighed**: a further attempt after 529 T05, not enough because nothing enforced the rule: the sixth question's page said that the mark settles how
  soon a miss is worked on, and the hand-in asked for a trigger alone. 529 T08 marked five by hand and left the hand-in as it was. **The cause**: the
  answer and the trigger are written apart, and nothing compared them.
- **Taken**: `finished_change_recorded` asks for the mark where the answer names a figure. The answer is read as builders write it: one that opens
  with `None`, or whose first figure is a minor miss, names none unless another is called ongoing damage; any other names one.
- **Rejected**: a fixed form for the answer, asked at `make decide`: the answers written so far would all fail it, and a changed answer voids its
  review.
- **Rejected**: the mark asked of the very figure named: "the third" is the third as the fourth answer lists them, and S1218 lists them in another
  order than its trigger. The refusal quotes the sentence, and its writer finds the figure.
- **Taken**: the 33 older triggers whose task named such a figure and that had no mark are marked here, 34 figures (observed 2026-12-27, method: a
  script over every task file that holds the six, each answer read beside its trigger). So are 10 figures of the 8 more that had landed by the hand-in.
- **Reopens**: a mark on another figure than the answer names, or an answer reworded to `None` only to pass.

## The file on a task's rule has a folder of its own (2026-12-28, S1907, S1919)

- **Weighed**: keeping what a builder wrote in the file past the rule's own text, or refusing a handoff written to it.
- **Taken**: `confirmed_at_the_start` writes it to `l7r-task-rules/`, out of the handoffs' folder, where the cap sent builders to it and the
  next brief wrote over what they left. Why no less would do is in `BUILDER_CONTEXT_CAP`'s entry of the same day.
- **Reopens**: a handoff found in that folder.

## A figure left to a person says why (2026-12-28, S2042, `finished_change_recorded`)

- **Weighed**: a first attempt at this trouble: 247 of the 260 changes looked at left their first figure to a person, and 109 of those named a
  command in their words. Refusing it at the hand-in, which asks the task's own trigger; or in the check of every trigger.
- **Taken**: the hand-in, with `no_command` as the way through.
- **Rejected**: the check of every trigger: it would hold the triggers that stand and eject work already handed in.
- **Reopens**: reasons in `no_command` that a command would have answered.

## The start tells a builder only that its rule may no longer fit (2026-12-28, S2289)

- **Weighed**: a further attempt after 529 T12, not enough because the rule was too loose: it took the ask off tasks that name no rule and left it
  on a program's filing, with a file for every other rule, changed or not. **The cause**: the file was written for whatever could be said of
  a rule, and not for something the builder has to decide.
- **Weighed**: a further attempt after 529 T01, not enough because other: it built the file with no count of what it takes. Its trouble, a rule
  changed while its task waited, stays mended.
- **Weighed**: S1907 and S1919 moved the file to a folder of its own: another trouble, and that stands.
- **Taken**: `confirmed_at_the_start` tells of the named rule's own change and of rules added near it: either can make a rule fit no longer,
  which is what the GM wanted rechecked at the start ("whether that's still valid", 2026-12-25).
- **Rejected**: the named rule alone, or no file, as two readings of the builders' steps asked: the first misses a nearer rule, and the
  second ends the recheck he spoke of. That no builder was found whose work the file changed is put to him.
- **Rejected**: a new history entry told by itself, as 529 FR-005 had it: 15 of 36 builders were told of that alone, and no rule changed for it.
- **Taken**: an unsettled or unreadable rule is left to `make decide`, whose refusal now names the placement checklist, as only the file did.
- **Reopens**: a task handed in with its rule unsettled, or the GM's word on the recheck.
- **Measurements**: `docs/process/BUILDER_STEP_WEIGHED/measurements/2026-12-28/s2289-rule-file/results.md`.

## A task briefed again is told what is newer than its last confirmation (2026-12-28, S2310, `confirmed_at_the_start`)

- **Weighed**: a further attempt after S2289, not enough because the rule was too loose: it compared every brief with the filing, so a task
  briefed again was sent to the file for a change its builder had confirmed already. **The cause**: a confirmation did not say what it was made against.
- **Weighed**: S1907 and S1919 (the file's folder) and 529 T12 (tasks that name no rule): other troubles.
- **Weighed**: the commit found by git from the line, or written in the line. **Taken**: written, as the file gives it. In a tree kept for the
  next builder the line is not committed, and at the hand-in it enters git on a later commit than the one it was made at.
- **Taken**: a line with no commit, or one git does not know, confirms nothing: the filing is compared with, as before.
- **Taken**: the recheck stays at the start, settled 2026-12-28 by escalation-check without the GM: his words name the start, 529 FR-005 says
  before anything is built, and `make decide` first runs after the first code edit.
- **Reopens**: a task briefed again that is told of a change older than its confirmation.

## The attempts at the same files are shown, and a review's bundle holds only what the change wrote in (2026-12-28, S2304)

- **Weighed**: a further attempt after S2095 and S2117, not enough because the rule was too loose: S2095 shows the entries of the rule and of its
  decision, and S2117 settles a block by naming what the reviewer found, a review late. **The cause**: an attempt recorded under another decision is
  tied to the work by the files both touched, and only the reviewer looked there: S2227's was refused for S1811, met by `split.py`.
- **Weighed**: a further attempt after S2037, S2229 and S2101, not enough because other: the first mended the rounds after the first; the second says
  the size only where a section claims to be small; the third took the blocks still owed out of the tick, since it judged other builders' sections.
  `make decide` says the size on every pass, and names this tree's own blocks alone.
- **Weighed**: the entries that name a file the work changes or touches, by their words or by the folder of measurements they cite: 4 of the 88
  attempts that reviewers found left out in 25 tasks, in lists of 5 entries at the median and 27 at most (measured 2026-12-28, method: a script
  over the kept `left_out` rows, each task's commit and the histories). By the path written whole: none of the 88.
- **Rejected**: the entries whose tasks' commits changed two or more of the same files: 23 of the 88, in lists of 23 at the median and 229 at most. A
  list so long is passed over, and it asks git for the history of each file.
- **Taken**: `block_asked` shows the first, twelve at most, and refuses nothing for them: most name the file for another reason.
- **Weighed**: a further attempt after S2010 at what the search is given. **Taken**: `own_entry_left_out`: the bundle holds the decisions that the
  change wrote in, and the tree is searched for the rest. The copy of every decision was 299 files and 5.7 MB a run. Given up: one search is now
  two, and a reviewer who leaves out `--exclude-dir` meets the change's own entry.
- **Rejected**: one search over both places: `--exclude-dir` passes over the bundle's folder of that name too.
- **Weighed**: what `make decide` takes, 6.0 processor seconds a pass: patterns searched over 10 MB of plan and archive, and 27 git calls. **Taken**:
  each pattern asked only of lines that can hold a match, one status and one diff: 1.6 seconds. The reviewer's running of figures stays (feature 239).
- **Measurements**: `measurements/2026-12-28/s2304-decide/results.md`.
- **Reopens**: a review refused for an attempt that names a file of the work and that `make decide` did not show, or a reviewer who met the change's
  own words in the tree.

## A mark counts in any trigger of the task (2026-12-28, S2335, `finished_change_recorded`)

- **Weighed**: a further attempt after 529 T18, not enough because of a plain bug: it read the first named rule's trigger alone. S2312 marked its
  figure in `MARKDOWN_SIZE_CAPPED`, which its field did not name, was refused, and reworded its answer to `None` to pass. **The cause**: a work's
  figures may stand in the triggers of several decisions, and the answer is one.
- **Taken**: the triggers of the task in every decision are read for the mark. The three figures stay asked of the first rule's alone.
- **Rejected**: the triggers of the rules the field names: S2312's would be refused still.
- **Reopens**: a mark in one trigger while the answer names a figure of another.

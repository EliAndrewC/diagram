## The new citations judged too (2026-12-15, 485 T28)

- **Weighed**: leaving a conversion's citations to the claims triage, or judging every one that owes a check.
- **Rejected**: the triage alone: it covers only claims whose decision text moved, so it answered `NONE` for 485 T24, which had added 18.
- **Taken**: `new_citations_judged`.
- **Reopens**: a triage that shows added citations as well.

## The order held by a script (2026-12-16, 485 T56, T133; the GM's words in 485 request.md, on the close-out cost measurement)

- **Weighed**: who holds the close-out's fixed order: the main session, one defined agent (485 T56), one Rust command, the wave workflow,
  or a workflow of its own.
- **Rejected**: the main session: one close-out took it about 25 turns.
- **Rejected**: the defined agent, `close-out-cycle`: 85 to 142 turns a close-out spent on an order that never changes, 25% of five
  close-outs' cost, 7.4M of 29.2M weighted tokens (485 T133).
- **Rejected**: one Rust command: each step's prompt is built from the replies before it, so the script would still call a shell each step
  (`docs/process/audits/close-out.md`).
- **Rejected**: the wave workflow: its units are known before the run, and a close-out's are not (the same audit).
- **Taken**: `order_is_code`.
- **Reopens**: `close-out-runner` taking over half of the tokens in more than half of the last 20 close-outs (a GUESS).

## A text fix applied, not built (2026-12-16 to 2026-12-19, 485 T132, 490 T68, T91)

- **Weighed**: a whole builder for each fix round, a builder with a slimmer brief, or one agent applying the verdict.
- **Rejected**: a whole builder: each round took 14 to 59 turns and 220k to 1,142k weighted tokens, 35% of five close-outs' cost, to read the
  builder's rules, write a plan section and pass its reviews (485 T132). A round for facts the code states cost 2.2M tokens; `fix-reader` and
  a second apply settled six such findings, the apply in 62 seconds (`docs/process/procedures/verdict-apply.md`).
- **Rejected**: the slimmer brief: the plan gates, the brief and the hand-in were themselves the cost.
- **Taken**: `text_fix_applied`; the set-aside facts read once by `fix-reader` (490 T68); a drift finding on the text sent the same way,
  since two such builder rounds took 45% of one close-out's minutes and 48% of its tokens (490 T91).
- **Reopens**: over half of the findings set aside in more than half of the last 20 close-outs (a GUESS).

## Code faults filed, not fixed (2026-12-18 to 2026-12-24, 490 T80, 494 T62, 500 T87, 522 T92)

- **Weighed**: fixing a code fault in the close-out that finds it, filing one task a fault, or one task a source file.
- **Rejected**: fixing it there: 490 T73's two took 6.2 of its close-out's 11.5M tokens and 86 of its 140 active minutes, and the new code then
  drifted from the decision again.
- **Rejected**: one task a fault: 490 T92's five faults of one file stopped its close-out at the feature's task cap.
- **Rejected**: matching a fault to an open task by its key: a builder names it in other words, so 500 T77, T82 and T83 repeated open
  tasks.
- **Taken**: `faults_filed_not_fixed`, the successors' tasks read since 522 T92. 494 T62 credits the one-task-a-file rule to the GM, 2026-12-06;
  his words found of that time (RN-094) ask whether small cleanups should be one task and do not rule it.
- **Reopens**: a filed fault that let a wrong write through before its task was built.

## The scope asked before the hand-in (2026-12-19, 495 T60)

- **Weighed**: asking a conversion's scope at the close-out's record alone, in the hand-in's first pass, or before the hand-in acts.
- **Rejected**: the record alone: 495 T46 and T52 each stopped there with every review passed, after 30 to 45 agents had run, and each needed
  the round arbiter.
- **Rejected**: the first pass: the commit built by then holds the file, so a builder who took it out would be refused again (495 T60's
  plan section).
- **Taken**: `scope_asked_at_hand_in`.
- **Reopens**: a file the hand-in passed and the close-out's record refused.

## A close-out made a task (2026-12-22, 500 T62; the GM's words in 500 request.md)

- **Weighed**: a coordinator's script starting headless helpers in the coordinator's tree, or a docs task of the conversion's feature.
- **Rejected**: the script: it ran in the coordinator's own tree, outside the scheduler's count of builders.
- **Taken**: `own_docs_task`.
- **Reopens**: conversions waiting on their close-outs while light trees stand free.

## The old decision read beside the new (2026-12-22, 500 T85, T98)

- **Weighed**: judging a conversion on its new files alone, or beside the decision it replaced.
- **Rejected**: the new files alone: four format runs passed 500 T58 with a rule narrowed from an engine edit to a `.py` edit, and 500 T60's
  claims were judged against sentences the conversion had just written.
- **Taken**: `old_rules_kept` for the format review (500 T85) and `old_decision_names_the_side` for the drift review (500 T98). A rule lost or
  changed is the condition on which the GM's approval of the full conversion stops (500 request.md, 2026-12-22).
- **Reopens**: the last old-layout decision converted, which leaves neither rule a case.

## Another task's red passed over (2026-12-23, 500 T46)

- **Weighed**: stopping on any red of the tree, or on the close-out's own.
- **Rejected**: any red: 500 T33's close-out stopped on a setting that `staging` held red, which `verdict-apply` had passed over twice.
- **Weighed**: the whole tree checked after each small edit, or once before the filing.
- **Rejected**: after each edit: the four checks together took a median of 113 s over 126 calls, and each edit's own filing 96 s over 87 (measured
  2026-12-23, 500 T46's plan section).
- **Taken**: `own_reds_stop`, one rule for every step, the whole tree judged once.
- **Reopens**: a red passed over that the close-out had caused.

## The same text read at once (2026-12-24, no task; the GM's question and the choice in `docs/process/audits/close-out.md`)

- **Weighed**: one agent at a time throughout; the reviews of one text at once; the second claims pass beside the second format run too; or
  the drift review split over several judges.
- **Rejected**: one at a time: 24 close-outs took a median of 41 minutes (that audit).
- **Rejected**: the second claims pass beside the second format run: that run's fixes would leave a claim no fix round.
- **Rejected**: several judges: one reads a whole bundle in 0.7 minutes.
- **Taken**: `same_text_read_at_once`.
- **Reopens**: a verdict recorded on text a later fix moved, or more than half of the last 20 close-outs taking over 37 minutes (a GUESS: 4 under
  the median of 41).

## An ident of its own (2026-12-25, 528 T12)

- **Weighed**: which decision owns the close-out, whose procedures and agents said that none did: `COORDINATOR_ONLY_ORCHESTRATES`,
  `PLAN_REVIEWED_BEFORE_TICK`, `AGENT_WAVE_THROUGH_WORKFLOW`, or an ident of its own.
- **Rejected**: `COORDINATOR_ONLY_ORCHESTRATES`: it says what the coordinating session may do, and a builder now runs the close-out.
- **Rejected**: `PLAN_REVIEWED_BEFORE_TICK`: it holds a task until the close-out's record stands, whoever makes it and however.
- **Rejected**: `AGENT_WAVE_THROUGH_WORKFLOW`: it lets this workflow name its agent types, and says nothing of what they do.
- **Taken**: this ident, each rule as the code and its sources have it; no behavior changed. The one more format run on text written
  after the last (495 T22) is part of `docs/process/process-format.md`'s stopping rule and is left to the decision that holds it.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T05-22-44Z/` - over 77 close-outs, `close-out-runner` took a median of 35% of a close-out's tokens
    (7% to 59%) and a close-out a median of 2.07M; raw tokens, so not to be set beside the weighted 25% of `order_is_code`.
- **Reopens**: a rule of the close-out found in its code that this card does not hold.

## The findings folded into a task, and the tasks that name the file (2026-12-26, S1312)

- **Weighed**: a further attempt after 500 T87, 522 T92 and 498 T43, not enough because a plain bug: each looked for a task by who filed it, and
  added the one place a case had shown. Open tasks, 519 T62 and 509 T49, held three of the four faults 519 T54's close-out was about to
  file (2026-12-24). Both name the faulted file.
- **Rejected**: every open task's text: over 700 standalone tasks alone, for one judge to read.
- **Rejected**: the tasks the decision's history.md names: a fault newly filed stands in no history yet.
- **Taken**: `faults_filed_not_fixed` as it reads; the list of open tasks takes any whose line, or a finding folded into it, names a claim's
  file, and shows the folded findings.
- **Reopens**: `faults_filed_not_fixed`: a close-out files a fault that an open task held already, or calls one held by a task that does not
  name it.

## Work of the task that never landed passed over (2026-12-26, S1331)

- **Weighed**: a further attempt after 485 T29, 490 T56 and 490 T79, not enough because a plain bug. Each settled which commits are the
  task's own, and still read every ref: 522 T11's close-out of 519 T86 was refused over a put-back (c192b9f405) that `refs/l7r/keep/`
  alone held, committed before the hand-in that landed.
- **Rejected**: every ref that keeps work left unread always: before a later hand-in lands, that work may still be the task's.
- **Rejected**: `refs/l7r/keep/` alone: a hand-in's scratch commit and its first state are kept at refs of their own, for the same cause.
- **Taken**: `own_reds_stop` as it stands. A commit those refs alone hold is passed over once a later hand-in of the task has landed.
- **Reopens**: a commit so passed over whose work was on `staging` or `develop` after all.

## The close-out's own work asked at its record (2026-12-26, S1355)

- **Weighed**: a trouble 500 T62 brought, when a close-out's edits became work of its own with a hand-in after the record; 495 T60 had asked the
  conversion's work alone. Asked at the hand-in alone, after each fix round, or at the record.
- **Rejected**: the hand-in alone: 522 T63's close-out was recorded on 2026-12-24 with 5 files out of its scope, and only the hand-in refused
  them.
- **Rejected**: after each fix round: the drift round, the filings and a builder's round each write too, so each would need its own ask.
- **Taken**: `scope_asked_at_hand_in`, asked by `make procedure-close` too, of the uncommitted work, before it writes the record.
- **Reopens**: a close-out recorded and then refused by its hand-in for its scope.

## The run's own filings among the open tasks (2026-12-26, S1370)

- **Weighed**: a further attempt after S1312, not enough because a plain bug: it finds an open task by its words or the faulted file's path,
  and a fix round's builder may write neither. 522 T60's close-out filed one fault twice on 2026-12-24, 523 T46 by that builder and
  523 T48 by the drift step.
- **Rejected**: the builder's last message naming what it filed: a resume or an odd reply would lose it, and the files stand in the tree.
- **Taken**: `faults_filed_not_fixed` as it stands. Each task whose file the tree adds is on the list of open tasks; so is one filed
  by a round's builder in a tree of its own, whose files are not here, by the report it saved. A round's builder is told the faults
  filed before it.
- **Reopens**: a close-out files one fault twice in the same run.

## A step the runner left out rerun by its name (2026-12-26, S1422)

- **Weighed**: a trouble that putting several steps in one call brought (2026-12-24, 5325295b65): a runner may answer for some of them alone.
  524 T77's returned step 1 of 2, and the resume its stop asked for replayed that stop from the cache.
- **Rejected**: asking the runner again within the same run: a step it ran and did not report would run twice with nobody told.
- **Rejected**: naming the step before it in the stop: a step that ran clean would run again for nothing.
- **Taken**: `order_is_code` as it stands. A resume reruns the step the call stopped at, whether or not the reply held it, and a step
  that hangs on the one before is told what that one returned.
- **Reopens**: a resume given the `rerun` its stop printed that stops again with no call run live.

## A ruling to go on with the drift claims given args of its own (2026-12-26, S1425)

- **Weighed**: a further attempt after 485 T29, 485 T31 and 523 T42, not enough because each opened the way for the one ruling its case
  had met: any on the format findings, an accept of the scope, an accept of the drift claims. 524 T90's `continue` stopped the close-out with no args named, and its trigger, given as an accept's, was refused at the
  record.
- **Rejected**: `make procedure-close` taking a `continue` as `RULED=`: that waives files out of the close-out's scope, which only an accept
  may.
- **Rejected**: the claims a `continue` names passed over in the next run: the session has changed the text since, so they are judged again.
- **Taken**: `order_is_code` as it stands. Every stop on a ruling prints all the args the next run needs, and claims still left are asked
  under a new subject.
- **Reopens**: a run given the args its stop printed that is refused, or stops, for want of another.

## The last run's findings sorted by a command (2026-12-26, S1455)

- **Weighed**: a further attempt after 490 T68, S1365 and S1420, not enough because each mended one of two readings of a finding: the
  runner's, of the last earlier run alone, and that of `make procedure-close`, of them all. Mend the runner's instructions, narrow the record's reading, or give both one command.
- **Rejected**: the instructions alone: an agent comparing text by eye can still differ from the record.
- **Rejected**: the narrower reading: words an earlier run judged would pass as text a fix wrote once they had been gone for one run.
- **Taken**: `order_is_code`, its sort step now `make procedure-sort`, on the record's own reading. 1 of 3 findings of 526 T07's
  close-out had been classed two ways, and its record refused (524 T58).
- **Reopens**: a finding the sort gives as new ground that `make procedure-close` refuses as old.

## Why a runner left a step out, and what its stop says (2026-12-28, S2071)

- **Weighed**: a further attempt after S1422, not enough because it mended the resume and left the step still left out. In the saved calls
  every step told to run nothing had its entry, 60 of 60; the 3 left out were drift bundles owed after a triage's `NONE`, 3 of 29 (524 T48,
  T51 twice), which the runner neither ran nor reported.
- **Rejected**: asking an entry of every step alone: a runner that misread the condition would then write `SKIPPED`, which the script mends at
  the cost of one more call.
- **Rejected**: the script asking for the bundle in a call of its own each time: one more runner after every such triage, to spare 3 of 29.
- **Taken**: `order_is_code` as it stands. The bundle's condition names the case that skips it and says a `NONE` makes it owed; the prompt
  asks an entry of every step up to the first that fails; and a step left out stops as a failed one, its line saying so.
- **Reopens**: a runner that leaves a step out under the new words.

## The claims records kept as written, and an ident's claims triaged by its own close-out (2026-12-28, S1144)

- **Weighed**: a further attempt after 493 T24, not enough because git asks its merge by key of commits alone, and a take reads an uncommitted
  edit by line. 511 T70's resume set back the records its steps had left uncommitted and judged 24 claims again; 511 T57 and 511 T63 gave one claim of a third decision two answers, each settled by hand.
- **Rejected**: the merge by key alone for the two answers: it keeps the touched one over the cleared, but both judgments are paid for.
- **Rejected**: a filing after each record: the one filing a close-out makes was chosen over a median of 96 s each (500 T46), and with
  no claim shared nobody else waits on the records.
- **Rejected**: a lease on each claim, held while a close-out triages it: one more store to keep, for claims whose judging that close-out never does.
- **Taken**: `order_is_code` as it stands. The step that writes a claims record commits it, or stages it in a held tree, and the triage
  asks for the claims citing the ident alone; the others stay owed, counted in what it prints.
- **Reopens**: a resume stopped at its take by the claims records, or a claim given two answers by two close-outs.

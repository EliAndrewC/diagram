# Feature 529: a change to our process names its rule, learns from the attempts before it, and is looked at afterwards

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-25

**Status**: Open

**Affects**: tooling, review process

**Approved**: the GM, 2026-12-25, "yes, I do like your idea where we're naming the rule, an existing one, a changed one, a new one."

**Input**: this feature's `request.md`, whole. His messages are cited by their order: "the first words" (11:46 AM ET), "the second words"
(11:55), "the third words" (12:35 PM), "the period words" (12:40), "the settings words" (12:35 to 12:45), "the split words" (about 1:25 PM)
and "the trial words" (about 1:35 PM). The approval answers the session's six steps, which stand in the paragraph between the two; of the
looks afterwards he said: "So, that probably needs to be part of this feature because it's part of every process change, right?" What is
neither his words nor those steps is listed under Choices.

## Why

The GM has had to ask "over and over again" that we "fix the flaws in the process decision rule and their enforcement that led to us having
multiple rounds of implementation needed instead of just doing the correct thing the first time" (the first words).

The case he raised it on shows the gap. The rule stood already: `COORDINATOR_KEPT_AWAKE.woken_only_to_act`. Its own history holds an entry
from 2026-12-03 (468 T129, 477 T486 and T546), one of 2026-12-24 in no task, and one of 2026-12-25 (526 T20). Two more attempts stand in the
histories of other decisions: 524 T13 in `STATUS_LINE_SAYS_EACH_ONCE`, S153 in `GM_ESCALATIONS_FILTERED`. S1509 is the next. Of that
week's three tasks, the session found, none asked why the one before had not been enough.

Nor does a change come back to be looked at. Of 237 live decisions, 233 name an `event` as their only trigger, which no tool ever finds due
(observed 2026-12-25, method: `jq` over each `docs/process/*/ident.json` with no `retired`).

## Scope

**A change to our process**, "process change" below, is any change to how our process behaves or what it asks: a rule, hook, check, tool, lane
step, checklist or reviewer, a new setting, or what a setting does, whether or not a rule speaks of it yet. Where none does, it owes a new
rule (FR-004). It may be a task or a fix made by hand. Only work that changes no such behavior is none: a file split, a bug that bears on no
rule, or a new VALUE for a setting: "you certainly shouldn't need to go through this full rigmarole every time you, for example, change the
number of builders" (the third words). A value has a process of its own (`spec/02-settings.md`).

In: the pick of the general checklist; the questions a process change answers; the reviewer's own search and what its strictness is worth; the
looks afterwards; the framework for settings.

Out, and not repeated here:

- S1089, S1090, S1103, S1104, S1069 and S1094 to S1102. S1089, S1090 and S1103 land first, and this feature builds on them.
- S1509 and S1532, the further attempt after it, which are only accounted for here (FR-015).
- The process reviewer, which does not exist yet. The looks leave it a record to read.
- Looks for decisions that stand and are not being changed: nothing is filled in backward.
- His questions in the second words on documentation tasks and on moving tasks between features: they ask how things stand, not for this
  feature.
- Named sets of values for the project's modes, such as clearing the backlog, documentation first or critical fixes first: "in the long run,
  we probably want to kind of think about and develop what those profiles are" (the split words). They go to the reviewer notes, and FR-023
  keeps what they would be made from.

## User Scenarios & Testing

- [`spec/01-user-scenarios.md`](spec/01-user-scenarios.md): stories 1 to 4, on a change to our process, and the edge cases.
- [`spec/02-settings.md`](spec/02-settings.md): story 5, on a setting's value, with its own requirements and choices. It stands apart: neither
  half waits on the other.
- [`spec/03-looks.md`](spec/03-looks.md): what is expected, the looks afterwards, and what the reviewer's strictness is worth.

## Requirements

### The checklist

- **FR-001** (US4): Every task picks the general map checklist or the general tooling checklist. The domain in its `KIND=`, `map` or
  `tooling`, is that pick, and no second field is made. There is no default. A filing with no domain is refused, naming both, and an
  open task filed before without one is given one, once. A finding a tool
  files takes the domain of the change it names or of the files it names; where neither settles it, the finding's reviewer says which. The
  plan check stops falling back on the approach checklist, and `TASK_APPROACH_ANSWERED.one_checklist` is changed to say so.
- **FR-002** (US4): The general tooling checklist is the one S1103 cuts. It opens with what "tooling" means here: our whole software factory,
  that is the process and its rules, the tools, hooks, checks, lane, builders and reviews.
- **FR-003** (US1): The questions of FR-004 to FR-007 and FR-011 are one short block of the tooling checklist. Work that is no process
  change answers the first with "no rule" and a clause saying why, which FR-009's reviewer judges, and owes none of the others. Where a
  type's list asks the same thing (questions 3 and 9 of `docs/process/question-lists/hooks.md`), one answer serves both. `answering.md`
  holds for them: a cheap look first, and an answer that can be looked up.

### The rule and its history

- **FR-004** (US1): A process change names, at its filing, the rule it serves, as `<IDENT>.<rule>`, in one of three ways: an existing rule,
  one it changes, or a new one. A new one is one sentence and its place: an existing decision, or a new decision where none fits
  (`docs/process/placement-checklist.md`). The filing refuses a rule that stands on no card. A tool that files with nobody to ask marks the
  rule unsettled, and the start settles it. The marker `` changes `<IDENT>.<rule>` ``, which `check process-idents` reads already, is
  extended to all three ways.
- **FR-005** (US1): The brief that starts the task prints the named rule as it now stands, and says whether its card or history, or for a
  new rule the decision it was to join, has changed since the filing. It also lists the rules added since then that are near it, as FR-006
  has near. Where there is neither, nothing is written. Where there is either, the rule is confirmed or named again in a line before
  anything is built.
- **FR-006** (US1): The plan section says whether this is a further attempt at something tried before, from the history of the rule and of the
  rules near it. One command prints, for a rule, the headings and `Reopens` lines of the entries to look at. Near means: the other rules of
  the same decision; the rules cited in the files the task names; and the entries of any decision that share a reviewer note or a task with an
  entry already found. An entry whose `Reopens` case has come true makes this a further attempt.
- **FR-007** (US1): A further attempt says, of the latest attempt and of each earlier one whose reason differs, why it was not enough. The
  reason is one of the words below, so that they can be counted, or `other` with its own words. The same work mends that reason:

  | why it was not enough | what the same work brings |
  |---|---|
  | a plain bug | the test that would have caught it, and no more |
  | the rule was too loose | the rule reworded on its card, so that the case is plainly inside it |
  | nothing enforced the rule | something that does: a tool first, a checklist question or a reviewer's criterion where no tool can |
  | the wrong checklist was used | what let it be picked, mended |
  | a question was missing | the question, added to the list that should have asked it |
  | a reviewer did not see it | the criterion or the bundle that would have shown it |

  The one exception is an open task that mends the whole reason, was open before this work began and was not filed by it: the answer names
  it, and the reviewer opens it to check. Otherwise the same work mends the reason.
- **FR-008** (US1): The code that carries the rule cites it, and the history entry the work brings names the earlier attempts and the reason,
  in its `Weighed` bullet. The checks that read citations and history entries today (`DECISION_RECORDED_WHERE_MADE`) are extended: a process
  change is not handed in while the rule it names is cited in none of the files it changed, or that rule's `history.md` has no entry naming
  the task. A rule the change removes owes the history entry alone.

### The reviewer

- **FR-009** (US2): The plan's reviewer settles FR-004 and FR-006 for itself, on every process change and not on a sample. It looks for the
  rule that fits, runs the history command and searches the histories in its own words, before it reads the task's answers. A rule that does
  not fit, an attempt left out, or a reason the history contradicts blocks the plan. It judges every "no rule" answer too, and blocks one
  given for work that Scope calls a process change. This is a criterion of the reviewer there is, put in its
  bundle (`REVIEWER_CRITERIA_IN_BUNDLE`), and no new agent.
- **FR-010** (US1, US2): A process change made by hand answers the same block on `docs/process/hand-edit-checklist.md`, in the lines its
  filing already requires. It has the same three looks at the same times as any other change (FR-012): the GM saw no reason for "a different
  threshold" (the third words). It has no reviewer beforehand, so its block is judged under FR-009 at its first look, about an hour after it
  lands, whatever it answered; what would have blocked a plan is filed as a task. That is one agent run beyond FR-014's daily one, shared by
  all the hand fixes whose first look has come due by then. Any other process change that would skip the plan
  review, by a procedure or by a filing checklist, has its block judged under FR-009 before it lands.

### Written out in the parts

In [`spec/03-looks.md`](spec/03-looks.md):

- **FR-011**: the figures a process change writes down beforehand.
- **FR-012**: when the three looks are due.
- **FR-013**: how a look is taken, and what a miss does.
- **FR-014**: the one agent a day that asks what nobody measured.
- **FR-018**: what the reviewer's strictness is worth.

In [`spec/02-settings.md`](spec/02-settings.md):

- **FR-019**: a new value owes none of the block.
- **FR-020**: every setting is given its place.
- **FR-021**: what a setting's own sheet holds.
- **FR-022**: tasks landed an hour judges a value, split by kind of task.
- **FR-023**: a tool takes the figures before and after.
- **FR-024**: the general sheet is the fallback.
- **FR-025**: the first four sheets.

### The example and the proof

- **FR-015** (US1): S1509 is the worked example. The tooling checklist's page shows its answers to the block: the rule, the attempts the
  Why names, why each fell short, what mends that, and the three figures, `make session-turns` among them. Its history entry is
  given what FR-008 asks. It is shown twice: what it answered at first, and beside that what it should have. It told the session to end a turn
  with nothing to say with a lone `.`, and left such turns out of `make session-turns`: so the GM was shown a message of one period, and the
  figure meant to show success could not see it. He called that "exactly the kind of example that Feature 529 is all about" (the period
  words). S1532, the further attempt, is named as what followed.
- **FR-016** (US1, US2): Before the block is in force it is replayed on past work, by an agent that is given the block and the tree as it
  stood and is not told what followed:
  - five repeats: the chattiness fixes, taken at S153; S1509, taken before it was built, where an honest answer has to bring out both faults,
    the needless wake left standing and a figure that could not see its own failure; lint put back into the builders on 2026-11-30 (464 T123,
    after his ruling of 2026-11-28; RN-063 calls it the third time); the wasteful hook messages (RN-070, a third time); and one drawn by
    chance from the histories' entries;
  - two process changes that were first attempts, so that a block which calls everything a repeat is found out.

  No decision directory stood before 2026-12-07, so the two older cases are given today's histories with what was written of the case and
  after it taken out, and the result says so. A repeat the block misses changes the block, which is then replayed with a fresh agent.
- **FR-017** (US1, US3): The block is held to its own rules. This feature names the rules it adds and its own three figures, and has its
  looks. The first twenty process changes (GUESS, as S1090 has it) note what the block cost and whether an answer changed what was done. A
  question that never does is put to the GM with its figures, and dropped only on his word. The reasons of FR-007 are counted. If "the wrong
  checklist" is often among them, a first question that asks for the right one is added: the GM named it, and found it "a little extreme for
  now".

## Success Criteria

- **SC-001** (FR-001, FR-002): no filing without a domain passes, no open task is left without one, and no tooling task filed after this lands
  holds a question about the reader of a map.
- **SC-002** (FR-003, FR-004, FR-005): of the first twenty process changes, each names a rule that stands on a card when it is handed in, or
  whose removal its history records; and each whose start listed a changed or an added rule has the line that confirms its rule or names
  another.
- **SC-003** (FR-006, FR-007, FR-016): in the replay all five repeats are called repeats, with the earlier attempts named and a reason given
  that the record bears out, S1509's two faults are both brought out, and neither first attempt is called a repeat.
- **SC-004** (FR-009, FR-010): given each replayed repeat with an answer that calls it a first attempt, the reviewer blocks it and names an
  attempt left out, in all five; given one of them answered "no rule", it blocks that too. No process change but a hand fix lands
  unjudged, and each hand fix is judged within an hour of its first look coming due (GUESS).
- **SC-005** (FR-008, FR-015): the rule S1509 names is cited in the code that carries it, and its history says why the attempts before it were
  not enough, and the example shows its first answers beside what they should have been.
- **SC-006** (FR-011, FR-012, FR-013): every process change landed after this has its first look recorded within an hour of its coming due
  (GUESS), with no turn of the coordinating session spent on a look but one that showed ongoing damage.
- **SC-007** (FR-013, FR-014): a change landed with a figure set to miss has a task filed at its next look, at the front of the queue
  with the session woken where the miss is ongoing damage and at neither where it is not; and beyond the run for hand fixes, looks start at
  most one agent a day, which covers every look come due since the last.
- **SC-008** (FR-017): over the first twenty process changes the block takes at most one token in twenty (GUESS) of the tasks that answer it,
  and how many of them were repeats is given beside that.
- **SC-009** (FR-018): after the first twenty process changes, and after the first hundred, the GM has the figures of FR-018 and one
  recommendation.
- **SC-010** (FR-019, FR-020): every setting has its place, and no set of a value files a task or starts an agent, but for FR-024's second
  move.
- **SC-011** (FR-021, FR-023): of the first ten sets of the four settings with sheets, each has its figures of before, and each trial its look
  or the word that it was not judged and why, with no command for a figure typed by a person or a session.
- **SC-012** (FR-022): no value is sent back in those ten on a wait or a kill alone.
- **SC-013** (FR-025): the sheet of the documentation places names what limits them, and it and that of the research places name what they
  take from compiled work, each with the measurement.
- **SC-014** (FR-022, FR-023): each look of those ten gives the tasks landed an hour for compiled, documentation and research tasks apart,
  with the time a compiled task takes and which kinds were put first; and no squeeze is entered as a gain.
- **SC-015** (FR-023): no set is refused or held for a trial under way; and each look of those ten names every other setting changed inside
  its span, with what was answered of it or that the sheet's own answer stood.

## Choices

Of this spec, none of them the GM's words. The simpler route was taken in each.

- **"Tooling" is kept as the word.** He is unsure of it, and every task's `KIND=` says it already; FR-002 says what it means.
- **When a look is due** (FR-012): he asks for "some combination". The later of count and time, with a latest time, is one: enough work to
  judge by, and enough time to have met different days. `BUILDER_PRE_REVIEW.check_ins` takes the first to come,
  which in a busy week is before the week is out.
- **The rule at the filing, the rest in the plan section**: the filer is often a tool or a builder with other work in hand.
- **What counts as ongoing damage** (FR-013): a mark made beforehand and one multiple, so that a tool can tell.
- **A hand fix's block is judged at its first look**, not before: before, it would wait for a reviewer, which is what a hand fix is for.
- Also ours: the exceptions in FR-007, FR-010 and FR-013, the one run a day in FR-014, and when FR-018's figures are read.

## Review history

- 2026-12-25, round 1: CHANGES REQUIRED, 8 items (definition; every look; review before landing; use count; open task; dropped questions;
  added rules; removed rule), applied.
- 2026-12-25, round 2: CHANGES REQUIRED, 2 items (hand fix's later check; our choices listed), applied.
- 2026-12-25, round 3: FAITHFUL.
- 2026-12-25, amended on his third, period and settings words: the settings' framework, hand fixes' looks, a miss's priority, the reviewer's
  strictness, the lone period. The stories and the looks moved to parts.
- 2026-12-25, amendment round 1: CHANGES REQUIRED, 1 item (two settings records left out), applied.
- 2026-12-25, amendment round 2: FAITHFUL.
- 2026-12-25, amended on his split words: a value is judged by the tasks landed split by kind, a squeeze is said as such, and the research
  places get a sheet.
- 2026-12-25, split round 1: CHANGES REQUIRED, 2 items (scenario 3's judging figures; a figure that worsens told), applied.
- 2026-12-25, split round 2: FAITHFUL.
- 2026-12-25, amended on his trial words: a change of another setting ends a trial only where it is said to spoil it.
- 2026-12-25, trial round 1: CHANGES REQUIRED, 1 item (the old rule in the sheet's form, plan D11), applied.
- 2026-12-25, trial round 2: FAITHFUL.
- 2026-12-26, plan amended on his words of that day: T06 built before T05, T08 waits on both T05 and T07.
- 2026-12-26, order round 1: CHANGES REQUIRED, 4 items (triggers T06 wrote; T07 uses T03's; T08's header; T05 refuses a missing trigger),
  applied.
- 2026-12-26, order round 2: FAITHFUL.

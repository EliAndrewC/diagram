# Feature 529: a change to our process names its rule, learns from the attempts before it, and is looked at afterwards

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-25

**Status**: Open

**Affects**: tooling, review process

**Approved**: the GM, 2026-12-25, "yes, I do like your idea where we're naming the rule, an existing one, a changed one, a new one."

**Input**: this feature's `request.md`, whole. His first message is cited as "the first words", his second as "the second words". The approval
answers the session's six steps, which stand in the paragraph between the two; of the looks afterwards he said: "So, that probably needs to
be part of this feature because it's part of every process change, right?" What is neither his words nor those steps is listed under Choices.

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

**A change to our process**, "process change" below, adds, changes or removes a rule of a process decision, or changes what carries a rule
out because the rule was not holding. It may be a task or a fix made by hand. Work that does neither, such as a file split or a fault in a
tool that no rule speaks of, is none.

In: the pick of the general checklist; the questions a process change answers; the reviewer's own search; the looks afterwards.

Out, and not repeated here:

- S1089, S1090, S1103, S1104, S1069 and S1094 to S1102. S1089, S1090 and S1103 land first, and this feature builds on them.
- S1509 itself, which is only accounted for here (FR-015).
- The process reviewer, which does not exist yet. The looks leave it a record to read.
- Looks for decisions that stand and are not being changed: nothing is filled in backward.
- His questions in the second words on documentation tasks and on moving tasks between features: they ask how things stand, not for this
  feature.

## User Scenarios & Testing

### User Story 1 - A process change names its rule and learns from what was tried before (Priority: P1)

**Independent Test**: replay a past repeat from the tree as it stood before it; the answers name the rule, find the earlier attempts and say
why they were not enough.

**Acceptance Scenarios**:

1. **Given** a process change being filed, **When** no rule is named, **Then** the filing is refused and says the three ways to name one.
2. **Given** a task whose rule was changed after its filing, **When** the task is started, **Then** the brief says so, and its rule is
   confirmed or named again before anything is built.
3. **Given** an earlier attempt that a decision beside the named one holds, **When** the history is read, **Then** that attempt is found.
4. **Given** a repeat whose earlier attempt failed because nothing enforced the rule, **When** the task is handed in, **Then** the same work
   gives the rule something that enforces it.
5. **Given** a repeat whose earlier attempt had a plain bug, **When** the task is handed in, **Then** it brings the test that would have
   caught the bug, and owes no change of rule, checklist or reviewer.

### User Story 2 - The reviewer finds out for itself (Priority: P1)

**Independent Test**: give the reviewer a plan that calls a known repeat a first attempt; the verdict names the attempts it left out.

**Acceptance Scenarios**:

1. **Given** a plan section that names the wrong rule, **When** it is reviewed, **Then** the reviewer blocks it, naming the rule that fits.
2. **Given** a plan section that says "never tried before", **When** it is reviewed, **Then** the reviewer has run the search itself before
   it accepts that.

### User Story 3 - What we expected is looked at afterwards, cheaply (Priority: P2)

**Independent Test**: land a process change with its three figures; the looks come due with nobody remembering them, and each leaves a line.

**Acceptance Scenarios**:

1. **Given** a landed process change, **When** a look comes due and every figure is within its line, **Then** a line is recorded, no agent
   runs and no session is woken.
2. **Given** a look at which a figure is past its line, **When** it is read, **Then** a task is filed naming the rule, the look and the
   figures.
3. **Given** a change that nothing has used by its last look, **When** that look is taken, **Then** it is not said to work.

### User Story 4 - No checklist is assumed (Priority: P1)

**Independent Test**: file one task for the map and one for the tooling, and try one that says neither.

**Acceptance Scenarios**:

1. **Given** a tooling task, **When** its plan section is written, **Then** no question about the reader of a map is in it.
2. **Given** a task that says neither, **When** it is filed, **Then** it is refused and both checklists are named.

### Edge Cases

- A change serving several rules names each; the first is the one its figures judge.
- The rule was retired, or another was written that fits better, while the task waited: the check at the start names it.
- The earlier attempt is still under way, or landed less than a look ago: the task says so, and why it does not wait.
- The history does not say why the earlier attempt fell short: the answer says "not recorded" and what the code or the logs show.
- Two process changes landed within one span and share a figure: the look names both and credits neither.
- A figure's command prints no number: the look lists it as owed, to be read by hand, as `DECISION_REMEASURED_AT_TRIGGER` has it.
- A change is taken out again: its looks end with it.

## Requirements

### The checklist

- **FR-001** (US4): Every task picks the general map checklist or the general tooling checklist. The domain in its `KIND=`, `map` or
  `tooling`, is that pick, and no second field is made. There is no default. A filing with no domain is refused, naming both. A finding a tool
  files takes the domain of the change it names or of the files it names; where neither settles it, the finding's reviewer says which. The
  plan check stops falling back on the approach checklist, and `TASK_APPROACH_ANSWERED.one_checklist` is changed to say so.
- **FR-002** (US4): The general tooling checklist is the one S1103 cuts. It opens with what "tooling" means here: our whole software factory,
  that is the process and its rules, the tools, hooks, checks, lane, builders and reviews.
- **FR-003** (US1): The questions of FR-004 to FR-007 and FR-011 are one short block of the tooling checklist. Work that is no process change
  answers the first with "no rule" and a clause saying why, and owes none of the others. Where a type's list asks the same thing (questions 3
  and 9 of `docs/process/question-lists/hooks.md`), one answer serves both. `answering.md` holds for them: a cheap look first, and an
  answer that can be looked up.

### The rule and its history

- **FR-004** (US1): A process change names, at its filing, the rule it serves, as `<IDENT>.<rule>`, in one of three ways: an existing rule,
  one it changes, or a new one. A new one is one sentence and its place: an existing decision, or a new decision where none fits
  (`docs/process/placement-checklist.md`). The filing refuses a rule that stands on no card. A tool that files with nobody to ask marks the
  rule unsettled, and the start settles it. The marker `` changes `<IDENT>.<rule>` ``, which `check process-idents` reads already, is
  extended to all three ways.
- **FR-005** (US1): The brief that starts the task prints the named rule as it now stands, and says whether its card or history, or for a new
  rule the decision it was to join, has changed since the filing. Where nothing changed, nothing is written. Where something did, the rule is
  confirmed or named again in a line before anything is built.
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

  Where an open task already mends the reason, the answer names that task and brings nothing twice.
- **FR-008** (US1): The code that carries the rule cites it, and the history entry the work brings names the earlier attempts and the reason,
  in its `Weighed` bullet. The checks that read citations and history entries today (`DECISION_RECORDED_WHERE_MADE`) are extended: a process
  change is not handed in while the rule it names is cited in none of the files it changed, or that rule's `history.md` has no entry naming
  the task.

### The reviewer

- **FR-009** (US2): The plan's reviewer settles FR-004 and FR-006 for itself, on every process change and not on a sample. It looks for the
  rule that fits, runs the history command and searches the histories in its own words, before it reads the task's answers. A rule that does
  not fit, an attempt left out, or a reason the history contradicts blocks the plan. This is a criterion of the reviewer there is, put in its
  bundle (`REVIEWER_CRITERIA_IN_BUNDLE`), and no new agent.
- **FR-010** (US1, US2): A process change made by hand answers the same block on `docs/process/hand-edit-checklist.md`, in the lines its filing
  already requires. That filing, and a process change whose procedure replaces the plan review, have no reviewer beforehand, so the daily look
  of FR-014 makes the search of FR-009 on them.

### What is expected, and the looks

- **FR-011** (US3): Before it is built, a process change writes down three things, each with the command that reads it and the line it must
  stay on the right side of: the figure that shows it works; the figure that shows it broke nothing else; and the count that shows it was used
  at all. Each has its value from before the change, where one can be taken. A figure no command can give is said to be so, with who reads it
  and how. A change that owes an audit entry (`MECHANISM_ARRIVES_WITH_AUDIT`) writes its figures once, and the other place points to them.
- **FR-012** (US3): There are three looks, each due when both its count of tasks landed on `develop` and its time have passed since the change
  reached `develop`, and at the latest at three times its time, however few tasks have landed. All are knobs, each a GUESS taken from his
  orders of magnitude ("that's just approximate"):

  | look | tasks landed | time | at the latest |
  |---|---|---|---|
  | first | 10 | 1 hour | 3 hours |
  | second | 100 | 1 day | 3 days |
  | third | 1,000 | 1 week | 3 weeks |

  Both are asked because each shows what the other cannot: enough work to judge by, and enough time to have met different days. The two do
  not keep step. On 2026-12-24, 290 tasks were handed in, and on the four days before 145, 155, 111 and 221 (observed 2026-12-25, method: the
  distinct tasks of the `done` lines with `handed_in` true in the pool's log, by UTC day). At 290 a day the counts take about 50 minutes, 8
  hours and 3.4 days, so the time decides; at 111 they take about 2 hours, 22 hours and 9 days, and mostly the count does.
- **FR-013** (US3): The looks are a new kind of trigger in `ident.json`, built from the `figure` trigger's fields and the landings count, and
  listed by `make process-owed` with the rest. A tool that runs anyway takes the looks as they come due, so that nobody has to remember them,
  and records each figure with its command under the decision's measurements, in a way that does not restart a `landings` trigger's count.
  - Every figure on the right side: the line is recorded, nobody is woken and no agent runs.
  - A figure past its line: one task is filed, naming the rule, the look and the figures. It is a process change and a further attempt, so it
    answers FR-007.
  - Not used at all: said at the first two looks, and a miss at the third.
  - Another process change to the same figure within the span is named beside it.
  - After the third look the trigger is done and is taken out of `ident.json`. The decision's other triggers stand as they were.
- **FR-014** (US3): Once a change, at its second look, one agent asks what nobody thought to measure. It is one run a day over every change
  whose second look came due, given their rules, expectations and figures. It names at most one thing a change, with the command that would
  show it, or nothing. It takes no measurement itself, and what it names is filed only where that command shows a fault. No other agent has a
  part in a look.

### The example and the proof

- **FR-015** (US1): S1509 is the worked example. The tooling checklist's page shows its answers to the block: the rule, the attempts the
  Why names, why each fell short, what mends that, and the three figures, `make session-turns` among them. Where S1509 has landed first, its
  history entry is given what FR-008 asks.
- **FR-016** (US1, US2): Before the block is in force it is replayed on past work, by an agent that is given the block and the tree as it stood
  and is not told what followed:
  - four repeats: the chattiness fixes, taken at S153; lint put back into the builders on 2026-11-30 (464 T123, after his ruling of 2026-11-28;
    RN-063 calls it the third time); the wasteful hook messages (RN-070, a third time); and one drawn by chance from the histories' entries;
  - two process changes that were first attempts, so that a block which calls everything a repeat is found out.

  No decision directory stood before 2026-12-07, so the two older cases are given today's histories with what was written of the case and
  after it taken out, and the result says so. A repeat the block misses changes the block, which is then replayed with a fresh agent.
- **FR-017** (US1, US3): The block is held to its own rules. This feature names the rules it adds and its own three figures, and has its
  looks. The first twenty process changes (GUESS, as S1090 has it) note what the block cost and whether an answer changed what was done; a
  question that never does is dropped. The reasons of FR-007 are counted. If "the wrong checklist" is often among them, a first question that
  asks for the right one is added: the GM named it, and found it "a little extreme for now".

## Success Criteria

- **SC-001** (FR-001, FR-002): no filing without a domain passes, and no tooling task filed after this lands holds a question about the reader
  of a map.
- **SC-002** (FR-003, FR-004, FR-005): of the first twenty process changes, each names a rule that stands on a card when it is handed in, and
  each whose rule changed between its filing and its start has the line that confirms the rule or names another.
- **SC-003** (FR-006, FR-007, FR-016): in the replay all four repeats are called repeats, with the earlier attempts named and a reason given
  that the record bears out, and neither first attempt is called one.
- **SC-004** (FR-009, FR-010): given each replayed repeat with an answer that calls it a first attempt, the reviewer blocks it and names an
  attempt left out, in all four.
- **SC-005** (FR-008, FR-015): the rule S1509 names is cited in the code that carries it, and its history says why the attempts before it were
  not enough.
- **SC-006** (FR-011, FR-012, FR-013): every process change landed after this has its first look recorded within an hour of its coming due
  (GUESS), with no turn of the coordinating session spent on a look whose figures were all right.
- **SC-007** (FR-013, FR-014): a change landed with a figure set to miss has a task filed at its next look; and looks start at most one agent a
  day.
- **SC-008** (FR-017): over the first twenty process changes the block takes at most one token in twenty (GUESS) of the tasks that answer it,
  and how many of them were repeats is given beside that.

## Choices

Of this spec, none of them the GM's words. The simpler route was taken in each.

- **"Tooling" is kept as the word.** He is unsure of it, and every task's `KIND=` says it already; FR-002 says what it means.
- **When a look is due** (FR-012): he asks for "some combination". The later of count and time, with a latest time, is one. The first of the
  two to come is what `BUILDER_PRE_REVIEW.check_ins` uses; it would look at 1,000 tasks before a week had gone by.
- **The rule at the filing, the rest in the plan section**: the filer is often a tool or a builder with other work in hand.
- **A miss files a task and wakes nobody**, since needless wakes are the fault this began with.
- **The adversarial look once a change** (FR-014), at the second look: there is something to see by then, and time to act on it.

Exceptions, for the reviewer to rule on:

- Where an open task already mends the reason of a failed attempt, that task is named and the same work does not mend it (FR-007).
- A process change with no plan review has its rule and history searched after it lands, not before (FR-010).
- A change not used at all is no miss until the third look (FR-013).

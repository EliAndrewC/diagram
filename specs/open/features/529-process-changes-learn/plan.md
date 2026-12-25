# Implementation Plan: a change to our process names its rule, learns from the attempts before it, and is looked at afterwards

**Branch**: none (each builder's own tree) | **Date**: 2026-12-25 | **Spec**: `spec.md` (FAITHFUL, round 3)

**Input**: `spec.md` and `request.md`. The task lines are in `tasks.md`, not yet filed (D9).

## Summary

A tooling task names its rule in its own file when it is filed, and one command prints what was tried before. A short block of questions on
the tooling checklist asks the rest, and the plan's reviewer searches the history before reading the answers. The block is tried on past
repeats, and only then does a tool refuse work without it. After a change lands, a tool takes three looks at the figures it named, and one
agent a day asks what nobody measured.

## What stands today (read 2026-12-25 on `staging`, f32e05ed5e, and in the builders' trees)

| task | state | what it leaves for this feature |
|---|---|---|
| S1089 | being built | `make task-add` writes a type's questions into the task's file, read from the list's page as it stands |
| S1090 | open, waits on S1089 | every type's list attached; the tool that refuses an unanswered question or one naming nothing to look up |
| S1103 | being built | a tooling task answers the approach questions marked for it: the goal, the constraints' sources, what shows it done, what is wrong. One file is kept, and a task with no kind tag still answers every question, as map work does: the default that D3 takes out |
| S1509 | landed on `staging` | the chattiness fix. Its history entry does not say why the attempts before it fell short, so T02 adds that |
| S1530 | being built | a second worked example: its own file names the rules it changes, calls itself a further attempt and says why. The example page points to it; nothing here changes it |

`make task-add` refuses a filing with no `KIND=<kind>/<domain>` already, so most of FR-001's refusal stands. What still falls back on a
default is the plan check and the findings tools file. Of 918 open task files, 206 carry no kind (observed 2026-12-25, method: `grep -L
"^kind:"` over the open features' and the standalone tasks' files).

## Rules Check

- **The historical grounding bookends**: N/A - nothing here changes what a map asserts.
- **The GM's setting**: N/A - no name or detail of the setting is written.
- **Placed right, never repaired**: N/A - nothing is placed on a map.

## Decisions

### D1 Where each piece lives

| piece | reused | where |
|---|---|---|
| the rule a task names (FR-004) | the task file's header, which keeps fields it does not know; the `changes` marker | `make task-add RULE=`, a field `rule:`, read by `process_idents/capture.rs` |
| the rule at the start (FR-005) | the builder's brief | `task_brief`, `builder_brief` |
| the history command (FR-006) | the readers of entries, ids and notes in `process_idents/` | `make rule-history RULE=<IDENT>.<rule>` |
| the block (FR-003, FR-007, FR-011) | S1089's page form and S1090's check | the tooling checklist's page |
| the reviewer's criterion (FR-009) | `criteria.md` and the bundle of `make decide` and `make plan-delta` | the new decision's `criteria.md`, for `spec-fidelity` |
| the refusals at the hand-in (FR-008) | the checks `changed_rule_in_same_hand_in` and `history_on_change` | `process_idents/` |
| the looks (FR-012, FR-013) | the `figure` trigger's fields, the landings count, `make process-owed` | `process_idents/owed.rs`, `ident.rs`, `landed.rs`; taken from `lane_watch` |
| the daily run (FR-014, FR-010) | the lane's start of a headless agent | `lane_dispatch` |

`process_idents/` is `rust/gate/crates/process_checks/src/checks/process_idents/`; the crates named alone are under `rust/gate/crates/`.

### D2 The rule in the task's file (T01; FR-004, FR-005)

- `RULE=` takes `serves <IDENT>.<rule>`, `changes <IDENT>.<rule>`, `adds <IDENT>.<rule>: <the rule in a sentence>`, or `none: <why>`;
  several with `;`, the one its figures judge first. `adds` names a standing decision or a new one. Those three words are the marker
  extended to all three ways: `capture.rs` reads them in the field as it reads `changes` in a line today.
- A rule on no card is refused from the first day, since a wrong name helps nobody. A filing that names none is told so and passes until T05.
- A filing by a tool writes `rule: unsettled`. A task filed before this, with no field, is read the same way at its start, so no open task
  is edited.
- The brief prints the rule as its card has it. It compares the card and the history (for `adds`, those of the decision it joins) with what
  stood when the task was filed, and lists rules added since that are near. Only where it finds something does it ask for a line that
  confirms the rule or names another; the builder writes that in the task's file.

### D3 Two checklists and no default (T02; FR-001, FR-002)

- `docs/process/map-checklist.md` holds the approach questions whole, with part B. `docs/process/tooling-checklist.md` holds those S1103
  leaves for tooling, what "tooling" means, and the block. `approach-checklist.md` goes, and what names it is changed: 63 files outside
  `specs/`'s features (observed 2026-12-25, method: `grep -rl` over the documents, code, scripts, agents, tests and standalone tasks).
  CHOICE: a file each over one with marks: he asks for a checklist each, and with one file a tooling builder still reads the map
  questions.
- The plan check reads the domain from the task's kind. With none it refuses at `make decide`, naming both checklists. So the 206 are asked
  as each is started, and not before.
- A tool's finding takes the domain of the task it names, else of the files it names; where neither settles it, the tier review's finding
  carries the word its reviewer gives. `change_kind::carried` stops ending in "tooling".

### D4 The history command (T01; FR-006)

`make rule-history RULE= [FILES=]` prints the heading and `Reopens` line of each entry, newest first, in two parts:

1. **To read first**: each entry that names the rule, and each of any decision that shares a reviewer note or a task with one of those.
2. **Near**: the decision's other entries, and those that name a rule cited in the files named.

A shared note counts the tasks its own text names. Without that the search misses an attempt the spec lists: for
`COORDINATOR_KEPT_AWAKE.woken_only_to_act` the entries that share a note or task are 13 in all with it and 11 without, 524 T13's among the
missed (observed 2026-12-25, method: the script named below). One step is taken and no more: two steps give 23 entries, and starting from
the whole decision gives 102 (observed 2026-12-25, method: a script over every entry of `docs/process/*/history*`). A rule named in no
entry says so.

### D5 The block, and what answers it (T02, T03, T05; FR-003, FR-007, FR-008, FR-010, FR-011)

- The block asks: the rule; is this a further attempt; why the earlier one was not enough; what mends that; and the three figures.
  "No rule" with its why ends it. It is in the form S1089 reads, so it is written into a tooling task's file as a type's list is.
- Until T05 the page says that the block is on trial and that nothing refuses work without it.
- The history entry says it in fixed words, so that a tool can count them: its `Weighed` bullet opens "a further attempt after <tasks>, not
  enough because <reason>", the reason one of FR-007's.
- At the hand-in T05 refuses a process change whose rule is cited in none of the files it changed, or whose rule's history names no such
  task. A rule taken away owes the entry alone.
- The hand-edit checklist gains the same block as its question 10. The refusal for a hand fix is in the coordinating session's own scripts,
  outside the repository. So T03 adds `make hand-fix COMMIT= ANSWERS=<file>`, which checks the lines and keeps them in the git common
  directory, and the session's scripts call it. The daily run (D8) also lists any commit on `develop` that no hand-in, filing or such record
  accounts for, so a fix that went round the command is found.

### D6 The reviewer looks first (T03; FR-009, FR-010)

- The criterion is a section of the new decision's `criteria.md`, for `spec-fidelity`. `make decide` and `make plan-delta` put it in the
  bundle of every tooling task's section, "no rule" ones too. No criterion reaches this reviewer in a bundle today: that is a known gap of
  `REVIEWER_CRITERIA_IN_BUNDLE.shared_agent_fed_criteria`, closed here for the plan review.
- The bundle is split. Its first file holds what the task changes, the criterion, the card of the rule named and the output of
  `make rule-history`. The second holds the task's answers. The criterion says: write down the rule that fits and the attempts found, then
  open the second. Both go in the verdict, so that a search left out shows.
- A process change whose procedure or filing checklist stands in the place of the plan review still gets this one criterion judged, on its
  block alone, before its hand-in.

### D7 The trial before anything is refused (T04; FR-016)

- Each case is a scratch copy of the tree as it stood before the work: S153 (before 328a151204), 464 T123 (before caf63fab8d), RN-070, one
  entry drawn by a seed that is written down first, and two first attempts. 464 T123 and RN-070 get today's histories, cut as FR-016 says.
  An agent gets the block, the copy and the case in a sentence.
- Then `spec-fidelity` gets the four repeats answered "first attempt", and one of them answered "no rule".
- That is 11 agents at the least (6 and 5), and a fresh one for each case replayed again. A builder is refused agents that are no defined
  check (`SPLIT_OK`), so this plan asks for these by name.
- Passing is SC-003 and SC-004 as written. A miss changes the page or the criterion and that case runs again. After three rounds (GUESS)
  with a miss still standing the task is set down with what failed, and T05 does not start.

### D8 The looks and the daily run (T06, T07; FR-012 to FR-014)

- **The trigger**: kind `looks`, with the task, the rule, and three figures of the `figure` trigger's fields and the value before; a
  figure no command gives says who reads it and how. The use count also says by which look it is to be judged, the third if it does not.
  The change's own commit writes it in the `ident.json` of the first rule it names. So a change taken out again takes its looks with it,
  with no code for that.
- **When**: the start is the `promoted` line of the lane's log whose `develop` first holds the change, not the commit's own date, which can
  be hours before. Tasks are counted by `landed.rs`.
- **Who takes them**: the coordinator's watchdog, or its stand-in when no session runs. CHOICE over the lane's runner, which is not up on a
  quiet day, when FR-012's latest time matters most. Every ten minutes (GUESS) it asks what is due and starts the looks as a process of
  their own, so that a slow command never holds up the watch.
- **What is written**: a line a look in the decision's `measurements/looks.jsonl`. `measurements.jsonl`, whose last line starts a
  landings count again, is left alone. All looks due together are one commit, filed onto `staging` as the tier review's own findings are.
  The third look's commit takes the trigger out.
- **A miss** files one task by the same door, with `rule: changes ...`, and wakes nobody.
- **The daily run**: once a UTC day, where a look came due or a hand fix waits, the watchdog starts one headless `spec-fidelity` on a bundle
  of the day's changes. CHOICE: no new agent, since its verdicts and tools fit. It writes at most one missing question a change, with a
  command; the tool runs that command and files only what shows a fault. It judges the hand fixes by D6's criterion.
- Changes handed in between T05 and T06 have their figures in the block and no trigger yet: T06 writes theirs.

### D9 The order, and when the tasks are filed

- T01 waits on S1090 and S1103, and through S1090 on S1089: they change the same filing code. Each task after waits on the one before,
  because each builds on the last one's code or result. T06 could be built beside T03 and T04, and is not: its hand-in check is T05's.
- **Nothing is filed yet.** `make task-add` in a paperwork tree or the coordinator's puts the task on `staging` and `develop` at once,
  where a builder may take it, and the GM is to see the tasks first. On his word they are filed by the commands in `tasks.md`, in their
  order. The feature holds no task yet, so the ids will be T01 to T08.

### D10 The rules this feature adds, and its own block (FR-017)

Proposed; the task that writes each one places it by `docs/process/placement-checklist.md`.

| decision | rules |
|---|---|
| `PROCESS_CHANGE_NAMES_ITS_RULE`, new | the rule named at the filing; confirmed at the start; earlier attempts read; the reason mended; cited and recorded; the reviewer searches first; hand fixes judged by the daily run |
| `TASK_APPROACH_ANSWERED` | `one_checklist` changed to two with no default; S1103's `tooling_asked_less` folded into it |
| `DECISION_REMEASURED_AT_TRIGGER` | three looks; a miss files a task; a look restarts no count; one agent a day. `trigger_says_when_owed` gains the fifth kind |

**Is this a further attempt?** Yes, at three things:

- Question 3 of the Hook list asks "Have we tried this before?". Nothing enforced it: the list was attached to no task. T05 enforces it.
- The `changes` marker asks for a history entry, but only of whoever thought to write it: 4 task files hold one (observed 2026-12-25,
  method: `grep -rlE` over the task files). Nothing enforced the rule. T05 enforces it.
- Every decision had to name a trigger, and an `event` that no tool reads was enough. The rule was too loose. T05 and T06 ask a process
  change for looks besides.

**Its three figures**, all printed by one new command, `make process-changes` (T05):

- **It works**: of the process changes landed since, how many a later one calls a further attempt. Line: 1 in 10 (GUESS). No value before
  can be taken, as nothing recorded it; the week it began in had three on one rule.
- **It broke nothing else**: the block's share of the tokens of the tasks that answer it. Line: 1 in 20 (SC-008).
- **It was used**: process changes that answered the block. Line: at least 20 by the third look.

T08 reads these after the first twenty, with whether each question changed anything. A question that never did goes to the GM. The audit
entry these mechanisms owe, `docs/process/audits/process-changes-learn.md`, is begun by T01 and points here for its figures.

## Which task carries which requirement

| task | requirements | what waits on it |
|---|---|---|
| T01 | FR-004, FR-005, FR-006 | every later one |
| T02 | FR-001, FR-002, FR-003, FR-007, FR-010 (the hand-edit checklist's lines), FR-011, FR-015 | the reviewer needs a block to judge |
| T03 | FR-009, FR-010 (work with no plan review; the hand fix's answers kept) | the trial tries it |
| T04 | FR-016 | nothing is refused before it passes |
| T05 | FR-004 and FR-008 refused, FR-017's counts | the looks use its check |
| T06 | FR-011's figures as a trigger, FR-012, FR-013 | the daily run reads its looks |
| T07 | FR-014, FR-010 (the hand fix judged) | the feature's own figures |
| T08 | FR-017 | the feature's close |

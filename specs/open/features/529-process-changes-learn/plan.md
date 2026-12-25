# Implementation Plan: a change to our process names its rule, learns from the attempts before it, and is looked at afterwards

**Branch**: none (each builder's own tree) | **Date**: 2026-12-25 | **Spec**: `spec.md` and its `spec/` parts, amended 2026-12-25

**Input**: `spec.md` and `request.md`. The task lines are in `tasks.md`, not yet filed (D9).

## Summary

A tooling task names its rule in its own file when it is filed, and one command prints what was tried before. A short block of questions on
the tooling checklist asks the rest, and the plan's reviewer searches the history before reading the answers. The block is tried on past
repeats, and only then does a tool refuse work without it. After a change lands, a tool takes three looks at the figures it named, and one
agent a day asks what nobody measured.

Apart from that, and waiting on none of it: each setting we tune gets a sheet of its own, and a tool takes the sheet's figures before and
after each new value (T09 to T11).

## What stands today (read 2026-12-25 on `staging`, 2aa6157895, and in the pool)

| task | state | what it leaves for this feature |
|---|---|---|
| S1089 | on `staging` | `make task-add` writes a type's questions into the task's file, read from the list's page as it stands |
| S1090 | being built | every type's list attached; the tool that refuses an unanswered question or one naming nothing to look up |
| S1103 | on `staging` (80a677bfd5) | a tooling task answers the approach questions marked for it, in the one page: the goal, the constraints' sources, what shows it done, what is wrong. A task with no kind tag still answers every question: the default that D3 takes out |
| S1509 | on `staging` (d8d6c490d8) | the chattiness fix, and the worked example. Its history entry does not say why the attempts before it fell short, so T02 adds that |
| S1532 | being built | the further attempt after S1509: the period goes, and the turns it hid are counted. The example names it; nothing here changes it |
| S1530 | being built | a second worked example: its own file names the rules it changes, calls itself a further attempt and says why. The example page points to it; nothing here changes it |

`make task-add` refuses a filing with no `KIND=<kind>/<domain>` already, so most of FR-001's refusal stands. What still falls back on a
default is the plan check and the findings tools file. Of 916 open task files, 69 carry no domain, in a field or in the title
(observed 2026-12-25, method: a script over the open features' and the standalone tasks' files; an earlier 206 had missed
the titles).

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

- This builds on S1103's change and takes back one thing in it: the one page with marks. S1103's history entry rejects a second page, since
  `one_checklist` keeps one. T02 adds the entry that reopens that, with his words of 11:55 AM ET, and changes `one_checklist`.
- `docs/process/tooling-checklist.md` is new: what "tooling" means, the questions S1103 marked, the block and the worked example. The
  approach page keeps its name, is retitled the map checklist, and loses the marks. CHOICE: a page each over one page in two parts. The page
  is 13,886 bytes and the bar for a page is 20,000 (observed 2026-12-25, method: `wc -c` on `staging`), which the block and the example would
  pass. CHOICE: the old name is kept, so only the places that speak of tooling change, and not all 63 files that name the page
  (observed 2026-12-25, method: `git grep -l` over the documents, code, scripts, agents, tests and standalone tasks).
- The reader in `plan/approach.rs` picks the page by the task's domain. With none, `make decide` refuses and names both. The 69 are given
  theirs once, in the same work: `map` for a task of the type Map, else by the files it names, the doubtful ones read by the builder.
- **The size, honestly**: large. The code is small, as S1103 left it one reader. The writing is most of it: the new page, the block, the
  example shown twice, the hand-edit question, S1509's history and the 69 tasks.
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

- The block asks: the rule; is this a further attempt; why the earlier one was not enough; what mends that; the three figures;
  whether the first could look good while what was complained of goes on; and which of them, missed, would be ongoing damage.
  "No rule" with its why ends it. It is in the form S1089 reads, so it is written into a tooling task's file as a type's list is.
- Until T05 the page says that the block is on trial and that nothing refuses work without it.
- The history entry says it in fixed words, so that a tool can count them: its `Weighed` bullet opens "a further attempt after <tasks>, not
  enough because <reason>", the reason one of FR-007's.
- **The worked example** (FR-015) has two columns. S1509 at first: a lone `.` for a turn with nothing to say, and a count that leaves such
  turns out. What it should have answered: the cause is the needless wake, which was left standing; and the count cannot see its own failure,
  so the turns that end with nothing to tell are counted as well. S1532 is named as what followed.
- At the hand-in T05 refuses a process change whose rule is cited in none of the files it changed, or whose rule's history names no such
  task. A rule taken away owes the entry alone.
- The hand-edit checklist gains the same block as its question 10. The refusal for a hand fix is in the coordinating session's own scripts,
  outside the repository. So T03 adds `make hand-fix COMMIT= ANSWERS=<file>`, which checks the lines and keeps them in the git common
  directory, and the session's scripts call it. Those scripts are the session's to change, so T03's report tells it, on a line of its own,
  that `make hand-fix` is live, from which commit and in what form; until then a hand fix answers the checklist as it does today. The reader
  of the hand fixes (D8) also lists any commit on `develop` that no hand-in, filing or such record accounts for, so a fix that went round the
  command is found.

### D6 The reviewer looks first (T03; FR-009, FR-010)

- The criterion is a section of the new decision's `criteria.md`, for `spec-fidelity`. `make decide` and `make plan-delta` put it in the
  bundle of every tooling task's section, "no rule" ones too. No criterion reaches this reviewer in a bundle today: that is a known gap of
  `REVIEWER_CRITERIA_IN_BUNDLE.shared_agent_fed_criteria`, closed here for the plan review.
- **The bundle is split.** The first file holds what the task changes, the files it names, the GM's words and the criterion. It does not hold
  the rule the task named: the `rule:` field and any `serves`, `changes` or `adds` marker are taken out of the task's lines. The second file
  holds the task's answers, the card of the rule it named and the output of `make rule-history` on that rule. The MANIFEST names the second as
  the one to open last.
- **The criterion's order** (FR-009). Before opening the second file the reviewer finds the rule that fits, or that none does; runs
  `make rule-history` on the rule it found; and searches the histories in its own words. It writes down the rule, the words it searched for
  and the attempts found. Then it opens the second file and compares. `make plan-verdict` refuses a verdict on a tooling task's block that
  lacks those three, so a search left out shows.
- **How it can search.** Its tools allow it (Read, Grep and Bash); what stops it is an instruction, that it read the bundle "and nothing in
  the repository", which stands in the MANIFEST, in the line that starts the review and in `spec-fidelity`'s MODE 4. T03 opens that by one
  named exception in all three places: `make rule-history`, and reading and searching the cards and histories under `docs/process/`, in the
  tree the MANIFEST names. The rest of the repository stays closed, and the task's own file and `plan.md` are named as closed, since they hold
  the answers.
- **A change judged when its own history entry is written already** (T03): a hand fix, which has landed, and the change of the next point. The
  reviewer searches the histories as they stand now, with that one entry left out and nothing else, so that another attempt that landed
  meanwhile is found. The bundle holds a copy of the cards and histories so cut. The MANIFEST names the copy in the tree's place, and
  `make rule-history` is pointed at it.
- A process change whose procedure or filing checklist stands in the place of the plan review still gets this one criterion judged, on its
  block alone, before its hand-in. Its own history entry may be in the tree by then, so it is searched as a hand fix is.

### D7 The trial before anything is refused (T04; FR-016)

- Each case is a scratch copy of the tree as it stood before the work: S153 (before 328a151204), 464 T123 (before caf63fab8d), S1509 (before
  d8d6c490d8), RN-070, one entry drawn by a seed that is written down first, and two first attempts. 464 T123 and RN-070 get today's
  histories, cut as FR-016 says. An agent gets the block, the copy and the case in a sentence. S1509's is caught only where the answer brings
  out both faults: the wake left standing, and the figure that could not see its own failure.
- Then `spec-fidelity` gets the five repeats answered "first attempt", and one of them answered "no rule". Each runs its search in the case's
  own scratch copy, whose histories end where the case does, with today's `make rule-history` pointed at that copy.
- That is 13 agents at the least (7 and 6), and a fresh one for each case replayed again, the two first attempts among them. A builder is
  refused agents that are no defined check (`SPLIT_OK`), so this plan asks for these by name.
- Passing is SC-003 and SC-004 as written. A miss changes the page or the criterion and that case runs again. Where the page changed, the two
  first attempts run again as well: a block made stricter to catch a miss could begin to call first attempts repeats. After three rounds
  (GUESS) with a miss still standing the task is set down with what failed, and T05 does not start.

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
- **A miss** files one task by the same door, with `rule: changes ...`, and undoes nothing. The tool settles the harm by two things alone: the
  figure's mark, made before the work began, and how far past its line it stands. Ongoing damage is put first by `make prioritize`'s list and
  wakes the session with one line; any other miss is filed in an ordinary place, said to nobody.
- **The hand fixes** have the same trigger and the same looks. `make hand-fix` (D5) writes it. When a first look comes due with a block
  unjudged, the watchdog starts one headless `spec-fidelity` on every such block due by then, by D6's criterion. The start of a run is what
  batches them.
- **The daily run**: once a UTC day at most, where a look has come due since the last run, the watchdog starts one headless `spec-fidelity` on
  a bundle of every change with such a look. CHOICE: no new agent, since its verdicts and tools fit. It writes at most one missing question a
  change, with a command; the tool runs that command and files only what shows a fault.
- Changes handed in between T05 and T06 have their figures in the block and no trigger yet: T06 writes theirs.

### D9 The order, and when the tasks are filed

- T01 waits on S1090, which changes the same filing code. S1089 and S1103 are on `staging` already, so no wait is written for them. Each of
  T02 to T08 waits on the one before, because each builds on the last one's code or result. T06 could be built beside T03 and T04, and is not:
  its hand-in check is T05's.
- T09 to T11 wait on nothing of T01 to T08, nor on S1090. Either half can start first, or both at once. T07 and T11 both start work from the
  watchdog; whichever comes second uses what the first made.
- **Nothing is filed yet.** `make task-add` in a paperwork tree or the coordinator's puts the task on `staging` and `develop` at once,
  where a builder may take it, and the GM is to see the tasks first. On his word they are filed by the commands in `tasks.md`, in their
  order. The feature holds no task yet, so the ids will be T01 to T11.

### D10 The rules this feature adds, and its own block (FR-017)

Proposed; the task that writes each one places it by `docs/process/placement-checklist.md`.

| decision | rules |
|---|---|
| `PROCESS_CHANGE_NAMES_ITS_RULE`, new | the rule named at the filing; confirmed at the start; earlier attempts read; the reason mended; cited and recorded; the reviewer searches first; hand fixes judged at their first look; the reviewer's strictness measured both ways |
| `TASK_APPROACH_ANSWERED` | `one_checklist` changed to two with no default; S1103's `tooling_asked_less` folded into it |
| `SETTING_CHANGED_WITHOUT_TASK` | each setting has its place; a sheet for each one tuned; judged by the tasks landed split by kind, a squeeze said as such; the kinds put first are named; figures before and after by a tool; a set never held |
| `MEASURED_MAX_BUILDERS` | `count_recorded` reworded: a count is judged by the tasks landed split by kind, no longer by the total alone; a kill still sends none back |
| `DECISION_REMEASURED_AT_TRIGGER` | three looks; a miss files a task and undoes nothing, its place by the harm; a look restarts no count; one agent a day. `trigger_says_when_owed` gains the fifth kind |

**Is this a further attempt?** Yes, at four things:

- Question 3 of the Hook list asks "Have we tried this before?". Nothing enforced it: the list was attached to no task. T05 enforces it.
- The `changes` marker asks for a history entry, but only of whoever thought to write it: 4 task files hold one (observed 2026-12-25,
  method: `grep -rlE` over the task files). Nothing enforced the rule. T05 enforces it.
- A new builder count was to be judged by the tasks landed (`MEASURED_MAX_BUILDERS.count_recorded`), and later sets gave memory, the disk or a
  kill as the reason. Nothing enforced the rule. T11 takes the figures itself. S1533, withdrawn for this, asked for one checklist.
- Every decision had to name a trigger, and an `event` that no tool reads was enough. The rule was too loose. T05 and T06 ask a process
  change for looks besides.

**Its three figures**, all printed by one new command, `make process-changes` (T05). None is marked as ongoing damage but the second:

- **It works**: of the process changes landed since, how many a later one calls a further attempt. Line: 1 in 10 (GUESS). No value before can
  be taken, as nothing recorded it; the week it began in had three on one rule. It could look good while the repeats go on, where nobody calls
  them repeats. So the repeats the reviewer or a later look finds, that the task did not call so, are counted beside it.
- **It broke nothing else**: the block's share of the tokens of the tasks that answer it. Line: 1 in 20 (SC-008).
- **It was used**: process changes that answered the block. Line: at least 20 by the third look.

**What strictness is worth** (FR-018) is printed by the same command, from the verdicts and the review's recorded tokens and minutes: blocks
borne out, blocks that were wrong, repeats let through, and the cost. T05 keeps what it needs, for nothing can be read back that was not kept.

T08 reads all of this after the first twenty, with whether each question changed anything; one that never did goes to the GM. It gives the GM
one recommendation: loosen, tighten, or leave it. It writes the trigger that brings the same reading back after the first hundred. Where "the
wrong checklist" is one in five or more of the reasons given, and at least three of them (GUESSES), at either reading, a first question that
asks for the right checklist is added to both checklists (FR-017). The audit entry these mechanisms owe,
`docs/process/audits/process-changes-learn.md`, is begun by T01 and points here for its figures.

### D11 A sheet for each setting that is tuned (T09 to T11; FR-019 to FR-025)

- **The place of each** (T09): a field on the setting's row of `docs/settings/knobs.json`: `sheet`, `general`, or `never moved: <why>`. The
  three switches outside the list (`claims`, `port`, `research`) get rows of the same kind. `make tiers` prints it, and a check refuses a new
  row without one. Of the 48, six were moved since 2026-12-01 (observed 2026-12-25, method: `spec/02-settings.md`, Why), so most lines will
  say never. The two other settings records, `step-back.json` and `builder-policy.txt`, have no row there: the line of each stands in its
  entry in `docs/settings/CLAUDE.md`. The first is an on/off switch, unmoved since 2026-10-21. The second is never moved to see how it goes:
  its line says that the GM's words alone set it, as they did in December.
- **One that is moved after all** (T11). A setting whose line says it is never moved has no sheet, so its set goes through the general one
  (FR-024): it is set at once, the answer says it has no sheet, and its figures are taken. The line is no longer true, so the same commit
  changes its place to `general`. That was its first move; the second files the task for a sheet. This holds for the switches' and the
  step-back's own commands too. `builder-policy.txt` has no such command: whoever writes the GM's words into it takes the general sheet's
  figures by hand.
- **The form of a sheet** (T09): a page a setting, `docs/settings/sheets/<setting>.md`, whose table a tool reads: a figure, whether the
  setting is judged by it or it explains, its command with the span left open, and how large a difference counts. Under it, the span, the
  settings that must stand still, and the past trials. `general.md` is the fallback.
- **The first four** (T10): `builders`, `compiler-places`, `builders-light` and `research-trees`, from the reasons and figures on record. A
  trial with no figures is entered as such, never filled in afterwards. `research-trees` has only one value on record, 9 since 2026-12-24, so
  its sheet begins with that and no trial.
- **What a value is judged by** (T10; FR-022). One new command prints, for a window, the tasks landed an hour in all and for each kind, and
  the time compiled tasks take from their take to their hand-in, by the pool's log. The kind is read from the task's tag, as the light
  builders' reader does: research is `docs/map`, documentation is the other work whose tree compiles nothing, and compiled is the rest.
- **The line for a squeeze** (T10). T10 takes the scatter before it sets a line: how far each figure moves from one hour to the next over
  hours in which no setting was moved. The line begins at twice that (a GUESS) and stands on the sheet, where it is changed like any figure of
  it. T10 rewords `count_recorded` with its history entry, which gives his words of 1:25 PM ET.
- **The commands of the compile sheet** (T10), for each thing the GM named. Memory, the processor and stalls: `make sampler-report`. Waits on
  the disk: `make sampler-report` too, its "io full avg60" and "io full avg300". How long builders are blocked on the compiler:
  `make sampler-report`'s slot-wait minutes a tree-hour, and `make measure-compare`'s blocking by category. How long tasks take:
  `make task-time`. How long promotions take: `make tier-counts`, hand-in to `develop` and `develop` to `main`. One gap is left: T10 finds out
  whether the waits count a build that has started and then waits for a compiler place; if no command prints that, T10 adds it.
- **What limits the documentation places** (T10). His view is memory; the reason on record for the last set, 25 to 15, is that at 20 "the
  writers took a third of the processor, load 114". The sampler's samples of the hours at 9, 17, 25 and 15 places are compared first: memory
  in use, memory stall, processor stall, tasks landed. If they do not settle it, one trial is run with nothing else moved. The builder asks
  the session for that set, since only its tree can make it.
- **What the light and the research places take from compiled work** (T10): the processor and the memory their sessions use at each count, on
  both sheets. `make sampler-report` gives them for the whole container; where no command gives them for those trees apart, T10 adds it.
- **The tool** (T11): `make tiers SET=` and `make builders-set` write the value first, then start the sheet's commands over the span before as
  a process of their own. The watchdog starts those of after when the span has passed. Both are kept beside the sheet and in one line of its
  trials. A set that breaks a trial marks it cut short. `FIRST=` on either command names the kinds put first for now; left out, none is, and
  the answer says so. The look judges by it (FR-022), prints the split each time, and tells the session once of a judging figure that got
  worse by what counts, or of a squeeze nobody asked for. The trial's line keeps `FIRST=`, the values the other settings with sheets stood at,
  and each set made within the span. With the general sheet the answer says "this setting has no sheet", and the second such set files a task
  for one.
- CHOICE: a set is never refused, and the tool never sets a value back. CHOICE: sheets before the tool, since the session can use a sheet by
  hand on the day it lands. The modes he describes are not built: each trial's line keeps what a set of values for one would be made from.
- Its figures as a process change: it works - trials with both sets of figures, of the sets made (line: 9 in 10, a GUESS; before: none, as
  nothing took them); it broke nothing else - the time a set takes (line: 5 seconds, a GUESS); it was used - sets through a sheet (line: ten
  by the third look). The first could look good while values still go back on a kill alone, so SC-012 is read beside it, or while a squeeze is
  entered as a gain, so SC-014 is too.

## Which task carries which requirement

| task | requirements | what waits on it |
|---|---|---|
| T01 | FR-004, FR-005, FR-006 | T02 to T08 |
| T02 | FR-001, FR-002, FR-003, FR-007, FR-010 (the hand-edit checklist's lines), FR-011, FR-015 | the reviewer needs a block to judge |
| T03 | FR-009, FR-010 (work with no plan review; the hand fix's answers kept) | the trial tries it |
| T04 | FR-016 | nothing is refused before it passes |
| T05 | FR-004 and FR-008 refused, the counts of FR-017 and FR-018 | the looks use its check |
| T06 | FR-011's figures as a trigger, FR-012, FR-013, FR-010 (a hand fix's looks) | the agent runs read its looks |
| T07 | FR-014, FR-010 (the hand fix judged at its first look) | the feature's own figures |
| T08 | FR-017, FR-018 (the reading and the recommendation) | the feature's close |
| T09 | FR-019, FR-020, FR-021 (the form), FR-024 (the general sheet) | T10 |
| T10 | FR-021, FR-022, FR-025 | T11 needs a sheet to run |
| T11 | FR-023, FR-024 (the word, the task for a sheet) | the feature's close |

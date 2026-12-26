<!-- Part 2 of feature 529-process-changes-learn's plan.md, its head's oldest decisions, whole and in order (477 T384); plan.md lists every part -->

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
- T06 was built before T05 (D9). It wrote the triggers of S1572, S1836, S1839, S1844, S1867 and S1906, of the builder count, and of T02.
  Other changes that landed before it have none. A change that lands before T05 writes its own, as question 4 of the tooling checklist says,
  and nothing refuses one without it until T05 (D5).

### D9 The order, and when the tasks are filed

- T01 waits on S1090, which changes the same filing code. S1089 and S1103 are on `staging` already, so no wait is written for them. Each of
  T02 to T05 waits on the one before, because each builds on the last one's code or result.
- T06 waits on T02 alone, whose block holds the figures it looks at, and no longer on T05: T05's check is joined to the looks when it lands.
  CHOICE, from the GM's words of 2026-12-26: 529 is put first, and builder times, chattiness and the slots are to be worked on that day "using
  529 as the framework for doing so". The looks are what tells whether such a change moved its figure.
- T07 waits on T06, whose looks it reads. It also uses T03's `make hand-fix` and criterion (D5, D6), whose code is on `staging` since
  12ac1917aa, so no wait is written for it. T08 waits on T05, whose `make process-changes` it reads, and on T07.
- T09 to T11 wait on nothing of T01 to T08, nor on S1090. Either half can start first, or both at once. T07 and T11 both start work from the
  watchdog; whichever comes second uses what the first made.
- **The tasks are filed** on the GM's word of 2026-12-25, T01 to T11, each a file of its own in `tasks/`.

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


# Tasks - feature 529, a change to our process names its rule

## Tasks

None is filed yet: the GM sees them first (`plan.md`, D9). On his word each is filed by its command below, in this order, each as a file of
its own; the filing gives the ids, T01 to T11. This list is then taken out. `SORT=` is S1089's, for the types with a question list.

Two halves, neither waiting on the other: T01 to T08, a change to our process; T09 to T11, the value of a setting. All are filed together,
so that the ids hold, whichever half starts first.

**T01**, large. Waits on S1090.

```sh
make task-add F=529 KIND=mechanism/tooling TYPE="Task handling, Rule text" PRIORITY=no WAITS="S1090" TITLE="a task names the process rule it serves, changes or adds as it is filed (RULE=, a field of its file; a rule on no card refused, one that names none told so), its brief says whether that rule or its history has changed since, and make rule-history prints the earlier attempts at it, those that other decisions hold among them (529 plan D2 and D4; FR-004 to FR-006)"
```

**T02**, large. Waits on T01.

```sh
make task-add F=529 KIND=mechanism/tooling TYPE="Rule text, Task handling" PRIORITY=no WAITS="F529.T01" TITLE="a tooling checklist of its own beside the map one, built on S1103, and no default between them: a filing with no domain is refused and the open tasks without one are given theirs once; the tooling page says what tooling means and holds the short block on the rule, the earlier attempts, why they fell short and the three figures, and whether the first could look good while the complaint goes on, on trial until T05; the hand-edit checklist asks the same; S1509 is the worked example, its first answers beside what they should have been, and its history says why the attempts before it were not enough; S1530 is pointed to (529 plan D3 and D5; FR-001 to FR-003, FR-007, FR-010, FR-011, FR-015)"
```

**T03**, large. Waits on T02.

```sh
make task-add F=529 KIND=mechanism/tooling TYPE="Review" PRIORITY=no WAITS="F529.T02" TITLE="the reviewer of a tooling plan finds the rule that fits, runs its history and searches the histories by itself before it sees the rule the task named or any answer, and blocks a wrong rule, an attempt left out or a false no-rule; a process change that skips the plan review has its block judged all the same, and make hand-fix keeps the answers of a fix made by hand where they can be judged, its report telling the session that it is live for the session's own hand-fix scripts to call (529 plan D5 and D6; FR-009, FR-010)"
```

**T04**, medium. Waits on T03. No code.

```sh
make task-add F=529 KIND=docs/tooling TYPE="Measurement" SORT="one figure" PRIORITY=no WAITS="F529.T03" FIGURES="of five past repeats, how many the block calls a repeat with the earlier attempts named and a reason the record bears out; of two first attempts, how many it calls one; of six false answers, how many the reviewer blocks" POPULATION="seven past process changes, five repeats and two first attempts, one of the repeats drawn by chance from the histories' entries" BEFORE="T05, which refuses work without the block" TITLE="the block and the reviewer are tried on seven past changes, S1509 among them, by agents that are not told what followed, and mended until they catch what was missed (529 plan D7; FR-016)"
```

**T05**, large. Waits on T04.

```sh
make task-add F=529 KIND=mechanism/tooling TYPE="Check, Task handling" PRIORITY=no WAITS="F529.T04" TITLE="the block is in force: a tooling task that names no rule and no reason for none is refused at its filing, one that does not answer the block at its plan check, and a process change whose rule is cited in none of its files or whose history does not name it at its hand-in; make process-changes counts the changes, the repeats, the reasons, what the block cost, and what the reviewer's blocks caught, got wrong and let through (529 plan D5 and D10; FR-003, FR-004, FR-008, FR-017, FR-018)"
```

**T06**, large. Waits on T05.

```sh
make task-add F=529 KIND=mechanism/tooling TYPE="Measurement, Lane" SORT="a tool" PRIORITY=no WAITS="F529.T05" TITLE="a landed process change, a hand fix like any other, is looked at three times, after about 10, 100 and 1,000 tasks and an hour, a day and a week, by a tool that reads the figures it named, and records them; a figure past its line files a task and undoes nothing, first in the queue and with the session woken where it is ongoing damage, in an ordinary place where it is not (529 plan D8; FR-010 to FR-013)"
```

**T07**, medium. Waits on T06.

```sh
make task-add F=529 KIND=mechanism/tooling TYPE="Review, Lane" PRIORITY=no WAITS="F529.T06" TITLE="the block of each fix made by hand is judged at its first look, all those due together in one agent run; and one agent a day at most asks, of every change with a look come due since the last run, what nobody thought to measure: only what its command shows to be a fault is filed (529 plan D8; FR-010, FR-014)"
```

**T08**, small. Waits on T07. No code.

```sh
make task-add F=529 KIND=docs/tooling TYPE="Measurement" SORT="one figure" PRIORITY=no WAITS="F529.T07" FIGURES="what the block cost of each task's tokens; how many were repeats, by reason; for each question, how many answers changed what was done; the reviewer's blocks borne out, wrong and missed, and their tokens and minutes" POPULATION="the first twenty process changes that answered the block, all read" BEFORE="the feature's close" TITLE="the first twenty process changes are read: what the block cost, how many were repeats and why, and which question never changed anything, which goes to the GM with its figures; a question that asks for the right checklist is added where the wrong one is often the reason; he is told whether to loosen or tighten the reviewer, and the same is read again after a hundred; set down until there are twenty (529 plan D10; FR-017, FR-018)"
```

**T09**, medium. Waits on nothing.

```sh
make task-add F=529 KIND=mechanism/tooling TYPE="Rule text, Check" PRIORITY=no TITLE="every setting is gone through once and given its place: a sheet of its own, the general sheet, or a line saying it is never moved in practice; the form of a sheet and the general one are written, make tiers prints the place, and a new setting without one is refused (529 plan D11; FR-019 to FR-021, FR-024)"
```

**T10**, large. Waits on T09. It lands code, so it is no `docs` task: a light tree compiles nothing.

```sh
make task-add F=529 KIND=mechanism/tooling TYPE="Measurement, Rule text" SORT="two compared" PRIORITY=no WAITS="F529.T09" TITLE="the first four sheets, for the builders, the compiler places, the documentation places and the research places, each with what it is judged by, the commands, the span and what its past trials found; one command prints the tasks landed an hour split into compiled, documentation and research, and the time a compiled task takes, and their scatter from hour to hour is known before a line is set; the last two sheets name the processor and memory they take from compiled work, and which of the two limits the documentation places; the rule that judges a builder count by the total alone is reworded (529 plan D11; FR-021, FR-022, FR-025)"
```

**T11**, large. Waits on T10.

```sh
make task-add F=529 KIND=mechanism/tooling TYPE="Measurement, Lane" SORT="a tool" PRIORITY=no WAITS="F529.T10" TITLE="setting a value runs its sheet's commands by itself, before and again once the span has passed, and keeps both with the past trials, with which kinds of task were put first and what else was set; the look judges by those kinds, always gives the split, and tells the session once where a figure it judges by got worse or compiled work was squeezed out and nobody asked for it; a set is never held, a trial cut short is said to be so, a setting with no sheet is told so and owes one at its second move (529 plan D11; FR-023, FR-024)"
```

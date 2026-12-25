# Tasks - feature 529, a change to our process names its rule

## Tasks

None is filed yet: the GM sees them first (`plan.md`, D9). On his word each is filed by its command below, in this order, each as a file of
its own; the filing gives the ids, T01 to T08. This list is then taken out. Once S1089 lands, a filing whose type has a question list is
asked for `SORT=` too, and its refusal prints the choices.

**T01**, large. Waits on S1090 and S1103.

```sh
make task-add F=529 KIND=mechanism/tooling TYPE="Task handling, Rule text" PRIORITY=no WAITS="S1090 S1103" TITLE="a task names the process rule it serves, changes or adds as it is filed (RULE=, a field of its file; a rule on no card refused, one that names none told so), its brief says whether that rule or its history has changed since, and make rule-history prints the earlier attempts at it, those that other decisions hold among them (529 plan D2 and D4; FR-004 to FR-006)"
```

**T02**, large. Waits on T01.

```sh
make task-add F=529 KIND=mechanism/tooling TYPE="Rule text, Task handling" PRIORITY=no WAITS="F529.T01" TITLE="the approach checklist becomes a map checklist and a tooling checklist with no default between them, the tooling one says what tooling means and holds the short block on the rule, the earlier attempts, why they fell short and the three figures, on trial until T05; the hand-edit checklist asks the same; S1509 is the worked example, its history told why the attempts before it were not enough, and S1530 is pointed to (529 plan D3 and D5; FR-001 to FR-003, FR-007, FR-010, FR-011, FR-015)"
```

**T03**, medium. Waits on T02.

```sh
make task-add F=529 KIND=mechanism/tooling TYPE="Review" PRIORITY=no WAITS="F529.T02" TITLE="the reviewer of a tooling plan finds the rule that fits and the earlier attempts by itself before it opens the task's answers, and blocks a wrong rule, an attempt left out or a false no-rule; a process change that skips the plan review has its block judged all the same, and make hand-fix keeps the answers of a fix made by hand where they can be judged (529 plan D5 and D6; FR-009, FR-010)"
```

**T04**, medium. Waits on T03. No code.

```sh
make task-add F=529 KIND=docs/tooling TYPE="Measurement" PRIORITY=no WAITS="F529.T03" FIGURES="of four past repeats, how many the block calls a repeat with the earlier attempts named and a reason the record bears out; of two first attempts, how many it calls one; of five false answers, how many the reviewer blocks" POPULATION="six past process changes, four repeats and two first attempts, one of the repeats drawn by chance from the histories' entries" BEFORE="T05, which refuses work without the block" TITLE="the block and the reviewer are tried on six past changes, by agents that are not told what followed, and mended until they catch what was missed (529 plan D7; FR-016)"
```

**T05**, large. Waits on T04.

```sh
make task-add F=529 KIND=mechanism/tooling TYPE="Check, Task handling" PRIORITY=no WAITS="F529.T04" TITLE="the block is in force: a tooling task that names no rule and no reason for none is refused at its filing, one that does not answer the block at its plan check, and a process change whose rule is cited in none of its files or whose history does not name it at its hand-in; make process-changes counts the changes, the repeats, the reasons and what the block cost (529 plan D5 and D10; FR-003, FR-004, FR-008, FR-017)"
```

**T06**, large. Waits on T05.

```sh
make task-add F=529 KIND=mechanism/tooling TYPE="Measurement, Lane" PRIORITY=no WAITS="F529.T05" TITLE="a landed process change is looked at three times, after about 10, 100 and 1,000 tasks and an hour, a day and a week, by a tool that reads the figures it named, records them and wakes nobody; a figure past its line files a task (529 plan D8; FR-011 to FR-013)"
```

**T07**, medium. Waits on T06.

```sh
make task-add F=529 KIND=mechanism/tooling TYPE="Review, Lane" PRIORITY=no WAITS="F529.T06" TITLE="one agent a day at most asks of the changes looked at what nobody thought to measure, and judges the block of each fix made by hand; only what its command shows to be a fault is filed (529 plan D8; FR-010, FR-014)"
```

**T08**, small. Waits on T07. No code.

```sh
make task-add F=529 KIND=docs/tooling TYPE="Measurement" PRIORITY=no WAITS="F529.T07" FIGURES="what the block cost of each task's tokens; how many were repeats, by reason; for each question, how many answers changed what was done" POPULATION="the first twenty process changes that answered the block, all read" BEFORE="the feature's close" TITLE="the first twenty process changes are read: what the block cost, how many were repeats and why, and which question never changed anything, which goes to the GM with its figures; set down until there are twenty (529 plan D10; FR-017)"
```

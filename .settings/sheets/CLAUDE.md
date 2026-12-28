# `.settings/sheets/` - what a setting's value is judged by

Load this file when: you write or change the sheet of a setting, or read one after its value was set.

A setting that is tuned has a page here, `<setting>.md`, and its row of `.settings/knobs.json` says `"place": "sheet"`: the page and
the word come and go together. Settings judged alike share one: `"place": "sheet: <page>"`, as
[model-and-effort.md](model-and-effort.md) is for the builders' model and effort, and for the agents' rows too. A setting whose row says `general` is judged by [general.md](general.md). A row that says `never moved: <why>` needs neither.

## The form of a sheet

`make trials` reads the page, so the four columns and their words stay as they are, and a test asks that each sheet can be read:

| figure | part | command | counts from |
|---|---|---|---|
| what is measured, with its unit | `judged by`, `must not get worse` or `explains` | the exact command, its hours left open as `<from>` and `<to>`; or, of one that takes both sides at once, as `<before>` and `<after>`, run at the look alone | the smallest difference that counts as one, first in the cell as a number or `<n>%`, with `GUESS` or where it was measured |

- `judged by`: a value is kept or taken back on these figures alone, the five that `make how-sure` reckons, named as on the other sheets. A
  setting that does not bear on tasks landed is judged by the price of a finished task alone, its sheet saying why. One that needs another
  figure names it, and the tool learns to reckon it in the same task.
- `must not get worse`: the price of a finished task and the reds of a hundred handed in, on every sheet; where the
  price judges, the minutes of a compiled task stand here in its place. They choose no value, and a gain that
  costs one of them is told as a trade.
- `explains`: what tells you what to mend. No wait and no kill sends a value back by itself.

Under the table, in this order, each a heading of its own:

1. **Span**: first the line `Look after: <n> hours`, by which the tool takes its look. Then, before the trial, the smallest difference that would matter, and how long a run must be to show it: `make how-sure
   MATTERS=<it>` reads the scatter of the week before. After it, the word of `make how-sure MATTERS= BEFORE= AFTER= COUNTS="<old> <new>"`.
2. **Other settings that do affect a trial of it**: each with the reason, as `` - `<setting>`: <reason> ``. A change of one named here spoils a
   running trial, and of any other does not, where nobody answers.
3. **Past trials**: `make trials SET=<setting>` lists them, from `.tooling/logs/setting-trials.jsonl`. Those from before the tool (529 T11) stand on the sheet,
   a line each. A trial whose figures were not taken says so; they are never filled in afterwards.

## Before a trial: is one owed?
<!-- PROCESS: SETTING_CHANGED_WITHOUT_TASK.result_stands_while_near -->

Three questions, answered from `make settled SET=<setting> TO=<value>` in the reason of the set:

1. **Is this settled?** SETTLED: set the value by that answer, with no trial of your own.
2. **What has moved since?** OWED AGAIN names each figure, then and now. The old answer is not relied on.
3. **Would another answer change what we do?** Each answer says what it decides. Where nothing would change, no trial is run.

The look keeps the figures of a trial it judges. A trial by turns, or one judged by hand, is added to `.settings/results.json` by whoever ran it.

## What a set does by itself

<!-- PROCESS: SETTING_CHANGED_WITHOUT_TASK.trial_looked_at -->
Every command that sets a setting opens a trial of the value (`FIRST="<compiled|documentation|research>"` says which kinds are put first for
now), starts this page's commands over the hours before, and prints each trial running on another setting with the command that answers for
it. The lane's runner takes the look after the hours named, and tells the session only of a loss or of a squeeze that nobody asked for.

## How a value is judged

<!-- PROCESS: SETTING_CHANGED_WITHOUT_TASK.judged_by_kind -->
`make tasks-landed SINCE= UNTIL=` prints the seven figures: tasks landed an hour in all, compiled, documentation and research, the middle
minutes of a compiled task, the price of a finished task and the reds of a hundred handed in. Two sides are compared by `make how-sure MATTERS=2 BEFORE= AFTER= COUNTS="<old> <new>"`, once with each `FIGURE=`.

- **No kind put first**: the total judges. Where it is not WORSE but compiled tasks or their minutes (`FIGURE=compiled`, `FIGURE=minutes`)
  are, that is a squeeze and not a gain, and is told as one. Where that word is CANNOT TELL and either got worse by the smallest difference or
  more, the command prints A POSSIBLE SQUEEZE, and it is told as that: the higher value still stands. Few trials are long enough to be surer.
- **Documentation or research put first**: the value stands as long as the total is fine. The split is still told.
- **Compiled work put first**: compiled tasks and their minutes judge, whatever the total did.
<!-- PROCESS: NO_SINGLE_MEASURE_IS_THE_AIM.trade_stated -->
- **A sheet with no tasks landed on it**: the price judges, whatever is put first; longer minutes or more reds are written after the word and told as below.
- **Whatever is put first**: a higher price a task (`FIGURE=price`) or more reds (`FIGURE=reds`), sure or possible, is written after the
  word. A sure one is told, a possible one beside BETTER alone. The value is not set back by it: whoever set it writes down the trade, or sets the value back.

The price is the mean, for a few dear tasks are most of what the week pays; a compiled task costs about half as much again as a documentation
one, so read beside it how many were compiled. Reds are told by when the task was handed in, so the last half hour's may still come.

The smallest differences, 2 an hour, a fifth of the minutes or of the price, and 5 reds of a hundred, are GUESSES to be changed on a sheet as trials show more. One hour read alone
settles nothing: `make tasks-landed` prints how much a figure moves from one hour to the next. The minutes' scatter is read from stretches
of 8 compiled tasks or more (GUESS): the middle of one or two is those tasks' own time, days for one that was held.

The hand figures on the first four sheets: `docs/process/SETTING_CHANGED_WITHOUT_TASK/measurements/2026-12-26/529-t10-first-sheets/results.md`.

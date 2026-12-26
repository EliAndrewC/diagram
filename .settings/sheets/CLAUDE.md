# `docs/settings/sheets/` - what a setting's value is judged by

Load this file when: you write or change the sheet of a setting, or read one after its value was set.

A setting that is tuned has a page here, `<setting>.md`, and its row of `docs/settings/knobs.json` says `"place": "sheet"`: the page and
the word come and go together. A setting whose row says `general` is judged by [general.md](general.md). A row that says `never moved: <why>` needs neither.

## The form of a sheet

A tool is to read the table, so its four columns and their words stay as they are:

| figure | part | command | counts from |
|---|---|---|---|
| what is measured, with its unit | `judged by` or `explains` | the exact command, the span left open as `<from>` and `<to>` | the smallest difference that counts as one, with `GUESS` or where it was measured |

- `judged by`: a value is kept or taken back on these figures alone. A setting that does not bear on tasks landed names another
  figure, and why.
- `explains`: what tells you what to mend. No wait and no kill sends a value back by itself.

Under the table, in this order, each a heading of its own:

1. **Span**: before the trial, the smallest difference that would matter, and how long a run must be to show it: `make how-sure
   MATTERS=<it>` reads the scatter of the week before. After it, the word of `make how-sure MATTERS= BEFORE= AFTER= COUNTS="<old> <new>"`.
2. **Other settings that do affect a trial of it**: each with the reason. A setting that is not named may move meanwhile.
3. **Past trials**: one line each, with its date, the value before and after, which kinds of task were put first, what else was set
   meanwhile, the figures of before and after with their range, and the command's word. A trial whose figures were not taken says so; they are never filled in afterwards.

## How a value is judged

<!-- PROCESS: SETTING_CHANGED_WITHOUT_TASK.judged_by_kind -->
`make tasks-landed SINCE= UNTIL=` prints the five figures: tasks landed an hour in all, compiled, documentation and research, and the middle
minutes of a compiled task. Two sides are compared by `make how-sure MATTERS=2 BEFORE= AFTER= COUNTS="<old> <new>"`, once with each `FIGURE=`.

- **No kind put first**: the total judges. Where it is not WORSE but compiled tasks or their minutes (`FIGURE=compiled`, `FIGURE=minutes`)
  are, that is a squeeze and not a gain, and is told as one. Where that word is CANNOT TELL and either got worse by the smallest difference or
  more, the command prints A POSSIBLE SQUEEZE, and it is told as that: the higher value still stands. Few trials are long enough to be surer.
- **Documentation or research put first**: the value stands as long as the total is fine. The split is still told.
- **Compiled work put first**: compiled tasks and their minutes judge, whatever the total did.

The smallest differences, 2 an hour and a fifth of the minutes, are GUESSES to be changed on a sheet as trials show more. Twice what a figure
moves from one hour to the next, which `make tasks-landed` prints, was 8.5 for the total and 5.1 for compiled tasks over the week to
2026-12-26, against 16 and 11 an hour that day: too wide for a line, and right for one hour read alone. The minutes' scatter is read from stretches of
8 compiled tasks or more (GUESS): the middle of one or two is those tasks' own time, days for one that was held.

The hand figures on the first four sheets: `docs/process/SETTING_CHANGED_WITHOUT_TASK/measurements/2026-12-26/529-t10-first-sheets/results.md`.

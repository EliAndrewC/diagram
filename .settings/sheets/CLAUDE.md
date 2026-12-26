# `docs/settings/sheets/` - what a setting's value is judged by

Load this file when: you write or change the sheet of a setting, or read one after its value was set.

A setting that is tuned has a page here, `<setting>.md`, and its row of `docs/settings/knobs.json` says `"place": "sheet"`: the page and
the word come and go together. A setting whose row says `general` is judged by [general.md](general.md). A row that says `never moved: <why>` needs neither.

## The form of a sheet

A tool is to read the table, so its four columns and their words stay as they are:

| figure | part | command | counts from |
|---|---|---|---|
| what is measured, with its unit | `judged by` or `explains` | the exact command, the span left open as `<from>` and `<to>` | the smallest difference that counts as one, with `GUESS` or where it was measured |

- `judged by`: a value is kept or taken back on these figures alone. Tasks landed an hour, split into compiled, documentation and
  research, and the time a compiled task takes from its take to its hand-in. A setting that does not bear on tasks landed names another
  figure, and why.
- `explains`: what tells you what to mend. No wait and no kill sends a value back by itself.

Under the table, in this order, each a heading of its own:

1. **Span**: how long a trial runs before it can be judged.
2. **Other settings that do affect a trial of it**: each with the reason. A setting that is not named may move meanwhile.
3. **Past trials**: one line each, with its date, the value before and after, which kinds of task were put first, what else was set
   meanwhile, and the figures of before and after. A trial whose figures were not taken says so; they are never filled in afterwards.

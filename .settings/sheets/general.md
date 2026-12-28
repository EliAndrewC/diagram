# The general sheet: a setting with none of its own

Load this file when: you set a value, and `make tiers` says the setting has no sheet of its own.

It is a fallback, and a gap in what we measure: it cannot say which figures explain this one setting. A setting moved a second time through
it owes a sheet of its own (`CLAUDE.md` beside this file; the second time is a GUESS).

| figure | part | command | counts from |
|---|---|---|---|
| tasks landed an hour, in all | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| compiled tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| documentation tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| research tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| middle minutes of a compiled task, take to hand-in | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 20% (GUESS) |
| price of a finished task, in thousands of tokens weighed by price | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 20% (GUESS) |
| reds of a hundred handed in: put out of promotion for a red | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 5 (GUESS) |
| memory, processor and disk waits, and the minutes builders wait for a compiler | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |
| how long promotions take | explains | `make tier-counts SINCE=<from> UNTIL=<to>` | not measured |

`<from>` and `<to>` are ISO UTC times. The set opens a trial, and a tool takes the figures over the span before the set and over the span after it.
How they are read together, and what a squeeze is: `CLAUDE.md` beside this file, "How a value is judged".

## Span

Look after: 4 hours (GUESS), taken by itself; seldom long enough to be sure.

<!-- PROCESS: SETTING_CHANGED_WITHOUT_TASK.unsure_keeps_higher -->
Before the set, name the smallest difference that would matter and ask how long a run must be to show it: `make how-sure MATTERS=<it>`.
It answers from the scatter of the week before. Where that is longer than can be had, set the two values by turns, as it says, or say
beforehand that the trial will not settle it. Two hours settle nothing (S1861's results,
`docs/process/SETTING_CHANGED_WITHOUT_TASK/measurements/2026-12-26/s1861-how-sure/results.md`).

After it, the word is the command's: `make how-sure MATTERS=<it> BEFORE=<from>..<to> AFTER=<from>..<to> COUNTS="<old> <new>"`. CANNOT TELL is
written so, never as no difference, and of a limit on how much runs at once the higher value then stays. Say beside it whether the
tasks were alike and what else changed; the command lists the hand-ins of each side and the settings that moved.

## Raising and lowering

<!-- PROCESS: SETTING_CHANGED_WITHOUT_TASK.limit_raised_quickly, FAULT_FIXED_AT_ITS_CAUSE.load_kept_until_mended -->
For a limit on how much runs at once: raise it by several at once where the machine has carried more before
(`SETTING_CHANGED_WITHOUT_TASK.limit_raised_quickly`). Before lowering it, say whether a bug is behind the strain. If one is, the limit stays
until the bug is mended, but for a rare exception such as urgent work held up, which the reason names (`FAULT_FIXED_AT_ITS_CAUSE.load_kept_until_mended`).
<!-- PROCESS: SETTING_CHANGED_WITHOUT_TASK.action_throttled_not_workers -->
Before lowering a count of workers, name the one action that uses up what is short, by its measurement, and limit that instead.

## Other settings that do affect a trial of it

None is known for a setting with no sheet, so another setting's change lets the trial go on unless somebody answers that it spoils it. Whoever
sets the other one is shown the trial: say what that setting does, whether it could have moved the figures above, and why.

## Past trials

Which still stand, asked before another trial: `make settled SET=<setting> TO=<value>` ([CLAUDE.md](CLAUDE.md), "Before a trial").

`make trials SET=<setting>`. What its moves before 529 T11 showed stands in the reasons of its commits:
`git log --format='%ad %s' --grep='<setting>' -- .settings/switches.toml .settings/switches.json docs/settings/switches.json`.

# What the brief's rule file is worth, and what it takes (S2289, 2026-12-28)

Question: which builders need the file on their task's process rule, and what does the brief cost once only they are sent to it?

**Answer.** Those whose rule may fit no longer: it was reworded, taken off its card or put on it since the filing, or a new rule was set near
it. That is 27 of 923 builders. The brief then takes about 26 minutes a day over all builders, 10 of them the file's. No builder was found
whose work the file changed, so whether it earns even that is open.

| UTC day | briefs | to the first call, min | own rule changed: builders, min | a rule added near | history alone | nothing changed | unsettled or unreadable | rule alone |
|---|---|---|---|---|---|---|---|---|
| 2026-12-26 | 588 | 25 | 6, 1.1 | 6, 2.9 | 4, 2.3 | 47, 10.0 | 1, 2.0 | 55, 39.6 |
| 2026-12-27 | 200 | 7 | none | 1, 0.1 | 1, 0.2 | 39, 15.5 | 9, 3.8 | 1, 0.9 |
| 2026-12-28 to 06:24Z | 135 | 4 | 6, 8.4 | 8, 11.0 | 11, 7.5 | 25, 22.2 | 33, 32.0 | none |

- **What stays**: the first call and the next two columns, 60 minutes in 2.27 days, so 26 a day. At the rate of 2026-12-28 alone it is 23
  minutes in 6.4 hours, 88 a day, 73 of them the file's: the tasks started that night had waited for days.
- **What goes**: the last four columns, 136 minutes in the same time, 60 a day.

## Did the file change anyone's work

Of 36 builders told of a change of any kind, 9 have another rule in their task's file now. The `builder-step-check` reader
(`aa2aae9300b61d0f9`) opened each of the nine: six became `none`, five of them measurements or looks that change no rule; two name rules
that their own work added; one, S1918, moved to a rule added near its own since the filing, after its code edits and by its own reading of
the card. So the nine show no work changed by the file, though S1918 shows that a nearer rule does come up while a task waits. 15 of the 36
were told of history entries alone, and none of these has another rule for that reason.

## Method

- `count.py`, over the builders' transcripts: each brief once; the time from the brief to the first call, 60 s at the most; and, up to the
  first edit, each call that names the rule file, the placement checklist or the field, with the turn that read its reply.
- `changed.py`: each rule file that told of a change, as the builder read it, beside what that task's file says now.

## What it does not show

- A call made beside others is counted whole, so the minutes lean high; a confirmation written after the first edit is not counted.
- "Rule alone" is a file cut by its reader or not told apart by the script; some of those builders may have had a change.

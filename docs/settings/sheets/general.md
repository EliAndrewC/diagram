# The general sheet: a setting with none of its own

Load this file when: you set a value, and `make tiers` says the setting has no sheet of its own.

It is a fallback, and a gap in what we measure: it cannot say which figures explain this one setting. A setting moved a second time through
it owes a sheet of its own (`CLAUDE.md` beside this file; the second time is a GUESS).

| figure | part | command | counts from |
|---|---|---|---|
| tasks landed an hour, in all and for compiled, documentation and research tasks | judged by | `make task-time SINCE=<from> UNTIL=<to>` names each landed task (it can run for several minutes); the split by kind is counted by hand from each task's tag | above the ordinary scatter from hour to hour, not measured yet: a GUESS |
| the time a compiled task takes, from its take to its hand-in | judged by | `make task-time SINCE=<from> UNTIL=<to>` | the same |
| memory, processor and disk waits, and the minutes builders wait for a compiler | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |
| how long promotions take | explains | `make tier-counts SINCE=<from> UNTIL=<to>` | not measured |

`<from>` and `<to>` are ISO UTC times. Take the figures over the span before the set, and again over the span after it.

## Span

Two hours at least, and as long before the set as after it (a GUESS).

## Other settings that do affect a trial of it

None is known for a setting with no sheet. For each setting that moved in the same hours (`make tiers` gives the time of each one's last
set), say what it does and whether it could have moved the figures above, and why. Where it could, the trial is not judged; where it could
not, the trial stands.

## Past trials

They are not kept here. What the setting's last moves showed stands in the reasons of its commits:
`git log --format='%ad %s' --grep='<setting>' -- docs/settings/switches.json`.

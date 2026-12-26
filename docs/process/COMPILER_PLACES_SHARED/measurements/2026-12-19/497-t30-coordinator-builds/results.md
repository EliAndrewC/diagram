# The coordinator's tree waiting on builds of its tool (497 T30, 2026-12-19)

Load this file when: you change which build of `l7r-gate` a command in the coordinator's tree runs, or count those builds again.

**The answer.** In the seven days from 2026-12-13T01:35Z to 2026-12-20T01:35Z the tree's commands stood behind 392 builds of
`l7r-gate`, 29,796 s in all, 161 of them a minute or longer. Briefs and filings were 123 of the builds and a third of the seconds.

| command | builds | total s | median s | longest s | 60 s or more |
|---|---|---|---|---|---|
| `make builder-brief` | 74 | 5,091 | 38 | 598 | 28 |
| `make file-staged` | 49 | 4,766 | 55 | 620 | 23 |
| `make tick` | 6 | 912 | 152 | 484 | 4 |
| no make target named | 183 | 13,175 | 32 | 423 | 71 |
| every command | 392 | 29,796 | 39 | 620 | 161 |

Beside the build, 59 briefs waited 3,835 s for a build slot (longest 305 s) and 38 filings 3,199 s (longest 561 s).

**How.** `builds.sh`, over the `tool-build` and `slot-wait` lines of `l7r-events/`. A line's seconds are its end less its start. Calls that
waited on one build at the same time each have a line, so the sum is time commands waited, not compile time.

**Not told here.** A brief started by the runner and one started by the session carry the same target, so the 74 are both. How many of
the 123 would have met a case that still builds is not measured.

# Builders started close together or apart (S2203, 2026-12-27)

**The trial.** `make builder-brief` of open standalone documents tasks in a scratch clone of `develop`, by the kept tools, while the
project's own builders worked beside it. No builder was launched. Seconds from a brief's start to its end; io stall from `/proc/pressure/io`.

| run | started | wall | a brief, median | longest | io stall |
|---|---|---|---|---|---|
| one alone, its tree made | 1 of 1 | 13 s | 10.8 s | 10.8 s | 2.1 s |
| twelve at once, their trees standing | 12 of 12 | 45 s | 39.2 s | 40.0 s | 23.9 s |
| twelve at once, the clone's first run | 12 of 12 | 150 s | 147.6 s | 148.6 s | 24.7 s |

The first run also made its twelve trees and built tools the new clone lacked, so it does not say what close starts cost. Twelve
starts 30 s apart were not run: the eleven gaps alone are 330 s.

**The logs.** Starts since 2026-12-18 in `builder-pool.log` (`take`) and `l7r-lane/agents/launched.jsonl`: the seconds from a tree taken to its
builder launched, by the time to the nearest other start.

| nearest other start | starts | median | 90% within |
|---|---|---|---|
| under 5 s | 43 | 8 s | 52 s |
| 5 to 15 s | 170 | 10 s | 26 s |
| 15 to 30 s | 163 | 16 s | 33 s |
| 30 to 60 s | 339 | 27 s | 59 s |
| 60 s or more | 1,028 | 26 s | 85 s |

These starts were not dealt out by chance, so the table shows no harm from close starts, not that they are quicker.

**The one harm.** In the trial 4 of the pool log's first 24 lines were broken, two or more briefs written into each other. The live log held 11
such lines of 37,245. Each line is now one write.

**Not measured**: twelve `claude` programs launched in the same second.

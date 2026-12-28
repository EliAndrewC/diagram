# The standard 4-line change: the report tried on real builders (S2236)

2026-12-27. No run of the standard change stands yet: the coordinating session alone starts builders by name, and a trial's hand-in needs
this code on `develop` first. S2236 built the target and tried its report on four fix builders that had finished that evening, whatever
they changed. These are NOT times of a 4-line change, and nothing is decided on them.

`make standard-change TASKS="S2219 S2220 S2225 S2229"`:

4 finished run(s)

| step | the middle run | least to most | S2219 | S2220 | S2225 | S2229 |
|---|---:|---:|---:|---:|---:|---:|
| the model, after it | 382 s | 125 s to 679 s | 254 s | 511 s | 679 s | 125 s |
| make builder-checks, rust-test | 247 s | 88 s to 836 s | 88 s | 99 s | 396 s | 836 s |
| make decide and the plan review | 82 s | 0 s to 147 s | 0 s | 147 s | 136 s | 28 s |
| edits | 75 s | 1 s to 261 s | 27 s | 123 s | 261 s | 1 s |
| make builder-done, to staging | 66 s | 21 s to 329 s | 21 s | 100 s | 329 s | 32 s |
| reading and other calls | 29 s | 12 s to 96 s | 13 s | 96 s | 45 s | 12 s |
| the model, before its first edit | 16 s | 11 s to 49 s | 11 s | 17 s | 15 s | 49 s |
| tree taken, to the builder's first word | 7 s | 5 s to 8 s | 6 s | 8 s | 7 s | 5 s |
| other make targets | 5 s | 4 s to 89 s | 6 s | 89 s | 4 s | 4 s |
| the whole | 1141 s | 427 s to 1871 s | 427 s | 1189 s | 1871 s | 1093 s |

Checked against another source: S2219, S2220 and S2225 each last what their `take` and `done` lines of the pool's log say (02:37:37 to
02:44:44, 427 s; 02:37:30 to 02:57:19, 1,189 s; 02:37:17 to 03:08:28, 1,871 s). In each run the steps add up to the whole, by construction.

**Its weak points.** A call that runs beside another counts only the time it adds. A trial's hand-in writes one more commit than a real
one and moves `staging` by its task's file alone, so what the hand-in reads of its commit after the swap is less than a real change's.

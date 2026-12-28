# The errors behind the other figures that the looks judge (S2714), 2026-12-28 at about 23:00 UTC

Five of the six misses that past looks filed from `make pace-report` lay within two standard errors of their line; the sixth is a count.

How got: `python3 -I past.py . /diagram/.git`: each recorded miss beside the row of `pace.jsonl` that the look read, its error worked out over that
row's tasks. The means agree with the recorded values.

| look | figure | mean | standard error | tasks | line | within two of it |
|---|---|---:|---:|---:|---:|---|
| S2002 look 2 | paper-turns | 12.4 | 1.16 | 40 | 11 | yes |
| S2278 look 1 | plan-review-min | 2.2 | 1.00 | 10 | 1.5 | yes |
| S2038 look 1 | tools-not-its-own | 0.2 | 0.10 | 83 | 0.1 | yes |
| S2209 look 1 | unnamed-min | 1.5 | 0.49 | 8 | 1 | yes |
| S2329 look 1 | work-min-to-10 | 24.2 | 13.87 | 2 | 15 | yes |
| S2296 look 1 | steps-asked-no-task | 24 | none, a count | - | 0 | no, a miss |

What the 154 figures with a command are (the `looks` triggers of `docs/process/*/ident.json` that day, by reading what each prints):

| what it is | commands | standard error |
|---|---|---|
| a mean over tasks, changes or runs | `pace-report`, `pre-review-figures`, `test-starts`, `builder-turns` | of the mean |
| a share of minutes or tokens | `task-time`, `task-time-turns-and-tokens`, `process-changes` (the six) | of a ratio of sums, over the tasks |
| a median | `task-time` (the hand-ins' steps), `task-time-turns-and-tokens` (the median task) | half the way between the cases half a root of their number to either side |
| a share of cases | `process-changes` (tried again), `past-cases`, `speed-aims`, `passed-over` | of a share |
| so many an hour | `screen-turns`, `watchdog-report` (UNACTED) | the root of the count |
| a count, a maximum, or one reading | the rest: `process-looks`, `split-count`, `trials`, `settled`, `session-turns`, `tool-yield`, `builder-steps-cost`, `guard-log`, `rule-history`, `call-cost`, the `steps-` and `look-processor-s` figures of `pace-report` | none: it is what it is |

Limits: tasks that ran side by side, and turns that came in a burst, are not independent, so the true scatter is wider than the error says. The past misses
of the other commands were not worked out again: their logs' cases at the time of the look are not kept beside the record.

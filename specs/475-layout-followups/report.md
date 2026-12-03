# Feature report - 475-layout-followups

Written by `make feature-report F=475` from 4813 events (2026-12-02T04:40 to 2026-12-03T10:13 UTC), 21 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 13 h 19 min | - |
| waiting: a background run | 8 h 19 min | 51% |
| thinking | 5 h 57 min | 37% |
| other tool | 1 h 12 min | 7% |
| waiting: spec-fidelity | 16 min | 2% |
| review | 10 min | 1% |
| waiting: the GM | 7 min | 1% |
| waiting: general-purpose | 3 min | 0% |
| waiting: round-arbiter | 3 min | 0% |
| tests | 3 min | 0% |
| waiting: spec-amend | 1 min | 0% |
| dispatching: other subagent | 1 min | 0% |
| waiting: spec-fidelity-verify | 1 min | 0% |
| docs | 1 min | 0% |
| waiting: subagent | 0 min | 0% |
| spec-kit step | 0 min | 0% |
| waiting: escalation-check | 0 min | 0% |
| waiting: tier-cycle | 0 min | 0% |
| waiting: impl-drift | 0 min | 0% |
| edit | 0 min | 0% |
| dispatching: record check | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |
| dispatching: claims check | 0 min | 0% |
| land | 0 min | 0% |
| waiting: message-check | 0 min | 0% |

The session's own time above; its 1046 subagent tool call(s) (of 1926) are counted apart (0 by the subagent transcripts, 1046 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 103 run(s), 6 h 41 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 76 | 27 | 0 | 1 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 7 | 0 | 0 | 0 | 0 | 32 | 0 | 1 | 0 | 0 | 0 |
| T09 | 160 | 41 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 9 | 37 | 11 | 0 | 0 | 0 | 0 | 59 | 1 | 0 | 0 | 0 | 0 |
| T06 | 223 | 44 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 7 | 16 | 6 | 0 | 0 | 0 | 0 | 54 | 4 | 2 | 0 | 0 | 88 |
| T41 | 31 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 11 | 0 | 0 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 |
| T02 | 331 | 101 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 0 | 21 | 62 | 8 | 3 | 0 | 0 | 2 | 122 | 1 | 5 | 0 | 0 | 0 |
| T03 | 14 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 |
| T04 | 17 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 |
| T48 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T127 | 664 | 33 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 20 | 32 | 11 | 0 | 0 | 0 | 4 | 55 | 0 | 0 | 0 | 0 | 507 |
| T05 | 230 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 223 |
| T01 | 11 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 4 |
| T07 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T08 | 14 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 4 |
| T15 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T24 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T50 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T26 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T23 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T34 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T38 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T33 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T70 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T25 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T39 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T27 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T29 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T121 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T31 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T129 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T40 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T47 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T57 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T79 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T650 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T100 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T83 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T42 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T128 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T59 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T60 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 5d79909889416ea87126ffd4d955771b88f13e12 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 1773 | 285 | 1 | 5 | 4 | 1 | 0 | 0 | 0 | 10 | 0 | 1 | 68 | 158 | 45 | 3 | 0 | 0 | 6 | 346 | 7 | 7 | 0 | 0 | 827 |

| task | agents | agent minutes | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 87 | 325 | 33943.2 | 460.2 | 1354.8 | 294.2 | 0 | 0 | spec-fidelity 31, tier-cycle 30, spec-amend 6, general-purpose 6, spec-cycle 4, round-arbiter 3, message-check 2, claims-triage 1, escalation-check 1, modal-triage 1, impl-drift 1, spec-fidelity-verify 1 |
| T06 | 1 | 15 | 4357.2 | 17.7 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T41 | 1 | 0 | 44.9 | 2.6 | 0.0 | 0.0 | 0 | 0 | quote-check 1 |
| T02 | 2 | 6 | 2701.2 | 20.3 | 35.0 | 4.6 | 0 | 0 | general-purpose 1, round-arbiter 1 |
| T03 | 2 | 16 | 3516.5 | 19.2 | 0.0 | 0.0 | 0 | 0 | general-purpose 2 |
| T04 | 1 | 7 | 2798.4 | 21.8 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T48 | 2 | 15 | 5441.1 | 26.3 | 0.0 | 0.0 | 0 | 0 | general-purpose 2 |
| T127 | 1 | 8 | 1726.7 | 8.2 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T05 | 2 | 22 | 4888.9 | 26.6 | 0.0 | 0.0 | 0 | 0 | general-purpose 2 |
| T01 | 1 | 12 | 1967.7 | 10.1 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T07 | 1 | 8 | 1229.1 | 8.6 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T08 | 1 | 8 | 1544.2 | 8.4 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T15 | 1 | 11 | 3069.8 | 15.4 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T24 | 7 | 40 | 14415.7 | 105.6 | 0.0 | 0.0 | 0 | 0 | general-purpose 7 |
| T50 | 1 | 48 | 11753.3 | 43.1 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T26 | 3 | 63 | 21279.9 | 93.2 | 0.0 | 0.0 | 0 | 0 | general-purpose 3 |
| T23 | 2 | 4 | 763.6 | 7.7 | 0.0 | 0.0 | 0 | 0 | message-check 1, general-purpose 1 |
| T34 | 1 | 49 | 18059.6 | 41.7 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T38 | 1 | 13 | 3518.0 | 16.2 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T33 | 1 | 0 | 14.8 | 0.8 | 0.0 | 0.0 | 0 | 0 | message-check 1 |
| T70 | 1 | 14 | 5390.3 | 19.2 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T25 | 2 | 39 | 11760.1 | 41.7 | 0.0 | 0.0 | 0 | 0 | general-purpose 2 |
| T39 | 1 | 39 | 12728.2 | 48.1 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T27 | 2 | 1 | 288.4 | 6.8 | 0.0 | 0.0 | 0 | 0 | impl-drift 1, record-format 1 |
| T29 | 1 | 1 | 86.7 | 2.9 | 0.0 | 0.0 | 0 | 0 | record-format 1 |
| T121 | 1 | 0 | 15.1 | 1.0 | 0.0 | 0.0 | 0 | 0 | message-check 1 |
| T31 | 1 | 14 | 3729.1 | 21.9 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T129 | 1 | 0 | 14.9 | 0.6 | 0.0 | 0.0 | 0 | 0 | message-check 1 |
| T40 | 2 | 23 | 6056.4 | 36.8 | 0.0 | 0.0 | 0 | 0 | general-purpose 2 |
| T47 | 1 | 50 | 13838.0 | 51.5 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T57 | 1 | 32 | 5640.9 | 33.5 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T79 | 1 | 7 | 2277.1 | 13.5 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T650 | 1 | 9 | 3158.1 | 18.3 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T100 | 4 | 16 | 9302.2 | 38.1 | 0.0 | 0.0 | 0 | 0 | message-check 3, general-purpose 1 |
| T83 | 1 | 17 | 4063.3 | 19.3 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T42 | 3 | 16 | 9077.2 | 41.3 | 0.0 | 0.0 | 0 | 0 | message-check 2, general-purpose 1 |
| T128 | 1 | 6 | 2201.0 | 12.4 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T59 | 2 | 22 | 11995.3 | 61.5 | 0.0 | 0.0 | 0 | 0 | general-purpose 1, message-check 1 |
| T60 | 3 | 13 | 7375.8 | 37.8 | 0.0 | 0.0 | 0 | 0 | message-check 2, general-purpose 1 |
| 5d79909889416ea87126ffd4d955771b88f13e12 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| all | 149 | 990 | 246031.9 | 1459.8 | 1389.9 | 298.8 | 1 | 0 | |

the critical path: 1773 min of wall clock; beside it, the agents' own minutes summed: 990 min over 149 agents, 246031.9k tokens in and 1459.8k out (0 with no count), the advisor's own 1389.9k in and 298.8k out beside them (0 with no count); rework: 1 refused landing, 0 plan re-rounds (feature 451 T10, D7)

booked by: carried 1694 min, the mark 76 min, named 3 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 159 min, an agent 399 min, a monitor alone 0 min, none 7 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 1320 | 1155.3 | 2.0 | 15.6 | 6.1 | 1.9 | 0.0 | 0.0 | 0.0 | 11.3 | 0.0 | 2.6 | 1115.8 | 894.8 |
| T09 | 1 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 |
| T06 | 42 | 13.7 | 1.4 | 4.6 | 4.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.3 | 6.1 |
| T02 | 30 | 1.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.1 | 0.0 |
| T03 | 40 | 10.4 | 0.0 | 0.1 | 1.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 8.9 | 2.8 |
| T04 | 28 | 3.1 | 0.2 | 0.3 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.5 | 0.0 |
| T48 | 5 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 |
| T05 | 50 | 18.6 | 0.8 | 5.6 | 9.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.5 | 7.2 |
| T01 | 19 | 9.6 | 0.4 | 5.0 | 3.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.9 | 2.7 |
| T07 | 17 | 9.0 | 0.6 | 3.2 | 1.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.8 | 5.3 |
| T08 | 20 | 10.9 | 0.6 | 4.7 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 5.5 | 5.4 |
| all | 1572 | 1232.0 | 6.0 | 39.1 | 26.5 | 1.9 | 0.0 | 0.0 | 0.0 | 11.3 | 0.0 | 2.7 | 1144.5 | 924.4 |

runs: 1572 Bash calls of every session and agent (157 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 36 refused before running; phases tied to no run: 260 (92.7 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-next | 31 min |
| Bash | 10 min |
| make owe | 7 min |
| make file-staged | 5 min |
| make builder-brief | 5 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| general-purpose | 37 | findings 17 |
| spec-fidelity | 33 | FAITHFUL 1, clean 4, findings 21 |
| tier-cycle | 30 | findings 30 |
| message-check | 14 | PASS 6 |
| spec-amend | 6 | FAITHFUL 2, findings 4 |
| round-arbiter | 4 | BLOCKED 1, findings 3 |
| spec-cycle | 4 | FAITHFUL 2, findings 2 |
| record-format | 3 | - |
| impl-drift | 2 | findings 1 |
| claims-triage | 1 | - |
| escalation-check | 1 | - |
| modal-triage | 1 | findings 1 |
| quote-check | 1 | findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| message-check | guard-messages | 9 |
| record-format | q-0001 | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 6 over 935 changed lines: cascade ratio 0.01
- tasks ticked: 6 of 9
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 6 (0.000) tagged of 6 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 6 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (935 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 31 | 2 h 02 min | 21404k | 307.0k | 0.033 | 22.9k |
| impl-drift | 2 | 4 min | 1275k | 9.7k | 0.002 | 1.4k |
| spec-fidelity-verify | 1 | 2 min | 745k | 10.6k | 0.001 | 0.8k |
| record-format | 2 | 2 min | 246k | 8.4k | 0.002 | 0.3k |
| message-check | 14 | 2 min | 214k | 12.9k | 0.015 | 0.2k |
| escalation-check | 1 | 1 min | 59k | 2.8k | 0.001 | 0.1k |
| quote-check | 1 | 0 min | 45k | 2.6k | 0.001 | 0.0k |

This report took 36.1 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).

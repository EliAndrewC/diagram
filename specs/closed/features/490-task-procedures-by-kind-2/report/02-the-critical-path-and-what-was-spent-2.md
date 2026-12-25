## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| T30 | 5 | 3.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.6 | 0.0 | 0.0 | 0.0 | 0.0 |
| T625 | 5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T84 | 19 | 11.5 | 0.0 | 1.8 | 1.7 | 0.0 | 0.0 | 0.0 | 0.0 | 3.7 | 0.0 | 2.2 | 2.2 | 0.0 |
| T88 | 14 | 6.7 | 0.0 | 0.0 | 3.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.0 | 2.6 | 0.7 | 0.0 |
| T91 | 159 | 338.1 | 5.8 | 20.0 | 66.3 | 0.0 | 0.0 | 0.0 | 0.0 | 7.8 | 0.0 | 11.9 | 226.2 | 94.3 |
| 489:T80 | 0 | 0.6 | 0.0 | 0.0 | 0.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| all | 4095 | 5049.5 | 600.5 | 108.5 | 726.1 | 0.0 | 0.0 | 0.0 | 0.0 | 94.9 | 9.2 | 65.0 | 3445.4 | 2170.7 |

runs: 4095 Bash calls of every session and agent (183 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 210 refused before running; phases tied to no run: 2203 (1564.1 min)


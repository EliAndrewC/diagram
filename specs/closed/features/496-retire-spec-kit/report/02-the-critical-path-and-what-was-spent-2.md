## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| T01 | 497 | 262.0 | 68.9 | 2.4 | 16.6 | 0.0 | 0.0 | 0.0 | 0.0 | 3.1 | 0.0 | 2.5 | 168.4 | 103.2 |
| T02 | 140 | 131.4 | 20.4 | 4.6 | 2.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.2 | 1.2 | 102.3 | 81.4 |
| T03 | 169 | 148.3 | 14.1 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.9 | 0.2 | 0.0 | 132.7 | 114.1 |
| T04 | 56 | 52.9 | 6.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 46.6 | 31.4 |
| T05 | 155 | 114.5 | 3.7 | 0.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.2 | 6.4 | 0.3 | 102.3 | 47.7 |
| T06 | 96 | 107.0 | 6.5 | 4.6 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.0 | 1.4 | 93.8 | 52.2 |
| T07 | 42 | 23.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 1.2 | 22.2 | 14.1 |
| T08 | 4448 | 5389.3 | 516.4 | 68.1 | 72.0 | 0.0 | 0.0 | 0.0 | 0.0 | 78.4 | 67.2 | 21.0 | 4566.1 | 3211.1 |
| T15 | 271 | 295.3 | 3.6 | 49.1 | 68.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.9 | 0.0 | 0.0 | 173.8 | 246.1 |
| T11 | 61 | 22.1 | 0.3 | 10.8 | 9.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.7 | 0.0 | 0.4 | 0.9 | 0.0 |
| T33 | 380 | 57.9 | 0.0 | 7.7 | 3.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.9 | 1.5 | 0.7 | 43.7 | 21.7 |
| all | 8081 | 9024.6 | 800.1 | 323.7 | 871.2 | 0.0 | 0.0 | 0.0 | 0.0 | 120.5 | 76.8 | 34.5 | 6797.7 | 5101.4 |

runs: 8081 Bash calls of every session and agent (375 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 506 refused before running; phases tied to no run: 2507 (1672.5 min)


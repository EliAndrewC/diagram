# How many of the older tests refused had been edited (2026-12-28, S2736)

`python3 -I edited.py /diagram 2026-12-28T13:02 2026-12-28T23:50 5a3e52967e`: the 143 tests of S2312a's count that stood before their
session's work and were refused for naming no rule, each read at `staging` before the run and at 5a3e52967e.

| the test's code and `Asserts` lines | tests |
|---|---|
| the same at both | 124 |
| read otherwise | 19 |

So asking only tests added or edited would have left out at least 124 of the 143. The 40 new tests that came to name a rule (S2312a's
table) are asked as before. 12 of the 35 refused runs held older tests alone.

Bounds: another task's edit counts among the 19 too, so fewer than 19 may have been edited by the session refused. A test in a suite is
looked up as a Rust function, as S2312a did, so its cases are not counted.

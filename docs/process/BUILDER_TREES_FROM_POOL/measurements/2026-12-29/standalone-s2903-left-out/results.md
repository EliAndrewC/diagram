# Runs refused for a T= or F= left out (standalone S2903)

`python3 count.py 2026-12-29T01:00Z 2026-12-29T17:00Z`, run 2026-12-29 over `~/.claude/projects`: tool results that hold a target's
refusal beside make's own error line for it, so that a retelling of one is not counted.

| target | neither T= nor F= in the call | T= given, F= left out |
|---|---|---|
| `decide` | 4 | 25 |
| `plan-section` | 5 | 38 |

In all 72 in 16 hours; `builder-done`, `verify`, `plan-delta` and the task targets had none. The 24 hours to the same end: 111, one of them
`task-withdraw`. `python3 settled.py` with the same two times asks the pool's log what each tree was held for then: of the 72, 51 were of the task the
tree was held for, 19 named another task or a decision (`D8`) of the same feature with its `F=` left out, and 2 ran in no held tree.

A call is told apart by the words `T=` anywhere in it, so one that names them for something else counts on the right.

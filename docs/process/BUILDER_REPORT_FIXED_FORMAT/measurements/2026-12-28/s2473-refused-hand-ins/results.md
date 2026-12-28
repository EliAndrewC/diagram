# Why hand-ins are refused, after S2219 (S2473)

Measured 2026-12-28. The question: S2219 was to lower `hand-ins-refused` and it had not fallen; what holds it up?

`replies.py` takes the reply to each call of `make builder-done` in the pool trees' transcripts of the last 30 hours, and `sort.py` sorts those
after S2219's landing (02:45Z) by the words of the refusal, before and after S1280's (20:42Z). Run: `python3 -I replies.py`, then
`python3 -I sort.py`; a later reader moves the dates in `sort.py`. The last reply is of 23:40Z.

| what was refused | 02:45Z to 20:42Z | 20:42Z to 23:40Z |
|---|---:|---:|
| a conflict no rule resolves | 102 | 6 |
| not verified after a conflict | 18 | 0 |
| no green: documents moved since the last | 23 | 14 |
| no green: a crate | 17 | 2 |
| a guard file with no `GUARD=` | 17 | 4 |
| questions, aims, a process change's record | 16 | 2 |
| a plan review or a rule's judging | 7 | 7 |
| other | 11 | 1 |
| **refused** | **211** | **36** |
| handed in | 329 | 65 |

What it does not show: a call whose reply was cut or still going has no verdict (264) and is left out; a task refused twice counts twice.

`before.py` asks which of those refused for moved documents or for `GUARD=` had a green of the checks earlier in the same transcript, where a
line of the checks would have been read: 32 of 37 and 18 of 21.

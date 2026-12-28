# What builders had left to do when they waited for a plan review (S2278, 2026-12-28)

**Answer.** Most waits had no work beside them because the review was sent last. Where the verdict was CLEAR and could be read, 83 of 127
waits (65%) were followed by the hand-in with no edit or check between; the other 44 had work that could have gone on meanwhile.

| waits of 2026-12-26 and 27 | waits | minutes | edits or checks after the wait |
|---|---|---|---|
| CLEAR | 83 | 98 | none |
| CLEAR | 44 | 66 | some |
| BLOCKED | 16 | 29 | none |
| BLOCKED | 65 | 137 | some, the mending of the finding with it |
| verdict not read | 134 | 206 | none |
| verdict not read | 219 | 465 | some |
| all | 561 | 1,002 | |

- **So** a rule about the wait alone reaches about a third of them. The other two thirds end only where the review is sent early, which the
  brief's STOP POINT line told builders not to do: it named the section and the review after the work.
- 46 dispatches of the 818 held their own call for over 30 s, 63 minutes in all: the wait made by `run_in_background: false`.
- These minutes hold up the builder; what else ran on the machine meanwhile is not measured.

## Method

`python3 -I waits.py 2026-12-26 2026-12-27` over the harness's transcripts, its output in `waits-2026-12-26-27.txt`;
`waits-2026-12-28.txt` is the same for that day up to about 14:30Z.

## Limits

- An edit made by a shell command is known by its form (`sed -i`, a here-document), so some are missed or wrongly counted.
- A verdict is read only where the builder printed it at the start of a line; 353 of the 561 were not.
- A check run once more just before the hand-in counts as work after the wait, so the 65% is a low figure.
- It counts 1,002 minutes to S2256's 790: this one takes every wait of a builder's transcript between a plan review and the hand-in, from
  the call to its answer, where S2256 took the event log's own times.

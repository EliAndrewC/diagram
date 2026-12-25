# The builder read bar after its first days (S1048), 2026-12-25

The bar stays at 8,000 bytes. Fewer builders pass the 300,000-token cap since it counts a call's reads together: 77 of 954 (8.1%), against
47 of 184 (25.5%) before, on the same model and with 491's test rewrites left out. How much of that the bar caused is not known, since the
tasks changed too. A refusal by itself saves about nothing: the builder reads 89% as much from the same files within five calls, and
the refusal's text and the commands typed for it take up the rest.

How got, read-only over the pool trees' transcripts:

- `measure.py 2026-12-15T00:00:00Z 2026-12-25T16:00:00Z > sessions.jsonl`, 501 T80's script
  (`docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-22/501-t80-context-cap-causes/`), then here `windows.py sessions.jsonl`,
  `follow.py sessions.jsonl > chains.jsonl`, `tables.py chains.jsonl` and `wasted.py sessions.jsonl`.
- 499 T15's `measure.py 2026-12-17T00:00:00Z` and 499 T16's `estimate.py`, in the same folder's `2026-12-20/`.
- `tables.txt` holds the tables of the scripts here and the use of `WHOLE_READ_OK`. `sessions.jsonl` (113 MB) is not kept.

Terms: the bar on EACH FILE (499 T20) first refused a read on 2026-12-21 at 00:01Z; the bar on A CALL'S READS together (501 T84) on
2026-12-22 at 22:00Z. A session belongs to the bar in force when it started. Every session that ended in the window was read, none sampled.

The bar on a call's reads had been live 2.75 days, and either bar 4.7, not the week the task's line asks for. The sessions are many (1,070 and
1,449), the days few.

## The share past the cap

| sessions started under | no bar | the bar on each file | the bar on a call's reads |
|---|---:|---:|---:|
| all | 106 of 734 (14.4%) | 61 of 379 (16.1%) | 130 of 1,070 (12.1%) |
| opus-5-6 | none ran | 57 of 197 (28.9%) | 130 of 1,069 (12.2%) |
| opus-5-6, 491's fixes left out | none ran | 47 of 184 (25.5%) | 77 of 954 (8.1%) |
| of these, in Rust trees | | 32 of 98 (32.7%) | 42 of 349 (12.0%) |
| of these, in light trees | | 15 of 86 (17.4%) | 35 of 605 (5.8%) |

Against 499 T15's 97 of 502 (19.3%, opus-5-5): 191 of 1,449 (13.2%) under either bar.

Read tokens a session, same model and tasks, fell from 111,238 to 88,521, all of it in results over 8.2 kB (85,200 to 48,326).

Two things weaken the comparison:

- The fall came in steps the bar does not explain. On its first full day, 2026-12-23, the share was 18.1% in Rust trees and 16.5% in light
  trees, and light trees had been at 17.6% the day before. On 2026-12-24 it was 14.6% and 0.5%, as the work turned to short conversions.
- By the first tasks handed in on each side, the fall is small: 11 of 63 sessions (17%) over the first 50 tasks after, 14 of 68 (21%) over
  the 50 before; over 100 tasks 15% and 22%, over 150 15% and 17%. A gap of 11 against 14 could be chance.

## What a refusal leads to

2,484 refusals, in 1,016 of the 1,070 sessions. Repeats on the same file within five calls are one row, which leaves 2,281. Tokens at 2.27
bytes each, the window's own figure.

| | rows | tokens the refused read held, mean | read from the same files in the next 5 calls, mean | share | refusal text and commands, tokens, mean |
|---|---:|---:|---:|---:|---:|
| all | 2,281 | 6,479 | 5,738 | 89% | 800 |
| `WHOLE_READ_OK` then given, not a builder rule | 698 | 8,074 | 8,513 | 105% | 624 |
| read by parts, not a builder rule | 1,307 | 6,008 | 4,503 | 75% | 969 |
| the refused call asked 8,000 to 10,000 bytes | 644 | 3,904 | 3,727 | 95% | 997 |
| the refused call asked over 24,000 bytes | 278 | 12,782 | 9,868 | 77% | 954 |

- **Reads alone cost less than what they replaced**, 5,738 against 6,479. With the text and commands they come to 6,538, about even.
- In 30% of the rows the builder read more than was refused; in 161 it read nothing back.
- 499 T16 supposed half the cut would be read back. It is 89%, so its 6.5% of tokens saved does not come from the refused reads. What the
  bar saves, if anything, is in the reads builders narrow before they ask, which no transcript shows.
- A read over 8.2 kB that was let through (2,374, under the bar on each file) was followed by 32% as much again from the same files. Set
  against that, a refusal saves about 2,000 tokens, but the two groups are different reads.
- 218 calls got back refusals and nothing else, so the next call read its context again for nothing: 19.2 million tokens, 0.37% of the
  input tokens spent. A refusal beside other results also delays the work, which is not counted.

Counting a result whole where its command named other files too, the share read back is 117%; the table counts it by the paths named.

## Tokens spent

4.91 million a session under the bar on a call's reads, against 7.43 under the bar on each file and 5.80 in 499 T15's window. A
call's cost did not move (149,000, 146,000 and 149,000 tokens), so this is fewer calls a session, which the bar was not meant to bring:
again the tasks. Run over the 1,070 sessions, `estimate.py` says whole reads held to 8 kB, half read back, would still save 4.5%: that
is what `WHOLE_READ_OK` and files read whole beside others let in.

## What gets round the bar

`WHOLE_READ_OK` was given 4,352 times, in 625 sessions. 3,513 of those results passed 8,000 bytes: 23,846 tokens a session, near half of
all that came in results over the bar. Two thirds were Rust files, and light trees took 33,726 a session against 7,038 in Rust trees. The
light trees' work of these days was comment passes and conversions, some of which need every line of a file. Whether each use did was not
read, so no change is proposed.

## Levers

- **The builder rules' own file is refused.** `common-end.md`, which every builder is told to read, is not on the brief's `Read first`
  line, the one the bar exempts. It stopped 274 sessions, 189 of the 394 started on 2026-12-25, the day it grew past 8,000 bytes. Price: about
  440 tokens and one more command each time. Filed as S1506, with the procedure files refused the same way.
- **This measurement takes five scripts**, and the audit repeats it every 30 days. Filed as S1508, a `measure` subcommand.
- **A higher bar** was weighed and not filed. 974 of the 2,005 refusals outside the builder rules asked at most 12,000 bytes, and cost a little
  more than they saved (about 820 tokens each up to 10,000 bytes, 270 up to 12,000), some 580 tokens a session. 499 T16 put a 12,000-byte bar well
  behind 8,000 for what it deters, and nothing here measures that.

## Limits

- No session ran under the old bar after 2026-12-22 22:00Z, so there is no control for the change of tasks.
- Two transcripts were gone when read. Transcripts older than about 10 days are removed, so the first days of "no bar" may be short.
- "The same files" is matched by a path's name and folder in the command. A later read of another part, wanted anyway, counts as read back.

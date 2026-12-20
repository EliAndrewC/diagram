# What fills a pool builder's context, and what a restart costs (499 T15), 2026-12-20

The first half of 494 T98, split as 499 T15 and T16: T15 measures, T16 picks the cut from these figures.

How got: `python3 -I measure.py 2026-12-17T00:00:00Z > sessions.jsonl` read every pool-tree session transcript
(`~/.claude/projects/-diagram--worktrees-*/*.jsonl`) whose first user message opens `BUILDER-BRIEF`, read-only; then
`python3 -I analyze.py sessions.jsonl 2026-12-20T15:00:00Z > tables.txt`. `sessions.jsonl` (one line a session, every result's
size and kind) is not kept: it is 13 MB and rebuilt by the first command while the transcripts stand (kept 10 days, so to
2026-12-27). Every table below is in `tables.txt`, with one row a session.

Terms. A SESSION is one builder process; a task met the cap and resumed from its handoff is two. Its CONTEXT at a call is input +
cache creation + cache read of that call's usage; it MET THE CAP when that passed 300,000 at any call. BYTES are the UTF-8 bytes
of what entered the context as the model read it: each tool result's text, each tool call's input, the assistant's text, the
brief and the attachments. Over the window, a call's growth in context against the bytes added since the call before was 2.07
bytes a token (494 T90's first session, 280,953 tokens for 582,249 bytes), so 300,000 tokens hold about 600 kB. A session's
opening context, before its first byte of work (system prompt, tools, brief), is 28,033 tokens at the median (p10 27,591, p90
28,198).

## The population

502 builder sessions ended from 2026-12-17T00:00Z to 2026-12-20T15:00Z, every one in the window: 97 met the cap, 405 did not. Of
the 403 first sessions (no handoff named in the brief), 79 met it (19.6%). By the brief's kind: fix 89 of 447 met it, fix-up 5 of
26, build half 2 of 12, measurement 1 of 15, closing half 0 of 2.

| | met the cap (97) | did not (405) |
|---|---|---|
| peak context, tokens | median 316,593, p10 308,441, p90 333,822 | median 157,064, p10 70,060, p90 264,826 |
| API calls | median 34, p10 19, p90 63 | median 30, p10 11, p90 77 |
| tool results, bytes | median 498,015, p10 412,864, p90 602,090 | median 203,454, p10 79,102, p90 403,284 |
| tool results | median 69, p10 53, p90 110 | median 49, p10 18, p90 86 |
| minutes | median 46, p10 13, p90 123 | median 31, p10 5, p90 91 |

A capped session makes about as many calls as one that finishes (34 against 30): it meets the cap by what each call brings back,
about 7.2 kB a result against 4.2 kB.

## The task line's seven builders

| task | session | start (UTC) | calls | peak | tool results kB | results | largest kB | met the cap |
|---|---|---|---:|---:|---:|---:|---:|---|
| 494 T83 | 79318f85 | 12-19 13:49 | 23 | 333,822 | 570 | 53 | 27.3 | yes |
| 494 T90 | 55d9cc60 | 12-19 15:23 | 30 | 309,001 | 491 | 57 | 29.1 | yes |
| 494 T41 | a6e5013a | 12-19 14:09 | 34 | 320,028 | 509 | 72 | 28.8 | yes |
| 489 T47 | 02454fda | 12-19 15:12 | 25 | 312,615 | 492 | 56 | 26.9 | yes |
| r644 (lane-611 fix-up) | 860ee458 | 12-19 14:31 | 22 | 330,836 | 522 | 50 | 29.5 | yes |
| 494 T65 | bf65c3a8 | 12-19 14:47 | 26 | 221,862 | 375 | 46 | 26.1 | no |
| 495 T35 | be3d3cd2 | 12-19 14:06 | 42 | 284,601 | 429 | 82 | 33.2 | no |

The task line's 863 to 892 kB in 87 to 107 results (T90, T41, T47) and 614 and 731 kB (T65, T35) are NOT reproduced: the same
sessions hold 491 to 509 kB in 56 to 72 results, and 375 and 429 kB. Neither the JSON-escaped results (T90 507 kB) nor the
transcript's duplicate `toolUseResult` field (T90 722 kB) gives the line's figures, and how they were read is not recorded. The
largest results, 25 to 29 kB, are reproduced, and explained: a Bash result is cut at 30,000 bytes (the largest of 7,702 in the
capped sessions, 29,999; 72 over 29,000), so a 25 to 29 kB result is a read that would have been longer.

## What fills the context, by kind

In the capped sessions, 58.06 MB entered context; tool results were 48.54 MB of it (83.6%). The kinds over 1% (all in
`tables.txt`):

| kind | capped sessions: share | kB a session | sessions not capped: share | kB a session |
|---|---:|---:|---:|---:|
| Bash read of a file, the call holding `cat` | 34.7% | 208 | 30.4% | 82 |
| Bash read of a file in part (`sed -n`, `head`, `tail`, no `cat`) | 30.6% | 183 | 29.6% | 80 |
| the builder's own tool inputs (Edit and Write text, commands) | 15.5% | 93 | 15.1% | 41 |
| Bash re-read of a saved output (`tool-results/`, a task's `.output`) | 4.2% | 25 | 2.7% | 7 |
| `make plan-section` | 3.3% | 20 | 4.9% | 13 |
| `make builder-checks` | 1.5% | 9 | 3.0% | 8 |
| `make tiers` | 1.3% | 8 | 2.3% | 6 |
| the Read tool, every form | 2.0% | 12 | 1.2% | 3 |
| the assistant's text | 0.4% | 2 | 0.7% | 2 |
| the brief | 0.4% | 2 | 0.9% | 2 |

Reads of files through the shell are two-thirds of everything a capped builder's context holds (65.3%), and the gap between a
capped session and one that finishes is almost all there: 391 kB a session against 162 kB. Every `make` target together is under
9%. A Bash call is classed by every command in it (split at newlines, `&&`, `;` and `|`), a `make` first, then a saved output,
then `cat`, then `sed`/`head`/`tail`/`nl`/`awk`/`cut`; a call that both `cat`s one file and `sed`s another counts as `cat`.
The assistant's thinking is not in the transcripts' text (0 bytes), so it is not counted.

What the shell reads name, in the capped sessions (a call naming several kinds counts under each, so these overlap): Rust
sources 56.2% of tool results, `docs/` and `CLAUDE.md` 15.8%, other `specs/` files 5.4%, the builder rules
(`scripts/container/builder/`) 5.2%, a plan or tasks file 3.6%. The builder rules are about 26 kB a session in both groups
(2,509,529 bytes over 97, 10,408,187 over 405): `common.md` (19,906 bytes) and the kind's file (`fix.md` 3,336), each read
whole once at launch as the brief's `Read first` line asks - about 12,500 tokens, 4% of the cap.

## A file read whole where a part would do

Whether a part would have done for a given read is not in a transcript; the measure here is a whole read that returned over
20 kB, where the file's size and not the question asked set what came back.

| in the capped sessions' tool results (48.54 MB) | results | bytes | share |
|---|---:|---:|---:|
| Bash calls holding `cat` | 1,709 | 20,159,301 | 41.5% |
| of them returning over 20 kB | 402 | 9,645,496 | 19.9% |
| Bash reads in part | 2,413 | 17,774,989 | 36.6% |
| of them returning over 20 kB | 193 | 4,639,566 | 9.6% |
| the Read tool, whole | 38 | 787,423 | 1.6% |
| of them over 20 kB | | 592,364 | 1.2% |
| the Read tool, in part | 115 | 507,391 | 1.0% |
| a file Read again in the same session | | 106,795 | 0.2% |

So a whole-file read over 20 kB is 21.1% of a capped session's tool results (19.9% by `cat`, 1.2% by Read), about 105 kB a
session, a fifth of the cap; in the sessions that finished, 16.2%. A `cat` result's median is 11,157 bytes and its p90 24,085.
The Read tool is barely used (153 reads in 97 sessions): builders read through `cat` and `sed`. Of all the shell reads bring
back (37.93 MB), 14.29 MB (37.7%) came in results over 20 kB, two-thirds of it by `cat`; the rest, 62.3%, came in smaller
results, so a cut on large reads alone reaches about a third of the shell's reads.

## What a restart costs

A restart is a capped session followed by another session of the same task (a fix-up by its brief's task list): 70 restarts
over 57 tasks; 27 capped sessions had no later session of their task in the window (ended, or taken by the restart review).

| figure | median | p10 | p90 |
|---|---:|---:|---:|
| minutes from the capped session's end to the restart's start | 1 | 0 | 4 |
| the restart's calls to its first edit of the tree | 9 | 6 | 50 |
| the restart's minutes to that edit | 2 | 0 | 61 |
| the restart's context at that edit (what it read back in), tokens | 127,448 | 52,641 | 308,551 |
| the restart's tokens spent to that edit | 671,014 | 314,269 | 10,778,189 |
| the restart session whole, tokens | 3,877,586 | 855,676 | 12,024,196 |
| the restart session whole, calls | 32 | 13 | 59 |
| the restart session whole, minutes | 40 | 9 | 126 |
| the capped session's own spend, tokens | 7,268,040 | 3,177,904 | 15,967,969 |

Tokens SPENT are each call's input + cache creation + cache read + output, summed (`make spent`'s fold); most is cache read, so
they are not priced alike. The first edit is the first Edit or Write outside `/tmp`, the handoffs and the reports. A restart
starts at once (median 1 minute) and is editing within 2 minutes and 9 calls, but it carries 127,000 tokens back in by then, 42%
of the cap: a restart re-reads much of what filled the session before it, and 16 of the 70 met the cap again.

## Limits

- The window is the transcripts kept (10 days); every builder session ended in it is read, none sampled.
- A session's kind of result is read from its command's words, not from what the command did; a `cat` in a pipe that a `head`
  ends counts as `cat`.
- The 2.07 bytes a token is one session's; it moves with the share of code against prose.

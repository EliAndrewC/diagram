# Why builders pass the context cap before their hand-in (501 T80), 2026-12-22

File reads fill the context. A builder that passed the 300,000-token cap had taken in 179,000 tokens of them, 61% of all that
entered; one that handed in under it, 85,000 (53%). No single cut to reads would have saved most of the stopped sessions: 40 of the
54 whose remaining work is known needed more than one builder's room even with every call's reads held to 8 kB.

How got: `python3 -I measure.py 2026-12-19T00:00:00Z 2026-12-22T07:40:00Z > sessions.jsonl`, read-only over the pool trees'
transcripts, then `python3 -I analyze.py sessions.jsonl > tables.txt`. `sessions.jsonl` (31 MB) is not kept; the transcripts are, for
10 days. `tables.txt` holds every table by kind of task, one row for each session past the cap, and its ten largest results.

Terms: a session is one builder process. A STOP is a session that passed the cap and did not hand in; its hand-in is the pool log's
`done` line. Tokens are the usage rows' own: the growth between two calls is the earlier call's output (`own words`: its thinking,
commands and edits), and the rest is shared over the results between them by their bytes.

## The population

646 builder sessions ended in the window, none sampled. 108 passed the cap: 80 stopped, 28 handed in between 300,000 and 340,000.
The task line's count of about 39, taken from handoff file names, is low. The comparison is 108 sessions that handed in under the
cap, each the nearest in start time of the same kind and day; 9 had none such and took the nearest of any kind. So the fix-ups past
the cap (7) have no fix-ups to stand against.

| median | past the cap (108) | handed in under it (108) |
|---|---:|---:|
| context at the first turn | 28,034 | 28,037 |
| context at the first edit | 192,787 | 115,327 |
| context at the end | 317,089 | 182,407 |
| API calls | 36 | 31 |
| minutes | 47 | 33 |

## What brought the tokens in

Tokens a session, mean, and the share of all that entered.

| | past the cap | handed in under it |
|---|---:|---:|
| files read in part (`sed -n`, `head`, `tail`) | 87,413 (29.9%) | 46,570 (29.1%) |
| calls holding a `cat`, or a whole Read | 78,088 (26.7%) | 31,628 (19.8%) |
| saved output read again, searches, git, other shell | 13,343 (4.6%) | 7,124 (4.5%) |
| own words | 62,936 (21.6%) | 33,468 (20.9%) |
| `make` output, every target | 30,760 (10.5%) | 27,585 (17.2%) |
| the builder rules | 10,217 (3.5%) | 9,440 (5.9%) |

`make` output and the rules are about the same in both groups, so they do not tell a stop from a hand-in. Reads and own words do. A
session's largest single result is 12,214 tokens at the median (31,120 at most) and its ten largest together 93,631, so it fills by many
reads, not by one.

## The three largest, and the cheapest change to each

**1. Many reads in one call.** The bar on whole-file reads (8,000 bytes, live 2026-12-20 16:31Z) judges each file alone. In the 24
sessions past the cap that started 2026-12-21 on, 84,000 of the 173,000 tokens of reads a session came in results over 8 kB made of
several reads in one call, which the bar lets through. A range as long as the file passes too (491 T36: `sed -n 1,420p`), as does
`WHOLE_READ_OK`, but closing those two alone saves about 8,000 tokens. The cheapest change is to count one call's reads together.

| estimated on these sessions | tokens off the peak, median: none read back / half | stops that would have finished under the cap, of 54 |
|---|---:|---:|
| long ranges and `WHOLE_READ_OK` refused | 7,914 / 3,957 | 0 / 0 |
| one call's reads at most 16 kB | 21,624 / 10,812 | 3 / 0 |
| one call's reads at most 12 kB | 43,426 / 21,713 | 5 / 3 |
| one call's reads at most 8 kB | 71,544 / 35,772 | 14 / 5 |
| the launch rules half as long | 6,365 / 3,182 | 0 / 0 |

"Finished" means the peak, less the cut, plus what the later sessions still added after their first edit up to the hand-in, is at
most 300,000. 499 T16 counted sessions kept under the cap at the point they stopped, with nothing added for the work left, so its 67
of 97 is not comparable. Filed as 501 T84.

**2. Reading on past the point where one builder can finish.** Context at the first edit tells the two groups apart early:

| context at the first edit | sessions | passed the cap |
|---|---:|---:|
| under 100,000 | 259 | 10 (4%) |
| 100,000 to 150,000 | 167 | 21 (13%) |
| 150,000 to 200,000 | 80 | 26 (33%) |
| 200,000 and over | 62 | 48 (77%) |

The cheapest change is one notice at 200,000 tokens with nothing edited: build one part that compiles, file the rest. It would have
reached 48 of the 108. How many it would have kept from stopping is not known; no session has had it. Filed as 501 T85.

**3. Own words.** The commands and edits typed are 94 kB a session past the cap against 48 kB; prose is 2.5 kB. That is mostly the
work itself, twice as much of it, so no cheap cut was found: it is a sign of a larger task.

## Which stops were a task too big

For 54 of the 80 stops the later sessions show the work left. Stop and remainder together come to 449,000 tokens at the median: 6 fit
in 340,000 (the band's ceiling), 20 in 400,000, 45 in 600,000. The remainder includes what the next builder read again after its first
edit, so these are upper bounds. With reads at 8 kB a call and none read back, 40 of the 54 were still too big for one builder.

The stops since 2026-12-21 20:00Z, sorted by reading their handoffs:

- **Too big for one builder**: the first sessions of 491 T35, T36, T44 and T58 (a module's tests moved off real processes; T35, T36 and
  T44 had compiled nothing, T58 had a red test and no plan section), 501 T68 (half the code, none compiled), 500 T62 (331,824 tokens,
  first write at 321,088), and lane-648's fix-up, twice (118 tasks, 32 crates).
- **Only the end left**: 498 T06 (two comment lines, then the checks), 501 T46 (four messages' wording and the review), 501 T51 (the
  hand-in's conflicts), 501 T32 and 499 T28 (a review's block), 500 T61 (one check's missing entries), and the second sessions of 491
  T35, T36 and T58.

The second group stops because the band to 340,000 allows no edit of code. Letting it take a small one could have finished at most the 6
of 54 that fit in 340,000; whether those 6 lacked a small edit was not read, so nothing is filed for it.

## What a stop costs

66 of the 80 stops had a next session that ended in the window. It started after a median 0.7 minutes (at most 74) and made its first
edit a median 1.3 minutes later, 199 minutes in all over 61, with 85,048 tokens of context by then. 18 of the 66 passed the cap again.
Where nobody started the next builder the wait was the larger cost: 22 to 74 minutes for 501 T46, T51 and 491 T35, T36, T44 (501 T68).

## Why the last night was worse

| started 2026-12-21 on | sessions | past the cap | kB of results a call, median |
|---|---:|---:|---:|
| opus-5-5, 491's fixes left out | 179 | 4 (2%) | 3.0 |
| opus-5-6, 491's fixes left out | 70 | 11 (16%) | 8.4 on 12-21, 9.2 on 12-22 |
| opus-5-6, 491's fixes | 11 | 9 | 4.1 on 12-21, 14.3 on 12-22 |

Builders moved from opus-5-5 to opus-5-6 at about 20:00Z on 2026-12-21, at the same effort (medium) and under the same bar. The newer
model puts more reads in a call (1.6 to 1.9 results against 1.1). 491's test rewrites came the same night and are heavy too. This is an
association: the tasks differ, and no task was run on both.

## Limits

- The levers are estimates by arithmetic on past sessions. "None read back" and "half" bound what a builder would read again; the true
  share was not measured.
- A `sed` range's size is taken at 43.3 bytes a line, the median of 577 single-range reads of Rust files.
- A shell command is classed by its words. An edit made through the shell is found by pattern, so a first edit can be placed wrong;
  3 of the 108 show none.
- 26 of the 80 stops have no later hand-in in the window, and the figures on work left out leave them out. Tonight's are mostly these.

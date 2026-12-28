# Four measurements the GM asked for (S2167), 2026-12-27

Asked in the reviewer notes RN-012, RN-018, RN-019, RN-134, RN-137 and RN-176, and never made. In short:

1. **The batching guard** works on the turn after its notice and hardly at all on the total: at most about 0.3% of all turns.
2. **Handoffs at the 300,000-token cap** save tokens and cost time. Against letting the builder grow, one saves 5.4 to 6.8 million tokens at
   the median and costs about 3 minutes of a builder's time. The tasks that need none cost the same for each token written.
3. **A feature's size** shows no effect on what its tasks cost. A feature that hands in over five days or more costs 19% more a task than a
   shorter one, cause unknown.
4. **What a record costs after it is read**: 24 times its own tokens in a builder, 73 times in the coordinator. Feature and task records are 14%
   of all the tokens builders read and 5.7% of the coordinator's.

## How got

`extract.py` reads the diagram project's transcripts, read-only, into one line a session; the other scripts read that file, and
`tables.txt` holds all they print. `sizes.py` reads the usage log instead. Everything that stood was read, none sampled: 15,814 sessions
from 2026-12-17T17:48Z to 2026-12-28T03:46Z. **Older transcripts are gone**, which settles what cannot be had, below. Sessions under other
directories than this project's were not opened.

"Tokens" are every token a model call read or wrote. A cached token is cheaper, so some figures are also given WEIGHTED: a fresh input token 1,
a cache write 1.25 or 2 (5 minutes, 1 hour), a cache read 0.1, output 5. Those rates are the price list as remembered, not looked up.

## 1. The batching guard (RN-012)

No session ran without the guard, and its first weeks are gone from disk, so its whole effect, on against off, **cannot be had from the
transcripts kept**. What can be read is what its notice changes. The guard keeps one window for a session and all its agents, and misreads
some commands (`TOOL_CALLS_BATCHED/why.md`), so notices fall on turns where the agent itself had done nothing special. Each noticed turn was set
beside turns of the same transcript with the same count of single lookups behind them and the same shape. 271 of the 784 notices could be matched,
in 96 transcripts; 127 had no like turn, the rest stood too near a transcript's end.

| | after a notice | like turns | difference (95% range) |
|---|---:|---:|---:|
| the next turn sends several calls together | 66% | 48% | +19 points (13 to 24) |
| calls a turn, next 5 turns | 1.94 | 1.91 | +0.02 (-0.16 to 0.19) |
| the same, where the noticed turn was one call alone (118) | 1.63 | 1.42 | +0.21 (0.08 to 0.35) |

- **Turns**: at best, after a lone call, the next five turns do what would have taken 5.7. If every one of the 784 notices did that, it is about
  550 of 196,984 tool turns, 0.3%. Over all notices the gain cannot be told from none.
- **Tokens**: a turn at a notice reads 203,000 tokens, so at that same best about 110 million of some 19,600 million read by builders and the
  coordinator (0.6%), and more agents than those had notices. The 43 refusals cost a turn each, at 77,000 tokens.
- **What is left to catch**: a single bare lookup is 7,335 of the 196,984 tool turns (3.7%); 47% of turns already send several calls.
- The guard's own log holds 918 notices for 17 to 27 December, against 784 here: a resumed session's second copy is left out here, and the log's
  first day began before the transcripts do.

## 2. Handoffs, growing, or neither (RN-134)

340 times in 268 tasks a builder session reached 300,000 tokens and another session took up its task. Growing did not happen, so it is worked
out: the same calls as the next session made after its first change, each reading the old context in place of the smaller new one.

| a handoff, at the median (mean) | tokens | weighted tokens |
|---|---:|---:|
| writing it, and the next session up to its first change | 1.06M (1.70M) | 241,000 (341,000) |
| what growing would have cost more | 8.31M (9.69M) | 831,000 (969,000) |
| **saved by the handoff** | **6.81M (7.99M)** | **530,000 (629,000)** |
| saved, counting every later re-reading of a file against it | 5.36M (6.47M) | 381,000 (440,000) |

- The handoff was the cheaper in 321 of 340 by tokens and 286 by weight; by the harder count 316 and 273. In all it saved 2,200 to 2,718 million
  tokens, against the 16,078 million builders used: without handoffs they would have used 14% to 17% more.
- **Minutes, of the builder's own time**: 2.7 at the median and 9.3 at the mean, for writing, reading in and re-reading. **Between the sessions**
  the task waits 1.3 minutes at the median, 36 at the mean, while other tasks run. Nothing is won back in speed: 1,000 tokens of output take
  8.4, 8.1, 7.9 and 8.1 seconds at under 100,000, 200,000, 300,000 and above. This agrees with the measurement of 2026-11-25: a saving
  in tokens, not time.
- **Limits**: above 340,000 tokens nothing was seen, since the cap stops it, so speed and quality there are supposed the same. By the reckoning
  no builder would have passed 1 million, and 98 would have passed 500,000.

**Using none** can be read two ways, and both are answered as far as they can be:

- *A job small enough to need none.* 2,002 tasks took one session: 3.9 million tokens and 22 minutes at the median. The 268 with a handoff took
  16.5 million and 102 minutes, and wrote 3.6 times as much. For each token written the two cost the same, 30.0 and 30.3 weighted, so
  a handoff is no waste to be cut from a large task, and cutting tasks smaller saves nothing in this figure.
- *A new builder with no handoff file.* Only 8 of the 340 read none before their first change. They took 2.2 minutes to that change against
  0.5 for all, and 431,000 tokens against 172,000. Eight are too few to decide on.

## 3. A task's cost against its feature's size (RN-137, RN-176)

From the usage log: 2,680 tasks handed in alone, 2026-12-09 to 2026-12-28, each with its later work; the lines before 2026-12-19 were filled in from
transcripts now mostly gone. The 36 features hold 3 to 744 tasks and all have since closed.

| fix tasks of | tasks | tokens, median | weighted, median | minutes, median |
|---|---:|---:|---:|---:|
| no feature (standalone) | 759 | 4.04M | 1.00M | 20 |
| a feature under 30 tasks | 104 | 7.16M | 1.42M | 19 |
| 30 to 59 | 306 | 5.63M | 1.36M | 46 |
| 60 to 99 | 1,113 | 5.81M | 1.28M | 37 |
| 100 or more (485 and 477) | 322 | 8.48M | 1.42M | 38 |

The rows ran on different days, by different models and rules. So tasks of the same day and the same sort (compiled or not) were compared:

| tokens a task | ratio (95% range) | tasks |
|---|---:|---:|
| features of 100 or more against smaller | 1.06 (0.83 to 1.33) | 231, 108 |
| 60 or more against under 30 | 1.06 (0.88 to 1.28) | 560, 92 |
| features handing in over 5 days or more against shorter | 1.19 (1.05 to 1.35) | 401, 744 |
| any feature against standalone tasks | 1.35 (1.21 to 1.50) | 369, 743 |

- **Size**: no effect shown; one of up to a third more is not ruled out. Within a feature the later half of the tasks cost 0.99 of the first at the
  median, higher in 12 of 28 features. Only 477, the one of 744 tasks, clearly rose: 8.1 to 13.5 million.
- **Length in days**: 19% more. The long features were, by their names, mostly the landing lane's and the tests', many short ones documents, and the
  compiled-or-not split does not take all of that out. It is a lead, not a cause.
- **Standalone tasks** are cheaper mostly because they are smaller: they write 35,000 tokens against 44,000 to 50,000. For each token written they
  read and write 117, against 115 to 130 in a feature under 100 tasks and 181 in the two above.
- **Whether the week of 2026-11-20 cost more for staying in one feature (RN-019) cannot be had**: that week's transcripts are gone and the usage
  log begins later. Of 451 and 449, the features asked about, no task is in either.

## 4. What a record costs after it is read (RN-018, RN-019)

The tokens a result added are measured: the next call's context less this one's and its output. Each is then read again by every later call until
the session ends or its context is compacted.

| | builders | coordinator |
|---|---:|---:|
| sessions, model calls | 3,019; 108,579 | 1; 14,206 |
| all input tokens | 16,042M | 3,526M |
| **feature and task records**: read once | 90.3M | 2.7M |
| read again on later calls | 2,182M | 198M |
| that is, times over | 24 | 73 |
| share of all input | **14.2%** | **5.7%** |
| code | 29.5% | 5.7% |
| process documents | 10.9% | 2.5% |
| handoff files | 1.6% | 2.1% |

- **One builder** reads 27,000 tokens of records at the median and 550,000 more in carrying them: 13.9% of its input, 26% at the 90th
  percentile. The 2026-11-27 estimate was 13,000 and about a million: it had half the reading, and 100 calls where the median builder makes 31.
- A second way, by bytes at the 2.27 a token found here, gives 14.7% for builders. A command naming a record and something else is
  counted whole under records, so the share is an upper bound.
- **The coordinator's records** moved between 2% and 9% of its input by day with no growth over the eleven days. Its largest class is calls that
  name no file (11.6%). The classes make 29% of its input; the rest is its standing instructions, messages, its own words and its summaries.
- **Were records why builders reached the cap?** Not mainly. At the peak of the 438 sessions that reached it, records were 12% and code 36%; in the
  2,581 that did not, 18% and 22%. Capped sessions read 34,000 tokens of records against 26,000, but 122,000 of code against 30,000.

## What it changes

Nothing is changed by this task. The cap of 300,000 and the cap of 100 tasks stand: the first is borne out, and the second is not shown to be
needed for tokens, which RN-199's ruling can take up. The batching guard's worth is too small to argue for making it stricter.
What would change this: a trial with the batching guard's notice off for every other builder, which alone gives its whole effect; and builders let
past 340,000 tokens, which alone shows how good their work is there.

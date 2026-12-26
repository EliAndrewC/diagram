# What builders recover from: refused and failed commands by cause (494 T88)

Measured 2026-12-20 over the tasks done on 2026-12-19, 01:35Z to 13:35Z: 60 tasks, 59 of them with a builder, every one read. The
task set is the tb12 reader's. `extract.py` takes each refused or failed result from the builders' transcripts, `causes.py` sorts them,
and `out.txt` is its output. A result is flagged by the reader's own rule: the tool's error mark, or a refusal's words in its first
140 characters.

## The total was undercounted

The reader counted 323 recovery turns of 2,560 (12.6%) and 58.4M of 438.9M tokens (13.3%). Its `engine.py` let each result of a
parallel batch overwrite the one before, so only the last one counted. Over the same turns and tokens:

| count | turns | share | tokens | share |
|---|---|---|---|---|
| the reader's | 323 | 12.6% | 58.4M | 13.3% |
| its rule, every result read | 473 | 18.5% | 82.3M | 18.7% |
| less text that only held the words (69 results) | 415 | 16.2% | 73.0M | 16.6% |

The tokens are the whole turn's, cache reads included: what those turns cost, not what a fix is sure to save.

## The five largest causes

| results | tasks | turns | tokens | cause | correct work refused? | usable command? | filed |
|---|---|---|---|---|---|---|---|
| 103 | 51 | 92.7 | 13.4M | builder-confine: a plan read | yes, the builder's own stub among them | no: `make plan-section` does not print a stub | 497 T80 |
| 93 | 56 | 82.0 | 12.1M | builder-confine: a write outside the tree | yes: 87 under `/tmp/<its own feature-task prefix>` | in part: it names the scratchpad, not its path | 497 T81 |
| 54 | 19 | 41.5 | 13.0M | the context cap's wrap-up band | yes: mostly `cut`, `cat`, `awk`, `echo` | in part: it lists what is allowed | 497 T82 |
| 31 | 27 | 29.5 | 5.7M | `make decide` | no: the section lacked what is asked | yes, each finding says its fix | none |
| 26 | 22 | 25.0 | 4.5M | make-only: a guard file written from the shell | the edits stood, the reason was missing | yes: 16 ran the same command with the marker next | none |

A turn after several results is shared among them, so the turns hold fractions. One more group is as large as `make decide`'s but is
not one cause: 47 nonzero exits of searches and command chains. Red tests were 6 and compile errors 6.

1. **Plan reads.** 46 of the 103 asked for the builder's own section, its stub or the part holding it, 16 for a plan file with no task
   section, 9 were recursive searches of `specs/`, 8 an archived section, 24 `plan.md` otherwise. `make plan-section` answered 126
   times, in 58 tasks, only that the plan holds an unfilled stub, which the builder must see to fill.
2. **Scratch files.** The brief says `Prefix scratch files` and names no place.
3. **The band.** 3 of the 54 were Edits of the builder's own plan section, its stop point's step. One was `make wait-reply`, 494 T77's.
4. **`make decide`.** 38 findings are a figure or count without its label (22, 10 and 6 by kind).
5. **Guard files.** The marker is the rule's own ask, a reason on each edit.

Outside the five: 7 commands waited 120 s each on a permission prompt no one could answer and were denied, filed as 497 T83.

## Still live

After the window, to 2026-12-20 about 10:15Z, `make guard-log` (blocked) shows 128 plan reads, 109 writes outside the tree, 38 band
refusals and 35 guard-file writes. It counts every session, not builders alone, so it shows that the causes go on, not their rate.

## Limits

The kinds of plan read are sorted by the command's words, so a command that did several things is counted under its first match.
Whether the work was correct was judged from the commands and the next turn, not from each task's outcome. The transcripts and the tb12
files are outside the repository, so a rerun needs them in place.

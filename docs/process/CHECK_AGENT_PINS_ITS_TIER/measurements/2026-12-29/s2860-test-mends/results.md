# Builders that mend failing tests on Sonnet (S2860, 2026-12-29)

`.settings/sheets/model-and-effort.md`, filled in. The week is 2026-12-22T16Z to 2026-12-29T16Z; prices are in fresh tokens, as S2596's `read.py` counts them.

**Verdict**: Sonnet at low, ahead of its trial at the GM's word. Low answered as medium did on the five reds that both settled, and neither settled the largest, r739.
The saving is small.

## What the week spent on such builders

| work | how many | price | method |
|---|---|---|---|
| repairs that had a builder | 66 | 25.3 M | `repairs.py`: each one's transcripts |
| of them, mended in tests, fixtures or paperwork alone | 23 | 7.3 M, the middle one 298 k | what the hand-in changed over the ejected change, files under `specs/` and `refs.json` left out |
| tasks filed to mend tests | 17 | 7.1 M | `tasks.py`, by their titles or the header `again`; some titles matched are of other work, so this is a ceiling |
| all tasks | - | 2,833 M | every line of `usage.jsonl` with tokens |

So both kinds together are 0.5% of the week. At half the price a token, some 7 M a week is the most that Sonnet could save, 0.25%.

## How a red of tests is told at the start (`rule.py`)

Asked of the 41 repairs since r724, from when promotion's output names each failing test:

| what mended it | repairs | read as tests |
|---|---|---|
| tests, fixtures or paperwork alone | 16 | 11 |
| code too | 23 | 8 |
| nothing handed in | 2 | 0 |

- The 5 missed: `builder-steps` reds (r732, r738, r748), whose mend is as often in the code, a change that touched its red's own crate (r745), and an
  output with a `make` error of its own (r767). They stay on the session's model. Paperwork that no test names is thus not taken in.
- Of the 8, three moved next to no behavior (r739, r751, r761) and five did (r742, r763, r765, r766, r768). No output tells those apart, so the
  builder is told to give such a red back.

## The trial

Ten past repairs were laid out as their builders met them (`cases.py`), three of them broken behavior, and mended by reading and editing alone (`trial.sh`): no build, no test
run, which is harder than a builder's work. Each answer was read against the mend that landed.

| case | right answer | low | medium |
|---|---|---|---|
| r725 | a test that reads the clock | right | - |
| r726 | a list names a moved folder | right | - |
| r739 | 21 tests with old fixtures | wrong: 2 of 21 mended, and it said so | wrong: given back whole as broken behavior |
| r744 | tests look for refs that moved | right | right |
| r750 | a list lacks a new verb | right | - |
| r755 | a list and a fixture out of date | right | - |
| r764 | two fixtures lack the project's list | right | right |
| r763 | behavior: a guard misses a file | given back, the cause right | given back, the cause right |
| r766 | behavior: a list of sources is short | given back, the cause right | given back, the cause right |
| r768 | behavior: a stray build misjudged | given back, the cause right | given back, the cause right |

The six that both ran cost 2.20 dollars at low and 2.37 at medium, by the launches' own count: 7% less, too few to be sure of. Low was first rejected on r739 alone, before medium
had been seen to fail it too; both reviewers of the plan refused that. Seven of low's first starts failed at once: `~/.claude.json` was corrupted for some 12 seconds as three
launches ran at once (S2881). They were run again, one at a time.

## The seven questions

1. **Figures.** Above. Too few to give a share of faults; S2876 reads the live runs.
2. **Cause of the trouble.** r739 is the largest of the week, 15 files. Both efforts erred on it alone. By the sheet one wrong of ten asks for ten more cases; medium,
   the other arm, did no better, so more would not have chosen between them, and S2876's live runs do.
3. **Better words.** The give-back line is in the prompt from the start, since the trial's prompt had it.
4. **One thing changed.** No: model and effort both, as the GM asked; the trial tells the efforts apart, and nothing here tells Sonnet from Opus.
5. **Ahead of its trial.** Yes, at the GM's word; S2876 reads it at ten builders.
6. **A repair.** Yes: others wait on it. So only the first builder of a repair is on Sonnet, and a given-back one goes to the session's model.
7. **Before.** S2591, S2596 and S2864 moved other kinds of builders; repairs were left out of all three.

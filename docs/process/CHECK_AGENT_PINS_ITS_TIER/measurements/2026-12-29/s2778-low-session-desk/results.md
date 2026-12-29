# `session-desk` at low effort: the runs at medium it is read against (S2778, 2026-12-29)

`.settings/sheets/model-and-effort.md`, filled in as far as it goes before a run at low. The desk acts in the live lane, so no case of it can be run again:
its effort is moved first, and S2782 reads its live runs once 100 at low are in.

**Verdict**: none yet. Low is set; whether it stands is S2782's to say.

1. **Figures**, from `live.py 2026-12-28T17:52:23 2026-12-29T05:50`, every run on Sonnet at medium from the move to Sonnet on:

   | of 94 runs | |
   |---|---|
   | price, middle and mean | 54 k and 66 k; the dearest 305 k |
   | minutes, middle | 2.3 |
   | runs whose reply was found | 94, one of them empty (2026-12-28T21:01Z; its log too, and it woke the session) |
   | runs that woke the session | 8 |

   Beyond that empty reply, faults were not counted here. S2582 read nine runs at medium and found none done wrong; S2782 reads 30 of each effort.
2. **What causes the trouble.** Nothing to place yet.
3. **Better words.** None changed: one thing at a time. Over a bar, S2782 mends them once before medium is put back.
4. **One thing changed.** The effort. The asks are whatever the lane had that day, so the two sides are never quite alike.
5. **Ahead of its trial.** Yes: its row names S2782, at 100 runs.
6. **A repair, or work others wait on?** Others wait: a builder's question and a standstill of `develop` are its work. So a serious fault weighs more than the price.
7. **Before.** The desk has not been below medium. `measure-reader` at low cost 23% less and missed no more (S2644); builders on low, 24% less (S2560).

## How sure 100 runs can be

Prices spread widely: a deviation of 48 k about the mean. By the usual reckoning (80% power, 95% sure) a fall of 23% takes some 150 runs a side, and one of
30% some 90. So 100 runs settle the price only if it falls by about 30%; for less, the price is told with its range, and later runs added.

## Again

`python3 <this folder>/live.py <from> [<to>] [read]`, from the root of a tree. `read` prints each run's asks beside its report. A
helper's own sub-agents are not in its price. End the window before any run still at work, which would count as short.

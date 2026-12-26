# The landing's first pass, check by check (S1782, 2026-12-25)

Load this file when: you are changing the landing's first pass, or timing it again once validation is back on.

**The part that grew with the batch was the ask for carried claims findings.** It ran once for each feature and read every claim of the
tree each time. It now stops at the first ask that passes, and a refused ask (the claims switch at `report`, or at `clean` a feature the
findings do not go into) reads no claim. The runs below are at `report`; `clean` was not timed.

## The pass over one batch, seconds

Nine features, 197 commits, 836 files. Old and new code by turns; the load is the machine's one-minute figure at the end.

| check | old, load 32 | new, load 36 | old, load 26 | new, load 36 |
|---|---|---|---|---|
| carried findings | 82.8 (9 asks) | 0.04 (1) | 36.5 (9) | under 0.05 (1) |
| known drifts | 20.2 | 6.3 | 6.5 | 15.4 |
| claims gate | 10.9 | 5.3 | 15.1 | 15.7 |
| review gate | 140.7 | 158.6 | 169.3 | 303.6 |
| push table | 15.1 | 18.6 | 7.1 | 23.4 |
| the pass | 285.1 | 201.3 | 244.4 | 375.9 |
| the pass, less the review gate | 144.4 | 42.7 | 75.1 | 72.3 |

- **The whole pass is not shown faster here.** The review gate alone varied by 163 s between runs, and the machine was busy with other work.
- One carried ask took 5 to 21 s in the first old run and 3 to 6 s in the second.
- One feature alone on the old code, at a load of 49: 330.6 s, of which one carried ask 10.8 and the review gate 244.4.
- The review gate's time is this clone's. Two compounds had no earlier drawing in it, so about 60 of their rooms were owed a review; the gate drew no map. By a
  trace (168.9 s), 64.5 s went to 39 asks for the same list and 72 s to two programs for each unit with a verdict. No landing log named
  `lane-6*` shows a unit with no verdict record.

## The old landings

- Over the 155 landings of 2026-12-18 to 12-22, a least-squares fit gives 81 s, 54 s for each feature and 0.75 s for each change. The features
  are those named in each run's own log, the seconds S1778's `rows.tsv`; 109 of the runs named two features or more.
- In the 62 landings whose pass took over 300 s and that checked a map, the first map check came at a median 250 of 448 s. All that ran before it
  is the records, the ledger, the hold and the claims gate, with the start of the review gate.
- The carried ask is 4 to 9 s of the 54 a feature took. The rest was not timed then and is not accounted for. Between those landings and this
  measurement the ledger's reading was made cheaper (dbcda8d0f8), and nine ledger asks take 3 to 10 s here.

## How it was got

The landing's own first pass (`L7R_LAND_FIRST_PASS=1`) in a scratch clone of develop with its own origin 150 first-parent steps back, its own
pool registry and copies of the records. Each code was built with the tools' optimized profile, and the seconds are the `pass:<name>`
lines the pass now writes. The clone held no transcripts, so a ledger ask in the lane's tree may cost more: 2 s when asked by hand in a pool tree.

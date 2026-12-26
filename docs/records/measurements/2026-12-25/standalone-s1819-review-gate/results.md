# The review gate over 58 owed units, before and after one ask (S1819, 2026-12-25)

Load this file when: you are changing `scripts/gates/review-gate.sh` or the asks it makes, or timing it again.

**The gate asks for the owed units once and takes 12 to 25 s, where it took 73 to 169 s.** Its refusals were the same, word for word, in
both pairs of runs compared.

## The gate, old and new by turns

| run | records | code | seconds | processor seconds | asks of the tool | load at the end |
|---|---|---|---|---|---|---|
| 1 | none | old | 73.4 | 142.5 | 123 | 33 |
| 2 | none | new | 13.9 | 15.3 | 7 | 33 |
| 3 | none | old | 87.0 | 136.6 | 123 | 34 |
| 4 | none | new | 12.2 | 15.4 | 7 | 35 |
| 5 | one a unit | old | 134.9 | 265.4 | 239 | 45 |
| 6 | one a unit | new | 24.6 | 12.0 | 9 | 51 |
| 7 | one a unit | old | 169.2 | 279.7 | 239 | 31 |
| 8 | one a unit | new | 13.4 | 18.5 | 9 | 28 |

- The old code's own spread was 14 s without records and 34 s with them. The gain is 60 s at the least and 156 s at the most.
- The one ask, `reviews owed --landing --verdicts`, took 1.1 and 2.4 s, 2.7 and 3.0 processor seconds and 22 MB. The bare list took 0.7 and
  1.1 s, 2.2 and 2.5 processor seconds and 21 MB.
- The rest of the new gate's time is asks this work does not touch. The largest is the tree's engine key, `make engine-key REF=worktree`: 7.7 s,
  timed once by itself.
- With a record each, the two asks left for a unit alone are the arbiter's, for the two units whose verdict did not stand.

## How it was got

A scratch clone of develop (dd16cf35d7), its base a commit without the Hayakawa and Ubame magistracy sheets: 2 building reviews, 28 glyph
checks and 28 size audits owed, the port switch at `rust-only`. The range given touched no drawing, so nothing was redrawn. In runs 5 to 8
each unit had a record: 54 a PASS at another engine key whose sheet had not changed, one a PASS at this key, and three refused (a changed
sheet twice, NOT-REVIEWABLE once). Each gate was the script beside a small launcher that logged each ask and passed it on. All asks ran
develop's kept tool, an optimized build, but `--verdicts`, which ran this tree's own, a build made for speed of compiling. The machine was
shared with other builders throughout.

Not measured: a landing. None since 2026-12-02 is known to have owed a unit; the newest record in `.git/review-verdicts` is of that day.

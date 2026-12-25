# Sources given their build's times back (S167)

2026-12-25. The question: of the handouts that gave a library file a new time at the content the tree last held
(`../s138-four-line-change/results.md`), how many still would once its old time is put back?

| handouts of b1 to b11 after a hand-in, 2026-12-23 to 12-25, 16:30 UTC | before | by the rule |
|---|---|---|
| all | 455 | 455 |
| a library file with a new time at the same content | 244 | 3 |
| one of them in `l7r_base`, with no real change there | 87 | 0 |

**How it was got.** `python3 replay.py "2026-12-23 00:00:00"` reads each tree's reflog as S138's script did, and calls a file's time put back
unless the event log shows a build in that tree between the hand-in's commit and the handout: that is the 3. It is a replay, not a count of
trees that ran the new code, which none had yet. It does not see what else can end a note (a file of no known kind written in the
build cache), so 3 is the least it can be. S138 counted 447, 237 and 87 some hours earlier.

**That cargo takes the old time.** `trial.sh`, three crates in a chain, the lowest one's file written over and back by `git checkout`: 3
crates compiled with git's new time, 0 with the old one put back. A build made at the other content marked all 3 units later than the note,
the sign the rule reads.

**Not measured**: the seconds saved in real trees. S138's estimate stands, up to 20 builder-minutes a day.

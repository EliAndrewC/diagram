# What the discard guard's refusals and escapes named, 2026-11-28 to 2026-12-28 (S141)

Method: `kinds.py` beside this, over the guard log and its archives, firings under `/tmp` (the suites' own) left out. It sorts by the words of
the logged command, not by what the files held. An escape is logged before the guard asks whether anything would be lost, so escapes are an
upper bound. Beside it, one escape reason in four was read by eye.

| kind | refusals | escapes | refusals since 2026-12-18 |
|---|---|---|---|
| `--ours` or `--theirs` | 74 | 90 | 39 |
| `refs.json` alone, no side named | 12 | 11 | 8 |
| a tree under `/tmp` or the kept scratch | 10 | 17 | 9 |
| other | 310 | 516 | 161 |
| all | 406 | 634 | 217 |

Of the 406 refusals, 291 were followed by an escape in the same session within ten minutes.

- A side chosen was refused only where no merge was under way or the file was not in conflict, since the guard passed the rest already. The
  reasons speak of hand-in conflicts. By `conflicts.py`, 28 of the 37 whose transcript is left had just seen the file in conflict; for 37 more none is left.
- Two escapes were of files only deleted: a half-swept tree, and files a session's own `git rm` took.
- "Other" is mostly the session's own edits, thrown away on purpose. The guard cannot tell those from edits lost by mistake.

So at most 86 of 406 refusals (21%), 47 of 217 since 2026-12-18 (22%), would now pass.

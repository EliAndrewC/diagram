# The carries that stopped in three days, replayed under the rules before and after S1280 (2026-12-28)

**Asked**: which conflicts that stopped a hand-in need no judgment, and how many of them the new rules settle.

**Population**: every no-commit carry the event log calls `stopped`, 2026-12-26T00:59Z to 2026-12-28T19:57Z, whose two commits still stand in git: 316.
Not sampled. A task stopped several times counts each time.

**Method**: `cases.sh` lists them from `.git/l7r-events/*.jsonl`. `replay.rs.txt`, put in the carry's crate as a test module, asks each of
`carry/foresee.rs`, which applies nothing: once by the code of `develop` at 0572603f75, once with this change. `cases.tsv` holds both answers. Its second
test merges each history that had stopped, and counts the entries of the file and its parts that a side wrote and the result lacks, and those it holds twice.

| day | stopped | pass by the rules as they stood | pass by the new |
|---|---|---|---|
| 2026-12-26 | 165 | 28 | 32 |
| 2026-12-27 | 47 | 18 | 18 |
| 2026-12-28 | 104 | 1 | 22 |
| all | 316 | 47 | 72 |

Of the 25 that newly pass: 9 stood on a decision's history, 7 on the builders' steps, 5 on a task's own file, 2 on an audit page's findings (landing-phases-and-steps,
shared-crate-cuts), and 1 each on a table row and the Makefile's list of names.

**Past cases** of the fault, a hand-in sent back though nobody had to choose, on 2026-12-28: 46 stops held no source, script or manifest. By the reason each
gives, 22 of them name a passage or a record both sides changed; the other 24 are of place alone, and 21 of those pass now. The 3 left: two over
`git_starts_standing.txt` (S2314, S2415), and S1805's below. All 47 carries that passed by the old rules still pass.

Histories: 15 had stopped. 13 merge with 0 entries lost and 0 doubled; 2 stop, one entry changed on both sides (T24) and one entry rolled over by both into
parts of two numbers (S1805).

Of the 244 that still stop, 173 hold a source, a script or a manifest. The other 71 are mostly prose both sides changed and files one side deleted.

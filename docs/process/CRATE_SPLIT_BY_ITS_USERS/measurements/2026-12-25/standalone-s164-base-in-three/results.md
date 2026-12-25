# `l7r_base` in three, replayed on the moved tree (standalone S164, 2026-12-25)

The question: S157 modeled a cut of `l7r_base` before it was made. Does the saving show on the tree as the cut left it?

## The answer

- **It shows, so the cut stays**: about 142 of the 6,859 build minutes builders spent from 2026-12-22 to 2026-12-25 12:18Z (2.07%, about
  40 minutes a day). S157 modeled 131 (1.91%). Each of the four days shows a saving: 24, 7, 87 and 23 minutes.
- **By commits**: over the 1,109 commits to `rust/` since 2026-12-20, 345,333 modeled seconds against 347,909 (0.74% less).

| crate | library lines | crates above it |
|---|---|---|
| `l7r_text` | 2,677 | 89 |
| `l7r_os` | 3,686 | 87 |
| `l7r_base`, what is left | 5,115 | 85 (87 before the cut) |

- **Why so few crates fewer above `l7r_base`**: `l7r_records` and `l7r_tree_walk` alone left it. The saving is that those two, large and
  below nearly everything, no longer compile again when only `l7r_base` changed.

## Method

- `after.py` asks S157's `replay.py` (in `../standalone-s157-eight-crates`) which crates each of the same 9,395 builds would have compiled, once over the
  tree before the cut (`c719257a49`) and once over the tree after it, with no candidate cut laid over either. A build's minutes are
  cut by its share of modeled seconds spared, as S157 did. Its output is `after.txt`.
- A check that named the old crate is taken to name the pieces its work edits.

To rerun: unpack `git archive c719257a49 rust` in a directory, then
`python3 after.py <that directory> <tree> <git dir> <phase.jsonl> 2026-12-22`.

## Limits

- The minutes are modeled, as S157's were, and no build was timed. S157's other limits hold here too.
- 87 of the 142 minutes fall on one day, 2026-12-24.
- The cut adds 376 crate builds over the 9,395, each charged 0.95 s and its lines.

# What builders still compile, and what copied build files could save (S1516)

2026-12-26. **Answer**: of a task's compile minutes 61% go to the crates it changed, 17% to those built on them, and 19% to crates it neither
changed nor built on: 2.6 minutes a task, 1.4 at the median. That 19% is the most that copying `develop`'s build files into a tree could save. What
stood ready to copy was 7% of the minutes, 1.0 a task and 0.2 at the median, from every tree, and 5% from promotion's alone. So the files are
not copied. S1947, which landed as this day ended, goes after the same 19% by having promotion fill the shared compile cache.

## The day

2026-12-25T17:47Z, when S1507 reached `develop` (S167 was there already), to 2026-12-26T18:15Z, the builders' numbered trees alone.

| | tasks | crates compiled | build minutes | a task, median | a task, mean |
|---|---|---|---|---|---|
| the whole day | 300 | 20,638 | 3,740 | 45 crates, 7.3 min | 69 crates, 12.5 min |
| from 22:41Z, when the log began to name each crate | 247 | 22,678 | 3,522 | - | 92 crates, 14.3 min |

The second row counts a crate's library and its tests as two, and crates of other people; the first is the log's own `compiled`, so the two counts do not add
or compare. **The split below is of the second row**: 19.5 hours, not 24. A builder waits on its builds. Their minutes hold its wait for a compiler
place too, which was not taken out.

## The split

| why it was compiled | crates | minutes | share | a task, mean min | a task, median min |
|---|---|---|---|---|---|
| the task changed the crate | 8,517 | 2,149 | 61% | 8.70 | 3.78 |
| it is built on one the task changed | 6,384 | 613 | 17% | 2.48 | 0.61 |
| **neither: its text and all below it are `staging`'s own** | 6,309 | 653 | **19%** | 2.64 | 1.44 |
| a crate from outside | 1,468 | 106 | 3% | 0.43 | 0.00 |

- **The third row, taken apart**: 518 minutes moved with the base since this tree last built them; 84 were not seen built so in this tree since the log
  names crates, new to it or built before; 52 were compiled again at the very same text, cause not looked for. Only the 518 are surely the tree
  having fallen behind. 398 of the 653 fell in a task's first build in the tree, 255 later, when a hand-in or a conflict had moved the base again or a
  build took in more crates.
- **It is spread out**: 138 of the 247 tasks lost a minute or more to it, and the five largest hold 15%.
- **What moves it**: cargo's reason names `l7r_text` for 225 of the 653 minutes, `l7r_lane` for 39, `l7r_gate_core` for 33.
- **The largest part is the tasks' own tests**: 1,502 of the 3,522 minutes. No copy touches it.
- **S1947 left out**: ended at 17:05Z, before it reached `develop`, the split is 61%, 18%, 18% and 2% (232 tasks), so its one rebuild of each tree
  does not carry the result. The shared cache of S1527 served tasks' first builds throughout.

## What copying could have saved

S1947's replay (`replay.py`), over the full day: each library a builder compiled is looked for among those built before the task began, at the same text
with everything below it at the same text.

| copied from | libraries | minutes | share | a task, mean min | a task, median min |
|---|---|---|---|---|---|
| promotion's tree as it stood | 1,941 | 179 | 5% | 0.71 | 0.05 |
| any tree as it stood | 3,051 | 260 | 7% | 1.03 | 0.20 |
| any tree, had nothing ever been thrown away | 3,613 | 336 | 9% | 1.33 | 0.27 |

- Unlike the split, it runs to 18:22Z and counts 253 tasks and 3,637 minutes. Its first figure, 4% on 52 tasks, was of a shorter window.
- It counts a library of the task's own text too where another tree had built it, so it is no part of the 19%.
- Why so much less than 19%: promotion compiles the crate that moved and what its own tests need, not all that is built on it, so the rest stood
  nowhere. S1947's fill compiles that rest.
- The copy's own trial of 2026-12-25 (0 to 1 of up to 90 crates compiled again) shows a copy works. The files to copy are what is missing.

## How it was got

`python3 split.py /diagram/.git 2026-12-25T17:47:22Z 2026-12-26T18:15:00Z <out.json>`; `libs.py`, then `replay.py 2026-12-25T17:47:22Z`. What they
printed: `output.txt`; each task: `tasks.txt`. They read the `build` lines of `.git/l7r-events/`. A build's minutes are shared over its
crates by each one's own seconds: an apportionment, since crates compile side by side.

A crate is the task's own when its text (the digest the log keeps) was on `staging` in no commit before the task's own. A crate is built on the task's
where one below it is so, in a file that is no test or note. A task's commits are found by the pool's hand-in lines and by the ids their subjects open with.
**Checked**: S1540 comes out at 187 of 304 seconds, as the hunt of the same morning had it by another method (the crates its commit names).

**Not sure**: 20 of the 247 tasks have no commit with code on `staging`; each text of theirs `staging` never held is counted as their own.
The minutes are of a loaded machine, on two holidays.

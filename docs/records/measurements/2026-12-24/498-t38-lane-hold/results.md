# Should a task started in another tree hold the lane's landing? (498 T38, 2026-12-24)

The question: the hold reads a landing's delta against `develop`, and the lane lands `develop`'s own tip, so the delta is empty and no
other tree's started task holds it. Read against `main` instead, which pushes would it have refused, and rightly?

## The answer

**No push would have been refused rightly.** Of the last 250 pushes to `main`, the rule read against `main` would have refused 8 (3.2%), and
each was false: the edit that held was made in the started task's own pool tree and stayed there, and the commit in the push was another
task's, or a filing's, of the same file.

| pushes replayed | the replay's holds | of a task handed in already | made by the rule | carrying half-done work |
|---|---|---|---|---|
| 250 | 20 | 12 | 8 | 0 |

- **The 12**: the task's own commit is in the push. A hand-in ends the task's mark, so the real hold would not have asked of it; the replay
  reads "started" from the event log, which goes on after the hand-in.
- **The 8**: 477 T576, T401 and T398 (two pushes), 484 T49, T23 and T13 (two pushes). `who.py` names the commit that took each file.
- **By lines too.** One of the 8 (477 T398, push `73e60d8974`) held a file by its changed lines, the rest by time alone, so a rule that read
  lines alone would still have been wrong once and right never.
- **What a false hold costs.** The lane lands nothing until the held task's builder hands in.

## How it was got

`replay.py 250` walks the reflog of `origin/main`. For each push it takes the tasks open in the pushed `tasks.md` with tagged events both
before and after it, and asks `touch.rs`'s rule of their edits: after the file last landed, before the push's last commit of it, and by its
lines where the edit names them. `replay.txt` is its output, `classify.py` splits its holds, `who.py` names the commits and the trees.
Its limit: an edit the event log does not record is not seen, here or by the hold.

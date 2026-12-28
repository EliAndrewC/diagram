# The tests' git in memory, taken out from under the libraries (S2363)

2026-12-28. **Answer**: yes. Of the 8,066 minutes builders' builds compiled from 2026-12-26 to 2026-12-28 10:40Z, 132 (1.64%) were
libraries compiled for no other cause than an edit of `l7r_held_git`. The least cut ever built saved 0.45%.

| day | builds after its edit | all compiling, min | libraries spared, min | share |
|---|---|---|---|---|
| 12-26 | 128 | 5,777 | 67.3 | 1.17% |
| 12-27 | 3 | 886 | 5.9 | 0.66% |
| 12-28, to 10:40Z | 26 | 1,403 | 58.9 | 4.20% |

- `replay.py` reads the logged builds and the manifests as they stood before the cut. A unit is spared where it is a library, was compiled
  for a crate under it, and nothing else under it had a file of its own changed. Its output is `replay.txt`.
- The test programs still compile after such an edit, 25 minutes in the same builds, and are not counted: 83 of the 98 crates' tests ask the git in memory.
- The task's own bound, 135 of 605 minutes in one look, counted every unit compiled for one below it, whatever else had changed.
- `libraries.py` prints the three figures the change is looked at by; its output before the cut is `libraries.txt`. It counts by the reason
  cargo gave and reads no manifest, so a library that names the crate again shows. The one red run it finds on 12-28 is this task's own, a
  test program that did not name the crate yet.

## On the moved tree

A line of code added to `held_git/src/extended.rs`, then `make rust-test CRATE=rust/guard/shared/queue` (2026-12-28 11:26Z, the units from the event log): 2 units
compiled, `l7r_held_git` (4.4 s) and the queue's test program (20.1 s). By the manifests before the cut, 10: 8 libraries between them as well.

## Limits

- No build was timed against another. The seconds are those each unit took on a loaded machine.
- `replay.py` needs a tree in which `l7r_os` still names `l7r_held_git`.

# Whether `make archive-split` settles a filing stopped on an archive (S920, 2026-12-25)

When `make file-staged` stops on a file of a feature's `archive/`, it tells the session to run `git merge --abort`, then `make
archive-split F=<feature>`, commit, and file again (477 T451). The coordinator guard, refusing a hand merge of an archive, names the
same route. Nobody had tried it on a real stop.

## The answer

**No. It settled none of the four stops that could be built.** Each filing after it stopped again on the same file.

**The conflict the task feared does not stop a filing.** Where both sides add a part, the archive's own merge rule settles it: both
parts are kept, one renumbered, and the filing goes through. That rule runs inside the filing.

**No real stop on a feature's archive was found.** The transcripts name 161 clone commits whose filing stopped, 3 of them from tests,
from 2026-12-12 to 2026-12-25. None stopped on one.

## Why the route cannot work

- The filing lays the clone's commits onto `staging` one at a time. The commit that stopped it is still among them after the split, and
  it is laid first, so it stops again. This is so even where the split does write something (`strayflat` below).
- `make archive-split` moves flat records into parts. It never compares the parts with the index or with `staging`, so in the other three
  stops it wrote nothing.
- `git merge --abort` changes nothing here: the filing works in a scratch tree and leaves no merge begun in the clone.

## The cases

Each is a scratch repository with one feature, whose archive holds part 001 (task T2). `staging` and the clone then each make one
commit. "The other route" is a trial, not a rule: `staging` merged into the clone with `staging`'s copy of the archive kept whole, then
`make archive-split`, then the filing.

| case | staging's commit | the clone's commit | first filing | after the named route | after the other route |
|---|---|---|---|---|---|
| `parts` | adds part 002 (T9) | adds part 002 (T8) | filed, T9 renumbered 003 | - | - |
| `flat` | adds part 002 (T9) | T8 in a flat `tasks-done.md` | filed | - | - |
| `gone` | removes part 001 | edits part 001 | filed, the clone's copy kept | - | - |
| `edited` | edits part 001 | edits part 001 | filed, the clone's copy kept | - | - |
| `noindex` | removes `index.json` | adds part 002 (T8) | filed, but the index lost part 001 | - | - |
| `stray` | adds a part no index names | adds another of that name | stopped | stopped | filed |
| `strayflat` | the same | the same, and a flat record | stopped | stopped, twice | filed, T8 archived |
| `clonejson` | adds part 002 (T9) | an `index.json` that is not JSON, part 002 (T8) | stopped | stopped | filed, T8's part left out |
| `notjson` | an `index.json` that is not JSON | adds part 002 (T8) | stopped | stopped | filed, the index still broken |

So the other route files all four and leaves a sound index in three. It has a price: the clone's own archive edits are dropped, so a task
that only the clone archived (T8 in `clonejson`) must be put back. An index broken on `staging` has to be rebuilt from its parts, and no
command does that.

## What follows

- S1743: one command that settles these stops, named by both texts. The guard's rule was to be reopened by "an archive conflict `make
  archive-split` cannot settle" (`docs/process/COORDINATOR_ONLY_ORCHESTRATES/history.md`), and these are four. No real stop was seen, so
  it is not urgent.
- S1744: the `noindex` fault. The filing goes through, and part 001 stays on disk with no index naming it.

## How it was measured

- `bash repro.sh <l7r-gate> <scratch directory>`, its whole output in `repro.txt`, one run. The binary is the shared tools' build of
  075797afdc, the commit this tree stands on. The parts and indexes are written by the script, not by a tick.
- `count.py` on ripgrep's output, the command in its head: 24,556 transcript files, the oldest of 2026-11-16, this session's left out.
  The wording it looks for is seen from 2026-12-12 on; a stop worded otherwise, or whose text no transcript kept, is not counted.
- Read from the code: `file_staged/replay.rs` (`own`, `replayed`) for the order, `features/archive.rs` (`fold`) for what the split does.

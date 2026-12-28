# S2621: what the outside-tree rule refused, measured 2026-12-28 at about 19:00 UTC

Commands: `rows.py` takes `builder-confine`'s refusals and escapes from the guard log and its archive, tests' rows left out; `replay_input.py`
finds each one's task in its transcript, and puts a tree that still stands in place of one that is gone; `replay.rs.txt` asks the mended guard of each.
18 rows whose brief was not found are left out. The replay reads the disk as it stands now, so a file made or gone since may count wrongly.

| day | refused then | replayed | still refused |
|---|---:|---:|---:|
| 2026-12-20 | 178 | 162 | 11 |
| 2026-12-21 | 1 | 1 | 1 |
| 2026-12-22 | 6 | 6 | 2 |
| 2026-12-23 | 17 | 17 | 6 |
| 2026-12-24 | 26 | 26 | 8 |
| 2026-12-25 | 36 | 36 | 17 |
| 2026-12-26 | 57 | 55 | 22 |
| 2026-12-27 | 15 | 13 | 3 |
| 2026-12-28 (to 18:30) | 46 | 46 | 15 |

The 73 of 12-22 to 12-28 still refused, each read by its command:

| kind | needed? | 12-22 to 12-28 | of them 12-28 |
|---|---|---:|---:|
| a file in `/tmp` whose name says no task of the builder's | yes | 27 | 8 |
| shared state or another's place: the common git directory, the home directory, another tree, the host | yes | 16 | 3 |
| a heredoc that an inner `EOF` ended early, so the rest would have run as commands | yes | 2 | 0 |
| the builder's own tree's build folder or git directory, where the tools keep what they know of its checks | a reason is owed | 9 | 0 |
| a `cd` in the task's own scratch that may fail, the shell standing in a tree before it or the command removing | correct work; `\|\| exit 1` clears it | 10 | 2 |
| a command misread: S2632 lists them | correct work | 9 | 2 |

A builder: 340 builders on 12-28 (S2246's count), so 46 refusals were 0.14 a builder and 15 are 0.04; 11 of the 15 were needed.

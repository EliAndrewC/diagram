# The stops on a list in a task file's header (2026-12-28, S2764)

**Asked**: whether merging `waits-on:` and `touches:` as sets settles the stops they caused, and loses or doubles an id.

**Population**: every no-commit carry the event log calls `stopped`, to 2026-12-29T03:20Z: 1,204, listed by `../s1280-stopped-carries/cases.sh`.
Not sampled; 68 of them name a file under a `tasks/` or `standalone-tasks/` folder, 87 files.

**Method**: `replay.rs.txt`, put in the carry's crate as a test module, gives each file's three sides to the carry's rules as they are with this
change (`files.tsv`), and prints the lists before and after, read by eye. A decision named in a passage is written `<IDENT>` there.

**Result**: 4 files are settled by the new rule, each of them a `waits-on:` line: F503.T77 (S2187), F532.T26 (T22), F532.T27 (T21) and
F532.T30 (T24). Each merged line holds every id either side added, once, and no id a side took out. Of the others, 9 are settled by older
rules, 17 lack a side, and 57 stop on a passage of their own, none of them a `waits-on:` or `touches:` line. No stop on `touches:` is on record.

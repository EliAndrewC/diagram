# S1334: is a gate run typed after a picked subset of tests?

The question: would a guard that stopped `make done` where the last test run was `make rust-test ONLY=` have anything to stop?

**Answer: no.** From 2026-12-12T13:02Z to 2026-12-25T18:23Z no session or builder typed this project's `make done`, after an `ONLY=`
run or otherwise. The lane runs the gate.

Measured 2026-12-25, read-only, method: `scan.sh 2026-11-19T00:00:00Z > cmds.tsv` prints every Bash command of each transcript under
`~/.claude/projects` whose text names a `make ... done` (172,040 commands of 2,743 transcripts, of about 24,200 kept; the oldest
command is of 2026-12-12), and `tally.awk` prints each command piece that reads as a typed `make done` with the last test run before it.
`tally.txt` is its output: 10 pieces, each then read by hand.

| what the piece is | pieces | last test run before it was `ONLY=` |
|---|---|---|
| this project's gate, typed | 0 | 0 |
| the gm-assistant webapp's `make done` | 4 | 0 |
| words in a search, a script or a task's title | 6 | 0 |

`ONLY=` itself is common: 4,456 of the commands name a `rust-test` with it.

## Limits

- A command is read to its first 2,000 characters, and a `make done` started inside a script file is not seen.
- Transcripts before 2026-12-12 are gone, so the weeks just after the guard's subset block left (2026-11-19) are not counted.
- The lane's own gate runs are no Bash call of a session, so neither this count nor a guard sees them.

---
kind: adopted
title: the format of make builder-checks starts no rustfmt for a text rustfmt has already left as it was
for: a builder who checks again after a small edit pays rustfmt for the files edited, not for every file the tree changed (standalone S1753)
measured: 2026-12-25
first-audit: how many of the day's changed files the `make builder-checks` replies say were known as formatted, against the ceiling of 93% counted on 2026-12-25
measurement: 500 changed files in a scratch clone on 2026-12-25, load 24 to 31, three runs each - the last build before it, unoptimized, 23.2 to 27.0 s of processor time and 3.3 to 5.9 s of waiting; this one, unoptimized too, 2.4 to 2.7 s and 0.7 to 1.3 s; the same files, and a reply that differs by the count known alone
command: make builder-checks CRATE=<dir> twice on a tree with hundreds of changed Rust files; the second one's format line says how many were known
falsifier: a file passes as known that `cargo fmt --check` would change, or fewer than half of a day's changed files are known
threshold: one such file, or under half known over a day (a GUESS)
cost: one small module, a file of at most 3.3 MB under the common git directory (`l7r-cache/formatted-texts`), and one `rustfmt --version` a run, about 26 ms
last-audited: never
cadence-days: 30
---

On 2026-12-25, 1,180 runs of `make builder-checks` formatted 71,342 files. At most 66,504 of them (93%) had gone through the same tree's last run of the same crate: for
each tree and crate, the smaller of a run's count and the last run's. The day before it was 13,749 of 16,635. That is a ceiling, since the event log names no file and an edited one is
counted too. One tree held most of it: 2,380 changed files, formatted whole at each check.

The builders mostly run the optimized build. The one before this change took 11.5 to 18.1 s of processor time for the same 500 files, of which all but rustfmt itself is about
1.1 s (4.6 s with a script that copies its input in rustfmt's place, less the 3.5 s that 500 starts of that script take alone). So a known file saves some 20 to 35 ms, and
the ceiling of 2026-12-25 comes to about 20 to 40 minutes of processor time. The optimized build with this change was not timed: a builder's tree builds none.

With no rustfmt left the search for assert messages was the largest part: 500 known files took 5.9 to 6.6 s unoptimized. It now passes over a text that names no assert, and searches the text
at HEAD only where the new one has a message to set against it, for the same answer: 2.4 to 2.7 s.

What is in the hash of a kept text: the text, the crate's edition, the configuration rustfmt finds from the file's directory, and what `rustfmt --version` says there. Not noticed: a
`rustup override` set on a directory inside a tree (none is), and a rustfmt that reads something new. The gate's `cargo fmt --check` keeps nothing of this and would be red.

Not taken:

- Keeping a text as rustfmt wrote it anew, unseen: rustfmt does not promise that its own output stands. It is kept at the next run.
- `make format FILE=`: a file is named there because it was just edited, and one file would pay the `--version`.
- The commit hook, which formats each staged file once more: 6,827 Rust files in the 24 hours to 2026-12-25 19:00, at most 5 minutes of processor time. Taken since by S1795 (`format-known-texts-at-commit.md`).
- An event-log line for each known file: a kept result writes none, so the log now counts the files formatted, and the reply the files known.

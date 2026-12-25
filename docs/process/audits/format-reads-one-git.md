---
kind: adopted
title: the format of make builder-checks reads the changed files as HEAD holds them from one git
for: a builder's format starts as few git processes for thousands of changed files as for one (standalone S1606)
measured: 2026-12-25
first-audit: how many git processes one `make builder-checks` format starts, and its share of the format's time
measurement: a scratch clone of this repository on 2026-12-25, load 26 to 38, git's starts counted by a shim on the PATH - 64 git processes for 60 changed files before, 5 after; 500 files read by one `git show` each took 1.96 s, and 2,081 by one `git cat-file --batch` 0.85 to 1.14 s (three runs)
command: git grep -n '"show"' -- rust/gate/crates/rustc/src, for a call in a loop over files; the test a_changed_run_reads_every_file_at_head_from_one_git_and_sets_each_against_its_own holds the one read
falsifier: the format's git processes grow again with its files, or a message HEAD already had is named as new
threshold: more than 20 git processes in one format (a GUESS), or one message wrongly named
cost: none: the reader (`cat_blobs`) stood already, and the format holds the old texts in memory together, some megabytes for thousands of files
last-audited: never
cadence-days: 30
---

The whole format was not shown faster: 500 files took 23.3 and 43.4 s before, and 49.3 and 32.8 s after, by turns. The old way alone varied by 20 s,
and the expected gain was under 2 s. What the format mostly waits on is one rustfmt a file, one after another: 100 took 3.3 s on
standard input. That is filed as a task of its own.

Not taken: listing HEAD once (`git ls-tree -r`) and reading by id, as `hand-in-hashes-once.md` does. For 2,081 of this repository's Rust files it took
0.36 to 0.41 s against 0.85 to 1.14 s by path, at most 0.8 s on a run of that size, and a run of a few files would pay for the listing of the whole tree.

`rust fn-length` read the files at its base by one git each too (`fn_length/split.rs`), found by the plan review and mended in the same task. Its starts were not
measured. The test `the_files_at_the_base_are_read_from_one_git` holds it.

---
kind: adopted
title: the format of make builder-checks and make format FILE= runs eight rustfmts at once
for: a builder whose tree changed hundreds of Rust files waits seconds, not half a minute, for the format that opens its checks (standalone S1650)
measured: 2026-12-25
first-audit: the seconds a `make builder-checks` format takes for its files, from the event log, against the 4,381 s for 70,098 files of 2026-12-25
measurement: 500 changed files in a scratch clone on 2026-12-25, old and new built alike and run by turns, load 25 to 29 - 24.5, 22.8 and 25.2 s one by one, 5.8, 4.1 and 4.8 s eight at once, the same reply; 100 files with some to rewrite and one broken gave the same reply and the same files, 5.5 s and 2.0 s
command: make builder-checks CRATE=<dir> on a tree with hundreds of changed Rust files, then the `format` lines of its run in the event log, first start to last end
falsifier: an edit or a file is lost to a format, or the rustfmts of builders side by side slow the machine's other work by more than they save
threshold: one lost edit, or a format of 500 files over 15 s at a load under 30 (a GUESS)
cost: up to eight rustfmts at once, about 40 MB each at their peak, and about a tenth more processor time
last-audited: never
cadence-days: 30
---

A file costs about 46 ms of processor time in the format: about 15 ms is starting rustfmt, 11 ms is rustup finding the toolchain, and the rest is the formatting.
On 2026-12-25, 1,105 runs of `make builder-checks` formatted 70,098 files, one after another. Only the waiting is shorter. The processor time rose by about
a tenth: 29 s on average for the 500 files against 26, over five rounds by turns. The rustfmts alone cost the same eight at once as one by one, so where the tenth
comes from is not shown.

Eight is the number the commit hook uses, a GUESS and a knob (`AT_ONCE` in `fmtfile.rs`).

Not taken:

- The toolchain's own rustfmt in place of rustup's: 100 files took 2.6 to 3.1 s in place of 3.6 to 4.6 s one by one, and 0.46 s in place of 0.64 to 0.67 s eight
  at once. For 70,098 files a day that is some 13 minutes of processor time. This code would then have to choose the toolchain as rustup does, from each
  `rust-toolchain.toml`, and a wrong choice formats a file another way.
- One rustfmt for many files: 100 paths took 1.1 to 1.6 s in one process. Given a path, rustfmt also formats every file that one declares as a `mod`, and the stable
  channel has no option against it.
- Keeping which texts are already formatted, so that a second run skips them. It would save the processor time too. How many of a day's files are formatted again
  unchanged was not measured, because the event log names no file. S1753
  counts them and takes it from there.

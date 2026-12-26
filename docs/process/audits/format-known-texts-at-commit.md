---
kind: adopted
title: the commit hook starts no rustfmt for a text make builder-checks has already found formatted
for: a hand-in's commit does not format again what the checks just before it found formatted (standalone S1795)
measured: 2026-12-25
first-audit: how many of a day's committed Rust texts stand in `l7r-cache/formatted-texts`, by the hash the hook makes
measurement: commits staged in a scratch clone on 2026-12-25, load 19 to 35, the kept file full (100,000 lines). Seven files known, three runs - 0.12 to 0.13 s of processor time in place of 0.71 to 0.82 s, and 0.11 to 0.13 s of waiting in place of 0.21 to 0.25 s. A hundred files known - 0.31 to 0.50 s in place of 13 to 14 s, and 0.30 to 0.64 s of waiting in place of 2.9 to 4.4 s
command: time bash scripts/git-hooks/pre-commit in a clone with Rust files staged, after make builder-checks over them
falsifier: the gate's rust format --check red on a text the hook passed as known, or fewer than half of a day's committed texts known
threshold: one such text, or under half known over a day (a GUESS)
cost: the kept hash is made in two languages, held together by a test (the_commit_hook_knows_the_texts_the_gate_kept), and one rustfmt --version a commit, about 23 ms of processor time
last-audited: never
cadence-days: 30
---

In the 24 hours to 2026-12-25 20:30, 439 commits held 7,283 Rust files (`git log --all --no-merges --raw`): 7 at the median, 37 at the 95th percentile, 2,387 at most.
The hook took about 0.13 s of processor time a file, so some 15 minutes that day.

Rustfmt, with rustup, was about 0.046 s of each 0.13 (S1650). The rest was the hook's own: `dirname`, `grep`, `sed`, `git show`, `cat` and `wc`, started for every file. So the hook now also
does those in bash itself, reads every staged text by one `git checkout-index`, and hashes them by one `sha256sum`. With nothing known a hundred files take 4.3 to 4.7 s of processor time, in
place of 11 to 13 s.

What share of a day's commits is known was not measured: the kept file held five lines when this was built, an hour after S1753. The checks' own ceiling is 93%.

A commit of one file saves little: 0.09 to 0.14 s of processor time in place of 0.13 to 0.19 s, since the `--version` takes half of what the format did.

Not taken:

- A word of the gate program for the hook to ask: it may have to be built first, and a commit would wait for it.
- Keeping what the hook finds formatted: 281 of the 7,283 files (4%) had been in an earlier commit of the day.
- Dropping `rustfmt --version`: a new toolchain would then pass old texts as formatted.

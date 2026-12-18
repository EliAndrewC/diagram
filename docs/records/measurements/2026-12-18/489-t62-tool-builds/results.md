# 489 T62: which commands build the gate tool in builders' trees, how often and why

Measured 2026-12-18 by 489 T62 over 2026-12-17 21:00Z to 2026-12-18 15:16Z (18.3 h), the window and the 251 `tool-build` lines of
the coordinating session's builder-cycles reading. No source was changed. Seconds are summed over builders that ran side by side, so
they are not wall time.

## The short answer

- The 251 builds took 15,117 s, and the builders waited a further 9,904 s for a build slot before 155 of them.
- A shared prebuilt tool per develop commit already exists (`~/.cache/l7r-tools`, 464 T62 and 461 T213). It is missed because the
  launcher compares all of `rust/gate` and `rust/guard`, so one edit anywhere in them turns it off for every command.
- The usual cause is the builder's own tool edit: 222 builds (11,790 s). A develop commit whose shared build was not finished is
  second: 11 builds (1,526 s) with no edit in the tree.
- 70 builds had nothing to compile. They cost 18 s of cargo and 3,181 s of waiting for a slot.
- No build was seen to start because of a stale target directory, but the lines cannot show one that only ran longer for it.
- 7 builds (912 s, the largest `make guard-edit`'s 456 s) had no edit seen and a kept build that matched, so the existing rule
  should have served them. They are unexplained: an edit this reading missed is one candidate, not checked.

## Method

- Input: the `tool-build` and `slot-wait` Phase lines of `/diagram/.git/l7r-events/*.jsonl` and 61 builder transcripts, as the
  coordinating session had them loaded (`bc/a1.pkl`, `bc/ph.pkl` under its job directory, which will not outlive it).
- `python3 -I -W ignore classify.py` (this directory) writes `output.txt` and one row a build, `builds.tsv`.
- The tree's commit at each build is its HEAD reflog; its tool sources' git tree ids are compared with those of the shared builds
  finished by then, the newest 8 (`build.log`, joined to the `l7r-tools` Phase lines). A build some tree pinned past the 8 reads
  `evicted` here.
- The edits are read from the transcripts (Edit, Write, and Bash calls that write). Checked against the crates of each task's
  commits: the same in 22 of 34 tasks, more in 5, fewer in 4, mixed in 1, no commit yet in 2.
- A command's crates are the launcher's own map (`tools_crate_of`, `tools_closure`), read at this tree's manifests.
- A build whose line names a session launched in another tree (9 of them, most the handout's pre-warm, which carries the id of the
  session that started the lane's runner) is given to the builder of its own tree.
- A slot wait is joined to the build that starts within 1.5 s of its end, in the same tree and make.

## By make target

| target | builds | building s | slot wait s |
|---|---|---|---|
| rust-test | 57 | 2,445 | 3,013 |
| tiers | 17 | 2,413 | 1,138 |
| decide | 30 | 2,291 | 1,164 |
| no make (pre-warm at handout, a direct launcher call) | 25 | 1,537 | 1,266 |
| builder-done | 9 | 1,501 | 100 |
| process-refs | 11 | 1,075 | 178 |
| builder-checks | 62 | 946 | 2,025 |
| plan-delta | 3 | 594 | 217 |
| guard-messages | 12 | 574 | 0 |
| help | 4 | 508 | 264 |
| guard-edit | 1 | 456 | 48 |
| task-withdraw | 2 | 295 | 141 |
| lint-fix | 2 | 206 | 30 |
| plan-verdict | 6 | 110 | 51 |
| task-time | 1 | 106 | 21 |
| claims-triage, procedure-apply, procedure-take, builder-brief, comment-form-fix, wait-reply | 9 | 61 | 248 |

By binary: `l7r-gate` 98 builds, 9,591 s; `l7r-rust` 132, 4,365 s; `l7r-guard` 17, 675 s; `l7r-mode-a` 2, 434 s; `hamlet` 2, 52 s.

## Why, each build counted once

| cause | builds | building s | slot wait s | fix |
|---|---|---|---|---|
| A. cargo had nothing to compile: a test, a guide or a guard file outside the binary was newer | 70 | 18 | 3,181 | ask cargo's dep-info (`l7r-gate.d`, `l7r-rust.d`) and the manifests |
| B. nothing in the command's crates was edited and a kept shared build held them | 23 | 1,857 | 1,024 | compare the command's crates, as the coordinator's tree does (477 T72, T74) |
| C. no edit; the tree stood at a develop commit whose shared build was still compiling | 11 | 1,526 | 596 | hand out at the newest kept build's commit, or join its build |
| D. a paperwork command, only a crate it builds on edited (mostly `rust/guard/shared`) | 33 | 2,879 | 678 | the kept shared build, unless the command's own crate is edited |
| E. `l7r-rust`, only `rust/guard/shared` edited | 56 | 2,871 | 2,496 | the same rule, for the Rust checks |
| F. `l7r-guard` for its own suites and messages | 15 | 674 | 0 | none: it tests the edit |
| G. `make builder-done`, its engines (`l7r-mode-a`, `hamlet`) included | 9 | 1,501 | 100 | not looked into |
| H. the command's own crate edited | 11 | 1,212 | 733 | none: it tests the edit |
| I. the rest, 15 of them with no kept build matching | 23 | 2,578 | 1,096 | not priced |

A to E are 193 builds, 9,152 s of building and 7,976 s of waiting: 68% of the 25,021 s. That is a ceiling, not a forecast.

- B holds 6 of the 7 unexplained builds (456 s building), which its fix may not take.
- C saves compile time, not much wall time, if the tree only waits: the shared build was ready 1 to 585 s after the own build
  began, 2,074 s summed over the 11, against the 2,122 s they cost.
- D and E trade against 451 T41, which has a verdict come from the code it judges. Each needs that decided first.
- A's rule agrees with cargo's own: neither `.d` file names a test file or a `CLAUDE.md`, and `l7r-rust.d` names no file of
  `rust/guard/src` (read in b1's target directory).
- Freed slots would shorten other waits too, which is not counted.

## Two cases seen live

This task's own `make tiers`, its first gate call in b6 on 2026-12-18, had printed nothing when the harness stopped it at its
10-minute background limit. At about 4 minutes its launcher was running with no compiler of its own yet.

Its `make decide` later took about 6 minutes, with no tool source edited in the tree: the launcher waited over 180 s for a slot,
then its link failed on stale incremental state (451 T142's rebuild mended it). That is a stale target directory making a build
longer. This reading does not look for such rebuilds inside the 251, whose lines do not name them.

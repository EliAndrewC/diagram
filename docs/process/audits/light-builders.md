---
kind: adopted
title: builders set aside for work that compiles nothing
for: a docs task or a process-decision conversion gets a builder without waiting for a Rust builder's tree - a second set of pool trees, `light<N>`, with no build cache and a count of its own (the setting builders-light), which neither the Rust count nor the memory sampler's step bounds (497 T07); two of them since 497 T09, which keeps a light tree from building anything
measured: 2026-12-19
measurement: BEFORE, one builder count of 6 for every kind of task - a builder's own process held 65 to 88 MB (six read, PSS, 2026-12-19 17:49Z) while the container stood at 5.7 GiB of its 10 GiB in anonymous memory and the load at 53 to 76 on 22 cores; of 542 task ids named by develop's commits in seven days, 386 changed Rust code and about 122 only documents, comments or scripts (read from the commits' files, filings not told apart, so a ceiling). AFTER - not measured, owed now that 497 T09 has turned the count on - light tasks a day, their wait for a tree, hand-in conflicts, and the wait of Rust builds with them running
command: make builder-trees (the light trees and their holders); make lane (`6 + 2doc / 6 builders`, the word `active` dropped by 499 T44); grep light <git common dir>/builder-pool.log; make rust-test CRATE=rust/gate/crates/task ONLY=light
falsifier: Rust builds wait longer with the light builders at work than before them, or the light trees stand idle most of the day
threshold: the median wait for a build slot over a week up by a tenth, or the light trees held under half of the hours the runner is up; both GUESSES
cost: 65 to 88 MB of memory a light builder at work and one worktree each, no build cache; a light count above 0 adds one read of `staging`'s tasks for each feature the walk of the ranked work names
last-audited: never
cadence-days: 30
covers: LIGHT
covers: make _doc-checks
---

The GM, 2026-12-19, `specs/497-lane-builder-followups-6/request.md`, "builders set aside that cannot compile": "if we had a couple of
builders set aside that were for that category of task, then that would allow us to have higher throughput on tasks, because we are
mostly right now, today, limiting our builders because of concerns about RAM and CPU that are almost entirely concerns driven by our
Rust tooling". The same day, of the status line: "can we represent it in the status line as e.g. `6 + 2doc / 6`?"

Which tasks: the kind tag `docs`, or `[procedure: process-decision-conversion]`, read by one function
(`rust/guard/shared/queue/src/builder_queue/light.rs`) that the walk, the handout and the take all ask; never the prose. A light
task's repair, a bundle of light tasks and a close-out's round of one are light too; an owed repair and a close-out's round pass the light
count as they pass the Rust one. Two to begin with is a GUESS.

Each set is briefed from its own ranking (497 T72): `make builder-brief` holds a light task to the first light work the scheduling policy
ranks and a Rust task to the first Rust work, as the walk asks the two sets apart. On 2026-12-20 from 08:13Z to 08:59Z, the Rust trees
full and light1 free, the runner's brief of 495 T55 was refused about once a minute for a Rust task ranked above it.

Weighed and not built: raising the one count, since a seventh place could go to a Rust task as well as a light one; and letting the
sampler step the light count too, since every reading that steps the Rust count is caused by builds, and a light builder runs none.

What a light tree cannot do (497 T09). Its hand-in takes documents and files whose every changed line is a comment, by the rule
`make builder-checks` has for such a change, and the records its own stop point writes: the claims triage's and a feature's plan review's
(497 T73; 495 T55 was turned back on four of them). Anything else is refused: the work is kept at `refs/l7r/keep/<feature>-<tasks>-light`, a
`light-back` line goes to the pool's log, the tree is freed, and the task's next handout is a Rust tree that starts with that work. A
process-decision conversion is never turned back: its refusal says to take the code out, file it and hand in the conversion. Nothing
compiles there, in three layers: the guard refuses cargo, rustc and the make targets that build
(`rust/guard/builders/src/guards/builder_confine_hooks/light.rs`, its list held to the Makefile by a test), `l7r-gate rust`'s compiling
steps refuse, and the tool wrappers run a kept shared build, waiting for one where none is.

What a light tree checks before its hand-in (500 T35, 2026-12-23): `make doc-checks`, every line of `make quick` but its engine build. The
lines the two share are the target `_doc-checks`, which `_quick` runs too, so the gate gained no work by it. From 2026-12-24T00:33Z to
18:14Z `make doc-checks` ran 84 times, 26 of them green, a median 34 s and 61 s at the 90th percentile, 52 minutes in all, read from the
`doc-checks` Phase lines of the event logs (`<git common dir>/l7r-events/*.jsonl`).

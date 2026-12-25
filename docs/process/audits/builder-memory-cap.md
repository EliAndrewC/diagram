---
kind: adopted
title: a builder is warned when its tree takes more memory than one builder may
for: the setting builder-mem-gib (3 GiB, 0 for none) of make tiers (501 T24) - the memory sampler (rust/gate/crates/measure_sampler/src/measure/sampler/over.rs), which sums each held tree every sample, writes a warning when a tree passes it, and builder-memory-hooks prints it once at the end of the builder's next Bash call; nothing is stopped
measured: 2026-12-24
measurement: each held tree's tree_pss over three days of samples, 668 tasks (docs/process/BUILDER_MEMORY_WARNED/measurements/2026-12-24/501-t24-builder-memory/results.md, read.py, out.txt) - a task's peak 0.22 GiB at p10, 0.43 at the median, 1.43 at p90, 3.24 at p99, 4.6 the highest; over the last 38 hours, 509 tasks, 1.82 at p99 and 2.53 the highest
first-audit: a week after it reaches develop
command: grep "of builder-mem-gib" /diagram/.git/l7r-events/samples/sampler.log; make guard-log GUARD=builder-memory
falsifier: most of a week's warnings at a compile, which needs nothing done (the cap too low), or a memguard kill of a builder's own script whose tree had stood past 2 GiB unwarned (the cap too high)
threshold: more than 10 warnings in a week with fewer than 1 in 5 a runaway, or one such kill (GUESS)
cost: one small file read a builder's Bash call, and one a crossing written
last-audited: never
cadence-days: 30
covers: builder-mem-gib
covers: CAP_GIB
covers: CAP_GIB_UNREAD
covers: rust/guard/builders/src/guards/builder_memory_hooks.rs
---

The GM asked for it on 2026-12-21, after a builder's capture of a program's output reached 4.7 GB and memguard killed it (RN-226): the
figures first, then the cap from them. His guess was "certainly not more than three".

<!-- PROCESS: BUILDER_MEMORY_WARNED.cap_is_a_setting -->
**Why 3 GiB.** Of the 8 tasks past it in three days, 7 were wide compiles, back under it within 6 samples. The eighth was one script
holding 3.37 GiB by itself, which is what the warning is for. Fewer compilers have run at once since, and over the last 38 hours nobody
passed it. At 2 GiB, 38 tasks would have been warned, nearly all of them compiling.

<!-- PROCESS: BUILDER_MEMORY_WARNED.warned_at_next_call -->
**Why a warning and no kill.** Most of what passes the cap is the checks' own work. The builder is told what is largest and can tell a
compile from a script of its own.

<!-- PROCESS: BUILDER_MEMORY_WARNED.tree_sum_judged -->
**What it misses.** A call that runs away in the foreground is told of as it ends. A process started outside the tree is in no tree's sum, and
a peak between two samples is not seen.

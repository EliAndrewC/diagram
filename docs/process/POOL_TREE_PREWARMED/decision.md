# POOL_TREE_PREWARMED: a pool tree's moved crates were built while its builder read

## The decision

Retired 2026-12-23: no builder's tree is compiled ahead of its builder. The GM, on the coverage builds a fix-up's handout asked, the
last part weighed: "We should definitely remove that"; an idle folder not compiling ahead was fine with them too (519 T77).

Until then a pool tree handed out, and one released while it stood idle, was pre-warmed: `l7r-gate rust prewarm`, started detached by
`make builder-tree`, built the test builds and lint passes of the crates that had moved since the tree's cache was last warm, and on
a fix-up's handout their coverage builds, so that the builder's first run of the checks would find them fresh (451 T316).

It almost never did. The builder's first run ended it, and it started a crate only while a build slot was spare, so on a busy day it
built next to nothing.

## Its record

The figures, what was tried and what would reopen it stand in `docs/process/audits/builder-prewarm.md`; the rules it ran by stand in
this file's and the code's history before 519 T77. A link that a killed build leaves broken is still healed, by
`COMPILER_RUNS_SUPERVISED.heal_lock_bounded`'s rule.

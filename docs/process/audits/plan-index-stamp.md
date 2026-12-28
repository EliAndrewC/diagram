---
kind: adopted
title: the plan index outlives a change of the lock that no digest reads
for: a plan command reads one old version of the plan, not every one, after an unrelated crate is added to the workspace (standalone S1868)
measured: 2026-12-26
first-audit: how often the index is made whole again, by the stamps of the tools builds kept, and the versions one plan command reads
measurement: one walk over the standalone plan's 640 versions, with and without its index by turns, five warm and six cold on one test build at a load near 40 - 640 versions read and 2.0 to 3.4 s of processor without, 1 read and 0.05 to 0.08 s with. The 29 tools builds still kept from 2026-12-25 and 26 carried 5 stamps in turn, so 4 changes; without the lock, 1
command: git log --since=<day> -- rust/Cargo.lock beside the same for the other files of SOURCES (rust/gate/crates/plan/src/plan/sections/digests.rs), and ls of plan-index in the git common directory: the stamps in the file names of one plan
falsifier: an index made whole again with no change to the code that computes a digest, or an answer from an index another digest code wrote
threshold: more than 3 files of one plan in 3 days (a GUESS), or one such answer
cost: a second file of an index, under 1 MB for the largest plan, for 3 days after the digest code changes
last-audited: never
cadence-days: 30
covers: UNUSED
---

The index of a plan's versions names the digest code that wrote it by a stamp, and a file with another stamp is read as nothing. The stamp
hashed the whole of `rust/Cargo.lock`, which 73 commits changed from 2026-12-16 to 26, against 4 for the other files it hashes. Now only the
lock's entries for `fancy_regex` and what it is built of are hashed (since S2217 from a file of their own, `digests/pinned.txt`, which a test holds to the lock), and each stamp has a file of its own (`own`), so that builds
which do digest differently no longer write over each other's.

Not known: how many calls paid for it. No log names the build a call ran. A count by the commit each builder's tree stood at was made and
thrown out, since a plan command runs a kept build and not its tree's code.

Not taken: the lock left out of the stamp whole. A new version of the regex engine could then digest otherwise, with the one version read at
each load to notice it.
Not taken: one file holding several stamps' digests. Each reader would decode what it cannot use.

A builder read for a median of 4.6 to 5.7 minutes before its first edit (measured 2026-11-26) while its tree compiled nothing, and its
first run then compiled what other builders had landed. Building that meanwhile looked free. It worked on a quiet machine and seldom on a
busy one: it ran only on spare room, and the builder's first run ended it. It is gone because what it did build took memory and
compilers from builders at work, and almost no first build was found warm.

`moved_crates_built` went by the crates whose build read a moved file, not by those with no kept result: a builder's tree keeps results
only for the crates it tested, so that count would have built the whole workspace at every handout. The lint passes were there because
a lint compiles units of its own, which the test builds do not warm. A release started one too because one started at the handout was
ended by the builder within a crate or so. A tree with an empty cache started none; no source says why.

`coverage_for_fixup` stopped at fix-ups because theirs was the first run known to be a coverage run, compiling dozens of crates cold.
It went on past a test or lint run because coverage builds have a directory of their own, which such a run neither builds nor waits on.

`spare_slot_only` asked for a second free slot because nobody waited on this compile: in the slots' queue it would have held a place a
real run wanted. With one slot on the machine it therefore built nothing. It looked again every half second (a GUESS, the slot's own
interval).

`build_never_cut` came from a broken link. A test build killed while its compiler is past the front end can leave the crate's last
finished incremental session written into, and later links of that crate fail. Of 54 builds cut, 29 then failed to link; of 20 left to
finish, none did (measured 2026-11-26). The cost accepted was a wait for the rest of one crate: 2.0 s at the median, 82.7 s at the longest.
The slot was held to the build's end so that no compile ran beside the slots' count when memory was shortest. The critical path was
excepted because every builder waits on a promotion, while a broken link costs one builder a rebuild. The ceiling, 900 s, was a GUESS:
the build slot's own, well past the builder's reading.

`hung_build_killed` stands beside it because one cargo sat 5 h 36 min in one crate, holding a build slot and the tree's lock. Its 900 s
was a GUESS, eleven times the longest crate measured. A build whose own pre-warm had gone was killed past the same bound by the next one.

`fails_nothing` holds because nobody waited on it: a crate that does not build is the builder's own run's to report.

`warm_when_green` was drawn at every build asked because a run cut short would otherwise have left crates unbuilt that the next no
longer counted as moved. Each green build was kept by itself because, cut short every time, a tree's count never moved on. The coverage
builds counted from a commit of their own, since a test build says nothing of them.

What outlives it: a link that a killed build breaks is still healed, as `COMPILER_RUNS_SUPERVISED.heal_lock_bounded` says
(`docs/process/COMPILER_RUNS_SUPERVISED/`). A tree's `prewarm-base` file is no trace of these rules left by mistake: it names the commit
of the tree's last handout, which the pool still reads.

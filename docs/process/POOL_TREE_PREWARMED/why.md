A builder read for a median of 4.6 to 5.7 minutes before its first edit (measured 2026-11-26) while its tree compiled nothing, and its
first run then compiled what other builders had landed. Building that meanwhile looked free. It worked on a quiet machine and seldom on a
busy one: it ran only on spare room, and the builder's first run ended it. It is gone because what it did build took memory and
compilers from builders at work, and almost no first build was found warm.

`moved_crates_built` went by the crates whose build read a moved file. The lint passes were there because a lint compiles units of its own,
which the test builds do not warm. A release started one too because one started at the handout was ended by the builder within a crate or
so. At the retirement no reading of memory held one back: what bounded its compiles was the machine's one pool of compiler tokens, which
every build shared. The pool held eight by default (a GUESS: a line fitted to measured builds puts eight compilers at 5.7 GiB, under the
memory guard's kill at about 9.3). A tree with an empty cache started none; no source says
why. The one use of `KARO_PREWARM=0` on record is of 2026-11-26: pool handouts carried it from the finding that a cut build broke a link
until `build_never_cut` landed. No source records a case for `KARO_PREWARM_LINT=0`: it was a knob on a GUESS, that the lint's seconds were
seconds nobody waited on.

`coverage_for_fixup` stopped at fix-ups because theirs was the first run known to be a coverage run, compiling dozens of crates cold.
It went on past a test or lint run because coverage builds have a directory of their own, which such a run neither builds nor waits on.

`spare_slot_only` asked for a second free slot because nobody waited on this compile. With one slot on the machine it therefore built
nothing. At the retirement the two free slots were still asked for, and compiler tokens beside them: one free at once for the crate, so
that no compile ran past the pool's count, and by default a second, since builds then waited for a token and not for a slot, and the last
one a long build may start on was left to it. It looked again every half second (a GUESS, the slot's own interval).

`build_never_cut` came from a broken link. A test build killed while its compiler is past the front end can leave the crate's last finished
incremental session written into, and later links of that crate fail. Of 54 builds cut, 29 then failed to link; of 20 left to finish, none
did (measured 2026-11-26). The cost accepted was a wait for the rest of one crate: 2.0 s at the median, 82.7 s at the longest. The slot was
held to the build's end so that no compile ran beside the slots' count when memory was shortest. With no spare slot it waited and did not
end, since ending would have left every later crate cold whenever two trees compiled for a moment. A moved HEAD ended it because a handout
moves HEAD, which shows that a builder has come. The critical path was excepted because every builder waits on a promotion, while a broken
link costs one builder a rebuild. The ceiling, 900 s, was a GUESS: the build slot's own, well past the builder's reading.

`hung_build_killed` stands beside it because one cargo sat 5 h 36 min in one crate, holding a build slot and the tree's lock. Its 900 s
was a GUESS, eleven times the longest crate measured. A build whose own pre-warm had gone was killed past the same bound by the next one.

`fails_nothing` holds because nobody waited on it: a crate that does not build is the builder's own run's to report. Its time was booked to
no task so that a build made ahead, running while a builder's own command ran, was not counted as that command's compile. Why only one ran
at a time in a tree is unexplained: the sources state the rule and its lock file, `prewarm.lock`, and give no reason.

`warm_when_green` was drawn at every build asked because a run cut short would otherwise have left crates unbuilt that the next no
longer counted as moved. Each green build was kept by itself because, cut short every time, a tree's count never moved on. The coverage
builds counted from a commit of their own, since a test build says nothing of them.

What outlives it: a link that a killed build breaks is still healed, as `COMPILER_RUNS_SUPERVISED.heal_lock_bounded` says
(`docs/process/COMPILER_RUNS_SUPERVISED/`). A tree's `prewarm-base` file is no trace of these rules left by mistake: it names the commit
of the tree's last handout, which the pool still reads.

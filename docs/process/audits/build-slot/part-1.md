# build-slot - part 1 of 6

Part 1 of [build-slot.md](../build-slot.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## The small lane (451 T347)

A builder's test build of one crate waited its turn behind coverage builds: four runs of `rust/gate/crates/reviews` after a body
edit waited 57.3, 18.2, 2.5 and 34.9 s for a wide slot for compiles of 2.3 to 4.0 s. Measured 2026-11-26
(`docs/process/COMPILER_PLACES_SHARED/measurements/2026-11-26/small-build-memory/results.md`): a test build that compiles ONE crate alone, its dependencies
fresh, is 0.19-0.64 GiB anonymous after a body edit and 1.42 GiB at the most (every source of `rust/mode_a`), two rustc at
once; a wide slot's own kind of build is 2.0 GiB a tree at three at once and a dozen rustc.

**A lane one wide, not a skip** (two wide since 489 T57: [part-3.md](part-3.md); below, the first width's reasons)**.** A build told to be of that class (below) takes one of `L7R_BUILD_SLOTS_SMALL` places - files
`small-<i>` beside the `slot-<i>` - and never a wide slot, so it waits only behind another of its kind. The width was 1, a GUESS
knob (`SMALL_DEFAULT`): the budget is 1.4 GiB of sessions and two wide builds at 2.0 against a 7 GiB margin (itself a GUESS
knob, `L7R_MEM_MARGIN_GIB`), which leaves 1.6 - one build at the class's ceiling, not two (2.8). A lane also bounds a WRONG
telling, as no slot at all would not: at the worst three large builds at once, 3 x 2.0 + 1.4 = 7.4 GiB of the container's 10.
`L7R_BUILD_SLOTS_SMALL=0` is no lane (such a build takes a wide slot, as before the lane); with no wide slots
(`L7R_BUILD_SLOTS=0`, a run under a holder) there is no lane either.

**The telling** (`rust/gate/crates/rustc/src/rustc/kept/alone.rs`), asked once a crate a run beside the binary key's build:
a KEY - the content ids of every file of the crates it builds from by path and of the files those compile in, the workspace's
manifests, lockfile and `.cargo/config.toml`, the compiler, the build's words and the `RUSTFLAGS` and
`CARGO_ENCODED_RUSTFLAGS` it inherits; not its own sources - kept in the target directory the build writes
(`<target>/l7r-alone/units/`), one a dependency and one a line of a manifest's dependency sections (497 T46), TOGETHER WITH the times: every such file older than the key's file, whose time is the
start of the build that kept it. Content alone is not enough: cargo judges a path crate by its files' times (a dependency's
file put back by `git checkout` at its committed content recompiled it, the record's run `w`). The same answer stands at both
slotted calls of a test run: the binary key's build (`kept.rs`) and a red build's second asking (`stepped`, through
`stale.rs`); a heal's second build is a wide one. A build told alone that fails leaves its key (no dependency moved), so the
run after a red build is told alone again; a wide build keeps its key only where it passes. Not told, so wide: the first build
in a target directory, a fresh run (`FRESH=1`), a run outside a repository, `test-no-counters`, the pre-warm's builds, the
doctests' `cargo test --doc`, `make test-times`.

**An outside crate any build of the family compiled (497 T46, adopted 2026-12-20).** A crate's own key alone said its outside crates
were built: 880 of 939 one-crate builds told wide in 8.65 h had every dependency's key standing. Now each line of a manifest's
dependency sections has a key any build of the family keeps, and a crate's own build keeps its library's. Replayed, 907 of the 939 are
told short, and 21 larger builds wrongly so (`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-20/497-t46-wide-telling/results.md`). Reopened where
over 5% (a GUESS) of the builds told alone compile more than one crate.

**What is counted.** `slot-tell`: one `Phase` line a telling, its span the telling's cost, its code 0 where the build was told
alone, 1 where not and 2 where nothing is left to compile. A line of code 1, and a `tool-build` line told wide, says why in its `wide`
field (497 T46): which key did not stand and how, or the source newer than the last build. `slot-small`: one line a build that took the lane, its span its wait for the lane, its code 1 where it
ran without (no `flock`, the ceiling). A wait in the lane is a `slot-wait` line like a wide wait - so `make task-time` books it
as `waiting on a build slot` - and is told from one by the `slot-small` line of the same span and tree that follows it. The
readers book `slot-tell` and `slot-small` to no category.

**Measured in the built tool, 2026-11-26** (pool tree `diagram-backlog-t269`, a scratch slot directory through
`L7R_BUILD_SLOT_DIR` so no other tree's builds were held; both wide slots held by `flock <slot file> sleep 60`, nothing
compiling; a body edit of `rust/gate/crates/review_ledger/src/reviews/census.rs`, then `make rust-test
CRATE=rust/gate/crates/reviews`): with the lane off (the tool before the change, twice, and `L7R_BUILD_SLOTS_SMALL=0` after it) the build waited 59.98, 59.97
and 60.00 s for a wide slot and the run took 63.9, 64.5 and 63.9 s; with the lane, three runs waited on no wide slot and 1 to 2
ms for the lane and took 3.99, 7.13 and 3.88 s. The telling cost 4 to 7 ms a crate (sixteen tellings; `reviews` builds from
three crates, about 220 key lines). One negative on the real graph: a body edit of `rust/gate/crates/core/src/difflib.rs` was NOT
told alone (`slot-tell` code 1) and waited 56.4 s for a wide slot; the file put back by `git checkout` (its time moved, its
content as committed) was not told alone either, and the run after that wide build was. The record:
`docs/process/COMPILER_PLACES_SHARED/measurements/2026-11-26/small-build-memory/lane-results.md`.

**Falsifier** (any one reopens the lane or its telling): an OOM kill, or a sample of anonymous memory over the 7 GiB margin,
with a `slot-small` build running (`make sampler-report` over the window of the `slot-small` lines); a `slot-small` build seen
with more than two rustc at once, or a lint pass with more `clippy-driver` than its crate has targets - its library, its
tests, a binary: three at the most in this workspace, counted 2026-11-27 (a wrong telling); lane waits (`slot-small` spans) summing past the wide waits the lane saved
in a `make task-time` window (the lane too narrow: the width's own condition is part 2's, 489 T57).

**The lint in the lane (451 T355, `rust/gate/crates/rustc/src/rustc/lint.rs`).** Until 2026-11-27 every clippy pass took a wide
slot whatever it compiled. Measured that day (`docs/process/COMPILER_PLACES_SHARED/measurements/2026-11-27/lint-memory/results.md`, T347's sampler with
`clippy-driver` counted and each pass read from the live `cargo clippy`'s words): a pass that compiles one crate alone is 0.08
to 0.37 GiB anonymous after a body edit (1 to 8 s) and 0.66 GiB at the most (every source of `rust/mode_a`, 17 s), one to three
`clippy-driver` at once - the library, then its tests and its binary - and no link: under the test build's class at every
point, so it takes the SAME lane under the same budget, in a test build's place and never beside one (the lane was one wide).
The telling is the test build's kind and not the test build's own: after a dependency's body edit and a green test build, whose
key then stood, the lint compiled the dependency again (clippy's check units have their own fingerprints), and the `--lib` pass
compiled the dependencies again straight after the `--all-targets` pass had. So EACH PASS keeps a key of its own, named by its
words (`<crate>-lint--all-targets`, `...--all-targets--all-features`, `...--lib`) and holding them with `-D warnings`, and is
told alone only by what that pass last built; a pass told alone leaves its key, red or green, and a wide pass keeps its key
only where it passes. A fresh run's lint is told like any other (cargo's fingerprints know nothing of `FRESH=1`); outside a
repository nothing is told. Its `slot-tell` and `slot-small` lines are the test build's steps, told from them by the span they
lie in: the crate's `lint` line, where a test build's lie in its `build` line. In the built tool, both wide slots held for 60 s,
`make builder-checks CRATE=rust/gate/crates/reviews` after a body edit: the lint waited 55.5 and 49.9 s before (the runs 65.8
and 63.9 s) and 1 to 2 ms for the lane after, three runs (8.9, 7.7 and 7.9 s); a telling costs 5 to 10 ms a pass; a body edit
of `core` with one of `reviews` was told wide at both passes, wide again once the file was put back, and alone on the run after.
Still told wide: the first lint of a crate in a target directory - so a builder's first after a handout, since the pre-warm runs no
lint (451 T367) - and the lint after a dependency's edit, a put-back or a red wide pass; since 461 T258 those take the lane too
(below).

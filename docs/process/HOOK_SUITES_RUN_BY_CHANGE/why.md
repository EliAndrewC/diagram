The suites run a guard as a session would, in scratch repositories, so they are slow, and most changes touch no guard. Running them all
each time made them the longest phase of the gate. Skipping too much is the worse mistake, though: a suite wrongly run costs seconds,
and a suite wrongly skipped reports green on a guard the change broke. Each rule below takes the first cost to avoid the second.

**Which suites there are.** `suite_on_no_roster_refused` is there because a suite that nothing runs can stay red with nothing to say
so. The roster is worked out from the scripts of `scripts/hooks/`, the
links in `tests/hooks/` and the names in the `hooks-test` recipe, so a guard outside all three would be missed there. The guard crate's
own test covers that: each guard the binary holds needs its link and its suite. A roster name that is no file still runs the suite of that
name. The other suites run all the same when one is refused. What to do: link the guard to `guard-shim.sh` under the suite's name, add the
name to the recipe, or remove the suite. `SUITE=<guard>` runs one guard's suite and does not ask.

**A name nobody reads.** `unread_variable_refused` is there because make passes over a variable no recipe reads, so a wrong name for
`SUITE=` runs every suite. What to do: use the name the refusal gives.

**What a suite depends on.** `affected_alone` compares a digest of the suite's inputs with those it went green at. A suite with no
digest runs, and so does one whose rendered messages were not kept. Those are the messages its guards printed in its last green run,
kept by digest in `<git common dir>/hooks-test/rendered/`. The full run holds every suite's messages to their word budget and their
review (`GUARD_MESSAGE_TERSE.budget_by_kind`), and it reads a skipped suite's from there. `HOOKS_ALL=1` is for a run that must stand on
no earlier green, such as a timing of every suite; `SUITE=<guard>` is for one guard being worked on, and runs its suite even where
nothing moved.

`affected_alone` has one exception, a lane's fix-up attempt, whose keep is `CHECKS_RERUN_ONLY_WHAT_CHANGED`'s. What the fix-up's files
reach is found by `deps --own`. A full run can so stamp the hooks area with suites unrun on the fixed code. No green is kept for that
code, and `HOOKS_ALL=1` never skips this way.

`derived_from_code` follows helpers through helpers, since a guard that names only the log library depends on all that the library
calls. The helpers are found on disk, so a new one is known as soon as it is there.
Comments and docstrings are left out because nearly every guard names the shared files in its prose, which would tie every suite to
every helper. A Python import counts by its bare name, since it never writes the extension. It has no escape: a dependency it misses is
mended in the derivation, and until then `HOOKS_ALL=1` runs the suite.

The code falls short of `derived_from_code` here, a fault that is filed: a comment naming the guard's or the gate's binary counts, a
binary driven only through a helper is missed, and so is a script directly in `scripts/` or `scripts/hooks/`, or a `*-gate.sh`, that a
suite's code names. Until it is mended, `HOOKS_ALL=1` runs such a suite.

`derived_from_code` stops at the shell and Python files of `scripts/` and `tests/hooks/`, the `.txt` files of `scripts/`, the `Makefile`,
and the files a
suite reads from the real tree by a path from its own directory (`$HERE/../../<path>`). The `Makefile` is in because a suite that drives
its targets would otherwise stay unrun after an edit of it alone, and the `$HERE` form because every suite sets `HERE` to
`tests/hooks/`, so the pattern is exact. Why the rest of the boundary stands where it does is unexplained. A file outside it that a
suite reads by another form of path is not seen, and a change to it does not move the suite's digest. A suite that drives the Rust guard
is held to the whole of the guard's and the gate's sources, since the binary is built from all of them. So an edit of any guard's Rust
moves nearly every such suite, and no arrangement of files changes that.

`doubt_runs_it` is for what a reading of the code cannot show. `sync-with-main.sh`'s suite copies `scripts/` and the `Makefile` into the
repositories it builds and finds its scripts there as it runs. It is not held to the other suites, which it does not read. A suite that
reads the whole scripts directory is found by the pattern its code writes, not by its name, and is held to all that the derivation
indexes. There is no way to exempt a suite: one held too widely is narrowed by showing what it reads.

`read_when_green` narrows that. What a suite opened, listed or looked for is recorded as it runs, so a suite held to a whole directory
runs only where a file it read has changed. A suite that read the repository through git is not recorded, since the recorder does not
see what comes through git. Nor is one that read a file git ignores, since the record knows a file by the content id git's listing gives
it, and an ignored file has none, so a change to it would not show. Both keep the derived answer. A record made by an older recorder is
not believed, and the derived answer stands.

`derivation_tested` exists because a wrong derivation looks right: it prints a plausible list. Unit tests assert on
small trees that a helper reached only through another counts. `deps --check` asks the real tree, once a landing: every shared helper on
disk is known, the suite that copies `scripts/` is held to it, and no small suite is held to the whole tree. The most widely shared helper
must reach 75 in 100 of the suites on disk, and `guardlog.sh` 33 in 100. On 2026-12-26 they reached 74 and 37 of the 82 suites, and 3 and
2 with no helper followed, so each floor falls between (where in between is a GUESS). A red one is answered by mending the derivation, never
by lowering the check.

**Whose green counts.** The greens stand in the git directory that all trees share. `green_kept_by_content` keeps 6 a suite, since
trees of different content would otherwise replace each other's green: one for each tree thought to run suites at once (a GUESS; nothing
measured set it). Past 6 the oldest goes, and its content runs once more.
`HOOKS_STAMP_KEEP=<n>` changes the number.
A suite may wait minutes for its turn, so its content is taken again as it goes green, and no green is kept where that moved: the one it
was keyed at was never run. An edit put back before the suite ends, made during its run or while it was queued, is not seen.

**The correctness tier.** By their full inputs nearly every suite runs at each promotion, since nearly every promotion changes some
guard's Rust. `own_hook_at_tier` asks the narrower question of whether the hook itself changed: its script, its suite and fixtures, its
Rust module, a shared module that module reads directly, and the shell files its suite depends on. The Rust behind a
launcher script does not count as the launcher's own and is left to the crates' tests at that tier. A change to the harness that every
suite runs under selects them all. A guard that reaches a shared module only through another is left out, because counting those selects
nearly every guard. What the tier leaves out, the crates' own tests and the full `make hooks-test` of the promotion to `main` still
judge. The tier counts only its own greens for the suites it selects because a suite can pass in a builder's tree and fail in the
tier's, and the other tree's green would hide that. `HOOKS_NAMED` is for a suite that was red in the snapshot being searched: it runs
though its hook did not change, and on no earlier green, since a suite may read the state of the machine as well as the tree.

**Running them.** `suites_in_parallel` is what helps when a widely shared file changes and nearly every suite must run. Each suite works
in its own scratch directory. A suite that fails only beside others has a race, and a retry would hide it behind a green, so it is taken
out of the parallel run. That is done in the `Makefile`'s `hooks-test` recipe, which hands every suite to one `xargs -P` call and has no
list of suites to run alone: the change that takes a suite out adds its own run there, with the reason in a comment beside it. The 8
is a GUESS, taken over from the repository's limit for local test workers, which leaves processors to the other sessions on the machine:
8 suites at once were timed only against one at a time. A machine with fewer processors runs as many suites as it has processors.
`HOOKS_JOBS=<n>` changes it.

`long_suite_split` stops at a suite whose shards make no run shorter, since shards that save nothing only repeat their setup. The shards
are `test-<name>.<k>.sh`, with no whole `test-<name>.sh` beside them: that, or a shard no guard on the roster owns, fails the run, and
the message names the fix. The suite counts as green when every shard is. About 20 s is a GUESS that no measurement set, and each shard's
last seconds are in `<git common dir>/hooks-test/<guard>.<k>.s`.

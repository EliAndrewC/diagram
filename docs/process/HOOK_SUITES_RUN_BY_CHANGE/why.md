The suites run a guard as a session would, in scratch repositories, so they are slow, and most changes touch no guard. Running them all
each time made them the longest phase of the gate. Skipping too much is the worse mistake, though: a suite wrongly run costs seconds,
and a suite wrongly skipped reports green on a guard the change broke. Each rule below takes the first cost to avoid the second.

**What a suite depends on.** `affected_alone` compares a digest of the suite's inputs with those it went green at. A suite with no
digest, or whose rendered messages were not kept, runs. `HOOKS_ALL=1` is for a run that must stand on no earlier green, such as a timing
of every suite; `SUITE=<guard>` is for one guard being worked on, and runs its suite even where nothing moved.

`derived_from_code` follows helpers through helpers, since a guard that names only the log library depends on all that the library
calls. The helpers are found on disk: a list kept by hand does not know a new file, and a change to that file would run nothing.
Comments and docstrings are left out because nearly every guard names the shared files in its prose, which would tie every suite to
every helper. A Python import counts by its bare name, since it never writes the extension. It has no escape: a dependency it misses is
mended in the derivation, and until then `HOOKS_ALL=1` runs the suite.

It stops at the shell and Python files of `scripts/` and `tests/hooks/`, the `Makefile`, and the files a suite reads from the real tree
by a path from its own directory. A suite that drives the Rust guard is held to the whole of the guard's and the gate's sources, since the
binary is built from all of them. So an edit of any guard's Rust moves nearly every such suite, and no arrangement of files changes that.

`doubt_runs_it` is for what a reading of the code cannot show. `sync-with-main.sh`'s suite copies `scripts/` and the `Makefile` into the
repositories it builds and finds its scripts there as it runs. It is not held to the other suites, which it does not read. A suite that
reads the whole scripts directory is found by the pattern its code writes, not by its name, and is held to all that the derivation
indexes. There is no way to exempt a suite: one held too widely is narrowed by showing what it reads.

`read_when_green` narrows that. What a suite opened, listed or looked for is recorded as it runs, so a suite held to a whole
directory runs only where a file it read has changed. A suite that read the repository through git, or read a file git ignores, is not
recorded, since the recorder does not see what comes through git; it keeps the derived answer. A record made by an older recorder is not
believed, and the derived answer stands.

`derivation_tested` exists because a wrong derivation looks right: it prints a plausible list. The tests assert that a helper
reached only through another counts, that every shared helper on disk is known, and that the widely shared ones still reach nearly every
suite. A number there that falls is the warning, not a gain. The code falls short on the last: that test reads one guard and passes even
where none reaches the helper, a fault that is filed. A failing one is answered by mending the derivation, never by lowering the test.

**Whose green counts.** The greens stand in the git directory that all trees share. `green_kept_by_content` keeps 6 a suite, one for
each tree thought to run suites at once (a GUESS; nothing measured set it). Past 6 the oldest goes, and its content runs once more.
`HOOKS_STAMP_KEEP=<n>` changes the number.

**The correctness tier.** By their full inputs nearly every suite runs at each promotion, since nearly every promotion changes some
guard's Rust. `own_hook_at_tier` asks the narrower question of whether the hook itself changed: its script, its suite and fixtures, its
Rust module, a shared module that module reads directly, and the shell files its suite depends on. A change to the harness that every
suite runs under selects them all. A guard that reaches a shared module only through another is left out, because counting those selects
nearly every guard. What the tier leaves out, the crates' own tests and the full `make hooks-test` of the promotion to `main` still
judge. The tier counts only its own greens for the suites it selects because a suite can pass in a builder's tree and fail in the
tier's, and the other tree's green would hide that. `HOOKS_NAMED` is for a suite that was red in the snapshot being searched: it runs
though its hook did not change, and on no earlier green, since a suite may read the state of the machine as well as the tree.

**Running them.** `suites_in_parallel` is what helps when a widely shared file changes and nearly every suite must run. Each suite works
in its own scratch directory. A suite that fails only beside others has a race, and a retry would hide it behind a green, so it is taken
out of the parallel run with the reason written there. The 8 is the repository's usual limit for local work, and a machine with fewer
processors runs that many; past 8 the longest suites decide the time. `HOOKS_JOBS=<n>` changes it.

`long_suite_split` stops at a suite whose shards make no run shorter, since shards that save nothing only repeat their setup. The shards
are `test-<name>.<k>.sh`, with no whole `test-<name>.sh` beside them: that, or a shard no guard on the roster owns, fails the run, and
the message names the fix. The suite counts as green when every shard is. About 20 s is a GUESS that no measurement set, and each shard's
last seconds are in `<git common dir>/hooks-test/<guard>.<k>.s`.

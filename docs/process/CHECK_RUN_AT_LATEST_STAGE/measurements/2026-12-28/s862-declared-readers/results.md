# The tests of a crate a builder did not name that read a file it changed (S862, 2026-12-28)

The question: `make builder-checks` tests the crates `CRATE=` names. Should it test each other crate that declares it reads a file the work
moved, and if not each, which?

**What it would catch** (`recount.py`, the plan reviewer's, 2026-11-28 to 2026-12-28): of 338 repairs that name a change, 102 have a log that
names a red crate. In 45 the red test was in a crate the change did not touch and which declared, at that change, that it reads a file the
change moved: 31 in `rust/gate/crates/checks`, which declared the whole tree until b85462f60b (2026-12-24, 491 T30), and 14 in another crate. The first count (`count.py`) said
five: it knew two of the three forms a log names a red crate in, and read each crate's reads as they are declared today.

| the 14 | what was red |
|---|---|
| r735, r737, r750, r752 | a make file's target or command missing from a list, in the last three days: the table below |
| r626 (check-3146, 2026-12-18), r718 (check-3974, 2026-12-25) | the tests of the `make builder-checks` recipe itself, `crate_checks`; r626 filed S862 |
| r407, r639, r723 | the agent files behind their sources, which S1777 has the promotion runner write |
| r562, r680, r701 | an agent file's words, the launcher's library, the build's closure tables: once each |
| r647, r715 | tests of `last_run_hooks` that start programs and wait for them: read as chance |

The five of the first count:

| repair | change | the test, and what it found | from snapshot to the last event, changes in the batch |
|---|---|---|---|
| r735 | 529 T03 | `the_index_sends_each_target_to_its_own_file`: a new make target with no row in the index | 16.9 min, 41 |
| r737 | 529 T15 | the same test: a new target that two rows matched, its own and the row of `process-*` | 47.2 min, 34 |
| r750 | S1877 | `each_form_a_recipe_runs_is_on_one_side`: a new recipe form on neither list; S1852 was put out for it | 22.8 min, 18 |
| r752 | S2303 | the same test, the same fault | 21.0 and 26.9 min (check-4441, 4442), 27 and 55; another red stood in both |
| r723 | S1641 | the agent files behind their sources, S1777's: a document, not a make file | |

So two tests, both of the make files, made four in three days.

**What each choice costs.**

- Every crate that declares a moved read: 4,437 crate runs over 533 of 1,744 commits since 2026-12-23, 8.3 for each of the 533.
- So some 890 crate runs a day, those that declare the whole tree left out, for the 12 faults seen in 30 days: about
  2,200 runs for each. 139 of the 338 repairs have no log left; at the rate of those that do it would be some 20 faults, 1,300 runs for each.
- The tests of the recipe alone, `crate_checks`: 111 s for a run on 2026-12-28, `ONLY=` naming them. 10 commits moved
  `scripts/make/builder-checks.mk` in the two days since it was split off, so 9 minutes a day at one run each, for 2 faults in 30 days.
- Those on a test program that stands, nothing compiled: hardly any stands. By file times, 0 to 5 of 46 such crates in each of the 15 pool
  trees in use, 28 in all (`standing.py`).
- The two tests where they stood (`builds.py`, builders' builds that compiled something): `rust/gate` a median of 411.2 s (10 builds),
  `cohort` 13.0 s, 74.8 s at the 90th percentile (54 builds).
- Both in `core`, built once for each change of a make file: a median of 17.7 s and a mean of 99.8 s in `make builder-checks` (`core.py`, 143
  builds since 2026-12-18). 77 commits of tasks moved a file under `scripts/make/` in the two days since it was split off (the
  `builder-step-check` agent's count), about 38 a day: 11 to 64 minutes a day. 17 of the 77 added a target or a command. Refused.
- The same question asked of the added lines by a check that compiles nothing: `check feature-sets`, its like in the same run, took a median
  of 0.4 s and 1.0 s at the 90th percentile over 448 runs since 2026-12-26 (the event log's Phase lines). At 38 changes a day and 4 runs each (a GUESS), 1 to 3 minutes a day.

Of the five red runs only check-4435 and 4442 were red for this alone; `lane_base`, `lane` and `land_run` were red too in 4182, 4208 and 4441.

`count.py` reads the reads as the tree it is given declares them: the table is of `develop` before S862, whose `rust/gate` still declared
`scripts/make/`.

**The check as built, over past changes** (`past.py`, 2026-12-28): caught 4 of 4, stopped 0 of 87. Every commit on `develop` since 2026-12-23
that moved a file `scripts/make/*.mk`, 92, each put to the built check as its builder would have been; one is older than the index and has
nothing to be asked. It refuses the four of the table, 12ac1917aa, 24c8eba3ad, a5d3006171 and 2e10f856d3, each for its own fault, and none
of the other 87. The commits from before the forms were a list (2026-12-26) are judged against today's list of them, so a stop for a form
since renamed would show there; none did.
The four are the faults of these two lists. The check catches neither r626 nor r718, which are of the recipe's own behavior.

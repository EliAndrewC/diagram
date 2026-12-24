A session may run its gate, see it fail and push all the same: a red `make hooks-test`, joined to the push by a `;`, once reached main.
That no work lands on a red gate was already the rule, but the push never knew whether a gate had run.

## `stamped_on_green`

- The stamp is a hash of the files the gate covers, written to `gate-green-<area>` in the git directory that every tree shares. It
  proves that this gate went green on this content, and nothing about a gate the change also needed but nobody ran.
- `make done` that finds its content already verified runs no test. It then stamps the engine's area alone: a stamp of the page there would pass
  an asset edit that no run had seen.
- `make hooks-changed`, which leaves suites out, stamps the guards' area only where every suite is green or unchanged since it was, and
  the check of the guards' messages is green too. The stamp skips the full run later, so it may not stand for a suite left unrun.
- The code falls short for the page: `make page-check` runs no test since the page's Python tests were deleted, and stamps all the
  same. Its stamp says that somebody ran the command. A task is filed for it.
- It has no escape of its own.

## `unstamped_refused`

- Each area is judged alone, since each has its own gate: a green `make hooks-test` says nothing of the engine. A change to a guard's
  Rust falls in two areas and owes both gates.
- The engine's area is all Rust under `rust/`, the building types and the pool's drawings, manifests and notes. It holds every path that
  sends a push down the gated route. When the pool's files were missing from it, `make land` skipped `make done` and the push then
  refused.
- A question git cannot answer refuses the push. Outside a git checkout the check stands aside, since there is no push to judge.
- Its escape is `stamp_escape`'s.

## `ungated_owes_nothing`

- A stamp of everything would refuse a doc edit made after a green gate, and the first thing learned would be how to get round the check.
- A guard script, or the `Makefile`, owes `make hooks-test` and not `make done`, by the GM's ruling.
- `tests/` is out by his ruling too, at a stated cost: a test edited after the last green run can land without having run. It runs at the
  next gate. The hook suites, `tests/hooks/`, are in the guards' area. A Rust crate's own tests are Rust under `rust/`, so they count as
  code; no source weighs that boundary.
- It needs no escape, as it refuses nothing.

## `stamp_escape`

- It is read from the environment of the push, and its value is the reason: two words and eight characters, or the push stops and asks for
  one. It skips this check and `hash_tested_first`'s, and no other check of the push.
- The first case is a gate that was green on the content while the stamp differs, as when the same change landed by another route. The
  second is a fix so urgent that the GM let it bypass the gate, the full gate then running on main and its reds fixed there. The gated
  route has conditions of its own, whose escape is `EXPEDITE_OK` (`docs/process/EXPEDITE_BYPASSES_FULL_GATE/`).
- A gate that has not been run is no case for it: run the gate named.

## `comments_move_nothing`

- A comment cannot change what a gate finds, and while comments counted, writing down a reason cost a whole gate. For Rust, the hash reads
  the code's tokens.
- The page's assets are hashed by their bytes, as their words are what a reader sees. Files of other kinds are too: only Rust has a
  reader that tells code from comment.
- It has no escape. An edit of a comment in a shell script or in the `Makefile` owes `make hooks-test`.

## `hooks_test_skipped`

- The hook suites are nearly a project of their own, and map code is not expected to break them. Run beside the other checks they still
  took processor and memory: a median of 119 s a full gate over 12 gates.
- The hook paths are listed once, in `rust/gate/crates/tree/src/stamp.rs`: `scripts/`, `tests/hooks/`, the hook settings, the `Makefile`, and
  the Rust of the guard and of the gate. The gate is in because 135 of the 146 suite files ran it or a make target. A comment in Rust is
  no change here either.
- A red suite caused by a change outside those paths would be missed, and would reopen the list.
- To run the suites all the same, type `make hooks-test`. Which of them it then runs is `docs/process/HOOK_SUITES_RUN_BY_CHANGE/`'s.

## `one_hooks_stamp`

- The check that runs on the way to `develop` and the lane's batch gate stand in different trees. With each file named by its full path,
  three trees of one content had three stamps, and the second ran again what the first had passed.
- Only the guards' area is so. The others name the full path, so a stamp of theirs holds in the tree that made it. Sharing them would
  change landings beyond the case at hand, and nobody has weighed it since.
- It has no escape and refuses nothing.

## `green_keys_kept`

- All trees write the same stamp file. With one stamp in it, a tree's green gate wiped out another's, and the other gated again for
  nothing: `make hooks-test` ran again in 32 of 37 gates that followed another tree's.
- 6 is a GUESS, one for each tree that gates at once: the session's, its landing and review trees, and three of the pool's. Past it
  the oldest goes, and content whose stamp is gone owes its gate once more.

## `landing_runs_named`

- One command then lands a change, and a change that owes `make hooks-test` alone runs no full gate.
- If the check still refuses after those gates went green, nothing lands and the landing says so. A gate that goes red stops it too.

## `skip_key_never_owed`

- The stamp of the browser tests also covers research pages. If the push asked for it, an edit of a page would owe a browser run.
- Nothing reads that stamp now: the step it skipped went with the Python tests. It is still written, and a task is filed for it.

## `hash_tested_first`

- A hash that stopped moving would pass every push in silence. The test changes, deletes and re-comments sample files and sees that the
  hash moves or stays as it should. A failure stops the push and names the file to fix. `stamp_escape` skips it.

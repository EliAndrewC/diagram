A session may run its gate, see it fail and push all the same: a red `make hooks-test`, joined to the push by a `;`, once reached main.
That no work lands on a red gate was already the rule, but the push never knew whether a gate had run.

## `stamped_on_green`

- The stamp is a hash of the files the gate covers, written to `gate-green-<area>` in the git directory that every tree shares. It
  proves that this gate went green on this content, and nothing about a gate the change also needed but nobody ran.
- `make done` that finds its content already verified runs no test. It then stamps the engine's area alone: a stamp of the page there would pass
  an asset edit that no run had seen.
- `make hooks-changed`, which leaves suites out, stamps the guards' area only where every suite is green or unchanged since it was, and
  the check of the guards' messages is green too. The stamp skips the full run later, so here it may not stand for a suite left unrun.
- A suite may be kept across a fix-up: green in the lane's red attempt, not run again on the fixed code. The full `make hooks-test` then
  stamps the guards' area for its own attempt of the lane alone. That attempt's landing may push what it just gated. Every other run
  finds no stamp, so the next gate runs `make hooks-test`, and the kept suite with it. `make hooks-changed` writes no stamp in that case.
- `make done` does the same where its run was told to keep crate checks: its stamps and its record of a green gate
  (`verification-state.json`, which the next `make done` and a gated push read) name that attempt. The kept crates hold no green of
  the fixed code, so the next gate runs them and finds the rest green. A gate that finds such a green verified renews it as it stands.
- It asks what the run was told, not what was in the end kept. Where nothing was, the cost is one more gate, its crates all standing on
  their kept greens; a count that got lost would cost a crate's tests never run.
- `make page-check` runs the tests of the building-map crate, `rust/building_maps`: they alone read the page's assets. It takes the
  assets' key first, so an asset edited while they run gets no stamp. While the map work is off that crate is left out of every run, this
  one too: the run says so and stamps, as `make done` does. The push's own checks still read the pop-ups and the glossary then.
- `make hooks-test` runs for minutes, so it hashes the hook paths before it picks a suite and stamps them only where they hash the same at
  its end. The run stays green, since no suite failed, and says that it wrote no stamp. An edit put back before the suites end is not seen.
- It has no escape of its own.

## `too_fast_refused`

- `make` runs the `$(MAKE)` lines of a recipe even under `-n`, so a dry run of `make done` reaches the lines that record it green with no
  work done. Two did, in 3 s and 4 s, and each later gate found the tree verified and renewed the record.
- The flag alone would miss any other way to do nothing, so the time is asked too. 5 s stands between the two dry runs and the fastest
  green gate that reused results, 7 s among 822. It was a GUESS when set.
- 10% of the baseline (a GUESS) follows the gate as it slows or quickens, where one number would soon be wrong: its daily median had run
  from 21 s to 587 s in two weeks. Every `make done` now reuses what it can, so 5 s is the only floor it meets.
- A gate that finds its tree verified takes no time and rightly so: there the flag alone is asked. The engine's stamp is written just before
  that question, of content already verified.
- It shows that something ran, not that the right things did.

## `floor_tried_on_record`

- The floor hangs on a baseline that people move, and one set too low would let a dry run through in silence. The two known dry runs try
  it at each `make static`.
- Under 2% of the day's median, a run is taken for a dry run nobody has seen. The two known stood at 0.8% and 1.0%, and the next fastest
  of the 843 runs at 9.0%. It was a GUESS when set.
- It judges only runs that reused nothing, and none has been recorded since 2026-11-10: a new dry run is `too_fast_refused`'s to stop.
- A true run that it names joins the known ones in `rust/gate/crates/checks/src/checks/run_plausible/history.rs`.

## `unstamped_refused`

- No area is kept only for a gate to skip by. The browser tests' was, and it went on being written after its reader had gone, since no push
  would have missed it.
- Each area is judged alone, since each has its own gate: a green `make hooks-test` says nothing of the engine. A change to a guard's
  Rust falls in two areas and owes both gates.
- The engine's area is all Rust under `rust/`, with its Cargo files. It must hold every path that sends a push down the gated route, or
  `make land` would skip a gate that the push asks for.
- The code also asks `make done` for data: the building types, the pool's drawings, manifests and notes, and the frozen maps' manifests.
  The decision names engine code alone, and no ruling adds these. Until one is given, a push that changes them is refused all the same: run
  `make done`. A task is filed for the ruling.
- The page's area is every file under `map-data/interactive/assets/`: the script, the style sheet, the pop-ups' texts and the
  glossary. It owes `make page-check` and not `make done`, because only the page reads those files, and a change of style is no reason
  to run every test again. The Rust that writes the page is under `rust/`, so it is the engine's.
- The guards' area is the hook paths listed under `hooks_test_skipped`.
- A question git cannot answer refuses the push. Outside a git checkout the check stands aside, since there is no push to judge.
- Its escape is `stamp_escape`'s.

## `ungated_owes_nothing`

- No gate reads docs, specs or research, so no green run could vouch for them.
- A guard script, or the `Makefile`, owes `make hooks-test` and not `make done`, by the GM's ruling.
- `tests/` is out by his ruling too, at a stated cost: a test edited after the last green run can land without having run. It runs at the
  next gate. The hook suites, `tests/hooks/`, are in the guards' area. A Rust crate's own tests are Rust under `rust/`, so they count as
  code; no source weighs that boundary.
- It needs no escape, as it refuses nothing.

## `stamp_escape`

- It is read from the environment of the push, and its value is the reason: two words and eight characters, or the push stops and asks for
  one. That is the floor `docs/process/GUARD_ESCAPE_STATES_REASON/` sets for every guard's escape, a ruling, not measured. It skips
  this check and `hash_tested_first`'s, and no other check of the push.
- The first case is a gate that was green on the content while the stamp differs, as when the same change landed by another route. The
  second is a fix of the gate itself that would wait behind it, the full gate then running on main and its reds fixed there. The gated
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
- The hook paths are listed once, in `rust/gate/crates/tree/src/stamp.rs`: `scripts/`, `tests/hooks/`, the hook settings, the `Makefile`,
  the Rust and manifests of the guard and of the gate, the tables compiled into the gate, and the workspace's `Cargo.toml` and
  `Cargo.lock`. The project's own guards and the libraries they judge by are hook paths too, their folders read from
  `.settings/project/names.toml` (`guards`, `guard-libraries`), so that a guard moved out of the tools' folder stays held. The gate is in because 135 of the 146 suite files ran it or a make target. A comment in Rust is no change here either.
- A red suite caused by a change outside those paths would be missed, and would reopen the list.
- To run the suites all the same, type `make hooks-test`. Which of them it then runs is `docs/process/HOOK_SUITES_RUN_BY_CHANGE/`'s.

## `one_hooks_stamp`

- The check that runs on the way to `develop` and the lane's batch gate stand in different trees. With each file named by its full path,
  three trees of one content had three stamps, and the second ran again what the first had passed.
- Only the guards' area is so. The others name the full path, so a stamp of theirs holds in the tree that made it. The guards' suites
  drew the line: they were what the second tree ran again.
- It has no escape and refuses nothing.

## `green_keys_kept`

- All trees write the same stamp file. With one stamp in it, a tree's green gate wiped out another's, and the other gated again for
  nothing: `make hooks-test` ran again in 32 of 37 gates that followed another tree's.
- 6 is a GUESS, one for each tree that gates at once: the session's, its landing and review trees, and three of the pool's. Past it
  the oldest goes, and content whose stamp is gone owes its gate once more.
- It has no escape of its own. For content whose stamp was pushed out, run the gate again: that is what the code's own comment says of
  it, and no source offers `stamp_escape` for this case.

## `landing_runs_named`

- One command then lands a change, and a change that owes `make hooks-test` alone runs no full gate.
- A gate that goes red stops the landing. Fix it and run `make land` again.
- If the check still refuses after those gates went green, nothing lands, and the landing prints the areas still refused. In the lane,
  the runner stops with its batch open, for the session to answer in the lane's tree. No source gives a further step.
- It has no escape. `make land` asks the stamp before it pushes and does not read `GATE_STAMP_OK`; only `scripts/sync-with-main.sh
  done` does.

## `hash_tested_first`

- A hash that stopped moving would pass every push in silence. The test changes, deletes and re-comments sample files and sees that the
  hash moves or stays as it should. A failure stops the push and names the file to fix.
- A failed test of the hash is no case for the escape by itself: fix the file named. `stamp_escape` skips the test only because it skips
  the whole check, in its own two cases.

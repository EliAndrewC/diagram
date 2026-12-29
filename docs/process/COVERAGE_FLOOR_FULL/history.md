## 2026-12-22: the binaries' lines are owed too (500 T84)

- **Weighed**: `own_lines_own_tests` as the coverage step has it, a crate's library tests alone, against the decision, the whole suite with
  nothing deselected.
- **Taken**: the decision stands, no ruling having narrowed it; the step's leaving out a binary's lines and tests is a fault of the code,
  filed as 500 T90.
- **Rejected**: the rule brought to the code: a program's lines could stand untested on main with nobody having let them off.
- **Reopens**: 500 T90 finds a binary whose lines no test of its crate can run.

## Where the code and the text disagreed at the close-out (500 T61, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `9. The verification and iteration rules, as ruled` in `part-3.md` (500 T72): lines 76-78 tell as current a Python floor and an exempt record that lists engine files. `docs_mechanism.rs` (500 T72): `prescribed` refuses with "the floor is `coverage report --fail-under=100` in the Makefile: describe that". `exempt_claims` in `docs_mechanism.rs` (500 T72): line 138 reads only `.py` files under `l7r`. `How the Rust code is written` in `rust-code.md` (500 T86): lines 45-46 allow an unreachable boundary call an exclusion from the count. `coverage.rs` (500 T88): `judged` drops any sentence holding a negation word anywhere, even one that does not negate the ask.
- **Taken**: for 500 T86 and 500 T88 the text stands and the code is to follow; 500 T72 retires the Python relics, and `exempt_record` leaves the card with them.
- **Rejected**: the text brought to the code: it would accept what the faults do: a session reading it looks for a floor and exemptions that are not there and is not told of the Rust one; an author it refuses is told to write a false description of the floor, and a document describing the retired Python floor as current passes; a Rust module whose comment claims it owes no coverage is never caught by this check, though the cover step still asks its lines; an author following the document marks production code out of the coverage build, and no check refuses that form; a wrong write passes: a note saying "Run coverage before you hand in, do not skip it" reaches the builder with no `COVERAGE_ASK_OK`.
- **Reopens**: code in a language other than Rust brought under the floor (500 T72); builders' notes that only decline a coverage
  run refused because the negation stands away from the ask (500 T88); for 500 T86, as the entry of 2026-08-31 says.

## Code no test can reach: left inside, or lifted out (2026-08-28, 503 T43)

- **Weighed**: a function inside another left there and tested through a long setup, against moving it out to where a test can call it.
- **Taken**: `nothing_marked_out`, its second half. The GM's words: `specs/503-top-level-tidy/rulings-2026-08-28.md`.
- **Rejected**: left inside - its test needs "a lot of very complicated setup", in his words.
- **Reopens**: a function lifted out for its test that other code then came to depend on, to its harm.

## 2026-12-23: two checks that serve the floor are named here (500 T75)

- **Weighed**: the format's naming of an unrun message and the test of the documents as rules of this decision; as another's.
- **Taken**: this one's (`unrun_message_named`, `documents_tell_floor`): each exists only because the floor does. What the test's
  refusal says of the Makefile is a fault of the code, 500 T72's.
- **Rejected**: another decision's - none is about what the coverage run counts or what the documents say of it.
- **Reopens**: 500 T72 leaves the test nothing to read for.

## 2026-12-23: a check refuses shipped code marked out of the coverage build (500 T69)

- **Weighed**: the form left to the author and the review; a check of its text; a check that works out which builds the code is in.
- **Taken**: the last (`nothing_marked_out`), a step of `make static`: refused where the code ships and the coverage build lacks it.
- **Rejected**: the author alone - a marked line reads as 100% and nobody is told. The text - `all(unix, not(coverage))` passes it, and
  `any(test, not(coverage))`, which is counted, does not. A list of uses let off - a test says it is one in its own attribute.
- **Reopens**: `#[cfg(not(test))]`, 43 uses on 2026-12-23, is ruled on; or shipped code that cannot be built with the coverage flag.

## 2026-12-23: a negation excuses only the words it governs (500 T88)

- **Weighed**: a sentence holding a negation word passed whole, as the guard on a builder's notes had it; the words the negation governs
  taken out and the rest judged; every sentence naming coverage beside an ask verb refused, negated or not.
- **Taken**: the words it governs taken out (`landing_tier_only`). A negation turned back ("do not skip coverage", "ensure no coverage
  gap is left") is an ask.
- **Rejected**: passing the sentence whole - "Run coverage before you hand in, do not skip it" reached the builder with no
  `COVERAGE_ASK_OK`. Refusing negated asks too - a note that tells a builder to run no coverage says what this decision wants said.
- **Reopens**: notes that only decline a coverage run refused because the negation stands away from the ask.

## 2026-12-26: the test of the documents is aimed at the Rust floor (standalone S1187)

- **Weighed**: a further attempt after 174 FR-011, not enough because a plain bug: the test asked the Python engine's configuration
  and was not re-aimed when that floor went (449 FR-001b). The choices: the test removed with its rule; its reading of the documents re-aimed at `rust cover`; its scan of the Python modules for a
  claimed exemption re-aimed at the Rust files.
- **Taken**: the documents' half re-aimed (`documents_tell_floor`): it refuses the retired `coverage report --fail-under` flag as well as
  the key, and its message names `make static`'s `rust cover`. The scans of `pyproject.toml` and of `.py` modules are removed, no such
  file being left.
- **Rejected**: the rule removed - a document can still tell of the retired floor as current, and the eight are still read before acting.
  The claim looked for in Rust files - `rust cover` asks a crate's lines whatever its comments say, and none makes the claim.
- **Reopens**: a crate is let off the floor on the strength of a comment.

## 2026-12-27: the exempt record retired (S1059)

- **Weighed**: a further attempt after 448, 449 T72, 449 FR-001b, 500 T61 and S1187, not enough because the first two made a list to
  shrink by hand and gave it no end, the third left the landing's refusal, the fourth changed documents alone and the last one test file. The choices: the record of exempt Python files kept, holding no entry, with its
  reader and the landing's refusal of a stale one; all of it deleted.
- **Taken**: deleted, and `exempt_record` with it: no Python engine is left to exempt, and the Rust coverage step never read the record.
- **Rejected**: keeping it - a landing asked a question that could have one answer, and the documents told of an exemption that let nothing off.
- **Reopens**: the GM exempts a kind of code by name, and no switch holds it as one holds the map crates.

## 2026-12-28: a Rust file that no `mod` line names is refused (S2354)

- **Weighed**: a first attempt. Where to ask it: a step of its own in `make builder-checks`; the format step there, which reads the changed files;
  `make static` alone; or the run of a crate's tests. What to look at: the changed files, or every file of the crate.
- **Taken**: `every_file_named`, in the run of a crate's tests before it compiles, over every file of the crate. Two such files were found
  among 4,929 by S2340: `rust/gate/crates/rustc_base/src/tests/reads.rs`, on `develop` from 2026-12-25 to 2026-12-28, and the tests of
  `rust/guard/shared/tree_walk/src/tree/py_c/files.rs`, handed in so by a builder whose checks were green.
- **Rejected**: a step of its own - every builder would start one more program, where the test run reads the crate already. The format step:
  `builder-step-check` refused it, and S2274 is to take it out. `make static` alone: the test would first run in a batch of many tasks' work, far from
  whoever wrote it.
- **Rejected**: the changed files alone - a `mod` line deleted leaves its file unchanged.
- **Reopens**: a file refused though some build compiles it, or one found that no build does.

## 2026-12-28: a blocking change main cannot take alone keeps back no other (S2458)

- **Weighed**: a further attempt after 461 T232 and 468 T199, not enough because a plain bug: the picks ended at the first that did not apply, so
  one commit (dc0dc5015e, 501 T16) was the only one tried in every direct line from 2026-12-22. The case that reopens the entry of 2026-12-05 has come
  true with it. The choices: passing over such a change; taking with it the changes it is built on; ending the route.
- **Taken**: passed over, named in the `direct` line's `stuck`, and not tried again while main stands where the route saw or put it. A change the audit
  register refuses is passed over the same way (`direct_route_unasked`).
  This alone puts nothing on main today. Of the 74 blocking changes main lacked on 2026-12-28, none applied to it, 65 of them in files
  outside `specs/` and `docs/`: validation has been off since 2026-12-22, and main is 1,961 hand-ins behind. Trying all 74 took 356 s, which is why a
  known one is not tried again.
- **Rejected**: the changes it is built on - they would reach main with no gate and no review, which 468 T199 ended. Ending the route: the GM's to
  say, since it stands on his ruling of 2026-11-29.
- **Reopens**: validation is on, and more than 10% of the blocking hand-ins among the last 200 changes to reach main are named in `stuck` (a GUESS).

## 2026-12-28: a message of words alone is moved into a comment, and refused no more (S2700)

- **Weighed**: a further attempt after S2221, S2309, S2312 and S2397 at the runs of `make builder-checks`, not enough because each took away
  another cause and none touched these messages. The choices: every message refused, as 468 T04 left it; one of words alone moved into a
  comment above its assert; an `assert!`'s condition bound to a local by the tool as well.
- **Taken**: the second (`unrun_message_named`). The comment opens `// fails with:`, since many messages say what went wrong and would read as
  false over an assert that passes. It spares 11 of 173 refused runs (`measurements/2026-12-28/s2700-moved-messages/results.md`).
- **Rejected**: refusing them all - the tool that finds the line can mend it. The binding is not rejected but left to a task of its own:
  it rewrites code, not words, and would reach 147 more of those runs.
- **Reopens**: a moved comment is found standing over other code than its assert.

## 2026-12-28: an `assert!`'s condition is bound to a local, so its message shares a line (S2734)

- **Weighed**: a further attempt after S2700, S2221, S2309, S2312 and S2397, not enough because S2700 moved only words alone, 11 of 173
  refused runs, and the others took away other causes of a second run. The choices: the condition bound by the tool; the
  message formatted ahead of the assert too, so that a long one also fits; `assert_eq!` as well.
- **Taken**: the first (`unrun_message_named`). Tried on the tree's own code it mends 798 of 807 `assert!` messages, and 136 files so
  rewritten compile and pass (`measurements/2026-12-28/s2734-bound-conditions/results.md`). At most 147 more of the 173 runs are spared.
- **Rejected**: the message formatted ahead - a passing run would pay for it, and a value that panics unless the assert failed would
  break a passing test. `assert_eq!` - a `let` could move its values or drop what they borrow, for 15 of 255 messages.
- **Reopens**: a bound condition is found that does not compile, or that changed what its test asserts.

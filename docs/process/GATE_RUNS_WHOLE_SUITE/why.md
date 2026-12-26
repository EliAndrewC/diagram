A filter picks the tests its writer was thinking of, and the test a change breaks is often one they were not. A run of the picked
tests before the gate therefore passes while the gate goes red, and the gate has to be run again.

- **`whole_before_gate`: the line is drawn at the whole unit the change touched, not at the whole suite.** A test a
  filter misses tends to stand in the same unit as those it picked, and the crate is the unit `make rust-test CRATE=` runs whole.
  The gate itself runs every test, so nothing wider is asked before it. A builder's `make builder-checks` runs less than the
  crate, the tests that reach its change, and is its run before the lane's gate: the tests are not picked by hand, which
  is what the rule is against. The rule is about the last run
  before the gate; a selected run between edits is not what it is against.
  The rule is told and no guard holds it: a `make rust-test` with `ONLY=` followed by `make done` goes through with nothing said.
  The lane runs the gate, on work whose builder's run a tool picked, so a session seldom types `make done` itself and a guard on
  that command would have next to nothing to stop.
- **`quick_folded`: `make done` does only part of what `make quick` does, so the part it lacks still runs.** `make quick` is
  `make doc-checks` and one engine check, whose file `make done` regenerates itself before it starts. `make done` does not run seven
  of the checks in `doc-checks`: `house-style-delta`, `process-idents`, `procedures`, `process-coverage`, `gm-attributions`,
  `measurement-doc` and `partial-citations`. So the rewrite leaves out the engine check alone, and what is paid for twice is the few
  checks both run. The order of the two does not matter, nor whether they stand in one `make` call or in two; the arguments, pipe
  and redirect of the `make quick` stay on the `make doc-checks`. Two commands sent apart are
  not joined: the guard sees one command at a time. It reads the Bash calls that reach the project's hooks and does not ask who
  made them, so a main session's, a subagent's and a builder's are treated alike; `unsure_left_alone` and `reasoned_escape` have
  the same reach. Why the line is drawn at the Bash tool, and why no caller is left out, is unexplained: no source gives a reason.
- **`unsure_left_alone`: a wrong rewrite costs the session its command, and letting it through costs one warm `quick`.** So the
  guard rewrites only what it can take apart and check: it leaves a command with a heredoc, one that puts a run in the background
  with `&`, a `make quick` started by another program (`timeout 5 make quick`) or behind a quoted value of several words
  (`WHY="two words" make quick`), and one whose brackets or quotes do not close. A
  command that only mentions the two, in a quoted string or a search, runs neither and is left too.
- **`reasoned_escape`: it turns off the rewrite, the one thing the guard still does.** The floor of two words and eight characters is
  `docs/process/GUARD_ESCAPE_STATES_REASON/`'s, every guard's alike. It was reasoned from examples, with no measurement behind it:
  it shuts out `GATE_OK: ok` and lets a true short reason such as `CI is down` through. The guard reads its
  token as a whole word, so `REVIEW_GATE_OK=`, another gate's escape, does not turn the rewrite off.
  The guard reads the token before it looks for the two targets, so a use with no reason is refused on any Bash command,
  `make done` alone among them. That every command guard refuses a bare token is
  `GUARD_ESCAPE_STATES_REASON`'s; why this one refuses it where there is no rewrite to turn off is unexplained: no source gives a
  reason.
- **`probe_or_survey`: the cost of running again decides.** Where a run is cheap, the first failure is enough; where it takes minutes, one run
  that shows them all beats several that each show one, and the pattern of failures tells one fault from five.

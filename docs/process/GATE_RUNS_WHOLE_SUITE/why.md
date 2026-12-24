A filter picks the tests its writer was thinking of, and the test a change breaks is often one they were not. A run of the picked
tests before the gate therefore passes while the gate goes red, and the gate has to be run again.

- **`whole_before_gate`: the line is drawn at the whole unit the change touched, not at the whole suite.** The unit was the test
  file when the rule was made, because the test the filter missed stood in the same file; it is the crate now, the unit
  `make rust-test CRATE=` runs. The gate itself runs every test, so nothing wider is asked before it. The rule is about the last run
  before the gate; a selected run between edits is not what it is against.
  The code falls short of the rule: the guard's block read pytest commands alone and left with pytest, so a `make rust-test` with
  `ONLY=` followed by `make done` goes through with nothing said. The rule stands all the same; that is a fault of the code.
- **`quick_folded`: `make done` is meant to do all that `make quick` does, so the two together pay for `quick` twice.** It is
  rewritten because a refusal costs the session a round trip to the model, more than the warm `quick` it saved (4.1 s, measured when
  the rewrite was made). The order of the two does not matter, nor whether they stand in one `make` call or in two; a `make quick`
  is dropped with its own arguments and the pipe or redirect it carries, the rest of the command kept. Two commands sent apart are
  not joined: the guard sees one command at a time.
  The code falls short here too: `make done` does not run seven of the text and ident checks `make quick` runs, so the notice that
  nothing asked has gone unasked is wrong for those. Until that is mended, run `make quick` in a command of its own where its own
  answer is wanted.
- **`unsure_left_alone`: a wrong rewrite costs the session its command, and letting it through costs one warm `quick`.** So the
  guard rewrites only what it can take apart and check: it leaves a command with a heredoc, one that puts a run in the background
  with `&`, a `make quick` started by another program (`timeout 5 make quick`), and one whose brackets or quotes do not close. A
  command that only mentions the two, in a quoted string or a search, runs neither and is left too.
- **`reasoned_escape`: it turns off the rewrite, the one thing the guard still does.** The floor of two words and eight characters is
  `docs/process/GUARD_ESCAPE_STATES_REASON/`'s, every guard's alike. The guard looks for the letters of its token, not the whole word,
  so `REVIEW_GATE_OK=`, another gate's escape, opens it as well: a fault of the code.

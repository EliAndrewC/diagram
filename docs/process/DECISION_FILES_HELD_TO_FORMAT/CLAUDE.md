A process decision's files keep to one written format, held by a check and by a reader who did not write them

The format is `docs/process/process-format.md`, each standard named once there and marked `checked` or `judged`.

- `reviewed_by_another`: `check process-idents` refuses a breach of a `checked` standard in any new-layout decision. The `judged` ones
  are ruled on by the `process-format` agent, one fresh agent a decision, for each decision a change adds or alters, and never by
  the session or builder that wrote it. Instead of a refused text: mend it as the refusal or the finding says. Two breaches
  `make builder-checks` mends itself, in the files a change holds: a decision's rule written with the decision's name in that
  decision's own files, which it writes bare, and parentheses in a `why.md` that hold task ids alone, which it cuts.
- `two_fix_rounds`: a decision's review is run and fixed at most twice, and its third run is the last, its findings settled by
  the format's stopping rule. Past it stand only a run the round arbiter rules and the one `closing_run` of a close-out's later text.
- `later_run_reads_change`: the first run judges the files whole. A later one is given the last verdict and what changed since, and
  judges that change and the last verdict's broken items alone.
- `format_before_citations`: `make builder-brief` refuses the first brief of a conversion task on a decision already in the new
  layout until a format review of it has passed. Instead: run the review, fix it, save the passing reply where the refusal says.
- `tests_name_their_rule`: each test a change adds or edits, of the code citing a decision, names the rule it tests, that decision's or
  another's, on a comment line, `Asserts <IDENT>.<rule>.`, or is listed in that decision's `untested_by_design` with why. `make
  builder-checks` refuses any other. A test the change leaves as it stood, or moves, owes none, though its code gains a citation, nor
  does a test in a file that only states a decision's rule so. `check process-idents` refuses, on every run, a rule named in a test on
  any other line, and an entry of that list covering no test of code citing the decision. Instead of such an entry: take it out.
- `touched_lists_alone`: `refs.json`, a decision's generated list of what cites it, is written again by `make builder-checks`,
  the hand-in, the filings and the revert of an ejected hand-in, only for the decisions their change touches and those whose lists
  that moves in turn. `check process-idents` refuses a stale list. Instead of a hand edit: `make process-refs IDENT=<IDENT>`.
- `specs_left_out`: that list takes nothing from a file under `specs/`. A path there that the decision itself names stays.

No rule here has an escape.

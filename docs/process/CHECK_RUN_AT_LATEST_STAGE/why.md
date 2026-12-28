A builder's minutes, and promotion's, hold up the next task: nobody can build on work until it is on `develop`. Nothing waits on
validation in the same way. So the same check costs more the earlier it runs, and the earlier stages run it many times where validation
runs it once for a batch. The price, accepted, is that some faults live on `develop` for a while before they are found.

- **`earlier_only_if_develop_breaks`: a late find is not a failure.** Validation is the stage for the many small faults, and it may take long
  over them. What makes a late find costly is a fault that stops others' work on `develop`, so that alone earns a check an earlier place.
  How many such faults are enough is not set by any source.
- **`correctness_at_promotion`: work can be built on before it meets every standard.** An uncovered line is a fault of the project's
  standards and stops nobody from using the code; a failing test may. A crate is tested for its own changed inputs, and a hook's suite for
  its own source. A test that reads the whole tree declares it, and so is picked. Whether a builder step was weighed is no question of
  correctness; why it is asked there is that rule's own, in its decision's `why.md`.
  - The code falls short: `check-tier-checks` has named `rust-changed` alone since 2026-12-21, so no hook's suite runs at promotion. It was
    held out over reds laid to promotion's environment until a repair of them landed. It has landed, and the
    suites have not been put back since (history.md).
- **`callers_at_promotion`: the record then showed it.** On 2026-12-26 three changes broke four crates they had not touched, and promotion
  stood still at each while its cause was looked for. The GM had put these crates off to validation "unless" such a precedent came. What it
  lets through: a crate that meets the change through a third crate's unchanged function, or a method whose body alone moved.
- **`dependents_at_validation`: no record showed them breaking often.** A dependent was seldom found broken by the change under it, and in
  a builder its tests cost as much building as the builder's own crates. How many of the reds they gave were a break the change itself
  caused is not known. What it lets through: a dependent's test, or a caller that no longer compiles, may be met first at validation, with
  the change on `develop`.
- **`lint_at_validation`: a lint red holds up nobody there.** A round more on the way to `main` stops no other task, where a lint in the
  builder is paid for by each one. A repair of a lint red lints because that is what it was sent to mend.
  - The knob's built-in default still names `lint-changed`; the setting that stands leaves it out. Were it named again, its red would be
    reported and put no change out.
- **`comments_compile_nothing`: the compile can wait for validation.** A comment changes no program. What it can break is a lint that reads
  comments or a test written inside one, and validation runs both. Documentation comments are let through like any other, since they are most
  of the citations and the ones that made a builder compile. A setting is code because the tools are configured by it. Unsure is code,
  since the skip is for what is surely safe. A `#` line that is data, in a shell heredoc or a string of several lines, is read as a comment.
- **`green_confirmed_at_hand_in`: the builder has run the checks already.** A hand-in that ran them again made each builder pay twice and
  wait for the others. Two greens are asked because the checks that compile nothing read every document, while a crate's
  tests depend on its code alone: a page written after the tests needs the quick checks again and no build. The text of a standalone task's
  own file is read by none of them but for its size and a ticked box, so an edit of it leaves their green true. What the work and
  `staging`'s newer work become together is promotion's to test. A repair is asked for less because its own first pass, or the later
  stages, ask the rest. A tree whose base is older than `scripts/gates/builder-green.sh`, told by that file missing from it, has nothing
  to keep a green with, so a refusal there could not be answered; promotion tests its work.
  A hand-in that goes on after a stop stands on `staging`'s newer text, which its builder never checked, so a green of it would cost a run
  after nearly every stop. A red the builder has already been given costs none to ask, and nothing excuses handing it in.
- **`documents_moved_keep_green`: a builder writes its plan section while its tests run, as its rules ask.** The crates were tested over the
  code that still stands, so their green is true. The checks that read documents are quick, and are asked of the new text in the same run,
  so that the builder has no second command to give. The run stops looking after a few times, since a file written without end would hold it.

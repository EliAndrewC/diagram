A builder's minutes, and promotion's, hold up the next task: nobody can build on work until it is on `develop`. Nothing waits on
validation in the same way. So the same check costs more the earlier it runs, and the earlier stages run it many times where validation
runs it once for a batch. The price, accepted, is that some faults live on `develop` for a while before they are found.

- **`earlier_only_if_develop_breaks`: a late find is not a failure.** Validation is the stage for the many small faults, and it may take long
  over them. What makes a late find costly is a fault that stops others' work on `develop`, so that alone earns a check an earlier place.
  How many such faults are enough is not set by any source.
- **`correctness_at_promotion`: work can be built on before it meets every standard.** An uncovered line is a fault of the project's
  standards and stops nobody from using the code; a failing test may. A crate is tested for its own changed inputs, and a hook's suite for
  its own source, because a hook whose source did not change seldom breaks. A test that reads the whole tree declares it, and so is picked.
  - The code falls short: `check-tier-checks` has named `rust-changed` alone since 2026-12-21, so no hook's suite runs at promotion. It was
    held out until a fault in how promotion ran the suites was mended, and has not been put back since.
- **`dependents_at_validation`: no record showed them breaking often.** Of the seven test reds of the night the rule was made, each was a test of
  the whole tree and none a dependent crate broken by what it is built on. In a builder those tests cost as much building as its own
  crates: 715 minutes in a day, and 268 more to run. How many of the reds they gave were a break the change itself caused is not known.
  What it lets through: a dependent's test, or a caller that no longer compiles, may be met first at validation, with the change on `develop`.
- **`lint_at_validation`: a lint red holds up nobody there.** A round more on the way to `main` stops no other task, where a lint in the builder
  is paid for by each one. The sum of machine minutes on the two sides is the wrong comparison; minutes a task waits is the right one. At
  promotion the lint held `develop` while it ran, and nothing acted on what it reported. A repair of a lint red lints because that is what it
  was sent to mend.
  - The knob's built-in default still names `lint-changed`; the setting that stands leaves it out.
- **`comments_compile_nothing`: the compile can wait for validation.** A comment changes no program. What it can break is a lint that reads
  comments or a test written inside one, and validation runs both. Documentation comments are let through like any other, since they are most
  of the citations and the ones that made a builder compile. A setting is code because the tools are configured by it. Unsure is code,
  since the skip is for what is surely safe. A `#` line that is data, in a shell heredoc or a string of several lines, is read as a comment.
- **`green_confirmed_at_hand_in`: the builder has run the checks already.** A hand-in that ran them again made each builder pay twice and wait
  for the others. Two greens are asked because the checks that compile nothing read every file, a plan section too, while a crate's tests
  depend on its code alone: a section written after the tests needs the quick checks again and no build. What the work and `staging`'s
  newer work become together is promotion's to test: compiling 33 such meetings at the hand-in, at a median of 134 s, found none broken. A repair is
  asked for less because its own first pass, or the later stages, ask the rest. A tree older than the record of greens is asked for none,
  and promotion tests its work.

## One kind of test (2026-12-15, 477 T574; 477 request.md, "one kind of test, one comment form")

- **Weighed**: the doctest step kept, or taken out with every test a `#[test]`.
- **Rejected**: keeping it: the workspace's 34 fenced blocks were 17 pairs marked as text, so the step ran no test. It was asked of two
  crates, each misread as holding one, for 5.7 s and 3.3 s cold and 0.38 s and 0.58 s warm (477 T574's plan
  section).
- **Taken**: `no_doctest`. A check that refused a fenced block by name came with it; the one comment form left it nothing to refuse, and
  it no longer stands.
- **Reopens**: something a doctest could show that a `#[test]` cannot.

## One comment form (2026-12-15, 477 T576 and T580; 477 request.md, "one kind of test, one comment form")

- **Weighed**: the three forms kept and read by every tool, or one form and a single rewrite of the workspace. For the refusal: asked
  against `origin/main` with the quick checks, or of the change's own lines.
- **Rejected**: three forms: the cost of several ways goes on, and that of the rewrite is paid once. Asked against `origin/main`: until the
  rewrite landed, it would have refused every batch for lines written before the rule (477 T576's plan section).
- **Taken**: `one_comment_form`. The rewrite changed 2,905 of 2,921 files (477 T580's plan section, counted at the sweep).
- **Reopens**: a tool the project comes to need that reads rustdoc's forms alone.

## What a comment is for (2026-12-22, 505 spec, "The standard"; carried out by 505 and 509)

- **Weighed**: the comments left as they were, or each one read against a standard drawn from the GM's words, a draft shown to him and the
  session's choices where both left a case open. For what holds it afterward: a lint, a reader for each edited function, or nothing yet.
- **Rejected**: leaving them: 26,621 of 107,822 comment lines named a task, a date or the GM, and comments were 28% of the bytes.
- **Rejected**: a check in the same feature: the GM left standing checks for the process reviewer to weigh later (RN-236).
- **Taken**: `why_never_history`, with no check for now; its reason is why.md's. Answers RN-236 with `why_never_history`.
- **Reopens**: RN-236 weighed; or, of the last 50 landed tasks, more than 5 (10%, a GUESS) that each added a comment line holding a date
  outside the tests.

## An ident of its own (2026-12-25, 528 T10)

- **Weighed**: which decision owns how a comment is written, until now in a spec and a builder's guide alone: `GUARD_EDIT_STATES_REASON`,
  `FILE_LINE_CAP`, `GM_ATTRIBUTION_NAMES_HIS_WORDS`, `COVERAGE_FLOOR_FULL`, or an ident of its own; and one ident or two.
- **Rejected**: `GUARD_EDIT_STATES_REASON`: it asks a reason of an edit, which is history once the edit stands.
- **Rejected**: `FILE_LINE_CAP`: it limits a file's length, whatever the lines say.
- **Rejected**: `GM_ATTRIBUTION_NAMES_HIS_WORDS`: it says how a ruling is credited where one is, not that a comment credits none.
- **Rejected**: `COVERAGE_FLOOR_FULL`: it asks how much the tests reach, and stands whatever kind they are.
- **Rejected**: two idents, what a comment says and its form: the markers the standard keeps are read by their place in the one form,
  so a change of the form weighs both again.
- **Taken**: this ident, each rule as the code and its sources have it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T05-18-35Z/` - the search finds 3,440 of 117,156 comment lines, 296 outside the tests hold a
    date, 20 still hold a guard edit's reason, and no doc comment stands outside a string.
- **Reopens**: a rule on comments found in the code that this card does not hold.

## A test build names the test targets too (2026-12-27, S2213)

- **Weighed**: a further attempt after 477 T574, not enough because of a plain bug: it gave `--tests` to the run and not to the build before it.
  The word in the build as well; `doctest = false` in each crate's manifest; or the build left
  as it was.
- **Rejected**: the manifests: a line in each of them, which a new crate would lack.
- **Rejected**: left: 477 T574 gave the word to the run alone, and the build before it went on compiling each asked crate's library for doctests:
  6.0% of builders' compile minutes in 27.75 hours
  (`docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-27/standalone-s2213-small-change/results.md`).
- **Taken**: `no_doctest`, unchanged, now kept by the build as well: one constant names the word for the run and its three builds.
- **Reopens**: a crate's test that needs a library or an example built that its test targets do not name.

## 2026-12-28: the form is asked at validation, of every file (S2274)

- **Weighed**: a further attempt after 477 T576 and 477 T580, not enough because other: they asked a change's own lines in the builder, the tree not being swept
  yet, and no one weighed what each builder paid. The form asked of each builder's own lines, as it stood; or of all of `rust/` by `make static`, once for a batch.
- **Taken**: the second, for `one_comment_form`: 21 red runs in five days, 20 of them one task's, for 47.9 minutes of runs.
- **Rejected**: the lines of the batch's own change: the whole tree is clean, and a whole read misses no line whose base is not known.
- **Reopens**: a marker that a tool missed on `develop` because it stood in a `///`, twice in a month (a GUESS).

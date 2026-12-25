Two gates ask for a spec's verdict on the way to main: the review gate at the push, and later the merge's check that the feature is
complete. While each read the verdict its own way, a spec the first had passed was refused by the second, twice, at the end of a
landing; the second refusal cost about 10 minutes.

- **`one_reader`: a change to what counts must reach every gate at once.** Both refusals came of a ruling the review gate had learned to
  take and the merge's check had not.
  - The filing of a feature onto `staging` asks it too, so that it never puts there what the review gate would then refuse.
  - It covers the gates that refuse work for want of a verdict. Two other readings of the word stay outside it. The spec review's
    round counter (`review_round_hooks.rs`) reads a verdict to number the rounds, and no landing waits on it. The builder queue
    (`unqueued.rs`) takes the last verdict of the `## Review history`, not any verdict, because an amendment under review is to hand
    out no work until it is faithful again. So the queue can hold back a feature whose spec the gates pass.
  - Nothing refuses a gate that reads the verdict itself; a test runs the same specs through the shared reading at the merge's check.
- **`line_names_review`: the line must report a review**, because the verdict is the review's and not the word's.
  - The four words are those the project's specs already used where they reported a review.
  - It is coarse on purpose: it proves that a review was recorded, never that the review was good. A sentence that has the word and one
    of the four, even inside a longer word such as "background", passes.
  - One such line anywhere in the file is enough, so that a spec rejected and then passed counts as passed. The order is not read:
    a later round that asks for changes takes nothing from an earlier FAITHFUL. Having an amended spec reviewed again is the
    review rounds' work, not this reading's; no source says why the line, unlike a ruling, is not tied to the text it judged.
  - A NOT is read through its markup, so that `**NOT** FAITHFUL` is a refusal as `NOT FAITHFUL` is. The queue, the round counter and
    the event log, which read the word for themselves, ask or match the same negation.
- **`ruling_stands`: past the round cap the arbiter rules in the reviewer's place**, so its ruling is the review's verdict.
  - An asked question counts as a capped round does because the arbiter was asked about the same review; the ask must say so with
    `REVIEW=spec`, or its ruling is no verdict.
  - `continue` is left out because it orders another round.
  - The ruling holds a hash of what was judged, `spec.md`'s title and everything from its first `## ` heading to its
    `## Review history`, so that no tree can push an amended spec on an old ruling. The header lines between the title and that heading
    are left out, since the `**Status**` line is rewritten at landing; a change to any of them keeps the ruling.

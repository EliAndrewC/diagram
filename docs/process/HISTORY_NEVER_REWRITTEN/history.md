## A force push is refused (2026-08-24, commit 083fa70193)

- **Weighed**: a rule written in the project's instructions, which an audit of the documented rules found nothing was checking,
  against a guard; and whether the guard takes an escape. The commit records the audit; no feature or task does.
- **Taken**: `force_push_refused` as a guard, with `no_escape` and `mention_passes`, for `why.md`'s reasons.
- **Rejected**: an escape that asks a reason, as other guards have, since it is how a never becomes a sometimes.
- **Reopens**: a push that no merge can bring through.

## No rewrite of any kind (2026-08-25, commit b3bb3782d6)

- **Weighed**: whether the rule stops at the force push or takes in every way of rewriting a commit. The GM ruled it that day; the
  commit names the ruling, and none records the words.
- **Taken**: `rewrite_refused`, under the same `no_escape`. `git pull --no-rebase`, which the pull of the landing uses, passes: the first
  pattern had refused it. The ruleset on GitHub that refuses a force push to main (feature 130 `spec.md`) stays beside the guard.
- **Reopens**: verification records that are no longer keyed by commit or content.

## One rewrite ordered, the rule kept (2026-09-03, 178 T34)

- **Weighed**: how to carry out a purge of large generated files from the history, which the GM had authorized (178 `request.md`), past a
  guard with no escape.
- **Taken**: an escape for the force push alone, asking a reason, used once and taken out inside the same feature, so that `no_escape`
  stands again. While it was added, a quoted value before the command (`FOO="bar" git push --force`) was found to pass the guard; that
  was closed for good, the first part of `git_however_spelled`.
- **Rejected**: a lasting escape, since the order was for one act and named no guard (178 FR-011a).
- **Reopens**: rewrites the GM orders become regular work.

## The next rewrite pushed by the GM (2026-10-01, feature 301)

- **Weighed**: who force-pushes a scrub of the built research pages from the history (301 `request.md`, sixth message).
- **Taken**: the session builds and checks the rewritten history and the GM pushes it, since a session cannot; `no_escape` is
  untouched.
- **Reopens**: a rewrite is ordered that the GM cannot push.

## A standing rebase can be taken back (2026-11-26, 451 T292)

- **Weighed**: the refusal of a landing over an unfinished rebase, which prints `git rebase --abort`, against this guard, which refused
  that command.
- **Taken**: `rebase_abort_passes`, for the abort alone, since it rewrites nothing; every other form stays refused.
- **Reopens**: a landing's refusal that prints a command this guard refuses.

## Git read however it is spelled (2026-11-26 and 2026-11-27, 451 T295, T306, T453)

- **Weighed**: which spellings of git to read: by its path, behind a backslash or a wrapper, run by `xargs`, in quotes, inside `sh -c`, or
  a name the shell builds.
- **Taken**: `git_however_spelled`, through the one reader the tree guards share, a quoted `"git"` among them though no call in a week had
  used it.
- **Rejected**: reading a name the shell builds, accepted as a limit (T306).
- **Reopens**: a rewrite that reached a shared branch through a spelling the guard does not read.

## The conversion (2026-12-24, 522 T62)

- **Weighed**: the spellings the guard lets through, as limits of the rule or as faults of the code; the label, a convention or a
  ruling; and a self-assessment left at none against a count of the guard's firings.
- **Taken**: the decision as made, no rule changed. The spellings are the code's fault, filed as 523 T20. The label is a ruling, the GM's of
  2026-08-25. The count reads what each refusal stopped.
- **Rejected**: writing on the card that `git push origin +main` passes, since the decision forbids every force push.
- **Reopens**: more than 1 in 100 of the last 200 landed tasks meeting a refusal of a command that rewrites nothing, each such
  firing taken as a task of its own, which bounds the share from above (a GUESS).
- **Measurements**: the guard's recorded firings
  - `measurements/results/2026-12-24T09-24-05Z/`: 9 refusals since 2026-11-26: 6 amends, 2 aborts of a rebase from before the
    abort was let through, 1 force push; 5 of the 9 were in throwaway repositories

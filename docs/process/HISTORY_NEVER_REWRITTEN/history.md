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
  that command. The plan review of T292 found it; its plan section records it (T292-D7,
  `specs/451-time-retro-and-efficiency/archive/plan-done/036-T281-T292.md`), and the task's line does not.
- **Taken**: `rebase_abort_passes`, for the abort alone, for `why.md`'s reason.
- **Reopens**: a landing's refusal that prints a command this guard refuses.

## Git read however it is spelled (2026-11-26 and 2026-11-27, 451 T295, T306, T453)

- **Weighed**: which spellings of git to read: by its path, behind a backslash or a wrapper, run by `xargs`, in quotes, inside `sh -c`, or
  a name the shell builds.
- **Taken**: `git_however_spelled`, through the one reader the tree guards share: a path, a leading backslash and a wrapper (T295), `xargs` as
  one more wrapper (T306), and a quoted `"git"` (T453), though no call in a week had used the last.
- **Rejected**: reading a name the shell builds (`$GIT`), accepted as a limit (T306), whose line records no reason.
- **Rejected**: reading the string of `sh -c`, since one call in a week's 71,565 ran git that way, a probe under `/tmp`
  (T453).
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

## Where the code and the text disagreed at the close-out (522 T62, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `REWRITE` in `repo_safety_hooks.rs` (523 T20): decided: "no rebase, `pull --rebase`, `merge --squash`, `commit --amend`". `FORCE` in `repo_safety_hooks.rs` (523 T45): decided: "No session rewrites git history or force-pushes". `at_pos` in `repo_safety_hooks.rs` (523 T45): decided: "No session rewrites git history or force-pushes". `sanitized` in `repo_safety_hooks.rs` (523 T45): decided: "No session rewrites git history or force-pushes".
- **Taken**: the text stands, decided before the conversion ("no rebase, `pull --rebase`, `merge --squash`, `commit --amend`"; "No session rewrites git history or force-pushes"), and the code is to follow, filed as 523 T20, 523 T45.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes, by the short flag, or by a `-c` setting that turns on the rebase or stands before it; a wrong write passes, by a `+` refspec, a bundled `-f` or `--mirror` overwriting a remote branch; a wrong write passes, by standing after a backgrounded command on the same line; a wrong write passes, by quoting the flag or the subcommand.
- **Reopens**: a GM ruling that a session may replay its own unpushed commits onto main when it pulls, the record of tested commits surviving the replay (523 T20); a GM ruling that a session may overwrite a remote branch by a `+` refspec or a mirror push, only the spelled-out force flags being barred (523 T45); the guard log shows harmless commands holding a lone `&` before the word git refused with no way on, while no rewrite was ever typed after one (523 T45); commit messages or search strings that merely name a rewrite are refused because their quoted words are read as git's own arguments (523 T45).

## The command's words read in place of its text (2026-12-24, 523 T20 and T45)

- **Weighed**: one more pattern for each spelling found to pass, against reading the command's words with the reader the tree guards
  share; and whether git in the string of `sh -c`, which 451 T453 chose not to read, is read now.
- **Taken**: the words, since a pattern knows no bundled flag, option's value or separator it does not list. `git_however_spelled` takes in
  git's options and its `-c` settings; `force_push_refused` a `+` refspec and `--mirror`; `rewrite_refused` a pull's `--squash`. `sh -c` is
  read because the shared reader follows it already, so leaving it out would take code of its own.
- **Rejected**: reading the repository's stored configuration, which would ask git at every call; how often a session sets one was not
  measured.
- **Reopens**: a rewrite that reached a shared branch through a stored setting or alias.

## Each wrapper's options kept in one list (2026-12-26, standalone S1231)

- **Weighed**: a further attempt after 178 T34, 451 T295, 451 T306, 523 T20, 519 T62, 527 T30 and S1541, not enough because a plain bug: the
  list of the options that take a value lacked some and held two that take none, and a second list, in the pattern text some guards use, had come apart from it. The
  missing options added to both lists, against one list that makes both.
- **Taken**: one list, so `sudo --close-from 3 git`, `sudo -nu x git`, `xargs -0I {} git` and `xargs --max-lines git` are git to the reader
  and the pattern alike. A comment ends at its line, so the command on the next line is read. No rule's words changed.
- **Rejected**: long options shortened as GNU programs allow (`sudo --us x`): none was looked for, and a list of prefixes would be longer
  than the options.
- **Reopens**: a rewrite that reached a shared branch behind a wrapper's option the list lacks.

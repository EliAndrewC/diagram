A command that commits reads the tree's HEAD, builds on it and moves it. Where a filing moves HEAD in between, one of the two is left
building on a commit the other has gone from, and its own commit ends on no ref: nothing shows it missing, and only the reflog has it.
This happened to two commits of one tree in one filing, and they were put back by hand.

- `one_committer_at_a_time`: a filing holds the lock for its whole run, not for its commit alone, because it moves HEAD twice: it
  commits at its start, and at its end checks the tree out at the tip it filed. The other commands hold it for their commit; the tick
  goes on to file and holds it for that too.
  - Where the code falls short: `make self-assessment-bundle ROLE=assessor` commits its record with no lock. No source weighs it.
- `lock_per_tree`: the harm is to one tree's HEAD, and another tree has its own. A builder's commit in a pool tree would otherwise
  wait on every filing of the coordinator's. A filing run from a pool tree or for the pages tree takes no lock, for it works elsewhere.
- `wait_bounded`: the bound is there so that a stuck holder is named and not waited on in silence. A filing that merges and checks a
  feature it closes runs for tens of seconds by the code's own comment, which names no measurement, and 300 s was put well above that
  by judgment, a GUESS.
  - The lock ends with the process that holds it, so a killed command leaves nothing to clear by hand.
- `tool_commit_kept`: a filing is refused for anything the tree holds, so a tool's sound commit waits behind another's fault on a detached
  HEAD. The session checks that tree out at `staging` by hand many times a day, and git lets go of the commit without a word.
  - It is filed alone because one record's row or box does not depend on the tree's other work.
  - A hand commit is not filed so: leaving it by a checkout may be the session's choice, while a tool's record is not the session's to
    drop unsaid. It is kept and named by `left_commit_kept`.
- `hand_commit_unheld`: a session's own commits come one after another with its own filings, so the lock was not put on them. An agent
  that commits by hand in the same tree is not in that order. What covers it is the filing's look at HEAD just before its checkout.
  - The limit: a hand commit made between that look and the checkout can still be left on no ref.
- `left_commit_kept`: on 2026-12-26 a script of the session's ran `git checkout -q --detach refs/heads/staging` before each task it
  filed, and twice left another agent's commits on no ref, a reviewed plan among them. The `-q` silences git's own warning.
  - It is git's `post-checkout` hook, since a guard reads the command a session types and not what a script runs.
  - It asks by change and not by id, since a replay gives a filed commit another id and leaving the old one is right.
  - The limit: a merge's own resolution is not kept, only the commits it joined.
  - The limit: git runs no hook at a `git reset`. Three from 2026-12-24 to 12-28 dropped commits, and the work of all three is on `staging`.

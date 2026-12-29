## The queue's end files the tree (2026-12-07, 477 T88)

- **Weighed**: the queue's end filing its tree, or `make file-staged` taking the pages tree by hand.
- **Rejected**: the filing by hand: 34 research commits of feature 454 had sat in the tree until the coordinating session carried them by
  hand (the task's line). It could also move the checkout under a running session, and somebody has to remember it (the task's commit,
  3590c2e0ec).
- **Taken**: `queue_files_at_end` and `synced_for_next_queue`, with the refusal of `make file-staged` that `own_door` keeps.
- **Reopens**: page sessions given a hand-in of their own.

## A door to run again (2026-12-07, 477 T147)

- **Weighed**: what follows an end whose filing stopped on a merge: the gate's command typed by hand, or a make target.
- **Rejected**: the typed command: the coordinating session had to know it, since the stop named `make file-staged`, which refuses that
  tree (the task's commit, a7b49bd758).
- **Taken**: `make file-pages`, in `own_door`, and every stop from a pages tree names it.
- **Reopens**: a stop that names a command which refuses the tree.

## Refused under a running queue (2026-12-07, 477 T154)

- **Weighed**: `make file-pages` with no check that the queue has ended, or a mark the runner keeps while its queue runs.
- **Weighed**: the queue's own filing let through by taking the mark down first, or by the runner's pid.
- **Rejected**: no check: the runner kept no lock or pid, so a run by hand could move a session's checkout.
- **Rejected**: the mark taken down first: a run by hand could then race the queue's own filing (the task's commit, 61651b5a07).
- **Taken**: `running_queue_held`, by the mark and the pid.
- **Reopens**: a checkout moved under a session, a queue's or one started by hand.

## A tree for each queue (2026-12-22, 501 T97)

- **Weighed**: several queues at once, each in a tree of its own: the documents builders' light trees, or a numbered set of pages trees.
- **Rejected**: the light trees: one is held and handed in by a task, which a queue does not have, its guard refuses the tool builds a
  queue's checks make, and a queue there takes a documents builder's place (the task's plan section).
- **Taken**: the numbered set. Each queue's end files its own tree, the mark holds that tree alone, and `make file-pages` files every
  idle one.
- **Reopens**: a queue that is given a task to hold its tree by.

## The end's build and its last line (2026-12-23, 511 T15)

- **Weighed**: the end run on the binary the queue started with, or on the tools' build that stands then.
- **Weighed**: a failed filing said on the log's `filed` line alone, or on its last line too.
- **Rejected**: the starting binary: 7 ends found it removed, and 3 more, in `pages8`, `pages9` and `pages11`, were refused as no pages
  tree. The task's plan section counted them over every run log on 2026-12-23, where its line had said five, and inferred from the code
  that an older build had refused the 3.
- **Rejected**: the `filed` line alone: the finished queue's log said only `ALL DONE`.
- **Taken**: `current_build_at_end` and `outcome_in_last_line`; the 200 characters of `WHY_CHARS` are a GUESS.
- **Reopens**: an end that cannot run its filing at all.

## An ident of its own (2026-12-25, 528 T90)

- **Weighed**: which decision owns these rules: `FILING_REPLAYED_NEVER_MERGED`, `BUILDER_TREES_FROM_POOL`, `HEADLESS_SESSION_RESUMED`,
  `COORDINATOR_ONLY_ORCHESTRATES`, or an ident of its own.
- **Rejected**: `FILING_REPLAYED_NEVER_MERGED`: it says how a filing's commits are laid on `staging`, whoever files and whenever.
- **Rejected**: `BUILDER_TREES_FROM_POOL`: it keeps a builder's build cache warm, and no builder takes a pages tree.
- **Rejected**: `HEADLESS_SESSION_RESUMED`: it carries one session past a stall or a failure, and could change with the queue's end
  unchanged.
- **Rejected**: `COORDINATOR_ONLY_ORCHESTRATES`: it says which files the coordinating session's own filing commits; this filing commits
  none.
- **Taken**: this ident, each rule as the code and its sources have it; no behavior changed. No rule was the GM's: each was its task's.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-52-50Z/` - 31 of the 89 ends from 2026-12-07 that tried their filing filed their tree: 30 stopped on a
    conflict, 10 were refused by a check, 15 had a build that could not run it and 3 were refused as no pages tree. Of the 51 on
    2026-12-24 and 2026-12-25, after 511 T15, 27 filed, 23 stopped on a conflict, 1 was refused by a check and none failed for its
    build.
- **Reopens**: a rule of the queue's end found in the code that this card does not hold.

## The runner's own rows committed first (2026-12-24, commit e6b41b4543)

- **Weighed**: the review-ledger rows the runner writes after the last session's commit left uncommitted, or committed before the filing.
- **Rejected**: left uncommitted: a tree with a changed file counts as unfiled, so a further session was started in each tree just filed.
- **Taken**: the rows alone committed, in `queue_files_at_end`. Written here with S65, the change having left no entry.
- **Reopens**: a filed tree found given a further session for a file the runner itself had changed.

## Which stopped ends a carry rule could settle (2026-12-25, F527.T99)

- **Weighed**: for each file the 23 stopped ends of 2026-12-24 and 2026-12-25 named, a rule of the carry's, or the stop kept.
- **Rejected**: a rule for question pages: no end's whole merge left one in conflict, and two changes of one judged text want a reader.
- **Rejected**: a rule for the one end that stopped on a `tasks.md` line both sides changed, and for the one on `research/to-download/`:
  one case each.
- **Taken**: no rule here changed. Four carry rules are filed as S42: the glossary's two assembled files, a review-ledger part both sides
  added, an archive row both sides wrote, and works-cited entries merged by words. S44 has a page tree's own merge ask the carry's rules.
- **Measurements**: `measurements/queue-stops.sh`.
  - `measurements/results/2026-12-25T09-02-33Z/` - 21 of the 23 trees had taken `staging` or `develop` in. For 12 of them git's merge of the whole
    tree was clean: the replay had stopped on a commit whose conflict the tree's own merge had settled, which
    `FILING_REPLAYED_NEVER_MERGED.own_merge_taken` has filed since 527 T15, after nearly all of these ends. The merges of the other 9 left
    `glossary.json` in 7, a feature's list of pages in 7, the glossary's variant index in 3, archive rows in 2 and works-cited entries
    in 2. Of the 2 trees that had taken neither in, one stopped on a ledger part and one on a `tasks.md`.
- **Reopens**: an end stopped, once S42 and S44 have landed, on a file those rules name.

## The last line names a source with no copy (2026-12-25, F526.T33)

- **Weighed**: what a queue's end says of a source its pages cite and the archive holds no copy of.
- **Rejected**: holding the filing back until each source has a copy: a paywalled page may never have one, and the pages would wait on it.
- **Taken**: before the filing the runner asks `record archive unheld` of the commit the queue started on, and the last line says `NOT
  ARCHIVED`. Two cited PDFs had stood in a session's downloads alone, the archive holding the site's error page, under a plain `ALL DONE`.
- **Reopens**: a queue whose last line named a source that had a copy, or missed one that had none.

## A queue is stopped by a command (2026-12-26, S1267)

- **Weighed**: the runner ended from outside and its log's line written for it, against the runner asked to end itself.
- **Rejected**: the first, which is what the coordinating session's own script did: the tree is left unfiled, `ALL DONE` is never written,
  and a filing under way could be cut.
- **Rejected**: a count of its own for `make page-session`: `research-trees`, 9 on the record, is that count, and a session started by hand
  is counted. A resumed session got past it and is held to it since this task.
- **Taken**: `stopped_by_command`. The request names the run log, so one left behind stops no later queue.
- **Measurements**: none; the one case is that of 2026-12-23. 10 run logs of that day hold a `STOPPED` line, written by hand.
- **Reopens**: a stopped queue whose log has no `STOPPED` line, or a stop that its runner did not answer within the minute.

## What holds for any tree goes to the filing's decision (2026-12-28, F532.T16)

- **Weighed**: `own_door` and `running_queue_held` kept whole here, moved whole, or split.
- **Rejected**: kept whole: a tree filed by its own command, and never under a session, is a rule of filing for any project.
- **Rejected**: moved whole: the queue's mark, its run log and `make file-pages` are this project's.
- **Taken**: the general half in `FILING_REPLAYED_NEVER_MERGED`, as `filed_by_own_door` and `not_under_a_session`; here, which command and
  which mark. `synced_for_next_queue` stays, the general move being `moved_by_one_checkout` there.
- **Reopens**: a second kind of queue that files its own tree.

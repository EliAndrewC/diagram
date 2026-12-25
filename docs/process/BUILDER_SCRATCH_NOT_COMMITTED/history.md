## A scratch file at the root refused (2026-12-04, 468 T151)

- **Weighed**: which of the 12 defects a review had found in batches' fix-ups, one of them a log committed at the root, a check of
  the hand-in's own delta could catch, and by what shape it would know a scratch file.
- **Rejected**: running a builder's checks over a fix-up: a fix-up ran them already, and they catch none of the 12 (468 T151's
  commit, `f827890d6b`).
- **Taken**: `root_scratch_refused`, for root files alone, by name. Replayed on the history since 2026-11-01, it takes the 3 root
  files added that were no project file, and no other (the same commit).
- **Reopens**: a correct file refused.

## The scratch directories too (2026-12-13, 477 T457)

- **Weighed**: an empty log committed under `scratchpad/`, one directory below where the check looked: refuse such a file or leave it
  out of the commit, and tell it by its directory or its name.
- **Rejected**: leaving it out silently: it would hide a log the builder meant to read (477 T457's plan section). The task line
  offered to leave it out and name it; why that was not taken is not recorded.
- **Rejected**: telling it by name at any depth: measurement records below the root are named so (the same section).
- **Taken**: `root_scratch_refused` widened to the three root directories, whatever the file's name.
- **Reopens**: tracked work that needs one of the three directories.

## What stands in `.scratch/` set aside (2026-12-20, 497 T13)

- **Weighed**: 17 files of `.scratch/` found on `staging` (497 T13's plan section: the 16 of its task line and one landed after it),
  and the other names a month of hand-ins had committed: how the hand-in leaves them out. The largest, 491 T03's
  `.scratch/491-t03-branch.json`, was 27,075,031 bytes (497 T13's task line; commit `ae9eb07e10`).
- **Rejected**: unstaging them after each staging: every place the hand-in stages at would need it (the same section names them).
- **Rejected**: a rule for a root `.md` file such as the one `t.md` found: it would refuse project files, and that one came by a
  filing, not a hand-in (the same section; the filing is `a31f4e863f`).
- **Taken**: `scratch_set_aside`, for `.scratch/` and a root `.out`, with `.gitignore` naming both.
- **Reopens**: a scratch file found committed by a hand-in under a name neither rule takes.

## A standalone task's prefix (2026-12-24, 498 T29)

- **Weighed**: whether a standalone task's scratch, named `standalone-s<n>-`, is told by name as a feature task's is.
- **Taken**: `root_scratch_refused` takes that prefix at the root as it takes `<feature>-t<n>-`, for the reason why.md gives.
- **Reopens**: a project file at the root with such a name.

## An ident of its own (2026-12-25, 528 T04)

- **Weighed**: which decision owns the two rules, until now recorded in their tasks alone: `WHO_MAY_WRITE_WHERE`,
  `DISK_SWEPT_BY_AGE`, `CONFLICT_MARKERS_NEVER_STAGED`, `RENDERS_DERIVED_NOT_TRACKED`, or an ident of their own; and whether
  they are one decision or two.
- **Rejected**: `WHO_MAY_WRITE_WHERE`: it says which places a builder may write, and its own tree, where this scratch stands, is one.
- **Rejected**: `DISK_SWEPT_BY_AGE`: it frees the disk of scratch that is dead or idle, and reads nothing that is to be committed.
- **Rejected**: `CONFLICT_MARKERS_NEVER_STAGED`: the same hand-in asks it, of a file's content and for another reason.
- **Rejected**: `RENDERS_DERIVED_NOT_TRACKED`: its files are left out because the engine can draw them again; a log cannot be remade.
- **Rejected**: an ident for each rule: they have one reason, and a place moved from one rule to the other changes both.
- **Taken**: this ident, each rule as the code has it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T05-19-31Z/` - 23 scratch files added on `staging` since 2026-11-20, none of them since
    `scratch_set_aside` landed on 2026-12-20, and none standing.
- **Reopens**: a rule on a builder's scratch at the hand-in that this card does not hold.

## One staged by force too (2026-12-25, 527 T62)

- **Weighed**: a file of `.scratch/` or a root `.out` put into the index by `git add -f`, which the set-aside, asking for untracked
  files alone, left to be committed (528 T04's reading of the code; 527 T62's test showed it): set it aside or refuse it.
- **Rejected**: refusing it: the same file untracked is set aside, and staging it does not make it work.
- **Taken**: `scratch_set_aside` takes what the index holds and HEAD does not, and puts it back untracked; `root_scratch_refused`
  takes a file named to the index alone (`git add -N`), which it had passed.
- **Reopens**: a file that is work, new under one of these places.

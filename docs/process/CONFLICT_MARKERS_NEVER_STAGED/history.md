## The merge state or the file's content (2026-09-13, 241 T01, 241 T02)

- **Weighed**: refusing `git add -A` while a merge is open, the proposal the GM first approved, against refusing a file that holds
  a conflict's markers; from two conflicted merges committed on 2026-09-12 and 2026-09-13 (241 research.md, R1).
- **Taken**: the content, as `conflict_refused`, a departure the GM approved as built (241 spec.md, D1; his words in
  241 request.md).
- **Rejected**: the merge state: it refuses the end of every resolved merge, `git add -A` with `MERGE_HEAD` present, and misses a
  marker that came by `git am`, a patch script or a typo (241 research.md, R2).
- **Rejected**: a fenced block passed as an example: 7 of the second incident's 23 files were Markdown or HTML (241 research.md, R4).
- **Rejected**: staging the resolved files in the refused command's place: the guard cannot tell which they are (241 spec.md, D3).
- **Reopens**: an unresolved merge committed in a form the content does not show.

## The guard's own reading of a command's paths, or git's (2026-09-13, 241 T02)

- **Weighed**: the guard reading `-A`, `.` and named paths itself, against asking git's dry run with the command's own arguments.
- **Rejected**: its own reading: it passed the second incident's command, `CL=<tree>; git -C $CL add -A`, and would have refused
  `git add .` in a clean subdirectory (241 research.md, R4).
- **Taken**: git's answer, `asked_of_git`; a file that is not text, or is gone, is skipped (241 spec.md, FR-002).
- **Reopens**: a form of `git add` whose dry run does not say what it stages.

## A conflict that leaves no markers (2026-09-13, 241)

- **Weighed**: accepting that a binary or a delete/modify conflict is unseen, against two ways to see it (241 spec.md, D5).
- **Rejected**: refusing while any path is unmerged: a correctly resolved file is unmerged until the add registers it.
- **Rejected**: a notice, not a refusal, naming such a path from `git ls-files -u`: more than the GM asked, so put to him and not
  built.
- **Taken**: the limit accepted; the GM approved the build on being told it (241 spec.md, D1).
- **Reopens**: a binary or delete/modify conflict committed unresolved.

## Where a file says it must show a conflict (2026-09-13, 241 T01)

- **Weighed**: the token anywhere in a file's first `HEAD_LINES` lines, against the token opening its line with a real reason.
- **Rejected**: anywhere: the first listing of exempt files named the detector itself, whose header only described the token
  (241 research.md, R4).
- **Taken**: the declaration as `file_declares` holds it (241 spec.md, FR-004).
- **Reopens**: a file that declares it and is committed with a real conflict.

## The check behind the guard: the static checks alone, or the push too (2026-09-13, 241 T03)

- **Weighed**: a scan of every tracked file at the static checks alone, against one at the push as well.
- **Taken**: both, as `tracked_scanned`; of the second incident's 23 files 15 were manifests, notes and research pages, which run
  no gate (241 research.md, R5).
- **Reopens**: every landing running the static checks, when the push's scan repeats them.

## Which spellings of git the guard reads (2026-11-26, 451 T295)

- **Weighed**: `git` by its bare name, against one reader of a program's name shared with the guards that read trees.
- **Taken**: the shared reader, so git by its path or behind a backslash is read by `asked_of_git` (commit fad80877be).
- **Reopens**: 490 T94, the five forms found passing since; taken below.

## The commands that commit for a builder (2026-11-26 and -27, 451 T394, 461 T07)

- **Weighed**: in no source found. 451 T394's plan lists a conflict's markers among what `make builder-done` refuses, and 461's
  plan does so for the hand-in; neither gives another option.
- **Taken**: both ask the guard's own detector, `tool_commits`.
- **Reopens**: another command that commits a session's files without asking it.

## Git asked while another process holds the index (2026-11-27, 451 T446)

- **Weighed**: git asked in the tree itself, against git asked on a private copy of its index.
- **Rejected**: in the tree: `git add --dry-run` exits 128 with the lock held, so the guard read an empty add and passed the
  conflict (451 T446's plan).
- **Taken**: the private copy, in `asked_of_git` (commit 4bcfca99fa).
- **Reopens**: the copy costing a call more time than the lock did harm.

## A conflict half removed, and the index a commit takes (2026-12-15, 477 T578)

- **Weighed**: all three markers in order and the files on disk alone, as from 2026-09-13, against any two in order and a commit's
  staged copies as well; from 1ca33c1dc9, a merge's commit of a plan with two openers, a middle and no closer.
- **Rejected**: all three: neither the add, the commit nor the push could see that file, as 477 T578's plan found, correcting
  its task line, which has the add refused: the file held no closer, and the guard counted only all three.
- **Taken**: any two in order in `conflict_refused`, and the staged copies in `asked_of_git` (commits c313ee0f7f and 1f050df5ec). A
  `git commit -i` was left out, beyond the task's three cases, and filed: 493 T21. No ruling allowed the change from all three to two:
  it rests on the task and its plan section, reviewed CLEAR.
- **Reopens**: a tracked file rightly holding two markers in order at column 0 and no declaration.

## What the guard's refusals are of (2026-12-19, 490 T92)

- **Weighed**: the guard changed in the decision's rewrite, for what its log and a trial of it showed, against the rules written
  as the code stands and each fault filed.
- **Rejected**: the change here. No source gives a reason for leaving the two faults out of the rewrite.
- **Taken**: the faults filed: 490 T93, the refusal of a command that resolves a file and then adds it, and 490 T94, the forms of
  `git add` that pass.
- **Reopens**: 490 T93's fix or 490 T94's.
- **Measurements**:
  - `results/2026-12-19T05-28-13Z/` - 193 refusals and one escape from 2026-11-18 to 2026-12-19, 188 of them of a command that wrote a file
    before its last `git add` or `git commit`, and 4 refusals over the last 50 landed tasks; nine forms of the command tried.

## Where the code and the text disagreed at the close-out (490 T92, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for five faults process-drift found in
  `rust/guard/shared/hooks/src/guards/conflict_marker_hooks.rs`. The refusal's words offer a file that keeps its markers the escape
  of one command, where `why.md` gives it `file_declares`. `each_git` reads no git call on the line after a `cd`.
  `exemption_reason` does not know a declaration written in an HTML comment, as a Markdown file writes one. `index_conflicted`
  takes a redirection or a flag's value for a path, so a commit of staged markers passes. `staged_by` reads git's paths from the
  directory the command runs in, not the repository's root, so a conflicted file passes from a subdirectory.
- **Rejected**: the text brought to the code: three of the five let a file with its markers be committed, which is what the
  decision is for, and the other two send correct work to a refusal.
- **Taken**: the text stands and the code is to follow, filed as 490 T99 (the first) and 495 T19 (the other four).
- **Reopens**: one of the five that cannot be mended without refusing a correct commit.

## The spellings that staged a conflict unseen (2026-12-19, 490 T94)

- **Weighed**: the guard's own split at `&&`, `||`, `;` and `|` widened by a newline and a parenthesis, against the shell reader
  the tree guards share.
- **Rejected**: the wider split: it would read a heredoc's text, or a quoted one, as commands, and leave a subshell's `cd` standing.
- **Taken**: the shared reader, in `asked_of_git`, so a later line, `git stage`, an option before the verb, a subshell and a string
  or heredoc a shell runs are all read. An add or a commit from a subdirectory passed as well, git naming its files from the
  repository's top, and is read now.
- **Reopens**: a conflict staged by a form `why.md` lists as an accepted limit.

## A command that resolves a file and then adds it (2026-12-19, 490 T93)

- **Weighed**: the refusal kept, with a message saying to resolve in one command and add in the next, against the add passed where
  the command writes the file.
- **Rejected**: the message alone: the refused work is correct, and each refusal costs a turn with the resolution not run.
- **Rejected**: the add passed with a commit beside it: a resolution that failed would be committed with nothing reading it.
- **Taken**: the add passed where the command changes the file and commits nothing, in `conflict_refused`. Of 202 logged refusals run
  through the new reading, 126 pass, 40 also commit and 36 write by a way the guard does not read. No ruling allowed the add
  that passes: it rests on the task, which asked for the two to be weighed, and its plan section.
- **Taken**: a merge's `--continue`, and its kin's, read as a commit in `asked_of_git`, as that rule says; and an
  option's value, `HEAD` in `git commit -C HEAD`, no longer read as a path.
- **Taken**: the message names `file_declares` for a tracked file and gives the command's escape to a scratch repository (490 T99).
- **Reopens**: a conflict committed after an add this passed.

## What the command takes, read closer (2026-12-19, 495 T19)

- **Weighed**: the code brought to the text for seven faults process-drift found (490 T92's close-out and the round after 490 T93),
  against the text stating each as a limit.
- **Rejected**: the limits stated: three of the seven let a file with its markers be staged or committed, and the rest refuse
  correct work or give a reason's floor short.
- **Taken**: in `asked_of_git`, a commit's options read with their values, a commit of named paths judged by those alone, a file
  added again judged by its new copy, a dry run passed, and each assignment read where it stands; in `conflict_refused`, a change
  after the add no longer a resolution; in `file_declares`, an HTML comment's marks read.
- **Rejected**: following a loop's or a `$(...)`'s value, and the order of an add inside a shell's string: each asks more of the
  shell than the guard reads, and is stated as a gap.
- **Reopens**: a conflict staged through one of the two gaps.

## The copy a commit takes, alone (2026-12-25, S127)

- **Weighed**: a commit refused for a conflict in either copy of a file, staged or on disk, against each file judged by the copy the
  command takes.
- **Rejected**: either copy: a plain commit was refused for a file removed from the index and in conflict on disk alone (seen
  2026-12-25, 491 T79), though nothing it commits holds a marker.
- **Taken**: the copy taken, in `asked_of_git`. The staged files of `git commit -i` are read from the index with it: they had been read
  on disk alone, so one staged with its markers and mended on disk passed.
- **Reopens**: a conflict committed from a copy this passed.

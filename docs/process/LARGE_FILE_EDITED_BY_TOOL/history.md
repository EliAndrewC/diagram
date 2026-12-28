## 2026-10-10: a large file is edited through a tool (376)

- **Weighed**: the GM's answer in `specs/376-research-group-fixed-costs/request.md`. The session had offered a lookup for the
  claims sheet as one of two small savings; he set the general principle, with `make tick` as its model.
- **Taken**: `edited_by_tool`, for any potentially large file, with the claims sheet as the one case built.
- **Rejected**: converting the other large files sessions edit in the same feature: each is proposed to him first. Also one check pass over
  several research groups, worth about 4%, which he judged not worth its complexity.
- **Reopens**: another file's hand reads or edits are measured at a cost like the sheet's.

## 2026-10-10: the claims tool (376 D1)

- **Weighed**: how a claim that nobody released should end.
- **Taken**: `live_claims_printed`, `claimed_under_lock`, `latest_line_live` and `forgotten_swept`, for the reasons `why.md` gives.
- **Rejected**: treating a closed feature's claims as ended whenever the sheet is read: no line would say so.
- **Reopens**: a live claim is refused to its own holder, or two sessions are found holding one question.

## 2026-10-10: the sheet's guard (376 D2)

- **Weighed**: whether the guard needs an escape, and what counts as acting on the sheet (376 FR-002 lists the routes to
  refuse).
- **Taken**: `sheet_hand_refused`, reads included, with no escape; and `mention_passes`.
- **Rejected**: an escape for repairs, since the tool can make every repair.
- **Reopens**: a repair of the sheet turns up that the tool cannot make.

## 2026-11-27: git is known however it is spelled (451 T453)

- **Weighed**: the guard's own pattern for git would refuse `\git mv` and `command git rm` of the sheet where it passed the bare
  `git mv` (451's plan, T453-D2). No such refusal is recorded: 451 T306 had measured 0 uses of those spellings in 71,565 Bash calls.
- **Taken**: `mention_passes` asks the shared reader which program a command runs.
- **Rejected**: the guard's own pattern for the bare name, which made the verdict turn on spelling.
- **Reopens**: the sheet comes to stand inside a repository, where a git command could change it.

## 2026-12-01: a quoted make call is a mention (467 T03)

- **Weighed**: the guard read a make call by its words alone. Of 79,075 Bash commands with make in them, one was refused wrongly for
  it: 463 T92's script, which quoted the Makefile's old example of `make lines` on the sheet (commit 4e28bce07c).
- **Taken**: `mention_passes` counts `make lines` and `make append` only where the command really runs them, asked of each piece of the
  command.
- **Rejected**: asking it of the whole command: 463 T92's command also ran a real `make lines` elsewhere (the same commit).
- **Reopens**: a real call of either target on the sheet passes.

## 2026-12-01: one command moves the sheet (463 T104)

- **Weighed**: the new tree layout needed the sheet moved, and the guard refuses every hand route.
- **Taken**: `moved_under_lock`, for the reasons `why.md` gives, the switch inside the hold among them (commit b21edcb1d4); the wait
  is 2 s, a GUESS.
- **Rejected**: trying the lock with no wait, which read a free lock as held in 2 of 52 parallel test runs, since a forking thread
  holds an inherited copy of the lock's descriptor. Removing the copy after a failed switch, which could leave every reader with an
  empty sheet if the switch had half run. Both are in commit b21edcb1d4.
- **Reopens**: a move is refused for a lock that no claim held.

## 2026-12-02: a move can change the claims' owner (463 T105)

- **Weighed**: the coordinating session's tree changed its name with the move, so its own live claims would have refused it.
- **Taken**: `owner_moved`: written release and claim lines, made by the move itself, for the reasons `why.md` gives (commit
  406c4721c0).
- **Rejected**: reading the old name as the new one at each claim: every reader would need the rule, and the alias would outlive the
  old tree, where written lines let the sheet record the change itself (`specs/463-develop-branch-layout/migration.md`, the claims
  sheet's entry).
- **Reopens**: a tree is renamed with no move of the sheet.

## 2026-12-02: a failed move gives the claims back (463 T141)

- **Weighed**: an error after the owner's change left the old sheet live with its claims in the new name.
- **Taken**: `owner_moved` gives them back on any error from the copy to the switch, by one wrapper around those steps.
- **Rejected**: a give-back at each place that can fail: the one there was covered one failure path and missed three later error
  returns (463 T141's line).
- **Reopens**: 509 T41, the read straight after the lines are written, which that wrapper does not cover.

## 2026-12-03: a quoted title is a mention, a quoted script is not (475 T05)

- **Weighed**: a `make task-add` whose title named the sheet and the word `cp` was refused; the first mending blanked every quote of several
  words and let quoted scripts through.
- **Taken**: `mention_passes` blanks such a quote unless a program that takes a script stands in the same pipeline segment, a script
  flag stands before it, or it runs a command inside it, for the reasons `why.md` gives.
- **Rejected**: reading the sheet's path only outside quotes, which the task's own line asked for: the build departed from it because
  a `cat` or `cp` of the sheet by a quoted lone path would pass (commit 08f76c0f43). Judging a script by the command's first word,
  which passed a script further down a pipe, as in `echo x | awk '...'` (lane-124's finding f174, commit e1fca47ff2).
- **Reopens**: a title is refused again, or a quoted script opens the sheet.

## 2026-12-24: two faults of the guard found at its conversion (523 T05)

- **Weighed**: whether the card should follow the code where the two differ.
- **Taken**: `sheet_hand_refused` and `mention_passes` stay as decided, and the code is to be mended: 523 T77 holds the programs it
  does not know and the mentions it refuses.
- **Rejected**: writing the guard's program list into the rule, since no ruling narrowed it. Bringing the text to the code
  would also accept what the faults do: `dd of=<sheet>`, `sort -o <sheet>` or `ln -sf <x> <sheet>` overwrites or replaces the sheet
  with no lock, `cut`, `sort` and `tac` print it whole, and a harmless listing or an edit of another file is blocked with no escape.
- **Reopens**: after 523 T77 lands, refused mentions and listings, each taken as a task of its own (a bound), exceed 0.4% of the last
  500 landed tasks (a GUESS, set at the share before the mending). Also: a session is found to have needed `sort`, `cut` or `dd` on
  the sheet for a repair or question that none of the research-claims targets could do; or a listing with `2>&1`, or a script that
  only quotes the sheet's name, is let through as a mention and is found to have printed or changed the sheet.
- **Measurements**:
  - `measurements/results/2026-12-24T12-15-03Z/`: 16 refusals from 2026-12-01 to 2026-12-23: 6 hand reads of the sheet, 8 mentions, 2
    listings. The 10 mentions and listings are 0.4% of the 2,461 tasks landed on `develop` in those days.

## 2026-12-24: the sweep's rule says what the tool does (523 T05)

- **Weighed**: the replaced text had `sweep` release "a closed feature's forgotten claims", "one written line each". The tool also
  releases the claims of a feature done with a review pending, and writes one line for each owner's claims of a feature.
- **Taken**: `forgotten_swept` states both as the tool does them, by the round arbiter's ruling on 523 T05's drift claims
  (`ask:LARGE_FILE_EDITED_BY_TOOL-drift`): the code states each as its choice, and the old text did not say what "each" counts.
  No reason is recorded for taking in a pending review.
- **Rejected**: keeping the narrower words and calling the wider reach a fault of the code: 523 T99, filed for it, was withdrawn on
  that ruling.
- **Reopens**: a sweep releases a claim still in use on a feature whose review is pending, and another tree takes its questions.

## 2026-12-24: the guard reads the place the sheet's name stands in (523 T77)

- **Weighed**: the two faults 523 T05 found. Both came from one pattern: a list of the programs that open a file, with any `<` or `>`
  near the sheet's name counted as a redirect into it.
- **Taken**: `sheet_hand_refused` and `mention_passes` stand as decided and the code now holds both. The list is turned round, to the
  programs that open nothing; a redirect counts by its own target, and a script by what it opens. Shell strings, heredocs, `xargs`,
  `find -exec` and variables holding the path are followed.
- **Rejected**: adding `cut`, `sort`, `tac`, `dd` and `ln` to the list: the next program would pass as they did. Refusing git's
  reading forms, as a plan review asked: the card names a git command among the mentions, and that rule was not in question.
- **Reopens**: the conditions of the entry "two faults of the guard found at its conversion" hold from this task's landing.

## 2026-12-28: nothing can fail between the owner's change and its give-back (S1667)

- **Weighed**: a further attempt after 463 T141, not enough because a plain bug: the move read the sheet again after writing the new owner's lines, and a failure of that read left the claims in the new
  name on the live sheet; so could a write cut short, with a release line and no new claim.
- **Taken**: `owner_moved` holds there too. The move adds the lines it wrote to the content it has and reads nothing again; every
  append to the sheet is cut back to the old end where the write fails.
- **Rejected**: giving the claims back when that read fails: it keeps a step that can fail and is not needed, since the lock is held.
- **Reopens**: a failed move is found to have left claims in the new name with no line of its output saying so.

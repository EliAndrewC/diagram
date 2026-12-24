## 2026-10-10: a large file is edited through a tool (376)

- **Weighed**: the GM's answer in `specs/376-research-group-fixed-costs/request.md`. The session had offered a lookup for the
  claims sheet as one of two small savings; he set the general principle, with `make tick` as its model.
- **Taken**: `edited_by_tool`, for any potentially large file, with the claims sheet as the one case built.
- **Rejected**: converting the other large files sessions edit in the same feature: each is proposed to him first. Also one check pass over
  several research groups, worth about 4%, which he judged not worth its complexity.
- **Reopens**: another file's hand reads or edits are measured at a cost like the sheet's.

## 2026-10-10: the claims tool (376 D1)

- **Weighed**: how a claim that nobody released should end, with the sheet kept outside every repository because every session
  shares it.
- **Taken**: `live_claims_printed`, `claimed_under_lock`, `latest_line_live` and `forgotten_swept`, for the reasons `why.md` gives.
- **Rejected**: treating a closed feature's claims as ended whenever the sheet is read: no line would say so.
- **Reopens**: a live claim is refused to its own holder, or two sessions are found holding one question.

## 2026-10-10: the sheet's guard (376 D2)

- **Weighed**: whether the guard needs an escape, and what counts as acting on the sheet.
- **Taken**: `sheet_hand_refused`, reads included, with no escape; and `mention_passes`.
- **Rejected**: an escape for repairs, since the tool can make every repair.
- **Reopens**: a repair of the sheet turns up that the tool cannot make.

## 2026-11-27: git is known however it is spelled (451 T453)

- **Weighed**: git moves and removals written with a backslash or behind `command` were refused where the bare `git` was not.
- **Taken**: `mention_passes` asks the shared reader which program a command runs.
- **Rejected**: the guard's own pattern for the bare name, which made the verdict turn on spelling.
- **Reopens**: the sheet comes to stand inside a repository, where a git command could change it.

## 2026-12-01: a quoted make call is a mention (467 T03)

- **Weighed**: a script that quoted the Makefile's old example of `make lines` on the sheet was refused as if it ran it.
- **Taken**: `mention_passes` counts `make lines` and `make append` only where the command really runs them, asked of each piece of the
  command.
- **Rejected**: asking it of the whole command: the script that was refused also ran a real `make lines` elsewhere.
- **Reopens**: a real call of either target on the sheet passes.

## 2026-12-01: one command moves the sheet (463 T104)

- **Weighed**: the new tree layout needed the sheet moved, and the guard refuses every hand route.
- **Taken**: `moved_under_lock`. The switch runs inside the hold because a hold cannot span two processes; the wait is 2 s, a GUESS.
- **Rejected**: trying the lock with no wait, which read a free lock as held in 2 of 52 parallel test runs. Removing the copy after a
  failed switch, which could leave readers with no sheet if the switch had half run.
- **Reopens**: a move is refused for a lock that no claim held.

## 2026-12-02: a move can change the claims' owner (463 T105)

- **Weighed**: the coordinating session's tree changed its name with the move, so its own live claims would have refused it.
- **Taken**: `owner_moved`: written release and claim lines, made by the move itself so that no claim slips between the two steps.
- **Rejected**: reading the old name as the new one at each claim: every reader would need the rule, and the alias would outlive the old
  tree.
- **Reopens**: a tree is renamed with no move of the sheet.

## 2026-12-02: a failed move gives the claims back (463 T141)

- **Weighed**: an error after the owner's change left the old sheet live with its claims in the new name.
- **Taken**: `owner_moved` gives them back on any error from the copy to the switch, by one wrapper around those steps.
- **Rejected**: a give-back at each place that can fail.
- **Reopens**: 509 T41, the read straight after the lines are written, which that wrapper does not cover.

## 2026-12-03: a quoted title is a mention, a quoted script is not (475 T05)

- **Weighed**: a `make task-add` whose title named the sheet and the word `cp` was refused; the first mending blanked every quote of several
  words and let quoted scripts through.
- **Taken**: `mention_passes` blanks such a quote unless a program that takes a script stands in the same pipeline segment, a script
  flag stands before it, or it runs a command inside it. Any word of the segment counts, so wrappers such as `xargs` need no list.
- **Rejected**: reading the sheet's path only outside quotes, which would pass a quoted lone path. Judging a script by the command's
  first word, which passed a script further down a pipe.
- **Reopens**: a title is refused again, or a quoted script opens the sheet.

## 2026-12-24: two faults of the guard found at its conversion (523 T05)

- **Weighed**: whether the card should follow the code where the two differ.
- **Taken**: `sheet_hand_refused` and `mention_passes` stay as decided, and the code is to be mended: 523 T77 holds the programs it
  does not know and the mentions it refuses.
- **Rejected**: writing the guard's program list into the rule, since no ruling narrowed it.
- **Reopens**: after 523 T77 lands, mentions are again more than half of the refusals over the last 50 landed tasks (a GUESS).
- **Measurements**:
  - `measurements/results/2026-12-24T12-15-03Z/`: 16 refusals from 2026-12-01 to 2026-12-23: 6 hand reads of the sheet, 8 mentions, 2
    listings.

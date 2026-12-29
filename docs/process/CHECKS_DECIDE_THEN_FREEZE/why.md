A check reads a page or a plan as it stood when the check was sent. Where the approach behind the text is still open, or the text moves
while the check reads it, the answer is about something no longer there and the check is paid for again. One question page went through
four rounds of five to seven checks in one wave because it was edited while its checks ran. So the rules stand
where a round is wasted: at the dispatch, and at the edit.

## `decided_first`

- Covers the twelve record, claims and pop-up checks `check_bundle_hooks.rs` lists and the review checks of a map or sheet. A
  `claims-triage` passes: it is sent beside the plan review so that the two run at once, and `impl-drift`, which acts on its answer,
  waits.
- The verdict asked is that of the task the check serves, read from the check's own words, its builder's brief or its page session's
  brief. There is one mark of a started task, and it names whichever task started last, so several builders' checks would be judged on one
  builder's section. A task with no plan section owes no decision and passes. Only where nothing names a task is the mark read, the plan's
  own verdict standing in for a section there is none of, and the refusal says so.
- `DECIDE_OK` is for a check whose task has no decision of its own to review, such as edits applied as a check worded them. Its reason
  needs two words and eight characters, `GUARD_ESCAPE_STATES_REASON`'s floor for every guard's escape, a ruling, not measured; a
  shorter one is no escape, and the check is judged as if it gave none. Instead of it: `make decide`, then the review it prints.
- One reader, `karo_event_log::own`, answers for both guards, so a review check and a record check of one task are judged alike.

## `page_frozen`

- Covers the ten checks that read a page or a pop-up, and an Edit, a Write or a MultiEdit of its file. `impl-drift` and `claims-triage`
  freeze nothing: what they judge is a claim in code or a procedure, not a page. That a shell command writing the page is not read, only
  `make apply-edits`, is a boundary no source explains.
- Every `make apply-edits` of a command is judged, here and under `round_edits_alone`, and one refused holds the whole command. A call
  inside a script's file is in no text the guard reads, so the command that writes the blocks asks the check state again, before the first
  of them. It asks only of the blocks it would write: not of those `SKIP=` names, and of none under `DRY=1`.
- That second asking reads `FREEZE_OK` from its environment, so a reason in a trailing comment passes the guard and not the command.
- A dispatch not yet launched freezes the page for 120 s (`PENDING_S`), and one sent in a check wave for 30 minutes (`WAVE_PENDING_S`,
  a GUESS), since a long wave queues for its agents. No source gives the basis of the 120 s. Past either it counts for nothing. A wave
  a guard refused has its dispatches dropped at once, so none freezes a page.
- Edited while the check reads, the page would need the same check again. No source names the case
  `FREEZE_OK` is for here; the one that fits is an edit no running check's answer turns on. Else wait until the round is in.

## `round_edits_alone`

- All of a round's edits go in in one pass, and the page is then checked once. An edit of the session's own at that point would be new
  words no check has read, and would owe the round again. By hand an edit passes only where its old text lies in a block's old text and its
  new text at the same place in the block's new text: the same place with other words is refused.
- It ends when the checks are answered. A round that proposed no edit admits none: answer its checks first.
- `FREEZE_OK` is for a block of the round's own that the check state does not hold. The code loses such blocks far too often: a
  fault, filed.

## `round_not_resent`

- Asked by check and page, only while some check of the round is running: a second copy would read the page before the first copy's edits
  were in. The batches of one bundle are one round, so each of them passes. No source names the case `FREEZE_OK` is for here; the one that
  fits is a first copy known to be lost. Else wait for the round, apply its edits and send the next.

## `silent_check_closed`

- 90 minutes (`STALE_S`) is the longest wait the no-polling guard allows, so past it nobody is still waiting for the check, and
  a lost return would otherwise lock the page. A live check is left alone: closing it would open the page under it. `AGENT=` closes a
  live one because a check the session stopped itself never returns; one stopped with TaskStop is closed without the command.
  `REASON=` has the same floor as `DECIDE_OK`'s reason; a shorter one is refused and closes nothing.
- The reason is kept in the check's record in the check state and in the guard log, where `make guard-log GUARD=checks` lists each close
  as `escaped/check-closed`.

## `plan_text_held`

- Covers the task section or the blocks a plan review's bundle names. `make plan-verdict` refuses a verdict on text that changed under
  the review, so an edit there costs the review, 1 to 4 minutes, and is noticed only at its end. There is no escape because none would
  save the verdict: a live review's text waits. So neither the refusal nor the message of a write-back offers one.
- An Edit is refused where its text overlaps the held text, both ends exclusive, so the next section's heading can be edited; a Write
  where it drops held text. A shell command is refused where it writes the plan and names held text. For a review under way and a
  foreground command, text the rest of the plan holds too does not count, or a template line every section shares would refuse a write
  to another section; a review not yet launched, or a background command, has no write-back behind it, so shared text refuses both.
- A hold is the tree's its bundle was built from. Worktrees share one check state, and a hold that reached them all would refuse, and
  write one tree's text over, another tree's own plan. An Edit of the held plan by its path is refused from any tree; a shell command run
  in another tree is not judged, and what it writes costs at most a review run again.

## `held_text_restored`

- The shell reading of `plan_text_held` cannot place what a program will write, so a change can slip by it. It runs after a command that
  failed as after one that passed. Each place the held text stands is put back by itself, and one that cannot be found, or that is new, is
  named with the `git diff` that shows it, never reported as restored.
- Every held text the call changed is put back and named, not the first alone: two plan reviews can run in one tree, and one command can
  change both sections.
- It stops at the call's one end event. A command moved to the background, or one that detaches its writer, writes after that event, and
  the write is put back only at a later call's end. Accepted: `make plan-verdict` still refuses the verdict.
- No escape: it undoes only a change to text under review. Make the change once the review has returned.

## `dead_hold_dropped`

- 60 s (the hold's own `PENDING_S`) and 30 minutes (`HOLD_MAX_S`) are GUESSes, the second set against a plan review's 1 to 4 minutes. A
  dispatch the guard refused never launches, and a killed session never returns; either would hold the section against its own builder.
  A review that returns, is stopped with TaskStop, or ran in the foreground and ended with its call, ends its hold at once.
- A return can go unseen: a hook that crashed, or another build of the guard answering, books nothing. The hold then writes the reviewed
  text back over the next round's. So the agent's own record is read too, the harness's `"finished": true`.
- Dropped with its kept text, a dead hold writes nothing back, so a review that returns later finds its text as it was left. No escape is
  needed: it refuses nothing.

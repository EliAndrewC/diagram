## 2026-12-18: a foreground review's hold ends with its call (494 T43)

- **Weighed**: a foreground review's stop is heard before the call that books it running, so the hold outlived the review: a section
  already handed in was written back into a tree since released. The task's line left the cause open; 494 T43's plan section
  (`specs/494-lane-builder-followups-5/archive/plan-done/003-T43-T43.md`) established it from the event log and the two builders'
  transcripts.
- **Taken**: `dead_hold_dropped`: a foreground call's end is its review's return, and ends the hold.
- **Reopens**: text written back after a verdict was recorded.
- **Measurements**: none of its own.

## 2026-12-23: the check state split, so a finished call waits for no lock (502 T44)

- **Weighed**: every Bash, Write and Edit call of every tree took one lock on one 10 MB file while any plan review ran: with eight
  callers in eight trees, a median of 10.5 s.
- **Taken**: the holds, each page's earlier texts and the checks ended over two days ago kept in files of their own. No rule changed: a
  hold an earlier build took is carried over once, so a review in flight keeps it.
- **Reopens**: a hook's wait on the state's lock back in seconds.
- **Measurements**: `docs/process/CHECKS_DECIDE_THEN_FREEZE/measurements/2026-12-22/502-t44-checks-state-lock/results.md` (the median from
  6.4 s to 77 ms, both builds at one load).

## 2026-12-24: the rules named, and two weeks of firings counted (519 T86)

- **Weighed**: whether each rule still does what 375 decided, from its firings and its code.
- **Taken**: no rule changed. Where the code does less than the decision the card keeps the decision and the fault is filed: a round's own
  edits refused under `round_edits_alone` (519 T97), a close that writes no log line under `silent_check_closed` and a refusal that
  offers an escape `plan_text_held` does not have (519 T98), and a review check held by another task's decisions under `decided_first`
  (519 T99).
- **Reopens**: as the first entry; its threshold is already passed, 102 escapes in two weeks, and 519 T97 is the answer to it.
- **Measurements**:
  - `measurements/results/2026-12-24T04-55-14Z/`: 44 checks held undecided, 295 edits refused by the round, 3 by a plan review; 94 of the
    102 `FREEZE_OK` escapes say the edit was the round's own.

## Where the code and the text disagreed at the close-out (519 T86, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `decided` in `review.rs` (519 T99): `gate(cx, &["plan", "decided", <clone>])` passes no task, so the clone's started task is judged whatever task the review serves. `judge` in `record_edit_hooks.rs` (519 T98): a held plan's refusal goes out through the shared `handle::blocked_text(&held)`, whose last line, by why.md's own account, offers `FREEZE_OK`, which passes nothing here. `held_text_restored`, `restore` in `planhold.rs` (522 T45): the loop over held texts does `return msg` at the first hold written back, so a call that changed two held sections has one restored and named, the other left changed. `page_frozen` and `round_edits_alone`, `apply_refusal` in `freeze.rs` (522 T46): `APPLY.captures(&unheredoc)` reads one `FROM=` of the command, so a second `make apply-edits` in the same command is never judged. `apply_refusal` in `freeze.rs` (522 T46): the same single `APPLY.captures`: the blocks of a second reply in one command are never compared with the round's.
- **Taken**: the text stands, decided before the conversion ("a record, claims or review check waits for its task's decisions' verdict"; "a held plan has none: a live review's text waits for its return"; "a call that changed held text anyway has it written back after it"; "a page or pop-up is frozen while a check on it runs"; "once its round returns only the round's own EDIT blocks go in"), and the code is to follow, filed as 519 T99, 519 T98, 522 T45, 522 T46.
- **Rejected**: the text brought to the code: it would accept what the faults do: with several builders, a review whose own task is unruled is sent, and one whose own task is CLEAR is refused for another's; a builder refused on a held section is told of an escape, tries it and is refused again; a wrong write passes: with two plan reviews running in one tree, one command changing both sections leaves the second changed and unnamed at the call's end; a wrong write passes: `make apply-edits FROM=a && make apply-edits FROM=b` applies b's blocks to a page whose checks are still running; a wrong write passes: a second `make apply-edits FROM=<an older round's reply>` chained after a good one puts in blocks this round did not propose.
- **Reopens**: review checks are found to serve a whole delta rather than one task, so that no review dispatch has a task of its own to ask about (519 T99); a plan review is found to keep its verdict through some edits of its held section, so an escape on that refusal would save a wait rather than void the review (519 T98); two plan reviews can no longer run at once in one tree, so a single call never has more than one hold's text to put back (522 T45); `make apply-edits` is shown to read the check state itself and refuse a page with a running check, so the hook's reading of the command is not what keeps the page still (522 T46); `make apply-edits` is shown to match each reply against the open round's returned blocks itself, so a reply from an older round fails there whatever the hook read (522 T46).

## Where the code and the text disagreed at the close-out (519 T86, drift run 3)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `close` in `handle.rs` (519 T98): `close` saves the reason in the check's record and prints it, and by why.md no line goes to the guard log.
- **Taken**: the text stands, decided before the conversion ("`make check-closed` closes only a check silent past 90 minutes, logged"), and the code is to follow, filed as 519 T98.
- **Rejected**: the text brought to the code: it would accept what the faults do: an audit of the guard log finds no check closed by hand, nor its reason.
- **Reopens**: audits of hand-closed checks are shown to read the reason from the check's own record or `checks-ended.jsonl`, so that record is the log the rule means (519 T98).

## 2026-12-24: every held text a call changed is put back (522 T45)

- **Weighed**: with two plan reviews running in one tree, a call that changed both sections had the first put back and named, the other
  left changed and unnamed.
- **Taken**: `held_text_restored`: each is written back and the call is told of each. The rule's text is unchanged; the code now does it.
- **Reopens**: a verdict refused as changed under review after a call's end named another section alone.
- **Measurements**: none of its own; found by process-drift in 519 T86's close-out.

## 2026-12-25: a hold ends once its agent's own record says it finished (526 T40)

- **Weighed**: a hold that outlived its review by half an hour and wrote round 1's text over the text round 2 had cleared. While
  `develop`'s tools build stood failed, the main checkout's guard of 2026-12-21 answered every hook, and it keeps the holds in another
  file, so the return was never booked where the hold stood.
- **Taken**: `dead_hold_dropped` reads the `"finished": true` of the agent's meta file as a return.
- **Rejected**: a new round's dispatch ending the older hold: the same fallback guard booked that dispatch too, in its own file.
- **Rejected**: a shorter limit than 30 minutes: it would free the text of a slow review that still runs.
- **Reopens**: a hold dropped while its review still ran, or the harness no longer writing `finished`.
- **Measurements**: none of its own; the incident's times are in the task's plan section.

## 2026-12-25: what the checks read of a page kept in the page's own file (S1736)

- **Weighed**: each check's dispatch, launch and return of every tree read and wrote one state of 10.6 MB under one lock, though it needs
  its own page's part alone.
- **Taken**: the sentences seen, the notes read and the check's own edits stand in a file a page, and what each dispatch answered for in a
  log that only a round's bundle reads. No rule changed. A state of an earlier build is moved over by the first call that saves it.
- **Rejected**: the pages' `flags` and `edits` moved too, and an answered check's record ended sooner than two days: a smaller part, filed as
  S1757.
- **Reopens**: a round counted that was a first look, or one passed over that was a repeat, traced to a page's file; or the state past
  5 MB again (GUESS).
- **Measurements**:
  - `measurements/results/2026-12-25T23-05-00Z/`: six launches at once ended in a median of 440 ms against 1,819 and 2,284, one launch in
    122 against 462 and 430; the state 1.6 MB against 9.1. The first save, which moves the old state over, took 1.4 s, once.

## 2026-12-26: an answered check's record ends in an hour, and a page's edits and flags stand in its file (S1757)

- **Weighed**: what S1736 left in the one state: the rows of answered checks, kept two days for a late return nobody had timed, and every
  page's edits and flags.
- **Taken**: a row leaves an hour after its dispatch once its agent has returned, since none of 5,471 returns came later than 10.9
  minutes; one whose agent was never heard from stays two days, so a late first return still books its reply and its round. The edits
  and flags stand in a file a page. No rule changed. The state keeps the times of the rows gone, for the cascade's count.
- **Rejected**: the counts by check and page (`rounds`, `round_home`, `round_batch`) moved too: 0.2 of the 0.33 MB left and at most the
  14 ms a launch still takes over an empty state, about half a minute a day, against a change to every reader of a round's count.
- **Reopens**: a check's agent returning more than an hour after its dispatch to a row that is gone; an Edit refused though its round
  proposed it, traced to a page's file; or the state past 1 MB again (GUESS).
- **Measurements**:
  - `measurements/results/2026-12-26T01-02-00Z/`: a launch in a median of 19 ms against 78 and 79, six at once in 104 against 627 and 399;
    the state 0.33 MB against 1.62. The first save, which moves the old state over, took 2.8 s, once.

## 2026-12-26: a round's list keeps what each returned check proposed (S1309)

- **Weighed**: a further attempt after 451 T489, S1736 and S1757, not enough because the first kept the edits for a workflow's checks
  alone and the others moved the lists and left what empties them. `round_edits_alone` refused edits the round's own checks had proposed.
  A check run in the foreground has its launch recorded only at its end, and the launch of a round's first check empties the page's list,
  so it took the edits of the checks that had ended before it. And an edit of a page the check was not sent on was listed under the other
  pages alone.
- **Taken**: no rule changed. The list, when emptied, keeps the edits of every check returned and not yet answered; an edit is listed
  under its own page too.
- **Rejected**: emptying the list when a check is sent: one that is then refused or never starts would empty it as well.
- **Reopens**: a `FREEZE_OK` whose reason says a returned reply's edits were missing from the list.
- **Measurements**:
  - `measurements/results/2026-12-26T21-50-00Z/`: since 2026-12-09, 722 replies with edits ended before a sibling sent on their page; 102 of 2,335 edit a
    page their check was not sent on.

## 2026-12-26: a review check is judged on its own task's decisions too (S1311)

- **Weighed**: a further attempt after 449 T258, not enough because a plain bug: it mended one of the two guards. The
  review checks of a map or sheet still asked the started-task mark, the fault left open on 2026-11-22, so one could be refused, or let
  through, on another task's decisions.
- **Taken**: `decided_first` reads a review check's task as it reads a record check's, by the one reader both guards now call. `F519.T99`
  is read as a task's name beside `519 T99`.
- **Rejected**: a second reader in the review checks' own guard, which could come to disagree with the first.
- **Reopens**: a review check refused on a task it does not serve.
- **Measurements**: none of its own; the guard log held one such refusal of a review check on 2026-12-26 (`make guard-log GUARD=pair
  EVENT=blocked`).

## 2026-12-26: a held section's messages offer no escape (S1310)

- **Weighed**: a further attempt after 490 T58 and 519 T86, not enough because a plain bug: the first mended the reader of an escape a refusal
  offers, and here none is read; the second found the refusal of a held section offering `FREEZE_OK`, which passes nothing there, and filed
  it. The escape line taken off by the message's own words, against by the rule each refusal is of.
- **Taken**: `plan_text_held` and `held_text_restored`: each message ends in words its writer and the hook share, and one that ends so is
  given no escape line. The rules' text is unchanged; the code now does it. `silent_check_closed` needed no change: a close was in
  the guard log since 449 T86, as `escaped/check-closed`, so the finding of 519 T86's drift run 3 was mistaken.
- **Rejected**: a word in each message that there is no escape: `message-check` holds a message to what its reader acts on.
- **Reopens**: a refusal that names an escape which passes nothing there.
- **Measurements**: `make guard-log` from 2026-12-09 to 12-26: 4 of 4 refusals of a held section offered it, and 13 of 13 of a trigger
  already ruled (`ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds`).

## 2026-12-26: a reply named through a variable or a loop is judged (S1448)

- **Weighed**: a further attempt after 375 T13 and 522 T46, not enough because a plain bug: the first opened each reply by its name as
  written, and the second judged every `make apply-edits` of a command by that same reading. `R=/tmp/r.md; make apply-edits FROM=$R` was looked for as a file `$R`, found nowhere, and let through.
- **Taken**: `page_frozen` and `round_edits_alone`: the name is read through the command's own variables and loops, by the walk the
  tree guards use. A reply that still cannot be read is refused while any page's round is open, since it may edit that page.
- **Rejected**: every variable refused: it is how the calls are written, and most can be read.
- **Rejected**: an unreadable reply let through with a warning: its edits would be in before anyone read it.
- **Reopens**: a `FREEZE_OK` whose reason says the reply could have been read, or edits of a frozen page put in by `make apply-edits`. One
  run inside a script's file is still unread (S2103).
- **Measurements**: none of its own; 217 of 525 `apply-edits` calls in the transcripts of the last 4 days named the reply through a
  variable, counted by `grep` on 2026-12-26, a call kept in several transcripts counted in each.

## 2026-12-28: `make apply-edits` asks the freeze itself (S2103)

- **Weighed**: a further attempt after 375 T13, 522 T46 and S1448, not enough because nothing enforced the rule where the pages are written:
  each mended how the guard reads a command's text, and a call in a script's file (`bash step2.sh`) is in no such text. The cause: the
  freeze was asked of what a command says, not of the program that writes the page.
- **Taken**: `page_frozen` and `round_edits_alone`: the command asks the check state before its first block, by the reading the guard
  uses, and a refusal applies nothing. Each refusal and each reason that passes one is in the guard log under `apply-edits`.
- **Rejected**: the guard opening the script a command runs: a script calls another, or is written by the command that runs it.
- **Rejected**: the guard's own asking dropped: it refuses the whole command, the steps beside the call too, before any has run.
- **Reopens**: edits of a frozen page put in by `make apply-edits` with no `FREEZE_OK`, or a round's own reply refused by it.
- **Measurements**: none of its own; 4 of 12 commands sampled from the transcripts of 2026-12-22 to 26 wrote such a script (S1448).

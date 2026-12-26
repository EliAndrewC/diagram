## 2026-10-10: decide first, then freeze, then apply once (375 T13, T15, FR-003, plan D3, D4)

- **Weighed**: how to stop a question from going round and round, after 372, where 0105 went through about four rounds of five to seven
  checks in wave 108 because its page was edited while its checks ran. What a verdict is asked of, when an edit may go in, and what a
  check that never answers does to the page.
- **Taken**: `decided_first`, asked at dispatch of the task's own plan section, or of the plan's verdict where it has none;
  `page_frozen` and `round_edits_alone`, on the edit of a page or a pop-up; `round_not_resent`;
  `silent_check_closed` at the no-polling guard's 90 minutes; reasons in why.md under each. A check returned by any of three signs,
  its stop, its foreground end or its recorded answer.
- **Rejected**: letting any edit at a place a check proposed go in: another replacement there is words no check read.
- **Reopens**: `FREEZE_OK` taken in more than 5 of the last 100 landed tasks (a GUESS, a bound).
- **Measurements**: the count of 372's rounds is 375's own (`specs/375-enforced-wave-process/spec.md`).

## 2026-10-13: a check the session stopped can be closed (374, the arbiter's fix on hour 4)

- **Weighed**: a check stopped by the session is not silent, so the freeze went on counting it as running
  (`specs/374-match-the-research-continued/arbiter.jsonl`).
- **Taken**: `silent_check_closed` takes `AGENT=<id>`, which closes the check it names though it is not silent. The round arbiter's
  ruling.
- **Reopens**: a live check closed by it whose answer then came.
- **Measurements**: none of its own.

## 2026-10-17: a check sent in a wave freezes its page for 30 minutes before its agent is seen (383 T54, D48)

- **Weighed**: a wave's checks are recorded when its workflow starts, and a long wave queues behind the cap on agents at once, so the
  120 s of a dispatch not yet launched, against a longer wait for a wave's.
- **Taken**: `page_frozen` counts a wave's dispatch for 30 minutes (`WAVE_PENDING_S`, a GUESS: the plan calls it a design number);
  reason in why.md, `page_frozen`.
- **Reopens**: a wave's check whose agent launched after its 30 minutes had passed, its page edited meanwhile; or a page held by a
  wave's dispatch that never launched.
- **Measurements**: none of its own.

## 2026-10-19: a plan section is held while its review runs (385 T85, D106; T104, D121)

- **Weighed**: 2 of an evening's 42 plan reviews came back to a section the session had edited meanwhile, and `make plan-verdict` refused
  them. Then, once held, a review the dispatch guard had refused left a hold that blocked its own section an hour later.
- **Taken**: `plan_text_held`, on an Edit, a Write and a shell write, for a task's section and for a block review's blocks, with no escape
  for a live review: the session waits. `dead_hold_dropped` for a hold still pending past `PENDING_S`; a review stopped with TaskStop
  ends its hold as a return does.
- **Rejected**: a later dispatch of the same task dropping the hold of an earlier one: a running review's hold stands until it returns, is
  stopped or dies.
- **Reopens**: a review returning on text changed under it, which `make plan-verdict` refuses.
- **Measurements**: none of its own; 385 T85's plan section (`specs/385-approach-checklist/plan.md`, "T85 Approach", item 4) holds
  the 2 of 42 and the refusals.

## 2026-10-19: a check stopped with TaskStop ends in its round (385 T148, D156)

- **Weighed**: two stopped checks on 0043, recorded as dropped, still held the page and the round's next check until each was closed by
  hand.
- **Taken**: `silent_check_closed`: TaskStop closes the stopped check's dispatches itself; the command stays for a check stopped by
  another way.
- **Reopens**: a check stopped by a tool the hook does not hear.
- **Measurements**: none of its own.

## 2026-10-26: a claims triage goes beside the plan review (430 T07, D7)

- **Weighed**: the triage ran after the plan review only because the claims round was begun at the landing; no guard held it.
- **Taken**: `decided_first` passes a `claims-triage` and holds `impl-drift` until the verdict.
- **Reopens**: a triage whose answer a later change of the plan made void.
- **Measurements**: none of its own.

## 2026-11-21: the hold reads its own text and its own tree (451 T77, T78, T80, T123)

- **Weighed**: the hold refused good work. An edit that began at the next section's heading was read as inside the held one (3 of the
  log's 6 Edit refusals). A shell write to another section was refused on template lines every section shares (7 of 18 task-held shell
  refusals replayed). The write-back missed a command that failed, and restored nothing where a section's headings stand apart (8 of 169
  task sections) while saying it had. A hold taken in one tree refused, and wrote over, another worktree's own plan.
- **Taken**: `plan_text_held`: both ends exclusive; shared text refused only where no write-back stands behind the call; the hold is the
  tree's its review reads. `held_text_restored`: after a failed call too, each place by itself, naming what it could not put back.
- **Rejected**: judging a shell command from another tree: by a relative path it writes that tree's own plan. One naming the held plan by
  its absolute path therefore passes.
- **Reopens**: a verdict refused as changed under review because of one of those accepted cases.
- **Measurements**: the replays are in 451's plan sections for the four tasks; the 3 of 6 Edit refusals is in 451 T77's
  (`specs/451-time-retro-and-efficiency/archive/plan-done/011-T48-T77.md`).

## 2026-11-22: a check is judged on its own task's decisions (449 T258)

- **Weighed**: with several builders in one clone, the one started-task mark judged a check on whichever task had started last: 113
  record checks carried `DECIDE_OK` and 32 were refused in one day, the escapes naming another builder's task.
- **Taken**: `decided_first` reads the task from the check's words, its builder or its page session's brief. A task with no plan section
  passes (why.md, `decided_first`); the plan's own verdict is asked only through the mark.
- **Rejected**: passing a check that nothing names a task for: that would let any check skip the rule by saying nothing. It falls back
  to the mark and is told to name its task.
- **Reopens**: a refusal on a task the check does not serve. The review checks still read the mark, a fault filed as 519 T99.
- **Measurements**: none of its own; 449 T258's plan section (`specs/449-rust-codebase/archive/plan-done/022-T250-T271.md`) holds
  the 113 and the 32, read from the guard log on 2026-11-22.

## 2026-11-26: a hold is of the tree its bundle was built from (451 T257, T295)

- **Weighed**: a review of a worktree's plan was dispatched from the session's tree, where the task's section was still the template, and
  its verdict was refused there on a mismatch in five tasks. The MANIFEST was then made to name its tree
  (451 T257). The hold still followed the tree the dispatch ran in, and a builder's dispatch runs in the session's clone while its
  bundle is built from its worktree: a `make task-add` in the clone was blamed, and the clone's own text of the section written back
  into the clone's plan (451 T295's plan section, D3, `specs/451-time-retro-and-efficiency/archive/plan-done/037-T289-T309.md`).
- **Taken**: `plan_text_held` and `held_text_restored` follow the tree the bundle's MANIFEST names, the plan the review reads; the tree the
  dispatch ran in only where the bundle names none.
- **Rejected**: reading a shell command's tree from where the command lands: the checks handler would ask it on every Bash call while a
  hold stands. So a builder's shell write of its own held section, run from the session's tree, passes and costs a review run again
  (filed as 451 T306).
- **Reopens**: a hold that refuses or restores in a tree its review never read.
- **Measurements**: none of its own.

## 2026-11-27: a hold whose return was lost is dropped, and its escape retired (451 T387, T489, T496)

- **Weighed**: only a pending hold was dropped. A review whose return never came kept its hold, went on refusing its text without
  `PLAN_EDIT_OK`, and sent every Bash call to the 3.0 MB check state.
- **Taken**: `dead_hold_dropped` for a running hold past `HOLD_MAX_S` too, its kept text with it. Nothing dead was then left to escape, so
  `PLAN_EDIT_OK` was retired and `plan_text_held` has no escape at all. The state is saved only where a call changed it, which changes no
  rule.
- **Reopens**: a plan review that runs longer than 30 minutes.
- **Measurements**: `measurements/2026-11-27/t387-hold-writes/` (a Bash call under a hold, 191 to 81 ms of CPU) and
  `measurements/2026-11-27/t489-dead-hold/` (the call before it under a dead hold, 95.4 to 7.8 ms).

## 2026-11-28: a section that stands apart is judged place by place (462 T120)

- **Weighed**: a section whose headings stand apart was judged by its joined text, which stands nowhere in the plan, so a Write that
  changed nothing was refused.
- **Taken**: `plan_text_held` judges each place the section stands, as `held_text_restored` already restored each.
- **Reopens**: a refusal of a write that leaves every held place as it was.
- **Measurements**: none of its own.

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

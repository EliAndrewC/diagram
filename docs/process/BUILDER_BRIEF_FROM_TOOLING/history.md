## 2026-11-28: a fifth kind, the fix-up (461 T155)

- **Weighed**: a red batch's one builder briefed by hand; the command gaining its kind.
- **Taken**: `fixup` is a kind `marker_borne_out` knows, briefed for the lane's entry alone, `REPAIR=r<n>`.
- **Rejected**: the four kinds alone, none of which takes its tree at the batch as carried; the task records no other reason.
- **Reopens**: the lane no longer owing a red batch one builder.

## 2026-11-29: one sizing for the brief and the ranking (461 T200)

- **Weighed**: the ranking naming a task whose brief the sizing refuses; one test both ask.
- **Taken**: one test, in `sized_first`.
- **Rejected**: two, under which 461 T162 stood first for two hours while its brief was refused and 22 briefs passed it on an escape.
- **Reopens**: a pick the brief refuses for its size.

## 2026-12-01: two more sizing refusals weighed on a week of briefs (470 T10)

- **Weighed**: refusing a measurement of more than one job; joining the numbered form `(n)` to `measurement_edits_nothing`; neither.
- **Taken**: neither; `sized_first` and `measurement_edits_nothing` stay as they were.
- **Rejected**: the job rule, whose one case in 906 briefs was a sound bundle of two measurements, a measurement with a build having come as
  `KIND=fix`; the numbered form, which would have refused 4 of 31 measurement briefs, none ordering an edit.
- **Reopens**: a measurement brief whose builder edited source on an order the rule did not read.
- **Measurements**:
  - 2026-12-01, 906 briefs of a week (`docs/process/BUILDER_BRIEF_FROM_TOOLING/measurements/2026-12-01/470-t10-brief-sizing-week/`).

## 2026-12-02: a brief sent to a builder that has reported (470 T15)

- **Weighed**: the knob `builder-reuse` (462 T588) held by the session's document alone; the guard reading `SendMessage` too.
- **Taken**: the guard reads it: `reuse_by_knob`. Answers RN-103 with `reuse_by_knob`. Answers RN-119 with `reuse_by_knob`.
- **Rejected**: the document alone, since nothing refused a marked message while the knob was `fresh`.
- **Reopens**: the knob's record moving its default to `warm`.

## 2026-12-04: the builder's own agent (470 T107, 470 T116)

- **Weighed**: a note of the command asking for the agent type 470 T103 defined; the guard refusing another type; the same for a workflow's
  `agent()` call, which let a general-purpose builder through while it refused the right type.
- **Taken**: the guard refuses it on both roads: `builder_agent`.
- **Rejected**: the note alone, under which a general-purpose builder still loaded both `CLAUDE.md` files.
- **Reopens**: the `builder` agent no longer launching without the root `CLAUDE.md`.

## 2026-12-05: a brief that asks to build on another task's commit (468 T242)

- **Weighed**: the hand-in taking a moved tree's work from the commit it stands on; the brief refused the line that moves it.
- **Taken**: both; the refusal is `no_build_on`.
- **Rejected**: leaving the brief's line to the session, whose order to build on another task's commits had made 468 T241's
  hand-in conflict in three files.
- **Reopens**: a builder that must work on another task's unlanded commit, which `BLOCKS=` cannot order.

## 2026-12-07: a target handed in is no new mechanism (477 T155)

- **Weighed**: `mechanism_split` sizing a target that `staging` holds and `develop` lacks as new; saying the task waits for its promotion.
- **Taken**: such a target counts as known, and the task waits for its promotion: `mechanism_split`.
- **Rejected**: two builders for a mechanism already built.
- **Reopens**: a task's line refused as a mechanism for a target some branch of the lane holds.

## 2026-12-12: only an order to build on a commit (477 T386)

- **Weighed**: `no_build_on` refusing any line that names another task; refusing only one that asks the builder to check out, merge,
  cherry-pick or build on a named commit or task branch.
- **Taken**: the order alone, in `no_build_on`.
- **Rejected**: the wider reading, which had refused notes that only named a case, a report or a waiting decision.
- **Reopens**: a builder's HEAD moved on a brief line the rule passed.

## 2026-12-13: a tree the session's own builder works (477 T489)

- **Weighed**: the status tool alone telling the session what is live; the command refusing a hand brief into a tree whose holder is alive.
- **Taken**: the refusal, in `one_builder_a_tree`, its escape `HOLDER_OK`.
- **Rejected**: the status tool alone, which had said nothing was live while the first builder worked, so a second was briefed beside it.
- **Reopens**: `HOLDER_OK` taken for a builder that was at work.

## 2026-12-16: the command's own integrate line (477 T598)

- **Weighed**: `no_build_on` refusing the line `make builder-brief` itself writes for an integrate repair; passing that line.
- **Taken**: the line passes, in `no_build_on`.
- **Rejected**: refusing it, since the line is the command's own and asks the builder to build on nothing.
- **Reopens**: another line of the command's own refused by the guard.

## 2026-12-16: a tree the runner's builder works (477 T611)

- **Weighed**: refusing by the lane's dispatch line alone (477 T484), which is written only once the builder has started; a lock over the
  runner's briefing, with the launch record read at the brief and at the dispatch.
- **Taken**: the lock and both readings: `one_builder_a_tree`. The two at the command have no escape.
- **Rejected**: the dispatch line alone, under which 485 T126 got a second builder while the runner's was still starting; an escape at the
  command, since briefing beside a live builder is the defect itself.
- **Reopens**: two builders found in one tree.

## 2026-12-18: small tasks offered together (489 T93)

- **Weighed**: the run list offering small tasks as a bundle, or raising `JOBS_MAX`; neither.
- **Taken**: neither: `bundle_whole` stays the session's to ask and `JOBS_MAX` stays 3, in `sized_first`.
- **Rejected**: offering them, which would have saved 1.6 to 6.4 hours of 285, with more tokens spent carrying the first task's context than
  the saving is sure to return.
- **Reopens**: a small task's fixed steps passing 17 minutes, or half the small tasks among the last 500 landed having an open
  partner, the minutes, the share and the window all GUESSes.
- **Measurements**:
  - 2026-12-18, 406 one-task builders of a week (`docs/process/BUILDER_SCHEDULING_POLICY/measurements/2026-12-18/489-t93-fixed-cost/`).

## 2026-12-22: a stopped builder's task briefed again (501 T68)

- **Weighed**: asking `mechanism_split` again when a task whose builder stopped at its context cap is briefed again in the tree it holds;
  asking it at the first brief alone.
- **Taken**: the first brief alone, in `mechanism_split`.
- **Rejected**: asking again, since the task was sized when it was first briefed (commit a237db333e, in its comment on the test in
  `rust/gate/crates/task_brief/src/builder_brief.rs`; T68's plan section says only that the brief is not sized again).
- **Reopens**: a task briefed again that stops at the cap a second time.

## 2026-12-23: a repair's block fitted to the cap (491 T75)

- **Weighed**: shorter standing words in a repair's block; its reading cut to the room left; the marker naming the lane's entry in
  place of its tasks; a second line of its own where the task list alone passes the cap.
- **Taken**: the first, the second and the last, in `block_short`.
- **Rejected**: the entry in the marker, since the tree's check, the confinement and the lane's runner each read the tasks from it.
- **Reopens**: a repair briefed again that the prefix guard refuses as a repeat.
- **Measurements**:
  - 2026-12-23, the 702 entries of the lane's `repairs.jsonl`, each block built and counted: 273 at 2,000 characters or more before; after,
    37, each by its task list, and none with 2,000 after its first line.

## Where the code and the text disagreed at the close-out (502 T63, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `judge` in
  `builder_brief_hooks.rs` (502 T99): the coverage note's escape, `COVERAGE_ASK_OK`, ends the reading before `measurement_edits_nothing`
  is asked. `PULLED` in `builder_brief_hooks.rs` (502 T99): a line that only reports a `git` merge or checkout of a named commit is
  refused under `no_build_on`.
- **Taken**: the text stands, decided before the conversion (451 T334 for `measurement_edits_nothing`; 477 T386, the order alone, for
  `no_build_on`), and the code is to follow, filed as 502 T99.
- **Rejected**: the text brought to the code: it would let a measurement brief that orders a fix through on the coverage note's escape,
  and would take back 477 T386's choice of the order alone.
- **Reopens**: the guard log shows measurement briefs sent on `COVERAGE_ASK_OK` whose `Job <n>` fix had to be made by that same builder
  for its coverage figure to be taken; a builder's HEAD moved on a `git` line that read as a report (502 T99).

## 2026-12-23: the guard brought to the text (502 T99)

- **Weighed**: for `no_build_on`, a `git` command read as an order by where it stands in its line; every one refused but those a list of
  reporting words marks. For `measurement_edits_nothing`, the coverage note's escape opening the coverage rule alone.
- **Taken**: the order by its place, in `no_build_on`, for a `git` command and for a tree's HEAD moved; the escape held to its own rule,
  in `measurement_edits_nothing`.
- **Rejected**: the list of reporting words by itself: a report can be worded in any way, and each new wording would be refused again.
- **Reopens**: a builder's HEAD moved on an order the place did not show.

## 2026-12-07 to 12-21: a task whose line says it is built (477 T159, T333, T600, 501 T22)

- **Weighed**: a fix-up or repair ticking the filed task whose work it did; the pick passing over a task whose check already holds; the
  brief refusing a task whose line names evidence of being built. Then, as the refusal met lines that named a repair for another reason,
  which repairs count.
- **Taken**: the refusal, `built_already_refused`, after two tasks were each briefed only to be withdrawn (481 T22 and T07a). It was
  narrowed three times: by the line's own words and the files the repair touched (477 T333), by where in the line the repair stands (477
  T600), and by whether the feature's tasks named it when it was handed in, a taking of main never counting (501 T22).
- **Rejected**: the fix-up or repair ticking the task, which catches neither case: 481 T22 never stood in the fix-up's tree, the batch as
  carried, and T07a became a task an hour after its repair was handed in; the pick alone passing over it, since both were briefed by hand
  and the pick could not read T07a's id (commit 48a684af29; the ranking passes such a task over as well now); every repair a line names,
  which refused 477 T314 and T306 on 2026-12-09, then 477 T586, T599 and 485 T123 on each of the runner's tries; the time the task was
  filed in place of the time its words were written, which would have cleared 481 T07a, the case the rule is for (501 T22).
- **Reopens**: `BUILT_OK` taken on more than 1 in 100 of the last 500 tasks (a GUESS; no source names a trigger), or a builder
  withdrawing a task whose line named the work's own repair.
- **Measurements**:
  - 2026-12-21, every open task line added since 2026-12-01: nine named a repair so, seven of them one handed in; one was built by it.
    The refusal then stood on that one and on three it should have passed (501 T22's plan section).

## 2026-12-12: a conversion's source notes (477 T410)

- **Weighed**: a fix round reading every source again; the converting builder leaving notes that the round reads instead. It is one of four
  cuts in a conversion's time that the GM approved on 2026-12-12 (483's `request/04-the-gm-on-one-procedure-for-every-kind.md`).
- **Taken**: the notes, their file named by the brief: `source_notes_named`.
- **Rejected**: the reading again, for its cost.
- **Reopens**: a fix round that read its notes and still opened most of the sources they list.

## 2026-12-25: two rules the card did not state (528 T55)

- **Weighed**: this card for what the command does with a task already built and with a conversion's notes; for the notes,
  `DECISION_FILES_HELD_TO_FORMAT` too, and for the built task `BUILDER_SCHEDULING_POLICY`, whose ranking passes it over.
- **Taken**: this card for both: each is the brief carrying, or refusing for want of, what its builder needs, weighed with the block and
  the sizing.
- **Rejected**: `DECISION_FILES_HELD_TO_FORMAT`, whose rules hold a decision's own files, and the notes are none of them;
  `BUILDER_SCHEDULING_POLICY`, since a task briefed by hand meets the refusal with no ranking asked.
- **Reopens**: the notes read by something other than a brief, or the refusal moved out of the command.

## 2026-12-25: a documents-only task is no mechanism (527 T09)

- **Weighed**: `mechanism_split` reading 524 T20 and T23, two corrections of one page, as new mechanisms, since each names a command the
  page got wrong; each was built whole as a build half, and nothing finished it. A line of kind `docs` passed, against leaving such lines
  to `SIZING_OK`.
- **Taken**: the kind tag: a line tagged `docs` names no mechanism, for the command, the queue's flag and the ranking's kind alike.
- **Rejected**: `SIZING_OK`, which the lane's runner never gives.
- **Reopens**: a task tagged `docs` that builds a command or a guard.

## 2026-12-25: a brief's most jobs is a setting (499 T83)

- **Weighed**: the most jobs as a constant that three readers share, or as a recorded setting they all read.
- **Taken**: the setting `brief-jobs`, in `sized_first`, its default the 3 it was. The command, the ranking and the guard read the one record.
- **Rejected**: `MEASURES_MAX` as a setting too: nobody has asked to move it.
- **Reopens**: a count set higher hands off unfinished as often as four jobs did.

## 2026-12-25: its escapes and false refusals reopen it by a share, not at one (S1732)

- **Weighed**: any one escape or false refusal, as the trigger stood, or a share of the last landed tasks, as `task_share_thresholds`
  (`docs/process/process-format.md`) asks. One case says nothing of how the decision works.
- **Taken**: more than 10 of the last 500 landed tasks, the 1 in 50 this file's first entry gives `BUILDER_BRIEF_OK`, now for all its
  escapes together and the refusals of a right brief.
- **Rejected**: leaving out the close-out's fix round, 167 of the week's 308 escapes, a dispatch the tooling itself orders: an escape
  that must be taken so often is what the line is there to show.
- **Measurements**: by the method of `specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1719-escape-triggers/`.
  - 308 escapes in the seven days to 2026-12-25T22:00Z over 1,510 landed tasks; 26, 275 and 7 in its three windows of 500, newest
    first, so it stands past the line in two of them, the newest one too. Refusals of a right brief were not counted.
- **Reopens**: the fix round no longer needing the escape, which would leave a smaller share to set the line by.

## 2026-12-26: a marker the claims round quotes is no marker of its own (S1220)

- **Weighed**: `dispatched` alone told to pass the claims round, or the round ruled out where the marker is read. `builders_only` passed it in
  `verdict`, and every other reader of the marker took the quoted one for the round's own: the refusal by type, the confinement, the
  context cap, the count of live builders.
- **Taken**: `l7r_lane_facts::builder_brief::parse` answers none for a prompt that `claims_round` knows by its opening words. The rule
  stands as it was; the code now keeps it.
- **Rejected**: `dispatched` alone, which leaves the same misreading in the other readers.
- **Measurements**: found by reading, and shown by a test that failed on the old code. No such dispatch is on record: none of the 44
  refusals `make guard-log` lists from 2026-12-01 to 12-26, nor of the first rows of the 23,308 agent transcripts kept since 2026-11-16.
- **Reopens**: a builder's own brief that opens with those words, which would then be held by nothing.

## 2026-12-28: notes written before the hold are named (S1884)

- **Weighed**: the first attempt at this. A brief named only what was written since its tree was taken, so the notes of 529 T01's builder were
  not in the brief of its repair r729, made after the tree's release. Every file of the task older than the hold could be named, or its notes alone.
- **Rejected**: every file: a handoff of an earlier hold tells of a tree that is gone.
- **Taken**: `notes_named`, for a task's brief and a repair's.
- **Reopens**: a builder misled by notes its task has outgrown.

## 2026-12-28: a context cap's handoff ends its builder (S1983)

- **Weighed**: a further attempt after S2138, not enough because it lets the run list's brief pass where no builder is in the tree and left
  the reading of the handoffs wrong: one named by the task and session alone counted for nothing, as when S1947 stood refused. The file's
  name alone read more widely, against the tree's path in its opening, as the brief's own list of handoffs reads it.
- **Rejected**: the name alone, which another feature's task of the same number shares.
- **Taken**: one reading for both, `run_held::handoffs`: `one_builder_a_tree` stands as it was.
- **Reopens**: a tree refused for a hand brief whose builder left a handoff, or a second builder let in beside one that wrote its handoff and worked on.

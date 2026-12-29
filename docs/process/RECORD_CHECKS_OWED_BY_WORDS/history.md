## A check reads a bundle (2026-09-26, 250)

- **Weighed**: what a record check costs. An agent's context was mostly the instructions attached to the files it opened, not the record
  (250 research, Finding 2).
- **Rejected**: leaving the instructions out at launch alone, as before: that drops the copy given at launch and none of those attached
  when a file is read.
- **Taken**: `bundle_not_repository`. Reading copies cut one check's peak context by 70% (250 research, Finding 2: one run a leg, so its
  direction is sure and its size is not).
- **Reopens**: instructions no longer attached to a file an agent reads.

## Owed by the words that changed, and refused both ways (2026-10-02, 311)

- **Weighed**: which checks an edit owes, on the GM's words that an uncited intro should not re-run the checks that read sources, that a
  formatting tweak must not re-run them all, and that the right thing be enforced (311's request).
- **Rejected**: every check on every new or changed entry, the written rule until then: two registry sweeps that moved the words of 163
  and 911 write-ups would have owed 171 and 2,110 checks (311 research R2).
- **Rejected**: `intro-check` whenever the opening paragraph changes (311's spec, Decisions Recorded): it would be asked of most questions
  in a sweep.
- **Rejected**: `record-format` alone for every unmarked block, as first proposed to the GM: new uncited prose may carry a historical
  claim, so it is kept for the marked intro only (311's spec, Decisions Recorded).
- **Rejected**: an answer committed beside the question (311's spec, Decisions Recorded): it would change a file for each check and conflict
  between trees.
- **Rejected**: a `source-reader` bundle never refused, the plan's first form: a read declared `NEW` passes instead (311's plan, review 1).
- **Taken**: `words_compared`, `change_owes`, `answer_at_words_read`, `push_refuses`, `unowed_bundle_refused`, `owed_notes_only` and
  `unowed_dispatch_refused`.
- **Reopens**: a check that finds a fault in words the listing said owed nothing.

## An answer holds for what the check read (2026-10-11, 352; 2026-10-19, 395 and 397)

- **Weighed**: whether a unit whose words moved, but not the words its check judged, is owed again. The round arbiter ruled each case.
- **Rejected**: a full round on all 43 notes owed `quote-check` again: those owed it only because another sentence of their block had
  changed, their own quotation and claim the same, stood as answered SUPPORTS (`ask:395-round3-all`). And two notes
  were owed a third read for passages their reader had itself quoted (`round:source-reader|q:0263@3`).
- **Taken**: `answer_stands`: first a `source-reader` note re-worded in English (352), then `quote-check`'s claim sentences (395) and the
  reader's own passages (397).
- **Reopens**: a note that stood answered so and is later found not to support its claim.

## A round's own EDITs owe no round (2026-10-11, 335 and 375 D26; 2026-10-18, 385 T21; 2026-11-23, 451 T188; 2026-12-07, 477 T123)

- **Weighed**: whether a check's fix, applied word for word, is a change the check must read. The arbiter ruled a further round would only
  confirm the check's own text (`ask:t05-lane-popup-round3`).
- **Rejected**: an answer recorded later covering an earlier check's unit too: that check never read those words (375 D26).
- **Rejected**: a pop-up's check after the round's settled too: it reads the edited words next (375 FR-019).
- **Rejected**: every finding owing the other checks again: on the GM's words of 2026-11-23, only one that something is wrong may (451
  T188).
- **Taken**: `own_edits_settle`: a round's own unit (335), but for a `record-format` unit whose EDIT brings in a word the round never ruled
  on (commit 8d4daf1783, which states the exception and gives neither a reason nor what was weighed); in a pop-up's order, a check before
  the round's, whatever the EDIT (375 FR-019, D26), an EDIT applied by hand (385 T21), a wording EDIT (451 T188) and a punctuation variant,
  after three commas owed four units again (477 T123).
- **Reopens**: a settled unit whose applied EDIT is later found wrong.

## The listing says what is answered (2026-10-17, 385 D12; 2026-11-25, 451 T241; 2026-12-14, 477 T520)

- **Weighed**: why a session dispatched, or chased, checks that were already answered, and how a pop-up that was owed came to be missed.
- **Taken**: `listing_marks_answered`: the marks (385 D12), the closing line, after a pop-up in a listing of 43 units was lost to a read
  of its tail (451 T241's plan section), and the same marks between two revisions, after 48 units were taken for unanswered (477 T520).
- **Reopens**: an owed unit missed by a session that read the listing.

## An absence note owes no reader (2026-10-18, 385 T42)

- **Weighed**: what `source-reader` could read of a note that says no source was found (385 D57).
- **Taken**: `absence_note_unread` (385 D57).
- **Reopens**: an absence note that quotes a page.

## A moved link owes the check that opens it (2026-10-20, 407)

- **Weighed**: 27 notes re-pointed to their exact pages, which owed nothing.
- **Rejected**: the link in every note's fingerprint: every recorded answer would go stale.
- **Taken**: `moved_link_owes`, carrying out 407's spec, approved by the GM on 2026-10-19: a re-pointed note passes `quote-check`,
  READABLE on the page it links (User Story 1, scenario 4; FR-004).
- **Reopens**: a re-pointed note whose passage is not on its new page.

## An answer from another builder's code (2026-11-23, 451 T197; 2026-11-24, 451 T224 and T225)

- **Weighed**: answers judged by a tool built from a tree that held unlanded code.
- **Rejected**: every changed file counted: it refused a landing over 53 answers, 49 of them for another tool's code and a document
  (`ask:mixed-build-53-record-answers`).
- **Rejected**: comparing with the landing's last commit alone: each later commit owed the day's earlier answers again
  (`ask:stamp-reads-committed-code-as-mixed`).
- **Taken**: `foreign_build_reasked`, narrowed to the code that can run in an answer (T224) and to code no commit of the landing holds
  (T225).
- **Taken**: with no source that weighs it, the `source-reader` exception. 397's rule, that a note holding only what its reader read or
  quoted is not owed again once `quote-check` is answered (commit 92a59b3e2b), is asked after T197's and passes the units T197 asks
  again too (commit 58d77915bf).
- **Reopens**: an answer that stood and was judged by code never landed.

## A hand-in reads its own delta (2026-11-27, 461 T34)

- **Weighed**: a hand-in refused for units that other builders' changes, applied before it, owed.
- **Rejected**: the merge base with `main` at the hand-in as at the push.
- **Taken**: `words_compared` takes the base the hand-in names.
- **Reopens**: a unit no hand-in was asked for that a landing then refuses.

## A hand-in onto `staging` asks no record gate (2026-11-29, 462 T592)

- **Weighed**: which of the first pass's checks a builder's hand-in onto `staging` should run, on the GM's ruling of 2026-11-29 that they
  belong at the promotion of `develop` to `main` (462's request).
- **Rejected**: the first pass kept at that hand-in, each check skipped where the delta cannot fail it, as the task was first filed.
- **Taken**: `push_refuses` leaves that hand-in out; the promotion asks the gate once, for `main`.
- **Reopens**: a unit found unanswered at the promotion that its builder could have answered at the hand-in.

## An answer that stands at other words (2026-12-07, 477 T127)

- **Weighed**: a batch refused three times for a unit already answered at `develop`'s later text, the refusal not saying so.
- **Rejected**: recording the answer against the batch's text, which the check did not read.
- **Taken**: `answered_elsewhere_named`.
- **Reopens**: a batch refused again after it formed on `develop`'s tip.

## An accepted round answers its units (2026-12-14, 477 T534)

- **Weighed**: the units a page queue's rulings had closed, 4 and 22 of two queues, recorded by hand so that the next batch could pass.
- **Rejected**: a continue answering too, as the task first asked: it lets another round run.
- **Taken**: `accepted_round_answers`, held to what the ruled round read and to the words it was ruled on: two rulings said that a later
  edit, or a sentence left unread, stays owed.
- **Reopens**: a unit answered so that no round had read, or a ruled unit the 600 seconds left out.

## The listing reads each page once a run (2026-12-23, 502 T88)

- **Weighed**: the time of a listing that read and parsed the same pages again for each pop-up, tagged item and new page.
- **Rejected**: a store of what a tree has not changed since its last run: it would spare 131 of 1,033 samples of the profile and 0.4 s of
  4.4 s of git calls (502 T88's plan section).
- **Taken**: one read and one parse a run, with the same units owed: from 55-67 s to 20-33 s on 4,144 units, processor time from 34-45 s to
  14-15 s, at a load of 57 to 67 (502 T88's plan section).
- **Reopens**: more than 5 of the last 50 landed tasks (10%, a GUESS) whose listing took past ten seconds (a GUESS), with those two the larger
  part of a run.

## Converted, a rule a line (2026-12-24, 523 T90)

- **Weighed**: which part of the shared row is this decision's, and what stands where the code does less than was decided.
- **Rejected**: the modals' half stated here: it is `MODAL_ENTRY_DRIFT_CHECKED`'s. The same guard's wait on a task's decisions and its hold
  on a round are `CHECKS_DECIDE_THEN_FREEZE`'s and `ROUND_ARBITER_RULES_AT_TRIPWIRE`'s.
- **Rejected**: the text brought to the code where an escape's reason reaches no log (`unowed_bundle_refused`), no ruling having asked for
  it: filed as 524 T55.
- **Rejected**: `change_owes` left saying that an intro removed owes `record-format` too, as 311's FR-004 decided: the round arbiter ruled
  that the text say what the code does (`ask:RECORD_CHECKS_OWED_BY_WORDS-drift`), the code's shortfall filed as 524 T52.
- **Taken**: the row's rules as they were decided, with what later features added.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-24T15-33-56Z/` - in 30 days the push refused 28 times, no `RECORD_CHECKS_OK` since 2026-10-13; 36
    dispatches not owed were refused and 13 escaped, 8 of those on 2026-12-23 with one reason.
- **Reopens**: a rule of the old row that neither directory holds.

## A re-run's wording finding: applied, or held (2026-11-25, 451 T232 and T249; placed 2026-12-24, 524 T63)

- **Weighed**: a pop-up passed in the morning and faulted in the afternoon on the same text, the fix owing a later check again (451 T232).
- **Weighed**: which decision owns it: this one, `CHECKS_RERUN_ONLY_WHAT_CHANGED`, `LATER_ROUND_READS_DIFF`,
  `ROUND_ARBITER_RULES_AT_TRIPWIRE` and `CHECKS_DECIDE_THEN_FREEZE`.
- **Taken**: `rerun_wording_held`, here, first for pop-ups (T232), then for a question's wording checks (T249): the same rule as
  `answer_stands`, that an answer holds while the words it read stand.
- **Rejected**: a re-run's factual EDITs held too: a wrong fact would stay on the page.
- **Rejected**: `CHECKS_RERUN_ONLY_WHAT_CHANGED`: it chooses which of the gate's checks a fix-up runs again, not what a second answer does.
- **Rejected**: `LATER_ROUND_READS_DIFF`: it hands a spec's reviewer the diff; here no word has changed.
- **Rejected**: `ROUND_ARBITER_RULES_AT_TRIPWIRE`: it stops a round past a count, and this holds at the first re-run.
- **Rejected**: `CHECKS_DECIDE_THEN_FREEZE`: its `round_edits_alone` says when a round's EDITs may go in, not which of them stand.
- **Reopens**: a held wording EDIT later found to have been a wrong fact.

## A bundle from a tree behind `develop` (2026-12-15, 477 T550; placed 2026-12-25, 528 T64)

- **Weighed**: on 2026-12-14 two bundles were built before the tree took another task's edits, and their `quote-check` and
  `record-format` answers had to be redone. Refuse, or take `develop` first.
- **Weighed**: which decision owns it: this one, `WORK_COMPARED_WITH_DEVELOP` or `CHECKS_DECIDE_THEN_FREEZE` (528 T64, by finding 03.17 of
  `specs/528-undocumented-process-decisions/findings/HOOK_SUITES_RUN_BY_CHANGE.jsonl`, which proposed this one).
- **Taken**: `stale_tree_bundle_refused`, a refusal, here: `answer_at_words_read` ties an answer to the bundle's words, so what a bundle
  may hold is weighed with it.
- **Rejected**: the bundler taking `develop` itself, whose merge and conflicts are the session's.
- **Rejected**: `WORK_COMPARED_WITH_DEVELOP`: it says which branch a delta is read from, not what a check may be handed.
- **Rejected**: `CHECKS_DECIDE_THEN_FREEZE`: it holds a page still while a check runs, and this asks before one starts.
- **Reopens**: a check's answer redone because its bundle held text `develop` had replaced.

## A link moved after its note was checked on the branch (2026-12-25, 527 T50)

- **Weighed**: a note new or reworded on a branch and checked there, whose link then moved with no word changed: it owed nothing, because the
  link joined the fingerprint only where its move was the note's first occasion.
- **Rejected**: the link in every note's fingerprint, again: every recorded answer would go stale.
- **Rejected**: the links kept apart from their words: words read at one page and a link read beside others would add up to an answer no
  check gave.
- **Taken**: `moved_link_owes` reaches a move since the answer; `answer_at_words_read` takes the link from the bundle, and
  `own_edits_settle` covers a link the round's own EDIT moved.
- **Reopens**: a note landed with a link no check opened.

## The store of the parsed notes, asked again (2026-12-25, 511 T56)

- **Weighed**: the store declined on 2026-12-23, over a working day since: 97 listings on 2026-12-24, median 101 s
  (`docs/process/RECORD_CHECKS_OWED_BY_WORDS/measurements/2026-12-25/511-t56-record-owed-day/results.md`).
- **Rejected**: the store. The notes parse and the `git log` are 39% to 40% of a usual run's processor time and 9% of a wide one's, not the
  larger part; much of the day's time is the wait for a place.
- **Taken**: three cheaper changes, filed as S145, S146 and S147.
- **Reopens**: a median past ten seconds (a GUESS) with those two over half of a run's processor time.

## The boxes of a physical task (2026-12-26, S1900)

- **Weighed**: the boxes left to the workflow's guide, a decision of their own, or a rule here.
- **Taken**: `task_boxes`, here: they say which checks a piece of research owes, as the rest of this card does. No behavior changes.
- **Rejected**: their own: a check added to the record would be weighed in both.
- **Reopens**: a check of the record that a task owes and no box asks.

## A check that had nothing to read (2026-12-26, S125)

- **Weighed**: three closed tasks whose box said in words why a check did not run (504 T08, 506 T05, 507 T08): the box ticked with a
  reason, the box left open with an answer, or the box left out.
- **Taken**: `box_none_owed`, the box left open with its answer, as `RESEARCH_WAITS_ON_SWITCH.boxes_answered` does. The source-reader that 504 T08
  and 507 T08 did owe was run: four claims, all read in their sources.
- **Rejected**: a tick with a reason: it says that the check ran.
- **Rejected**: the box left out: a forgotten check would look the same.
- **Reopens**: a check found owed at a task's close whose box said that none was.

## The project's own tools and the gate's programs (2026-12-29, 532 T93)

- **Weighed**: a further attempt after 451 T224, not enough because of a plain bug, no test asking a path of the folders made since. The
  rule knew another crate's code by `rust/gate/crates` and `rust/guard` alone, so an uncommitted file of
  any package under `rust/maps` or `rust/gate/programs` counted as code of every answer. Seen in a test on the old code, in no log.
- **Rejected**: leaving both folders out whole: `rust/maps/bundles` records the answers of an accepted round, `rust/maps/landing` runs the
  claims commands, and the programs `rest` and `common` hand the verbs on, so their code can run in an answer.
- **Taken**: both folders are other crates' code, the project's read from its list `tools`; the two tables name those four.
- **Reopens**: a program that records an answer and that neither table names.

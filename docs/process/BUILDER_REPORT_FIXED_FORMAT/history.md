## Free reports, or fixed fields (2026-11-26, 451)

- **Weighed**: reports as each builder wrote them, a median of 4,415 characters, against a fixed short form.
- **Taken**: `fields_fixed`, `unused_left_out` and `caps_held`: fourteen reports put into the form came to 55% to 98% of their length with
  nothing used lost (`docs/process/BUILDER_REPORT_FIXED_FORMAT/measurements/2026-11-26/report-format/m14r-results.md`). The GM had approved
  it in advance, if it proved shorter with nothing lost: `specs/503-top-level-tidy/rulings-2026-11-25.md` and
  `specs/503-top-level-tidy/rulings-2026-11-26/part-2.md`.
- **Rejected**: the form pasted into every brief, which would cost about half of what it saves.
- **Reopens**: one report among twenty from which the session lacked something it needed.

## The report in the chat, or in a file (2026-11-30, 464 T104)

- **Weighed**: each report of 40 to 80 lines as the final message, against a file and a headline.
- **Taken**: `headline_only`: over 30 reports that day were the largest share of the session's tokens.
- **Reopens**: the session opening most of the files it is given.

## A gap told in the plan, or in the report (2026-12-20, 494 T42)

- **Weighed**: a part not built explained wherever the builder chose, against a field for it.
- **Taken**: `unbuilt_named`: 5 of 40 reports were silent on such a part (489 T92).
- **Rejected**: a refusal at the hand-in for now, until the field has run and the silent parts are counted again.
- **Reopens**: that count.

## A format file with an audit entry, or a decision (2026-12-22, 503 T42)

- **Weighed**: the format standing with its audit entry alone, against a decision it cites.
- **Taken**: a decision (503 request.md, 2026-12-22).
- **Reopens**: the session given another way to learn what a builder did.
- **Measurements**: whether the reports keep the form
  - `2026-12-22T22-18-38Z`: of 2,887 reports, median 2,818 bytes, longest 10,530; each older field stands in 2,876 or more,
    `NOT BUILT`, two days old, in 301

## A page of its own, or printed by the checks (2026-12-28, S2531)

- **Weighed**: the page read by every builder, which its reader refused (BUILDER_STEP_WEIGHED), against the form printed by each kept green of the checks.
- **Taken**: printed, with `fields_fixed` and the other rules unchanged in what they ask.
- **Reopens**: a report that lacked a field because its builder had no green run.

## A gate on the unbuilt parts, or the field alone (2026-12-25, 499 T63)

- **Weighed**: a refusal at the hand-in where a part of the task line is not accounted for, against the field as it stands.
- **Taken**: the field alone; no rule changed. With it 2 of 40 tasks were silent on a part, 5 of 40 before
  (`docs/process/BUILDER_REPORT_FIXED_FORMAT/measurements/2026-12-25/not-built-recount/results.md`).
- **Rejected**: the refusal. All 40 reports held the field, so a check that it is there refuses none, and a tool cannot tell that a clause was
  overlooked.
- **Reopens**: a silent part that costs a duplicate task or a defect, or 5 or more silent tasks in a later 40.

## Three lines for a small change (2026-12-25, S1839)

- **Weighed**: every field for every change, against the three that something reads: the runner reads the state and what the session must
  do, and a part not built is said nowhere else.
- **Taken**: `small_change_three_lines`. Such a change is under ten code lines, so its commit and its plan section say the rest.
- **Reopens**: a small change's report that left the session without something it then had to look up.

## The report in a turn of its own, or with the hand-in (2026-12-27, S2220)

- **Weighed**: after its hand-in each of 24 small tasks' builders took exactly two turns, the report and the last message; 347 builders of
  all sizes took two or more in 318. The report as it was, or written by the hand-in's own command.
- **Taken**: `written_with_hand_in`. `docs/instructions/builder/common-end.md` says it, which every builder reads; the brief has no room, near its
  2,000 characters.
- **Rejected**: the hand-in writing the report itself: it would need every field as an argument, for the same turn saved.
- **Reopens**: a report that says handed in where nothing was.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-27/s2220-builder-turns/results.md`.

## The Write tool still named beside the hand-in's command (2026-12-27, S2232)

- **Weighed**: a further attempt after S2220, not enough because of a plain bug: it added the new words to
  `docs/instructions/builder-report-format.md` and left "WRITTEN, with the Write tool" three lines above them.
- **Taken**: the old words out, so that the page says `written_with_hand_in` alone. No rule changed. The Write tool is named there now only as
  what the context cap lets through.
- **Reopens**: a page a builder reads that gives the report a call of its own after a hand-in.

## The report's text after `&&`, or in a scratch file first (2026-12-27, S2233)

- **Weighed**: the text written after `&&`, which a refused hand-in never reaches, against a scratch file that the same command writes
  first and `&& cp` puts in place.
- **Taken**: the scratch file; `written_with_hand_in` stands as it was, since the report still appears only where the work was handed in.
  S2220's builder, the first to follow that rule, was refused twice and sent its whole command, 3,610 and then 3,897 characters, both times
  (its transcript, 2026-12-28T02:56Z).
- **Rejected**: the report written in a call before the hand-in, which is the turn S2220 took out.
- **Reopens**: a report in place that is another task's, or an older text than the hand-in's.

## A late find left to the session, or filed by its builder (2026-12-28, S2577)

- **Weighed**: 27 of the 154 run-list builder ends that woke the desk or the session in three days asked for a filing. The hand-in had
  freed the tree, or `ALREADY_BUILT=` wanted it unchanged. The session files them, or the builder does.
- **Taken**: the builder. `ALREADY_BUILT=` files what the tree holds first, and the hand-in's reply and
  `docs/instructions/builder-report-format.md` say that a freed tree still files. That was so since 464 T147, and no builder was told.
  No rule changed.
- **Rejected**: the hand-in filing what the report lists, since a filing asks for fields that a report does not hold; a scratch tree for the
  late filing, since no tree is handed out while its launched builder lives.
- **Reopens**: a late filing found in another builder's work.

## The report's text in a call of its own beside the hand-in's (2026-12-28, S2543, S2539)

- **Weighed**: a further attempt after S2220, S2232 and S2233, not enough because of other reasons: S2233 mended a refusal by `make
  builder-done` alone, and a guard refuses the whole call before any of it runs, so the scratch file was never written. In nine hand-ins what
  the context cap's band refused was the very `cp` of the report that the form asks for.
- **Taken**: `written_with_hand_in` changed: the text in a call of its own, sent in the same message as the hand-in's, so it costs no turn.
  `BUILDER_CONTEXT_CAP.wrap_up_band` lets that `cp` through, and the `[` and `git log` that four more hand-ins held.
  For S2220's figure, 3.19 turns from the last hand-in on: 145 of 325 builders whose hand-in went through wrote its commit into the report
  afterwards, a turn the form had never said was not wanted. It says so now.
- **Rejected**: the text in a message of its own before the hand-in, the turn S2220 took out; the band's `cp` alone, which leaves the text lost to
  every other guard.
- **Reopens**: a hand-in sent before its text's file stands, or a report's text sent again after a refusal.
- **Measurements**: `docs/process/BUILDER_REPORT_FIXED_FORMAT/measurements/2026-12-28/s2543-after-the-hand-in/results.md`.

## A document written after the green is checked in the hand-in's own call (2026-12-28, S2473)

- **Weighed**: a further attempt after S2219 and S2230, not enough because the first told only the questions and the record beforehand, and
  the second freed a standalone task's own text alone, since the checks read every other document. From 02:45Z to 23:40Z 37 of 247 refused hand-ins had a green that documents written since had ended, 14 of the last 36: the largest cause left.
- **Taken**: `written_with_hand_in`: the form printed on each green says to open the hand-in's call with `make builder-checks &&` in that case.
- **Rejected**: the hand-in running those checks itself: the GM ruled on 2026-12-23 that it only confirms (516 T01).
- **Rejected**: the checks opening every hand-in's call: most have nothing written since, and would read the tree and the form again for nothing.
- **Reopens**: the form read and the hand-in still refused for documents that moved.
- **Measurements**: `docs/process/BUILDER_REPORT_FIXED_FORMAT/measurements/2026-12-28/s2473-refused-hand-ins/results.md`.

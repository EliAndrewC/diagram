## A moved section names its modals, and the push refuses (2026-09-12, 234)

- **Weighed**: how a modal is held to the research it was written from, after the GM asked whether anything would have made the session
  update one it was not told of (234's request).
- **Rejected**: a refusal at the push with no way to discharge it: replayed over history it flagged 30 of the 32 commits that touched
  a named page and no modal, up to 41 modals at once, all correct work (234 research R2).
- **Rejected**: a narrower key, only what a reader sees: it fired on 27 of 30 research-only commits in place of 28 (234 research R5).
- **Rejected**: a written obligation with no mechanism, struck by the GM's ruling of 2026-09-12 (234's request).
- **Rejected**: a box in the feature's task list: the test that read those boxes saw no delta, so it could not tell when the box was owed
  (234's spec, D6).
- **Rejected**: the report kept as information and the obligation dropped, the other way out the GM's ruling left: nothing would then
  make a session look (234's spec, D6).
- **Taken**: `moved_modal_named`, `explanation_compared`, `agent_judges`, `other_checks_no_answer`, `page_check_reports`, `push_refuses`
  and `reason_covers_sweep`. Its price is one sentence a sweep.
- **Reopens**: a key that tells a changed finding from upkeep.

## A broken `Entry:` is refused with no escape (2026-09-12, 234)

- **Weighed**: whether the pointer is held as the prose is. It can be decided by a script, and a broken one is never correct work.
- **Rejected**: the gate alone: a heading breaks on a research-only change, which runs no gate, so the next session's unrelated change
  would have met it (234's spec, FR-007).
- **Rejected**: an escape for symmetry with `reason_covers_sweep`: the one case that looks legitimate is the declared silence (234's
  spec, D5).
- **Taken**: `entry_resolves`, `silence_declared` and `selftest_first`. It was preventive: of 51 entries none was broken, and one was a
  declared silence (234 research R1).
- **Reopens**: a legitimate `Entry:` that is neither a question nor a declared silence.

## Findings, not every word of the section (2026-10-02, 311 T02, T03)

- **Weighed**: what of a section counts as moved, once one gate held every record check, not this one alone (311's plan, D7, D8).
- **Rejected**: the whole body, as before: an edit of an intro, a comment or a tag owed a check of a modal though no finding had moved.
- **Taken**: `findings_compared`. `push_refuses` became part of the record gate, and `ENTRY_DRIFT_OK` went on discharging these units
  alone.
- **Reopens**: a modal found wrong after an edit of an intro alone.

## The About form owes its own checks (2026-10-03, 319 T06)

- **Weighed**: which check a rewritten modal owes when its page moves (319's plan, D6).
- **Rejected**: `entry-drift` for it as well: it asks only whether the modal agrees with its pages, and `modal-research` asks that and
  more.
- **Taken**: `about_form_checks`, for that form alone; the older form keeps `agent_judges`.
- **Reopens**: a modal written in a form that is neither.

## A moved page is triaged first (2026-10-10, 375 T08; 2026-10-11, 375 T27)

- **Weighed**: what a page's edit owes the modals that name it, and which of their checks.
- **Rejected**: the full check of each: about 12 `modal-depiction` runs of one feature came back clean, owed only because a drawing page
  had changed elsewhere (375's spec, the measurements).
- **Rejected**: every check of a named modal: an edit of a question page then owed the depiction again, and an edit of a drawing page
  the research checks, 11 of the 61 units of 343's kept triage (375's spec, FR-015).
- **Taken**: `moved_page_triaged`, each check owed only by a page it reads.
- **Reopens**: a modal the triage cleared and a later check finds wrong on the same change.

## The building maps' kinds are checked too (449 T164)

- **Weighed**: the `Entry:` check over the hamlet's kinds alone, as it was first written, against both registries.
- **Rejected**: the hamlet's alone: the entries of the 99 building-map kinds were never checked.
- **Taken**: `entry_resolves` over both, a building-map kind named `sheet/<slug>`.
- **Reopens**: a third registry of kinds.

## A split and an edit that states nothing owe no agent (2026-11-23, 451 T185, T186)

- **Weighed**: which changes of a page can alter what a modal states, on the GM's words of that day (451's request, the convergence
  talk).
- **Rejected**: a block moved to another page counted as removed: a split then owed a check of every modal citing its page, for text that
  had moved word for word.
- **Rejected**: clearing a changed quotation in its original language with the rest: a correction there changes what the page says a source
  says (T186's plan section).
- **Taken**: `tool_clears_first`, before `moved_page_triaged`'s agent.
- **Reopens**: a modal the tool cleared and a later check finds wrong on the same change.

## A new sentence is read against what the modal states (2026-11-24, 451 T209, T212)

- **Weighed**: when a block new on a page goes on to the triage's agent.
- **Rejected**: three fixed phrases of absence, a modal holding one sent on whatever changed: 8 false sends, while a new guess that
  contradicted a modal's own statement was cleared twice.
- **Taken**: `tool_clears_first` sends on a new sentence that repeats three words of the modal's subject. At three, 18 of the 167 pairs
  the tool had cleared are sent (`docs/process/audits/triage-text-rules.md`).
- **Reopens**: a new sentence that bore on a modal and was cleared.

## A new labeled item owes the Guesses tab a look (2026-11-25, 451 T226)

- **Weighed**: who sees a guess the map newly draws. A drawing page gained two GUESS items, and a modal went on saying rows ran to 300 ft
  while nothing on it said that the map draws none past 145 ft.
- **Rejected**: leaving it to `modal-depiction`, which a moved drawing page owes: it judges another tab, and ruled the gap not owed.
- **Taken**: `new_label_owes_form`, through `moved_page_triaged`.
- **Reopens**: a labeled item the map draws that no check brought to its modal.

## Moved out of the guard table (2026-12-07, 481 T12)

- **Weighed**: one row of `docs/process/guards/06-guard-table.md` recorded this decision and `RECORD_CHECKS_OWED_BY_WORDS` together.
- **Taken**: the row copied into both directories, unchanged.
- **Reopens**: nothing of its own; the conversion below divides the row.

## Converted, a rule a line (2026-12-24, 523 T10)

- **Weighed**: which half of the shared row is this decision's, and what stands where the code does less than it says.
- **Rejected**: the record gate's other checks and `RECORD_CHECKS_OK` stated here: they are owed for changes that touch no modal, so they
  stay `RECORD_CHECKS_OWED_BY_WORDS`'s.
- **Rejected**: `page_check_reports` dropped because `make page-check` prints nothing now: 449 T78 removed the lines with the Python
  tests and no ruling asked for it. The rule stands and the code is the fault, to be filed in 523's successor, 523 being at its cap.
- **Taken**: the row's rules as they were decided, with those that later features added.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-24T12-52-25Z/` - no modal in the older form of 299; `ENTRY_DRIFT_OK` used 9 times, all on 2026-10-25 and
    -26; the record gate refused 28 times in 30 days, for all its checks together.
- **Reopens**: a rule of the old row that neither directory holds.

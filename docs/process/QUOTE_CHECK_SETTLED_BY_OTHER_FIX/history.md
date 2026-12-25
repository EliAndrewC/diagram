## 2026-10-19: another check's fix outside the quotation (399 T01)

- **Weighed**: question 0251 had six quote-check passes, told apart by the edit before each: new material, a fix of the check's own
  finding, or another check's small fix. Counting every pass toward the round cap was weighed against skipping the third kind.
  The GM chose the skip (399's `request.md`).
- **Rejected**: counting every pass. The session had declined it because it would undo the rule that a later change to a page owes
  its checks again, with their rounds counted afresh (391's `arbiter.jsonl`); the GM's words choosing the skip give no reason of
  their own (399's `request.md`). A limit on the length of the fix, which the GM ruled out (399's `report.md`, "For the GM").
- **Taken**: `quotation_and_claim`, `other_fix_settles` and `hand_fix_declared`. Of 0251's last two passes one is now skipped, the locator
  fix's; the other is still owed (`why.md`, `quotation_and_claim`).
- **Reopens**: a later quote-check finding fault with a footnote that was settled so and has not changed since.

## 2026-11-23: a wording round settles other checks, quote-check excepted (451 T188)

- **Weighed**: a round of wording fixes was to stop owing other checks again. Quote-check could follow that rule or keep its own.
- **Rejected**: one rule for all: a changed quotation is a change of claim, whoever made it (451 T188's plan section).
- **Taken**: `quotation_and_claim` stands for quote-check, whatever the kind of the other check's finding.
- **Reopens**: harmless wording fixes inside a quotation re-owing quote-check in more than 10% of the last 50 landed tasks
  (a GUESS).

## 2026-12-07: punctuation variants (477 T123)

- **Weighed**: source-reader's own fix of three commas on question 0359 owed four checks again, quote-check among them, each past its
  round cap. The choice was which marks count as the same, and what a reply with other EDITs beside them does.
- **Rejected**: a mark added, cut or changed into another, and a full-width letter, counted as variants; and settling a reply of
  mixed EDITs, whose change to a quotation may be one of fact (commit a7eb94f967).
- **Taken**: `variant_settles`.
- **Reopens**: a variant swap that made a quotation differ from its source in a way quote-check would have flagged.

## 2026-12-24: the decision in its present layout (523 T86)

- **Weighed**: stating the rules as the code carries them out, against stating them as they were decided.
- **Rejected**: the text brought to the code, which would accept what its two faults let pass. The fault under `quotation_and_claim`
  (524 T42): quote-check never opens the page a link was moved to. The fault under `hand_fix_declared` (524 T40): a fix of
  quote-check's own finding gets no confirming pass, and is recorded "as another check's fix".
- **Taken**: `quotation_and_claim` and `hand_fix_declared` as decided, the two faults filed as 524 T42 and 524 T40.
- **Measurements**: how many quote-check answers rest on these rules, and whose fixes they were.
  - `measurements/results/2026-12-24T15-21-24Z/` - 91 of 7,573 records, 86 settled at `make apply-edits` and 5 declared; 3 of the
    5 name quote-check's own finding.
- **Reopens**: a declaration that names quote-check, once 524 T40 has landed. For 524 T42: a footnote's address is found to be
  derived from its source key alone, so that no edit can move the link while the key stands. For 524 T40: the GM rules that a hand
  fix of quote-check's own finding, made outside the quotation and claim, owes no confirming pass; or a declaration that names
  quote-check is shown to be always another check's finding misnamed by the session, so that refusing it only stops good fixes.

## 2026-12-24: a declaration that names quote-check is refused (524 T40)

- **Weighed**: how the check named in `FIXED_BY=` is read. The tool had not read it, and 3 of the 5 declarations on record name
  quote-check's own finding (the run of 2026-12-24T15-21-24Z).
- **Rejected**: refusing only one that opens with quote-check, which would take "record-format, quote-check: ..." and a name that is
  no check. Refusing any mention of quote-check, which would refuse another check's finding that speaks of it.
- **Taken**: `hand_fix_declared` as decided, now carried out by the tool: the words before the
  colon open with another check of the record and do not name quote-check.
- **Reopens**: the GM rules that a hand fix of quote-check's own finding, made outside the quotation and claim, owes no confirming
  pass; or a refused declaration is shown to have been another check's finding misnamed by the session.

## 2026-12-25: the link compared (524 T42)

- **Weighed**: the tool compared the source keys a footnote names and not its link, so a link moved to another page of the same source
  settled unread. How to compare the link, and what the answers recorded before it are worth.
- **Rejected**: refusing every older answer. All 7,573 records counted the day before (the run of 2026-12-24T15-21-24Z) were kept with no
  link, and each would owe a pass again; how many had a link that moved is not known, and 524 T42 gives no reason of its own.
- **Taken**: `quotation_and_claim` and `hand_fix_declared` compare
  the link. An older answer counts unless main's footnote links another page. `other_fix_settles`
  also leaves owed a footnote whose link was moved by hand since its answer, and `variant_settles`
  no longer covers a mark inside a link.
- **Reopens**: footnotes owed again for a change of address that opens the same page, more than 1 in the span of the last 50 landed tasks
  (2%, a GUESS; a bound, each such footnote taken as a task of its own).

## 2026-12-25: apart from the decision on what each check reads (528 T93)

- **Weighed**: these four rules moved into `RECORD_CHECKS_OWED_BY_WORDS`, whose `answer_stands` and `own_edits_settle` also say when an
  answer still holds, against the two kept apart. A change to what quote-check reads means weighing both.
- **Taken**: kept apart, each card pointing to the other. That decision says what any edit leaves standing, for every check; this one
  says what another check's fix may change inside the footnote itself, for quote-check alone.
- **Rejected**: one decision: its card would hold 21 rules, and this decision's trigger and count, of the footnotes settled so, would
  stand among those of every check.
- **Reopens**: a change to one of the two that had to be undone or repeated because the other was not weighed with it, once.

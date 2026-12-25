A footnote is not quote-checked again after another check's fix that left its link, quoted passages and claim unchanged

- `quotation_and_claim`: what must stand unchanged is the footnote's link, its quoted passages (the original and the English) and
  the sentences that carry its mark. A fix of any length outside them owes no pass. One inside them does, whoever made it, but for
  `variant_settles`.
- `other_fix_settles`: `make apply-edits` on another check's reply settles each footnote its EDIT blocks moved, with nothing to
  declare, where quote-check had answered it at the words and the link before the blocks or did not owe it then. It prints each one settled,
  and each one `still owed` with the reason.
- `hand_fix_declared`: a fix made by hand for another check's finding is declared: `make record-checked CHECK=quote-check
  Q=<NNNN> NOTES=<k,k> FIXED_BY="<check>: <its finding>"`. The tool compares the link, quotation and claim with those quote-check
  answered, or with main's. If any named footnote fails, it names it and records none. It refuses a declaration that names
  quote-check, or that does not open with another check of the record.
- `variant_settles`: another check's reply whose every EDIT only swaps a punctuation mark for its own variant (、 for ，) settles
  too, inside a quotation as well, but not inside a link. A reply that names no check, or names quote-check, is outside this rule.

No rule has an escape. A footnote left owed is checked: `make check-bundle Q=<NNNN> FOR=quote-check NOTES=<k>`. A fix of
quote-check's own finding owes its confirming pass; one that keeps failing is
`docs/process/ROUND_ARBITER_RULES_AT_TRIPWIRE/`, `quote_fix_held`. What any other edit leaves answered:
`docs/process/RECORD_CHECKS_OWED_BY_WORDS/`, `answer_stands`.

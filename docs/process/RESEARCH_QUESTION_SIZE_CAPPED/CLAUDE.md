A question of the research record holds at most 20,000 bytes of prose, and one that outgrows that is split by topic

- `split_by_topic`: a question over the cap is split along its topics into questions a reader would ask, each with the notes its
  sentences cite. The first page keeps a sentence and a link where the moved part stood.
- `joins_point`: the parts link to each other and say what the other is about; neither tells the other's evidence again. A split that would leave
  a finding without what it needs to be understood is not made.

**Refused** by `karo-gate check question-size`:

- `prose_capped`: a question page over 20,000 bytes (a GUESS, near the 90th percentile of 288 questions on 2026-09-26). Its HTML
  comments count; its notes and originals files do not. `make quick` asks it of the questions a change touched, `make static` of every
  one. Instead: split. There is no escape.
- `claim_not_trimmed`: an edit made to fit that drops a number, a label, a quotation, a name or a qualifier which neither the page nor
  a page it was split into still holds. Instead: put the words back and split. **Escape**: `SIZE_EDIT_OK="<why>"`, for an edit near the
  cap that is a correction and not a fit.
- `own_limit`: a page that is one indivisible topic has a limit of its own in `research/size-limits.json`, with the `size-exception`
  agent's INDIVISIBLE verdict. An entry without the verdict, or not above the cap, is refused.

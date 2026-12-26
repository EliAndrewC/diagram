A source is judged fit for the setting before its numbers are used, and its entry says what it is and its limits

- `judged_first`: the `source-applicability` agent judges a source when its two write-ups are written or changed, and before a number, claim or
  detail of it reaches a map or a rule.
- `better_source_first`: primary and scholarly work comes before works of reference, and the works an encyclopedia article cites before the
  article. A search engine's summary points to sources and is none.
- `explained_once`: a cited work's registry entry says in one to three sentences what it is, and in as many why it applies and what limits
  it. Every list of works is made from that entry. The record's build refuses a cited work without both.
- `own_limits_only`: the entry gives the limits of this work alone. The usual limits of its kind come with its tags.
- `tagged`: each entry has its period, region and kind from `research/source-tags.json`. The period is that of the evidence and not of the
  publication. The build refuses a missing or unknown tag; the GM's setting notes have none.
- `not_applicable_listed`: a source judged unfit is recorded so and listed for the GM. What rests on it keeps its label until they rule.
- `uncited_filtered`: a page read and not cited is judged once by `source-filter`: kept and written up like a cited one, or not kept, with the
  reason. A footnote cites a kept one only after `make cite-uncited KEY=<key>` has moved it to the works cited.

**Refused**: by the build, as said above; and a write-up whose words changed is held at the push until it is judged
(`RECORD_CHECKS_OWED_BY_WORDS`). Neither has an escape here. That no number is used before the judgment is kept by hand, in the fifth box of a
physical research task. Blocked and banned sites are `PAGE_FETCH_CHECKED_FIRST`'s.

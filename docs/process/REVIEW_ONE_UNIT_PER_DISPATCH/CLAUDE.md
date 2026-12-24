One review unit to an agent, the owed ones sent together, a dispatch naming more refused

- `one_unit_each`: a dispatch of a review check (`settlement-review`, `building-review`, `glyph-check`, `size-audit`, `fix-check`)
  names one unit, a check and its subject. The pair guard refuses one naming more before the agent starts, with each unit's prompt
  file. No escape: `PAIR_OK` does not pass it. Instead: one agent a unit, each with the contents of its prompt file.
- `units_counted`: the units a dispatch names are its `UNIT:` lines and the snapshot folders it cites
  (`review-snapshot/<check>--<subject>`), each counted once; with neither, the pool maps whose snapshot folders it cites, else those
  it names as whole words. A map counts whether or not a review of it is owed. A neighbor named for context: give the one unit its
  `UNIT:` line.
- `prompt_per_unit`: `make verify F=<feature> T=<task(s)>` writes each owed unit a whole prompt,
  `.git/review-snapshot/<unit>/dispatch.md`, naming that unit alone.
- `sent_together`: every owed unit's agent goes out in one message, 4 or more of one type as one workflow where
  `check-wave` takes the type (`settlement-review`, `building-review`, `glyph-check`; `AGENT_WAVE_THROUGH_WORKFLOW`). `size-audit`
  and `fix-check` go as Agent calls, all in the one message however many; 4 or more of one carry `WAVE_OK: <reason>` in each
  prompt. Sent apart, they still run: nothing refuses it, so it has no escape, and `span_recorded` shows it.
- `span_recorded`: when the last owed unit goes out, the guard log takes `reviews-parallel` where the owed units' dispatches span
  under 60 s, else `reviews-serialized`. Never refused.

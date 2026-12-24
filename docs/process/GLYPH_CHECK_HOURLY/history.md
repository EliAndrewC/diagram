## Due on the feature's hour (2026-10-12, 375 T56, T57, T58)

- **Weighed**: when an owed glyph check runs: on each occasion, once the gate is green, or periodically, as the GM sketched it in
  375 request.md, amendment 9.
- **Rejected**: each occasion as it comes: a long feature checked its new elements after each wave and again after each fix.
- **Rejected**: one clock for the whole repository, read from the guard's record of dispatches: it held glyph units of early October,
  never cleared, so another feature's dispatch would have started this one's hour.
- **Taken**: `due_on_hour`, `batch_together`, `waiting_named` and `early_refused`, a clock kept for each feature; `other_checks_unheld`,
  the other four checks left on their occasions. The reasons are in why.md.
- **Measurements**: on 374, the long feature open then, 20 glyph checks were launched in 24.9 hours, 0.8 an hour, and 10 of the 28
  ledger rows were later rounds (observed 2026-10-13). The figures before it count every clone over calendar days, so the two do not
  compare.
- **Reopens**: `GLYPH_DUE_OK` escapes above 5 of the last 50 landed tasks (10%, a GUESS, an upper bound: each escape taken as a task
  of its own); or a glyph defect the GM finds by eye that a check on its occasion would have met before he saw the map.

## No live feature, and the landing (2026-10-12, 375 T56, T57)

- **Weighed**: when a change with no feature, or made after its feature closed, has its glyphs checked, and how the dispatch a refused
  push asks for passes `early_refused`.
- **Rejected**: the closed feature's own clock: its event log is days old, so every small change would be due at once.
- **Rejected**: the escape at each landing: the push would ask for a dispatch the guard then refuses.
- **Taken**: `landing_due`, the push's refusal marking the work as landing and a clean push ending it.
- **Reopens**: a unit due by its own refused push found waiting again. The mark is one for every tree, a fault filed as 522 T68.

## A reopened feature's hour (2026-10-12, 375 T59, T60)

- **Weighed**: the GM's two ways, in 375 request.md, amendment 10: no hour at all for a reopened feature, or an hour counted from its
  reopening.
- **Rejected**: no hour: its new glyph units would have no time to come due before the landing.
- **Taken**: `hour_from_reopening`, the later of the reopening and the first event, read from the history of the feature's directory, at most 200
  commits back (375's directory held 137 then, 328's 476).
- **Reopens**: a feature with more than 200 commits to its directory in an hour.

## A turn's end no longer asks (2026-10-13, 383 T05)

- **Weighed**: asking which reviews are owed at every gate's start and turn's end, or only where the answer matters.
- **Rejected**: the turn's end and the gate's start: the lookup compares the work with main, which matters where it is about to land;
  the glyph check had already given up asking on each green gate for the hour and the landing.
- **Taken**: `waiting_named` narrowed to `make verify`, which is run on request; the push and a dispatch still ask.
- **Reopens**: waiting glyph units first met at the push's refusal in more than 5 of the last 50 landed tasks (10%, a GUESS).

## A tool not built skips the hour (2026-12-17, 489 T01)

- **Weighed**: what the guard does when the review tool it asks has no binary: refuse, build it in the hook, or skip.
- **Rejected**: refusing or building: a fresh container's hook compiled the tool in the foreground for minutes.
- **Taken**: `early_refused` skipped while there is no binary, as each of the guard's other questions to that tool is.
- **Reopens**: a glyph dispatch passed so before its hour.

## The card's rules (2026-12-24, 522 T05)

- **Weighed**: keeping the whole guard-table row this ident held, or the glyph check's own rules alone.
- **Rejected**: the whole row. The green gate is `REVIEW_ON_GREEN_GATE`'s, the occasions `REVIEW_OWED_ON_OCCASION`'s, one unit to an
  agent `REVIEW_ONE_UNIT_PER_DISPATCH`'s, the cap of two rounds `ROUND_ARBITER_RULES_AT_TRIPWIRE`'s, a hamlet's units set aside
  `PORT_DEFERRED_REVIEWS_RECORDED`'s, deciding first `CHECKS_DECIDE_THEN_FREEZE`'s. The feature's hourly checkpoint, which holds
  `make tick` for a step-back, is no ident's yet; 522 T69 is filed to name its owner.
- **Taken**: the seven rules of the card, each as it was decided.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-24T07-10-22Z/` - 11 escapes since 2026-10-12, 10 of them in its first day, each for units going out
    at a landing; none in the span of the last 50 landed tasks.
- **Reopens**: a rule of the old row that neither this card nor one of the idents above holds.

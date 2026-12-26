## Due on the feature's hour (2026-10-12, 375 T56, T57, T58)

- **Weighed**: when an owed glyph check runs: on each occasion, once the gate is green, or periodically, as the GM sketched it in
  375 request.md, amendment 9.
- **Rejected**: each occasion as it comes: a long feature checked its new elements after each wave and again after each fix.
- **Rejected**: one clock for the whole repository, read from the guard's record of dispatches: it held glyph units of early October,
  never cleared, so another feature's dispatch would have started this one's hour.
- **Taken**: `due_on_hour`, `batch_together`, `waiting_named` and `early_refused`, a clock kept for each feature; `other_checks_unheld`,
  the other four checks left on their occasions. The reasons are in why.md.
- **Measurements**: on 374, the long feature open then, 20 glyph checks were launched in 24.9 hours, 0.8 an hour, and 10 of the 28
  ledger rows were later rounds (observed 2026-10-13; 374's measurements, `sc034-375-a9-glyph-per-hour`). The figures before
  it, those why.md opens with (375 research R8, `375-a9-glyph-passes`), count every clone over calendar days, so the two do not compare.
- **Reopens**: `GLYPH_DUE_OK` escapes above 5 of the last 50 landed tasks (10%, a GUESS, an upper bound: each escape taken as a task
  of its own); or a glyph defect the GM finds by eye that a check on its occasion would have met before he saw the map.

## No live feature, and the landing (2026-10-12, 375 T56, T57)

- **Weighed**: when a change with no feature, or made after its feature closed, has its glyphs checked, and how the dispatch a refused
  push asks for passes `early_refused`.
- **Rejected**: the closed feature's own clock: its event log is days old, so every small change would be due at once.
- **Rejected**: the escape at each landing: the push would ask for a dispatch the guard then refuses.
- **Taken**: `landing_due`, the push's refusal marking the work as landing and a clean push ending it. A feature reads as closed by its
  status line, by its ticks, or with the GM's review alone open (375 D54), since most close by ticks alone (375 FR-042: 221 of 299,
  counted 2026-10-12, in the row of its review in `docs/records/review-ledger/2026-10-17.md`).
- **Reopens**: a unit due by its own refused push found waiting again. The mark was one for every tree, a fault filed as 522 T68 and mended by S1336, the
  next entry.

## One landing mark a feature (2026-12-26, S1336)

- **Weighed**: a further attempt after 476 T56, not enough because it mended where the mark is removed and left it one file for all; how
  `landing_due` holds until a feature's own clean push, when every tree shares the mark's directory.
- **Rejected**: one file naming one feature, as it stood: another feature's refused push overwrote it, and any clean push removed it.
- **Rejected**: a mark for each open feature alone: most features are closed when they are pushed, so nearly all would share one.
- **Rejected**: a mark a tree: the push and the dispatch it asks for can come from two trees.
- **Taken**: a mark for each feature the pointer names, closed or not, and one for work that names none. A clean push clears its own.
- **Reopens**: a unit due by its own feature's refused push found waiting again before that feature's clean push.

## A reopened feature's hour (2026-10-12, 375 T59, T60)

- **Weighed**: the GM's two ways, in 375 request.md, amendment 10: no hour at all for a reopened feature, or an hour counted from its
  reopening; and the clock as first decided, counted from the first event alone (375 D53).
- **Rejected**: the first event alone: a reopened feature's first glyph unit would be due at once.
- **Rejected**: no hour: its new glyph units would have no time to come due before the landing.
- **Taken**: `hour_from_reopening`, the later of the reopening and the first event, read from the history of the feature's directory, at most 200
  commits back (375's directory held 137 then, 328's 476).
- **Reopens**: a reopening less than an hour old that the walk of 200 commits did not find.

## What answers a unit at the push (2026-10-12, commits 2df357508c, ade027bbae; 2026-11-23, 451 T176)

- **Weighed**: a verdict at the pushed tree's engine key alone, as the old row had it, or also one whose sheet has not changed since,
  and the round arbiter's accept.
- **Rejected**: the engine key alone: a fix to one value on one sheet made ten verdicts read stale, most of them on sheets it never touched.
- **Taken**: both others, in `landing_due`. The unchanged sheet: the round arbiter's ruling of 2026-10-12 on `ask:batch4-review-close`
  (374 arbiter.jsonl) let ten named verdicts pass once, and the tooling fix it asked for in the same ruling is the general rule, that a
  verdict lapses only when its unit's own inputs change (374 gm-review.jsonl). Commit 2df357508c built it, read alike wherever a verdict
  is asked for since 451 T176. The accept: the arbiter accepted two sheets that day, `building-review--hoshigaoka-shrine@3` and
  `building-review--ochiba-magistracy@3`, whose last verdict stood at an older key, and commit ade027bbae let such an accept stand for a
  verdict, as a spec review's does. No ruling that makes that general was found. The rule for every review is
  `REVIEW_OWED_ON_OCCASION.ships_on_verdict`'s.
- **Reopens**: a glyph fault that shipped on a verdict or an accept given before its sheet changed.

## A turn's end no longer asks (2026-10-13, 383 T05)

- **Weighed**: asking which reviews are owed at every gate's start and turn's end, or only where the answer matters.
- **Rejected**: the turn's end and the gate's start: the lookup compares the work with main, which matters where it is about to land;
  the glyph check had already given up asking on each green gate for the hour and the landing.
- **Taken**: `waiting_named` narrowed to `make verify`, which is run on request; the push and a dispatch still ask.
- **Reopens**: waiting glyph units first met at the push's refusal in more than 5 of the last 50 landed tasks (10%, a GUESS).

## Idle time in the checkpoint's hour (2026-10-19, 397, the arbiter's ruling on `hour:397-campaign-costs-arrows-paper-rents-plays@1`)

- **Weighed**: what the hour of `checkpoint_holds_tick` counts, the waits for the GM already left out: all other time since the
  feature's claim; the time worked under the feature, read from its sessions, commands or commits, as the ruling put it; or all but
  the long gaps in the feature's own event log.
- **Rejected**: all other time since the claim: 397, claimed overnight and left idle, came due on its first touch with a window of 272
  minutes, about 260 of them the work of 395 and 396.
- **Taken**: the part past 20 minutes of any gap in the feature's event log that no turn's end opened is left out of the hour;
  the reason is in the why.md of `SESSION_STEPS_BACK_HOURLY`, which holds this rule since 522 T69. The 20 minutes, `IDLE_S`, is a GUESS:
  neither the ruling nor the commit that set it, ffc5adc4fd, gives a basis for it. Why the gaps are read, and not the sessions, commands
  or commits the ruling named, is unexplained, no source giving a reason.
- **Reopens**: a checkpoint that comes due on a feature's first touch after an idle stretch, or whose window is mostly another
  feature's work. Set at the conversion, no source giving a trigger.

## A tool not built skips the hour (2026-12-17, 489 T01)

- **Weighed**: what the guard does when the review tool it asks has no binary: refuse, build it in the hook, or skip.
- **Rejected**: building it in the hook: a fresh container's hook compiled the tool in the foreground for minutes.
- **Rejected**: refusing: the GM ruled, by 489 T01, that a few hooks skipped at a new container's start are acceptable.
- **Taken**: `early_refused` skipped while there is no binary, as each of the guard's other questions to that tool is:
  the GM's ruling of 2026-12-17, by 489 T01, that a hook skips a tool not built and starts a build if none is running.
- **Reopens**: a glyph dispatch passed so before its hour.

## The card's rules (2026-12-24, 522 T05)

- **Weighed**: keeping the whole guard-table row this ident held, or the glyph check's own rules alone.
- **Rejected**: the whole row. The green gate is `REVIEW_ON_GREEN_GATE`'s, the occasions `REVIEW_OWED_ON_OCCASION`'s, one unit to an
  agent `REVIEW_ONE_UNIT_PER_DISPATCH`'s, the cap of two rounds `ROUND_ARBITER_RULES_AT_TRIPWIRE`'s, a hamlet's units set aside
  `PORT_DEFERRED_REVIEWS_RECORDED`'s, deciding first `CHECKS_DECIDE_THEN_FREEZE`'s. The feature's hourly checkpoint, which holds
  `make tick` until each owed unit is dispatched and the step-back is ruled (383 FR-008 and FR-011), is no other ident's yet, so it
  is kept here as `checkpoint_holds_tick` until 522 T69 names its owner. The GM suspended it on 2026-10-21 without removing it (405
  request.md, amendment 4; 405 T43).
- **Taken**: the seven rules of the glyph check, each as it was decided, and `checkpoint_holds_tick` until it has an owner.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-24T07-10-22Z/` - 11 escapes since 2026-10-12, 10 of them in its first day, each for units going out
    at a landing; none in the span of the last 50 landed tasks.
- **Reopens**: a rule of the old row that neither this card nor one of the idents above holds.

## Where the code and the text disagreed at the close-out (522 T05, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `pair_hooks.rs` (523 T17): `find_root` falls back to the work tree `cwd` stands in where the session has no clone, and the glyph hour is then asked of that tree.
- **Taken**: the text stands, decided before the conversion (the guard judges by the session's own tree, found through `Session::clone_dir` in `rust/guard/shared/base/src/session.rs`, never by the directory its shell stands in), and the code is to follow, filed as 523 T17.
- **Rejected**: the text brought to the code: it would accept what the faults do: a session with no clone is judged by the owed units and feature of whatever tree its shell stands in, so an early glyph dispatch can pass, or a due one be refused.
- **Reopens**: a session with no tree of its own has its glyph hour judged rightly only because the guard read the work tree its shell stood in (523 T17).

## The hourly checkpoint has its owner (2026-12-24, 522 T69)

- **Weighed**: `checkpoint_holds_tick` kept here, or moved to a decision that owns the feature's hourly checkpoint.
- **Rejected**: keeping it: it holds `make tick` for a step-back over the session's work and is suspended by a switch of its own,
  while this decision says when a glyph check may be dispatched, and stands.
- **Taken**: `SESSION_STEPS_BACK_HOURLY`, which holds it as `SESSION_STEPS_BACK_HOURLY.tick_held`, with what the idle-time entry above
  took; no behavior changed.
- **Reopens**: a glyph check held or let through by the checkpoint and not by a rule of this card.

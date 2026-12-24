A stage's count of Python calls moves with the code, the seed or the versions it runs on and not with the processor or the load, so a
rise past the lines was real and named the stage that grew. It was not exact to the call: two snapshots of one commit differed
by 523 calls in 15.6 million, far inside the lines.

- `calls_refuse_push`: each stage was judged on each seed, beside the total, so growth in one stage could not hide in a fall
  elsewhere. The 5% and the 2% were the design's starting values, GUESSES to be tuned on the first landings that met them; they
  never were. A stage under 1,000 calls in the `-start` was not judged, a convention: a handful of calls is a large share of so few.
  Only Python calls were counted, not the C code inside the geometry libraries, which was taken as cheap. A push naming no feature
  passed here: the check ran on every push, a docs-only push carries no feature and owes nothing, and an engine push without one was
  refused at the gated route. A feature with no pair from one machine passed here too; that a pair must exist at all was
  `docs/process/PERF_BOOKENDS_REQUIRED/`'s. The one-machine pairing was made for the timings, where a percentage across two machines
  is the machines' difference and reads as a regression; the counts were read from the same pairs, and why they kept that bound is
  unexplained. The refusal stood at the push because the timing bands' check, which it replaced, stood there, so that a large
  slowdown was signed off before it reached main. `make done` was to print what the push would
  refuse, so that no one passed the gate and was then surprised. The code fell short of that for the counts: the report
  `make done FULL=1` ran printed the timing bands alone, though its help said the counts were judged there too.
- `uncomparable_refused`: a new interpreter or library changes the count with no change to the engine, so the comparison would have
  blamed the wrong thing; refusing kept such a pair from passing unread. The design compared a stage's count only with the same seed
  and size in the `-start`. Why a seed, a size or a stage that one snapshot lacked was left out and not refused is unexplained, and
  so is why a pair that shared none passed: such a pair would have passed with nothing compared.
  The arbiter's instructions had it accept an uncomparable pair when its change was the versions' alone. When it was to accept a
  pair refused because a snapshot held no counts is unexplained.
- `arbiter_accept_clears`: a count also rises when a feature adds a rule to the maps, which is no fault. The arbiter accepted a
  rise that was the cost of such a rule and in proportion to it, sent the rest back to be made faster, and raised to the GM one too
  large for what it bought: a stage doubled or the total up by a quarter was the scale its instructions gave, with no source for either
  figure. The accept was bound to the `-end`'s commit because other numbers are another question.
- `timings_printed`: they were still worth reading, as evidence.
- `records_unowed`: they had been owed on a slower timing, and with no timing refusing anything nothing was left to owe them. The
  session that caused a slowdown is not a reliable judge of it, so the review was the `perf-audit` agent's; the `AS=` word was a
  declaration, since nothing else told the two shells apart. The code asked for that word at `perf-confirm` and `perf-audit`
  alone: `perf-explain` was the session's own written cause, `perf-arbiter` only put the question to the round arbiter, and
  `perf-signoff`, for the GM's own words, was refused outside a terminal.

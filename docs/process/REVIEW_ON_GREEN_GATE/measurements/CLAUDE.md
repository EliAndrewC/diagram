- The guard log's rows of guard `pair` by event and rule: the live days are `~/.claude/guard-log/*.json`, the older ones
  `~/.claude/guard-log/archive/<date>.tar.gz`, about 30 days kept. `review-without-gate` is `green_first`, `review-gate-red`
  `red_refused`, `pair-ok-review` and `gate-red-ok` the two escapes, `gate-as-typed` a gate let run.
- The verdict records, `<common git dir>/review-verdicts/*.json`, by verdict and the gate each was written beside: the last verdict of
  each unit. A NOT-REVIEWABLE beside `red` is a review spent for nothing.
- The review tree's gate records, `<common git dir>/review-trees/*.json`, by state.
- The bound: a reviewer that skipped its own reading of the gate shows in none of these; its transcript does.

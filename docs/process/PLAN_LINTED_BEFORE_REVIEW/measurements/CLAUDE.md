- The guard log's entries of guard `plan-gate`, rule `defer-form-ok` (the escape taken) and `DEFER_FORM_OK-no-reason` (a thin reason
  refused): the live day is `~/.claude/guard-log/*.json`, the earlier ones `~/.claude/guard-log/archive/<date>.tar.gz`, read whole by
  `tar -xzO` and `jq`. `make guard-log GUARD=plan-gate` lists the live ones alone, beside the plan gate's other rules.
- The escapes' reasons, in each entry's `detail` after the feature and task, sorted by what they say.
- `git log main`'s landed-task subjects - the window of the last 50 landed tasks.
- A refusal by the lint is logged nowhere, so none is counted.
- `2026-11-26/plan-review-rounds/` - what each later plan review round of feature 451 was owed for.

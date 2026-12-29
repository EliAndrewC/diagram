The next builder task is the scheduling policy's pick, and a brief or a start that departs from it states why

- `policy_record`: the classes are `.settings/builder-policy.toml`'s, the features' forms `make feature-rank`'s, outside git, a line
  the GM's dated words; absent, measurement, perf then bugfix then
  every feature `share`; malformed, read so and said.
- `one_ranking`: every offer, brief, start and pick wake asks one ranking.
- `rank_order`: an owed repair or fix-up; `[detection]`; `[blocking]`; a bug of the status line; a `<key> first` feature; class measurement; the
  other class lines; the feature's form (floor unmet, `all`, `share`, floor met); the caller's feature; name order; queue
  lines by task number, then unlisted tasks. A `make prioritize` task comes next after an owed repair,
  `[blocking]` work and those bugs, the run list (`POOL_TREES_KEPT_BUSY.run_list`) after an owed repair, its `[blocking]` tasks
  and those bugs first where it holds a prioritized one. `make designate`'s work stands in this order, what `LAST=` names behind the rest.
- `closing_half_ahead`: a prioritized or run-list task whose build half is in goes ahead of the listed tasks not begun.
- `perf_by_benefit`: in class perf the larger `[benefit: ...]` first, an unestimated task last, one under 5 min/day after
  class bugfix; `make task-add` tags a speed filing `[perf]` and asks it `[blocking]` or not, and a `local` task
  `[blocking]`, `[perf]` or neither. A bug is asked neither: its severity says it (`TASK_IS_ITS_OWN_FILE.severity_said`).
- `stopped_bugfix_blocking`: a `[bugfix]` line naming a stopped lane, runner or landing ranks `[blocking]`.
- `status_line_bug_next`: a `[bugfix]` whose title says in its opening clause (up to the first `: `) that it is about the status line, or whose
  title or `touches` names a file that serves it alone (`rust/guard/shared/lane/src/class_tags/status_line.rs`), ranks right after `[blocking]` work.
  `make task-add` files it as critical, whatever lesser severity was given, and says so. Filed or tagged while `make designate` stands, it is in that work.
- `departure_refused`: `make builder-brief` by hand refuses work below the pick, `make task-start` below the class pick, light
  work held to the first light work and Rust work to the first Rust work; a start of the task its own pool tree is held for passes. Each
  refusal names the pick's command and `make prioritize`, the one way to put a task first. `make builders-start` is not ranked: its
  `REASON=` is required and logged.
- `wait_never_passed`: `make builder-brief` refuses, before a tree is taken, a task whose line's `(waits: ...)` names a task of its
  feature still open and outside the brief, or a time still ahead; no escape passes it, `SCHED_OK` neither. A lane repair is not asked.
- `category_held`: every open task of a category on hold is passed over, one filed later too: the map's while `map-work` is off,
  research's (`RESEARCH_WAITS_ON_SWITCH.tasks_passed_over`), and each `make pool-hold CATEGORY="type:<type> /<domain> F<n>" REASON=` names,
  lifted by `CLEAR=1 CATEGORY=`. A builder at work on one hands in and is not started again where it stops short, unless
  `RUNNING=goes-on`. A brief by hand takes one, the category standing.
- `pass_kept`: nothing records a pass now; one already kept passes its pick over to its end.
- `first_at_every_wait`: the first 8 names (a GUESS) of `make prioritize`'s list wait for no promotion of their filing, and their long
  builds take the next compiler place, behind critical and short ones (`COMPILER_PLACES_SHARED`). A ninth keeps its place in the ranking
  alone.
- `priority_asked`: `make task-add` refuses a filing that does not say whether the GM's words call it a priority: `PRIORITY=first` heads
  the list, `last: <reason>` ends it, `no` gives no place and is refused where the title quotes him saying so, or holds any words or
  named message of his of the last 7 days (a GUESS). `make queue` names such a task behind other work. No escape: answer `first`, or
  `last: <reason>` where he put it off or its kind is on hold.
- `ruled_priority_given_unasked`: work that meets what was already ruled high priority (a class of the record, `[blocking]`) is
  given its tag when that is found, without the GM naming it: at filing, or on a standing task by `make task-tag`, which writes
  `[blocking]` and `[bugfix]` alone. Nothing refuses an untagged one, so there is no escape.
- `follow_by_kind`: under `make pool-run FOLLOW=1` a task's kind sets its follow depth and cap, `run-follow-depth` and
  `run-follow-cap` with no kind, its own `:<n>` over either.

**Escape**: `SCHED_OK="511 T40 past 511 T04: <why T04 cannot run now>"` on the brief or start: it names the task it starts and the pick it
passes, whatever put that pick first, and one text passes one brief by hand. Instead:
`waits-on` in its own file a pick that waits on a task, `make pool-hold` one for the GM's go.

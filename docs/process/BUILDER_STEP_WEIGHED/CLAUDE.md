A step is added to every builder only when its cost has been weighed by someone other than its author

A step is what every builder runs, waits for or is told to read: `make builder-checks`, `make builder-done`, the brief, the files of
`scripts/container/builder/`. Each has a row in `docs/settings/builder-steps.json`.

- `row_judged`: a step with no row is refused, and so is a row added, or asking more minutes, commands or bytes than it did, until the
  `builder-step-check` agent has adopted the answers it holds. An answer changed afterward asks again.
- `taken_out_stays_out`: a step whose row says `out` may not run again, nor its row be dropped or reopened, without the GM's words, dated,
  in the row's `returned`. A step run by a knob that is off by default does not count as running.
- `asked_at_promotion`: the list is compared with the tree at each promotion of `staging` to `develop`, never in a builder. A red ejects
  the change that added the step, as any red there does.
- `waits_apart`: each row says whether the builder waits on the step (`blocking`), works beside it (`parallel`, with what in the logs
  shows it) or that nobody measured which. Time is a reason against a step only where the builder waits; the two are never summed.
- `day_told`: once a day each step's real minutes and memory are set against its stated ones, and the coordinating session is told of each
  past `PAST` times either and over it by more than `OVER_MIN` minutes or `OVER_GB_MIN` gigabyte-minutes,
  with whether the step is waited on or parallel, and of each step in the log that no row names.

**Escape**: none; a step that must go in at once goes in with its row judged.

**Instead**: ask the fault at promotion or validation, once for all. The questions are `docs/process/builder-step-checklist.md`'s.

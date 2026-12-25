No tracked Markdown file grows past 20,000 bytes, and one that a tool appends to rolls its oldest entries into parts

- `bar_refused`: a tracked `.md` over 20,000 bytes fails `l7r-gate check md-size`: a change's own files in `make builder-checks`,
  `make quick` and a filing onto `staging`, every file in `make static`. 20,000 passes. Instead: split it by topic or date.
- `baseline_shrinks`: a file with a row in `docs/settings/md-size-baseline.jsonl` is held to that row's bytes instead. It may shrink and
  grow back to them, never past them. A row is never added or raised; a moved file's row takes its new path, a removed file's row goes.
- `appender_rolls`: a file that a tool appends to is declared in `docs/settings/md-rolling.jsonl`, and its tool starts the next part
  at the bar. Where `rolls` is false the tool does not do so yet, and the refusal names the task that will make it.
- `units_moved_whole`: a feature's `plan.md`, `tasks.md`, `request.md` and the money tooltips' `backfill.md` roll over by whole
  units (a task's section, a task, a dated section, a line), oldest first and unaltered, into numbered parts that the file lists.
  Whoever wants the whole file reads it with its parts. A unit longer than the bar stands alone in a part, over it.
  A part of the plan, the tasks or the backfill that itself passes the bar keeps its oldest units, and its newer ones move into new
  parts listed right after it.
- `row_index_rolled_by_topic`: a gate crate's `CLAUDE.md`, a table of one row a module, and its `guide/` parts roll over by topic and
  not by age, in the hand-in and `make file-staged`. A row goes to the part that claims its path. An index or a part past the bar
  moves its largest topic into a new part that the index lists. One that no move brings within the bar is left to `bar_refused`.
- `one_writer_rolls`: a feature's own `plan.md` and `tasks.md` are not held to the bar. The hand-in and `make file-staged`, which
  write onto `staging`, roll them over. Their parts are held to it.
- `ledger_rolled_at_merge`: a carry's merge, or a filing onto `staging`, that leaves a part of the review ledger past the bar moves the
  newest rows into the month's last part or a new one. A pull's merge does not.
- `merge_passes_once`: a part of a rolling series passes up to 40,000 bytes where the base's copy was within the bar or there is none.
- `moved_part_not_grown`: a part over the bar passes when its feature changes folder in `specs/` and the part is no larger than it was there.

No rule has an escape. By hand: `make plan-split F=<feature>`, `make request-split F=<feature>`. A feature's finished records are
cut by `docs/process/PLAN_READ_BY_SECTION/`.

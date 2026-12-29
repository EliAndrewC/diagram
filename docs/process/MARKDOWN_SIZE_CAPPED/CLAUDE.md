No tracked Markdown file grows past 20,000 bytes, and one that a tool appends to rolls its oldest entries into parts

- `bar_refused`: a tracked `.md` over 20,000 bytes fails `karo-gate check md-size`: a change's own files in `make builder-checks`, `make
  quick` and a filing onto `staging`, every file in `make static`. 20,000 passes, and every byte counts, a citation comment's too.
  Instead: split it by topic or date.
- `baseline_shrinks`: a file with a row in `rust/gate/crates/checks/md-size-baseline.jsonl` is held to that row's bytes instead. It may shrink and
  grow back to them, never past them. A row is never added or raised; a moved file's row takes its new path, a removed file's row goes.
- `appender_rolls`: a file that a tool appends to is declared in `rust/gate/crates/checks/md-rolling.jsonl`, and its tool starts the next part
  at the bar. Refused where `rolls` is true: start the next part and write the rest there, as the tool does. Where it is false the tool
  does not roll over yet: append no more until the task the refusal names has made it, or build that roll-over now.
- `units_moved_whole`: past the bar, a feature's `plan.md`, `request.md` and the money tooltips' `backfill.md` roll over by
  whole units (a task's section, a dated section, a line), oldest first and unaltered, into numbered parts that the file lists.
  `make file-staged` rolls all three, the hand-in all but the backfill. Whoever wants the whole file reads it with its parts, a
  `plan/decisions-` part that a session cut by hand and named in the plan's head among them.
- `row_index_rolled_by_topic`: a gate crate's `CLAUDE.md`, a table of one row a module, and its `guide/` parts roll over by topic and
  not by age, in the hand-in and `make file-staged`. One that no move brings within the bar is left to `bar_refused`.
- `one_writer_rolls`: a feature's own `plan.md` is not held to the bar, nor a process decision's `history.md` up to 40,000 bytes. The
  hand-in and `make file-staged`, which write onto `staging`, roll both over, a history's oldest entries whole into its next
  `history/<nn>.md` until 10,000 bytes or fewer are left. The parts of both are held to the bar.
- `ledger_rolled_at_merge`: a carry's merge, or a filing onto `staging`, that leaves a part of the review ledger past the bar moves
  rows into the month's last part or a new one: those `staging` lacks first, then the newest. A pull's merge does not, and the filing's own
  size check leaves the ledger's parts, of any size, to this step.
- `merge_passes_once`: a part of a rolling series passes up to 40,000 bytes where the base's copy was within the bar or there is none.
- `moved_part_not_grown`: a part over the bar passes when its feature changes folder in `specs/` and the part is no larger than it was there.

No rule has an escape. By hand, where a check refuses the file before either has run: `make plan-split F=<feature>`,
`make request-split F=<feature>`. A feature's finished records are
cut by `docs/process/PLAN_READ_BY_SECTION/`.

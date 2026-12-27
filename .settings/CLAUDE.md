# `.settings/` - what was set, and what can be

Look here when a check or target behaves by a list, switch or baseline and you need to see or change it; most change through
their own make target, named in each entry.

<!-- PROCESS: MISSING_SETTINGS_RECORD_SAID.never_read_as_unset -->
Three hold what was set, each TOML and only what differs from the default, with who set it, when and why: `switches.toml`, `step-back.toml`,
`builder-policy.toml`. One with nothing set stays, holding its comment: move or delete it and a tool finds no file, which it says,
never taking the setting as unset.

- `switches.toml` - the iteration switches (`claims`, `port`, `research`: `make switches`) and the tiers' knobs (`make tiers`).
<!-- PROCESS: SETTING_CHANGED_WITHOUT_TASK.row_not_a_constant -->
- `knobs.json` - the list of the tiers' knobs whose values `switches.toml` holds: what each takes, its default, what it sets and why the
  default. A knob is added or reworded here, with no Rust but its reader's, which gives the name as text to `l7r_lane_facts::knobs::value`
  (`whole`, `seconds`). A changed default or `takes` of a knob in `rust/guard/shared/lane_facts/src/knobs/built_in.json` is changed there too.
  - `place` says how a value of it is judged: `sheet` (its page in `sheets/`), `general` (`sheets/general.md`), or `never moved: <why>`. A row
    without one is refused. `claims`, `port` and `research` have rows for this; `set-by` names the commands that set them.
<!-- PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at -->
- `pace.json` - the limits that the four-hourly look at finished tasks holds each figure to (`make pace-report`): what a figure counts, how
  much of it a change needs, the limit and its reason, read as the tree has them, with no Rust to change.
  Its place - never moved: a limit says what the work should take, so it changes with that reason, in a task that argues it, and never
  because today's figures stand above it.
- `sheets/` - the figures a setting's value is judged by, a page a setting; its `CLAUDE.md` holds their form. `sheets/trials.jsonl` holds what each trial showed, written by the tool alone (`make trials`).
- `builder-policy.toml` - who gets a free builder (the scheduling policy's class lines; a feature's rank is `make feature-rank`'s, outside git); only the GM's words set it.
  Its place - never moved: the GM's words alone set it, and nobody moves it to see how it goes.
<!-- PROCESS: STATUS_LINE_SAYS_EACH_ONCE.words_in_template -->
- `status-line.jinja` - the status line's format (499 T44, 502 T02): a Jinja template holding its every word, over the fields `l7r-gate
  lane segment` fills; the coordinating session edits it directly, no Rust, a draft tried by `make status-line DRAFT=<file>`
  (`rust/gate/crates/lane/src/segment/format.rs`).
- `step-back.toml` - the hourly step-back checkpoint, `off` to suspend it.
  Its place - never moved: an on/off switch, set on the GM's word and unmoved since 2026-10-21.
- `process-citation-baseline.jsonl` - checklist rows owing a process citation when the check landed; it only shrinks.
- `builder-steps.json` - every step a builder pays for, what it catches and costs and who approved it: `make builder-steps`; a new row
  answers `docs/process/builder-step-checklist.md`, its verdict written by `make builder-step-judged`.
- `md-size-baseline.jsonl` - every `.md` over the 20,000-byte bar when 484 T08 armed `check md-size`, each held to its bytes; it
  only shrinks.
- `tested-behaviors-baseline.jsonl` - each file's tests of code citing a new-layout ident that name no card rule when 485 T131
  made `tested_behaviors_stated` checked, or when 490 T98's reading of a guard suite first reached them, counted by ident and file; it only shrinks (`check process-idents`).
- `md-rolling.jsonl` - the `.md` files a tool appends to, each declared as rolling over at the 20,000-byte bar (`check
  md-size`).

Five lists that are no setting still stand here, `builder-steps.json`, the two `md-` and the two `-baseline` ones: S2187 moves them beside
their checks,
and the log `sheets/trials.jsonl`, which `make trials` writes, to the trials crate. The others stand beside
their tools since 2026-12-27 (503 T71), all under `rust/gate/crates/` but the last:
`checks/ledger-readers.jsonl`, `checks/tool-registry.json`, `claims/claims-deferred.json`, `cohort/room-table.json`, `tree/ratchets.json`,
`trials/work-budget.json` and `rust/phases/known-seeds.txt`.

There were two documentation directories, `docs/` and `dev/`, and neither name told a reader what was in which. Nobody could say which
files were still used.

- `one_tree_nested_by_kind`: folders inside one directory divide documents as well as two directories do, and a reader has one place to
  begin. The kinds are what a reader does with a file: reads it to know how to work, looks up what happened, sets what a tool reads, or
  leaves it to the tool that writes it. Process documents are one folder by the GM's ruling.
  - `guidance/` is how to do the work itself: the engine, the maps, the research record. `process/` is how the work is run: the decisions,
    worktrees, reviews, measuring, the container. Why the line is there is unexplained, no source giving a reason.
  - `instructions/` is what a program hands a session or a builder as it starts. The GM asked that `scripts/` hold scripts and its Markdown
    stand in `docs/` (F503 FR-012).
  - It covers what `docs/` and `dev/` held. The guides that stand beside the code they describe (a folder's `CLAUDE.md`,
    `rust/guard/guide/`, `rust/gate/guide/`), the research record, the features' specs and the maps' notes are outside it; why the
    line is there is unexplained, no source giving a reason.
- `record_placed_by_who_cites_it`: a reviewer who follows a citation must find the record at the commit under review, so a cited one is
  versioned with what cites it. An uncited log only grows, and in the repository it is carried by every tree and read by nobody. The store
  is copied to the private tooling-state repository, so it is not lost with the machine.
  - These reasons are this decision's own reading: the request that asked for the tree holds the rule, and no source gives a reason for it.
  - A log that gains a citation, or a record that loses its last one, is moved by hand: `make docs-audit` names the paths under `docs/`
    that nothing live cites. It counts no citation from a closed task, a feature's archive or another record: those are history. That line
    is the tool's; no source gives a reason for it.
- `measurement_with_its_decision`: the figures, how they were got and what was decided on them are then read in one place, and a decision
  measured again has its last run beside it.
  - The files fall short of this rule: 14 units that a decision's files name still stand in `docs/records/measurements/`
    (2026-12-25, after 19 were moved that day: history.md's last entry).
    Four of them stay, as several decisions rest on each; why such a unit is not put in one decision's folder is unexplained, no source
    giving a reason. The other ten are named by one decision and wait to be moved, which is filed as a task.

There were two documentation directories, `docs/` and `dev/`, and neither name told a reader what was in which. Process documents
stood in both, and nobody could say which files were still used.

- `one_tree_nested_by_kind`: folders inside one directory divide documents as well as two directories do, and a reader has one place
  to begin. The kinds are what a reader does with a file: reads it to know how to work, looks up what happened, sets what a tool
  reads, or leaves it to the tool that writes it. Process documents are one folder because the GM did not want them split between
  `process/` and a folder of the guidance.
  - It covers what `docs/` and `dev/` held. The guides that stand beside the code they describe (a folder's `CLAUDE.md`,
    `rust/guard/guide/`, `rust/gate/guide/`), the research record, the features' specs and the maps' notes are outside it; why the
    line is there is unexplained, no source giving a reason.
- `record_placed_by_who_cites_it`: a reviewer who follows a citation must find the record at the commit under review, so a cited one is
  versioned with what cites it. An uncited log only grows, and in the repository it is carried by every tree and read by nobody. The store
  is copied to the private tooling-state repository, so it is not lost with the machine.
  - A log that gains a citation, or a record that loses its last one, is moved by hand: `make docs-audit` names the paths under `docs/`
    that nothing live cites.
- `measurement_with_its_decision`: the figures, how they were got and what was decided on them are then read in one place, and a decision
  measured again has its last run beside it.
  - The files fall short of this rule: 14 units that a decision's files name still stand in `docs/records/measurements/` (2026-12-25). Four of
    them bear on several decisions, and the rule does not say which folder such a unit goes to. The other ten are named by one decision and
    wait to be moved, which is filed as a task.

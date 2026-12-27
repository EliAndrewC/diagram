There were two documentation directories, `docs/` and `dev/`, and neither name told a reader what was in which. Nobody could say which
files were still used.

- `one_tree_nested_by_kind`: folders inside one directory divide documents as well as two directories do, and a reader has one place to
  begin. The kinds are what a reader does with a file: reads it to know how to work, looks up what happened, sets what a tool reads, or
  leaves it to the tool that writes it. Process documents are one folder by the GM's ruling.
  - How to do the work itself, on the engine, the maps or the research record, had a folder, `guidance/`. It said the rules of the process
    decisions over again, up to four times, and some of its passages were at odds with a later ruling (F503's `sorting/guidance-research.md`). With its
    subject, a guide is met by whoever works there, and the program that reads it moves with it. `process/` is how the work is run.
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
  - One that several decisions rest on goes to the first, since a copy in each would let them differ. A folder of measurements alone was
    given up because nothing in it said what a unit was for: 207 were sorted by hand to empty it.
  - The old folder is refused because the unfilled stubs of 785 open tasks still named it on 2026-12-26. They were left as filed, since each is
    replaced as its task is worked and a change to all would conflict with every tree filling one in; `make plan-section` tells their builders
    the new place.

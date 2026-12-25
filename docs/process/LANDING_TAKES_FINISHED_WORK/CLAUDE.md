A push lands only a feature's finished work, and a filing puts on `staging` only what the landing would take.

- `active_task_holds`: a push touching an open feature (a `specs/<feature>/` the delta touches, or the one `.tooling/feature.json`
  names) is refused while a started task of it (`make task-start`), or a box nested under it, is open: this tree's own whatever
  the delta carries, another tree's only where the commits past `develop` carry its edits, so never the lane's landing of `develop`'s own tip. A task nobody started, a mark of a tree gone and the GM-review box hold nothing;
  a feature its status line closes passes. The standalone tasks are held as one feature's are, whichever of their files the delta touches. An error refuses the push; the CI merge reads it as holding nothing. Asked at the
  push, by `make land` and by the CI merge. No escape: hand the task in (`make builder-done F=<n> T=<id> MSG=`), or move the
  unrelated change to another tree.
- `spec_claim_passes`: a push whose delta stays inside the one held feature's `specs/` directory passes.
- `landing_own_tasks`: the tasks `make land` lands (`L7R_LAND_TICKS`) hold nothing, in the feature `SPECIFY_FEATURE` names alone.
- `ready_beside`: a landing whose every task `make land` rules ready - started (`task-starts.jsonl`), its plan section CLEAR,
  no file of the delta holding another open task's edit - is held by no other started task of its feature (`L7R_LAND_READY`,
  another landed group's as `<feature>:<task>`); every other feature's hold stands.
- `waits_on_holds_ticks`: `make tick` refuses a task of a feature whose spec says `**Waits on**: NNN` while NNN is open. No
  escape: take its tasks once NNN closes.
- `filing_holds_back`: `make file-staged` puts on `staging` no feature directory the landing's first pass would refuse there -
  no spec.md, a spec owing its FAITHFUL verdict, an Affects problem, a closing owing what closing owes, or, where the filing
  brings it, a refusal of the plan gate, spec-lint, the research pointers or the conflict markers, or a GM question owed
  escalation-check - nor a reviewer note pointing into one; the held directory stays in the filing tree. A filing that would
  turn red a check of the whole tree - process idents, process coverage, GM attributions, money, the audit register - stops
  with `staging` unmoved. What waits on its way to `develop` is `FILING_STRAIGHT_TO_DEVELOP.waits_where_it_would_break`'s. No
  escape but the audit register's own (`MECHANISM_ARRIVES_WITH_AUDIT`): do the step its line names, and a later filing takes it.

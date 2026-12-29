A push lands only a feature's finished work, and a filing puts on `staging` only what the landing would take.

- `active_task_holds`: a push touching an open feature (a `specs/open/features/<feature>/` the delta touches, or the one `.tooling/feature.json` names)
  is refused while a started task of it (`make task-start`) is open: this tree's own whatever the delta carries, another tree's only
  where the commits past `develop` carry its edits. A task nobody started, a mark of a tree gone, the GM-review box and a feature its
  status line closes hold nothing. The standalone tasks are held as one feature's are. An error refuses the push; the CI merge reads it
  as holding nothing. Asked at the push, by `make land` and by the CI merge. No escape: hand the task in
  (`make builder-done F=<n> T=<id> MSG=`), or move the unrelated change to another tree.
- `spec_claim_passes`: a push whose delta stays inside the held feature's own `specs/` directory passes. With two features held, or any
  other path in the delta, it is refused.
- `landing_own_tasks`: the tasks `make land` lands (`KARO_LAND_TICKS`) hold nothing, in the feature `SPECIFY_FEATURE` names alone.
- `ready_beside`: a landing whose every task `make land` rules ready - started (`task-starts.jsonl`), its plan section CLEAR,
  no file of the delta holding another open task's edit - is held by no other started task of its feature (`KARO_LAND_READY`,
  another landed group's as `<feature>:<task>`); every other feature's hold stands.
- `waits_on_holds_ticks`: `make tick` refuses a task of a feature whose spec says `**Waits on**: NNN` while NNN is open. No
  escape: take its tasks once NNN closes.
- `trial_code_kept_off`: the hand-in of a standalone task filed with the field `trial` in its header (`make standard-change RUNS=`, a change
  built only to be timed) runs every step of a hand-in, but moves `staging` to a commit of the task's own file, closed, and nothing else.
  Its code is kept at `refs/karo/trial/<task>` and no branch takes it. The field is read as `staging` holds it: one a builder writes into
  its own task's file sets nothing aside. A trial handed in with a task that is none is refused, with no escape: hand the other in alone.
- `filing_holds_back`: `make file-staged` puts on `staging` no feature directory the landing's first pass would refuse: no spec.md, a spec
  owing its FAITHFUL verdict, an Affects problem, a closing that still owes what `FEATURE_CLOSES_WITH_REPORT` asks, or, brought by the
  filing itself, a refusal of the plan gate, spec-lint, the research pointers or the conflict markers, or a GM question owed
  escalation-check. It stays in the filing tree, with any reviewer note pointing into it: do the step its line names, and a later filing
  takes it. A filing that would turn red a check of the whole tree (process idents, process coverage, GM attributions, money, the audit
  register) stops, `staging` unmoved. The same is asked of what a filing lays onto `develop`; what fails there waits
  (`FILING_STRAIGHT_TO_DEVELOP.waits_where_it_would_break`). The audit register's check alone has an escape, `AUDIT_ENTRY_OK="<reason>"`,
  for a thing it misreads as a mechanism.

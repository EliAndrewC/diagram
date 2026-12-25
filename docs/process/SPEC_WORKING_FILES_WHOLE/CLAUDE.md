Damage to a feature's task, plan or archive files is refused by a script, before a later reader takes it for the record

The script is `l7r-gate check spec-lint`, for every rule but `new_double_id_stops_a_move`. When it runs, what it sets aside as already
standing, and its one skip are `docs/process/SPEC_LINTED_BEFORE_REVIEW/`'s (`run_before_round`, `landed_spec_delta`, `touched_files_whole`).
These rules add no escape: mend the file as the refusal says.

- `task_id_on_one_line`: a task id stands on one task line of its feature, the open tasks and the archived ones read as one list, a task
  that is a file of its own counted as a line; `T076` and `T76` are one id. Instead: a different task takes the next free id from `make
  task-add`; the same box laid twice loses its later copy.
- `new_double_id_stops_a_move`: a move of `staging` or `develop` that adds such a second line is stopped as well, by a check of its own that
  no skip opens. A filing does not move the branch, a hand-in commits nothing, and a snapshot is held red with nothing ejected. Instead:
  keep one line and take the other out, in the tree that files or hands in, then run it again. For a held snapshot, file that change with
  `make file-staged`: the next snapshot is checked without the second line.
- `plan_section_stands_once`: a task's plan section stands in one of the plan's files, and never beside an unfilled `make task-add`
  stub of the same task. Instead: keep the written copy, remove the other.
- `stub_keeps_its_body`: neither heading of a `make task-add` stub, `### <task> (<why: ...>)` and `### <task> Approach (checklist part A)`,
  stands with no words under it. Instead: copy the body from another unfilled stub, or remove the headings of a closed task.
- `archive_entry_has_file`: each part that `archive/index.json` names is a file under `archive/`; a file the index does not name is not
  read. Instead: take the name out of the index and its row's count in `archive/INDEX.md`.
- `research_line_ends_at_value`: the `research:` line under a task line, open or archived, holds its value and at most a note in
  parentheses. Instead: take the added text off every line of the file it reached.

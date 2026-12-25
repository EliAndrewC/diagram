Damage to a feature's task, plan or archive files is refused by a script, before a later reader takes it for the record

The script is `l7r-gate check spec-lint`. When it runs, what it sets aside as already standing, and its one skip are
`docs/process/SPEC_LINTED_BEFORE_REVIEW/`'s (`run_before_round`, `landed_spec_delta`, `touched_files_whole`). These rules add no
escape: mend the file as the refusal says.

- `task_id_on_one_line`: a task id stands on one task line of its feature, the open tasks and the archived ones read as one list, a task
  that is a file of its own counted as a line;
  `T076` and `T76` are one id. Instead: a different task takes the next free id from `make task-add`; the same box laid twice loses
  its later copy.
- `new_double_id_stops_a_move`: a move of `staging` or `develop` that adds such a second line is stopped as well. A filing does not
  move the branch, a hand-in commits nothing, and a snapshot is held red with nothing ejected.
- `plan_section_stands_once`: a task's plan section stands in one of the plan's files, and never beside an unfilled `make task-add`
  stub of the same task. Instead: keep the written copy, remove the other.
- `stub_keeps_its_body`: neither of a stub's two headings stands with no words under it. Instead: copy the body from another unfilled
  stub, or remove the headings of a closed task.
- `archive_entry_has_file`: each part that `archive/index.json` names is a file under `archive/`. Instead: take the name out of the index
  and its row's count in `archive/INDEX.md`.
- `research_line_ends_at_value`: a task's `research:` line holds its value and at most a note in parentheses. Instead: take the added
  text off every line of the file it reached.

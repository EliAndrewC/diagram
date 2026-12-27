The project's documentation is one tree, docs/, divided by kind, and a record is placed by what cites it

- `one_tree_nested_by_kind`: how the project is worked on, and the records of it, stand in `docs/`, in a folder a kind:
  `instructions/`, `process/`, `settings/`, `generated/`. How to do the work on one subject - the maps, the engine, the research record -
  stands with that subject (`map-data/`, `rust/`, `research/`) or in its process decisions, never in a folder of guidance here. A new kind is a folder inside `docs/`, never a second documentation directory
  beside it, unless a compelling reason is put to the GM. All process documents are under `process/` alone.
- `record_placed_by_who_cites_it`: a record that something reviewed cites (a decision, a rule, a code comment, a feature's spec or plan, an
  open task) stays in the repository, in `measurements/` of what it was made for; one that is a log, or a list a tool writes,
  stands in `.tooling/logs/`. A list that a check allows exceptions by, or data a tool computes from, stands beside its tool. A log that nothing reviewed cites is kept in `<git common dir>/l7r-records/` and never committed.

Whoever adds a file places it by these. Nothing checks the first; of the second, a log at its old path is refused: `make builder-done` stops,
nothing committed, on a log written at the path in `docs/records/` it had before 2026-12-26, and names the file its rows go to. It has no escape.

**Refused:**

- `measurement_with_its_decision`: a push whose delta saves a file in `docs/records/measurements/`, where every measurement once stood.
  Instead: save it in `measurements/<YYYY-MM-DD>/<name>/` of what it was made for: the process decision (`docs/process/<IDENT>/`), else the
  feature, else the standalone tasks (`specs/open/standalone-tasks/`). One that several decisions rest on goes to the first of them, and
  the others name it there. Whether the place chosen is the right one, nothing checks. **Escape**: `AUDIT_ENTRY_OK="<reason>"`, two words
  and eight characters or more, as for `DECISION_RECORDED_WHERE_MADE.measurement_named`, whose check it is.

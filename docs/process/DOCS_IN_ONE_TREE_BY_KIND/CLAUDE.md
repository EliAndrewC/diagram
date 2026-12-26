The project's documentation is one tree, docs/, divided by kind, and a record is placed by what cites it

- `one_tree_nested_by_kind`: how the project is worked on, and the records of it, stand in `docs/`, in a folder a kind: `guidance/`,
  `instructions/`, `process/`, `records/`, `settings/`, `generated/`. A new kind is a folder inside `docs/`, never a second documentation directory
  beside it, unless a compelling reason is put to the GM. All process documents are under `process/` alone.
- `record_placed_by_who_cites_it`: a record that something reviewed cites (a decision, a rule, a code comment, a feature's spec or plan, an
  open task) stays in the repository, under `docs/records/`; one that is a log a tool writes or reads stands in
  `.tooling/logs/`. A log that nothing reviewed cites is kept in `<git common dir>/l7r-records/` and never committed.
- `measurement_with_its_decision`: a measurement that a process decision rests on stands in that decision's own folder,
  `docs/process/<IDENT>/measurements/`. One that several decisions rest on, or none, an engine or performance figure among them, is placed
  by the rule above.

Whoever adds a file places it by these. One thing is refused: `make builder-done` stops, nothing committed, on a log written at the path in
`docs/records/` it had before 2026-12-26, and names the file its rows go to. It has no escape.

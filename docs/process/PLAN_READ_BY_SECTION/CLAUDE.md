A feature's finished records are cut into parts, so a reader or a tool opens the part it needs and never the whole

- `records_cut`: a feature's `plan-done.md` and `tasks-done.md` are cut into `specs/<feature>/archive/`, in the record's own order,
  into parts of at most 20,000 bytes (the md-size bar). The records are cut whole task by whole task; a task is
  divided only where it is longer than a part, then at line breaks into parts that hold it alone.
- `review_cut`: `make archive-split` also moves a closed task's entries out of `plan-review.json` into JSON parts of at most
  `BOUND` (65,536 bytes, a GUESS). The live entries stay in the flat file; one task's entries larger than `BOUND` stand alone.
- `cut_when`: a tick and `make plan-archive F=<feature>` cut the two records where the feature has an `archive/` or either record is
  past 20,000 bytes. `make archive-split F=<feature>` cuts them at any size, and again whenever it is run.
- `part_by_index`: `archive/index.json` names each task's parts. For one task's plan section run `make plan-section F=<feature>
  T=T<n>`; for its task line or its review, open the parts the index names. A tool that needs one task does the same.
- `note_for_reader`: `archive/INDEX.md` says what is where and how to find one task, and warns off whole reads and broad greps.
- `part_numbers`: a new part's number follows the highest the record holds. Where two branches each added parts, the merge keeps the
  incoming side's names and renumbers the other's after them.
- `report_elsewhere`: a feature's `report.md` is cut by `docs/process/FEATURE_CLOSES_WITH_REPORT/`, `large_report_cut`.

These rules shape files and refuse nothing, so none has an escape.

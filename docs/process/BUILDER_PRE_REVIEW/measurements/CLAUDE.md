How this decision is measured, and where its runs stand.

- `results/<UTC>/`: a run - `commands.txt`, what was run, and `figures.txt`, what `make pre-review-figures` printed: the five
  figures over the window from `START` and over the last 60 changes, figure (1) by kind, the findings by class and the time
  the run took. Its tables (a row a change, a task, a builder) are left out of the record.
- The sources: the lane's `landed` and `finding` lines (`<git common dir>/l7r-lane/`), the `specs/*/tasks.md` diffs of each
  landed change, the tasks' kind tags and the builder transcripts of the window, read by `l7r-gate measure pre-review`.

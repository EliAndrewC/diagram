A light builder's tree compiles nothing, so it hands in documents, comments and deletions with a stated reason

A light tree is a pool tree named `light<N>`, which has no build cache. Which tasks take one, and how many there are:
`MEASURED_MAX_BUILDERS.light_counted_apart`.

- `nothing_compiles_there`: in a light tree cargo, rustc, each make target that builds, every compiling step of `karo-gate rust` and
  a drawing program are refused. The project's own tools and a guard's suite run on develop's kept build. Instead: check with
  `make builder-checks` and `make doc-checks`.
- `code_turned_back`: a hand-in from a light tree takes what is safe unbuilt: documents, the research record's pages, sources,
  glossary terms and tables written or changed among them, files changed in their comments alone, a
  research data file moved with its text unchanged that no code still names by its old path, and a
  deletion of code, Rust too, whose message says why it is safe, `Deletion safe: <what goes> - <why it is safe>`. What the deletion leaves
  behind goes with it (a `mod` line, a `use` name, a call's argument, an array's length), but no code is added or rewritten, and none may
  still name a file that is gone; promotion tests it. Any other change turns the task back: its work is kept as one commit at `refs/karo/keep/<feature>-<tasks>-light`, the tree is freed, and the task goes to a
  Rust builder, whose tree starts with that work. Instead of writing code there, run `make builder-done` with the work as it stands; so
  too for a measurement that needs a build. With nothing to keep, or documents alone while the task still needs code, which a hand-in would
  take for the finished task, the report's `RUNNER: a Rust builder takes it` does the same: the runner keeps the work, frees the tree, and starts a lane repair or a fix-up again at once.
- `conversion_not_turned_back`: a process-decision conversion, or a bundle holding one, that changes more is refused with nothing
  done, its tree still held. Instead: take the code change out, file it with `make task-add` as a task of its own, and hand in the rest.

No escape for any rule.

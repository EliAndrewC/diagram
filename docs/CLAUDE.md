# `docs/` - the project's documentation, one folder a kind

<!-- PROCESS: FOLDER_GUIDE_IS_AN_INDEX.what_and_when_to_open, FOLDER_GUIDE_IS_AN_INDEX.kept_where_needed -->
<!-- PROCESS: FOLDER_GUIDE_IS_AN_INDEX.given_where_names_do_not_tell -->
<!-- PROCESS: DOCS_IN_ONE_TREE_BY_KIND.one_tree_nested_by_kind -->
Each folder below has its own index: read it before you write there, and add a line to it with a new file. A folder with the name of
an `.md` beside it (`gm-rulings/` beside `gm-rulings.md`) holds that file's parts, listed in the file. A document points to what
another holds and does not copy it.

- `guidance/` - how to draw maps (`maps/`) and keep the research record (`research/`).
- `process/` - how the work is run: the process decisions, one folder each, and the documents on worktrees, reviews, measuring and
  the container. Open it when you change how work is organized, a guard blocked you, or a check names an ident.
- `instructions/` - what a builder, a page session and the main session are told at their start; read by the tools that start them.
- `records/` - what happened: measurements and session records. Open it for the evidence a decision cites. The logs the tools
  write, the review ledger among them, are in `.tooling/logs/`.
- `settings/` - the switches, policies, baselines and exemptions the tools read.
- `generated/` - what a tool writes; never edited by hand.
- `gm-rulings.md` - rulings of the GM's that no feature's `request.md` holds.

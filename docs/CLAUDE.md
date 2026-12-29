# `docs/` - the project's documentation, one folder a kind

<!-- PROCESS: FOLDER_GUIDE_IS_AN_INDEX.what_and_when_to_open, FOLDER_GUIDE_IS_AN_INDEX.kept_where_needed -->
<!-- PROCESS: FOLDER_GUIDE_IS_AN_INDEX.given_where_names_do_not_tell -->
<!-- PROCESS: DOCS_IN_ONE_TREE_BY_KIND.one_tree_nested_by_kind, DOCS_IN_ONE_TREE_BY_KIND.record_placed_by_who_cites_it -->
Each folder below has its own index: read it before you write there, and add a line to it with a new file. A folder with the name of
an `.md` beside it (`process/reviewer-notes/` beside `process/reviewer-notes.md`) holds that file's parts, listed in the file. A document points to what
another holds and does not copy it. How to do the work on one subject stands with that subject: `map-data/CLAUDE.md`,
`pool/CONVERSION.md`, `research/CLAUDE.md`, and the process decisions.

- `process/` - how the work is run: the process decisions, one folder each, and the documents on worktrees, reviews, measuring and
  the container. Open it when you change how work is organized, a guard blocked you, or a check names an ident.
- `instructions/` - what a builder, a page session and the main session are told at their start; read by the tools that start them.
- `generated/` - what a tool writes; never edited by hand. `make-targets.html` there is every make target and its help. The hand-in of a pool tree
  writes it again where a makefile changed, so a builder runs nothing; elsewhere `make docs`, after any edit to a target's `##` line (`make quick`
  refuses a stale one), and after a merge conflict in it. The rest of the folder: its own `CLAUDE.md`.

Not here: the switches, knobs and policies the tools read, in `.settings/`; the logs
the tools write or read, the review ledger among them, in `.tooling/logs/`; and the evidence a decision cites, a saved measurement, which
stands with what it was made for (`process/measurement/part-3.md`, section 7).

<!-- PROCESS: GM_ATTRIBUTION_NAMES_HIS_WORDS.words_kept_at_one_home -->
A ruling of the GM's that no `request.md` holds goes in the feature then at work, `rulings-<YYYY-MM-DD>.md` by the day he gave it, and
the decision it bears on names that file.

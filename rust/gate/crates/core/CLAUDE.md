# `core` - what every crate of the gate reads

Every crate of the gate but `pool` builds on it, and so does `rust/building_maps/`, so an edit here rebuilds them all. Look here before writing a helper.

| open (under `src/`) | when you need |
|---|---|
| `lib.rs` | `Reply`, what every command returns |
| `record.rs`, `record/` | git and files read (`repo.rs`), command-line arguments (`args.rs`), which record checks a change owes (`units.rs`), a bundle's helpers (`bundle.rs`), an outside-the-change note's named effect (`effect.rs`) |
| `make_files.rs`, `../make-forms.json` | a new make target, a new command in a recipe, or a new verb of the gate: the lists it must stand in |
| `checks.rs`, `checks/` | git's text, a scratch directory, what counts as a figure; files only moved (`moves.rs`); the label of a figure seen once (`one_shot.rs`) |
| `cohort.rs`, `plan.rs`, `measure.rs` | a record's value or JSON; a median, an ISO time |
| `measure/time_kind.rs` | every report that states time and which of its minutes block; a new report gets its row |
| `measure/tool_inventory.rs` | the project's tools listed from the code |
| `split_doc.rs`, `quoted.rs` | a document split into parts, read whole; the GM's quoted words, found and compared |
| `change_kind.rs`, `regresses.rs` | the `[kind: ...]` and `[regresses: ...]` tags of a task line |
| `spec_dir.rs` | a feature's directory: never build `specs/open/features/<name>` by hand |
| `delta_base.rs`, `pending_message.rs` | the base a change is read from at a hand-in, and the message its commit will carry |
| `codeid.rs`, `build.rs`, `own_tool.rs` | a file's id less its comments; which build gave an answer; a refusal by `develop`'s kept build and not the tree's own |
| `via_make.rs` | the refusal of an operation not run through `make`, and the list of them: a new verb that compiles or writes state gets its row |
| `difflib.rs` | two texts compared |
| `scatter.rs` | the standard error behind a report's mean, share, median or rate, by which a look tells a miss from chance |
| `word_origin.rs` | which commit brought a word in; any search of the history by content (`git log -S`), bounded and one at a time |
| `logs.rs`, `logs/` | the logs the shell writes through the gate |
| `page_queue.rs`, `checks_door.rs` | a page-session queue's mark; the pop-up batches the dispatch guard reads |
| `record/testkit.rs`, `ci/` | a scratch repository for a test, and one in the branch layout (the `testkit` feature) |

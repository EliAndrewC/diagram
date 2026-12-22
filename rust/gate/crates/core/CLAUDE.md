# `core` - what every crate of the gate reads

Every crate of the gate builds on it, so an edit here rebuilds them all. Look here before writing a helper.

How a module works, and why, is the comment at the top of its own file: this file says only which to open, and a new module gets one
line here.

| open (under `src/`) | when you need |
|---|---|
| `lib.rs` | `Reply`, what every command returns |
| `record.rs`, `record/` | git and files read (`repo.rs`), command-line arguments (`args.rs`), which record checks a change owes (`units.rs`), a bundle's helpers (`bundle.rs`), an outside-the-change note's named effect (`effect.rs`) |
| `checks.rs`, `checks/` | git's text, a scratch directory, what counts as a figure; files only moved (`moves.rs`); the label of a figure seen once (`one_shot.rs`) |
| `cohort.rs`, `plan.rs`, `measure.rs` | a record's value or JSON; a median, an ISO time |
| `measure/tool_inventory.rs` | the project's tools listed from the code |
| `comment_form.rs`, `comment_form/` | a comment read or taken out of a source; which files have comments (`opener.rs`); whether a change is comments alone (`only.rs`) |
| `split_doc.rs`, `quoted.rs` | a document split into parts, read whole; the GM's quoted words, found and compared |
| `change_kind.rs`, `regresses.rs` | the `[kind: ...]` and `[regresses: ...]` tags of a task line |
| `spec_dir.rs` | a feature's directory: never build `specs/<name>` by hand |
| `test_files.rs`, `ident_scope.rs` | a file's tests; the files that cite a process decision |
| `delta_base.rs`, `pending_message.rs` | the base a change is read from at a hand-in, and the message its commit will carry |
| `codeid.rs`, `build.rs`, `own_tool.rs` | a file's id less its comments; which build gave an answer; a refusal by `develop`'s kept build and not the tree's own |
| `difflib.rs` | two texts compared |
| `logs.rs`, `logs/` | the logs the shell writes through the gate |
| `page_queue.rs`, `checks_door.rs` | a page-session queue's mark; the pop-up batches the dispatch guard reads |
| `record/testkit.rs`, `ci/` | a scratch repository for a test, and one in the branch layout (the `testkit` feature) |

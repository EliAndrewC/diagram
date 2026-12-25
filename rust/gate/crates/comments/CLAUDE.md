# `comments` - comments, citations and the tests beside a file

Out of `core`, so an edit here rebuilds only the crates that read it; no crate re-exports it. Under `src/`:

| open | when you need |
|---|---|
| `comment_form.rs`, `comment_form/` | a comment read or taken out of a source; which files have comments (`opener.rs`); whether a change is comments alone (`only.rs`) or only deletes (`deletes.rs`) |
| `ident_scope.rs` | the files that cite a process decision, and which of them a conversion may touch |
| `test_files.rs` | a code file's tests |

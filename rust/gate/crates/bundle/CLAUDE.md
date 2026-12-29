# `rust/gate/crates/bundle/` - the check agents' bundles

What a check agent reads, copied out of the repository.
Paths are under `src/`.

| file | look here when |
|---|---|
| `record/bundle/check.rs` | `make check-bundle`: a question's or a source's bundle, its MANIFEST and what it is refused for |
| `record/bundle/parts.rs`, `keys.rs` | the parts of a question's bundle; a source key's, an intro check's |
| `record/bundle/owed.rs` | the refusal of a bundle for a check nothing owes |
| `record/bundle/check/behind.rs` | the refusal of a bundle from a tree behind `develop` |
| `record/bundle/modal.rs`, `depiction.rs` | `make modal-bundle`, and what `modal-depiction` reads beyond the pop-up, its glyph crop among it |
| `record/bundle/earlier.rs` | the earlier rounds' verdicts handed to the next round |
| `record/bundle/subject.rs` | the files a subject's checks read; a round's reply in this machine's transcripts (the marks: `round_marks`) |
| `record/helpers.rs` | `quote-verbatim`, `record-prepass`, `style-prepass`, `source-pages` as commands and in process |

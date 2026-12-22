# Feature 503 - spec, part 2: the order of the work, and what must not be lost

Part 2 of [`spec.md`](../spec.md), which lists every part. A "documentation tree" is what the tooling calls a light builder's tree: it
compiles nothing.

**FR-001 - Two phases, in the order he set.** "what can be done soon so that we can knock out, like, some of this right away pretty much
because it's just documentation changes"; "the larger stuff can get queued appropriately", as "sort of like low priority because actual
fixes probably come first" (11:10).

- **Phase 1, started at once, in documentation trees**: everything a documentation tree's hand-in takes and that breaks no path a program
  reads. That is:
  - how to make the secrets file, written into the document (FR-005);
  - the sweep of the `CLAUDE.md` files, with its adversarial check (FR-014 to FR-016);
  - "Mode A" and "Mode B" reworded in documents and in code comments (FR-004, FR-017);
  - the comments of `clippy.toml` and `.cargo/config.toml` (FR-026), and the text of the agent files (FR-025);
  - the reading that decides: the review of every script (FR-013), the sorting of the GM's rulings, a line an entry
    (FR-018), of the guidance, with its adversarial check (FR-020, FR-021), of the records (FR-022) and of the settings (FR-023, FR-024).
    Each is a written verdict a file or an entry, carried out in whichever phase its change belongs to;
  - the moves and deletions of documents that no program names by path.
- **Phase 2, queued at low priority**: everything that changes code, or a path code reads. A phase 2 task never goes ahead of a real fix
  that is ready.
- Some items have a part in each phase: the document is put right now, and the file moves when its reader does.
- A change that proves to be more than a documentation tree takes is moved to phase 2; it does not hold up the rest of its task.
- The marks in the session's contents list are a first sorting. The task that does an item checks its own.

**FR-002 - The first compiled task lets a documentation tree delete a script nothing names.** "I would expect that things like deleting
unused scripts would be things that we could do in a documentation tree. Does that sound right to you? I would hope that we could"
(11:10). Today it cannot: the hand-in (`rust/gate/crates/land_hand_in/src/hand_in/light.rs`) takes a change of documents and comments
alone, by the rule in `rust/gate/crates/core/src/comment_form/only.rs`, and a deleted script is neither.

- After it, the hand-in also accepts the deletion of a whole script, or of data or a fixture that served one, where nothing in the tree
  names it, read as the tree stands after the change: a document that named the script is corrected in the same hand-in.
- **It never covers a file the build compiles or reads**: Rust source, a manifest or a build script. Rust names a module by a `mod` line,
  without its file name, so such a file can look unnamed and still be compiled, and a documentation tree, which compiles nothing, would
  hand in a broken build unseen.
- A file counts as named by a full path, by a path from another folder, by its own name with or without the extension, or where a
  program reaches it by walking its folder or by a pattern. A finished spec or a dated record that names it does not count.
- Where something still names the file, the hand-in is refused and says where.
- Being first among the feature's compiled tasks is this spec's choice: each deletion after it then needs no compiling tree. It keeps
  phase 2's low priority against real fixes.

**FR-003 - Nothing is lost.** This binds every other requirement.

- **The GM's words.** No quotation of his is altered, shortened or paraphrased by a move, a rewording or a deletion, wherever it stands: a
  ruling, a document, a code comment, a setting's `why`. A file that holds his words is deleted only when each passage is found, character
  for character, in its new place or already stands in a `request.md`; the task records which.
- **Files git does not hold.** A deletion or a move in `/diagram` starts from a list of what is untracked there, ignored files included. An
  untracked file is deleted only when what writes it, and that it can be written again or is not wanted, has been stated. A landing neither
  moves nor removes such files, so each task that touches one says how it is done in `/diagram` itself.
- **References.** A file moves or goes in the same landing as every live reference to it: code, scripts, the Makefile, documents, links,
  agent files, `.gitignore`, `.gitattributes`, and the comments that name it. `.gitattributes` gives several files under `docs/records/`
  their own way of merging by path; a move that left it behind would lose rows silently.
- **Records of the past are not rewritten.** Finished specs, dated measurements and a decision's history keep the paths and terms of their
  day (a choice: they say what was true then).
- **Read first.** Nothing is deleted before its contents are read. "I haven't, like, looked at everything" (10:44) is his reason for asking
  that the feature do so.

**FR-004 - Comments in code are documentation work.** "we can edit code comments that refer to that without that becoming an actual task
that requires, uh com- compilation, right? ... that recompile can happen on staging and should be safe for us to do" (11:15).

- The wording of comments is changed in phase 1, in documentation trees. The hand-in accepts it already: `only.rs` strips the comments from
  a Rust file's old and new text and passes a change where the rest is equal, and does the like for the `#` comments of a shell file, a
  Makefile and a TOML file.
- What is not a comment is code and stays in phase 2: text inside a string, such as "engine code, Mode A procedure, cited page, claims
  record or task row" in `rust/gate/crates/cohort/src/push.rs`, and the names `mode_a` and `mode-a` themselves.
- A comment that must point to such a name keeps the name until the rename.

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
  - the moves and deletions of documents that no program names by path;
  - the deletions FR-002 takes: dead scripts, finished settings and retired agents, with what names them. "Since it's only deletion?  So we can
    dothat now." (2026-12-25, about 5:34 PM).
- **Phase 2, queued at low priority**: everything else that changes code, or a path code reads. A phase 2 task never goes ahead of a real fix
  that is ready.
  - **Except** the whole-folder moves of FR-027, with what must come before each: they are not held for low priority. He asked on 2026-12-25
    which of the work may go now: "And moving folders sounds like docs only too, right?" That they may is a reading of that question, made
    because the link leaves every reader working. What follows a move, its readers and the end of its link, stays at low priority.
  - **From 2026-12-25, 9:27 PM Eastern**, no phase 2 task is held for low priority. He wrote then, of 503 and other open features: "I'd like
    to prioritize closing out those features, since every open feature represents some amount of cognitive overhead for me to keep track of.
    Any reason we can't finish their work soon?  Like witin the next hour or two?" That this took the place of phase 2's low priority is a
    reading: he names neither the fixes nor the two phases. It reaches no task handed out before it.
- Some items have a part in each phase: the document is put right now, and the file moves when its reader does.
- A change that proves to be more than a documentation tree takes is moved to phase 2; it does not hold up the rest of its task.
- The task that does an item checks its own phase.

**FR-002 - A documentation tree may delete what is believed safe to delete.** "I would expect that things like deleting
unused scripts would be things that we could do in a documentation tree. Does that sound right to you? I would hope that we could"
(11:10). He ruled wider on 2026-12-25, about 11:55 AM (kept in
[S1513](../../../../closed/standalone-tasks/S1513.md), which built it): "let documentation builders hand in deletions for unused files, setting
lines, old scripts, and I guess in general things that we think are safe. Like, I think I do want Rust code to be able to be deleted if it
falls into one of these categories. [...] Or if there's just some reason to think it's safe, even if in general Rust code deletion usually
doesn't."

- **What it takes**: a deletion, of Rust source too, where the hand-in's message states the reason it is safe, on a line
  `Deletion safe: <what goes> - <why it is safe>`. One with no such reason is turned back.
- **What goes beside it**: only what the deletion leaves behind, its `mod` line or an import nothing else uses. A hand-in that adds or
  rewrites code is turned back, as before. A document that named the file is corrected in the same hand-in.
- **What the hand-in searches**: the code, for a deleted file's path from the root and, for a `.rs`, for its `mod` line. Where one still names it the
  hand-in is turned back and the naming file said. The wider search - the bare name, a path from another folder, a program that lists or
  matches the folder - is the builder's, by hand, and what it showed is the reason stated.
- **What confirms it**: "if we believe the deletion to be safe, then we can just do the deletion, land it on staging, and then let promotion
  confirm that it is safe [...] That commit gets ejected, and then we have a builder fix it" (2026-12-25).
- **What it reaches here**: "Clearing out dead scripts, finished settings, and retired agents should be a documentation task" (2026-12-25, about
  5:34 PM). Each is one where it is a deletion alone; where code must be rewritten with it, it is phase 2.

**FR-003 - Nothing is lost.** This binds every other requirement.

- **The GM's words.** No quotation of his is altered, shortened or paraphrased by a move, a rewording or a deletion, wherever it stands: a
  ruling, a document, a code comment, a setting's `why`. A file that holds his words is deleted only when each passage is found, character
  for character, in its new place or already stands in a `request.md`; the task records which.
- **Files git does not hold.** A deletion or a move in `/diagram` starts from a list of what is untracked there, ignored files included. An
  untracked file is deleted only when what writes it, and that it can be written again or is not wanted, has been stated. A landing neither
  moves nor removes such files, so each task that touches one says how it is done in `/diagram` itself.
- **References.** A file moves or goes in the same landing as every live reference to it: code, scripts, the Makefile, documents, links,
  agent files, `.gitignore`, `.gitattributes`, and the comments that name it. The one exception is a folder moved whole behind a link (FR-027). `.gitattributes` gives several files under `docs/records/`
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

**FR-027 - A folder that moves whole leaves a link at its old path, and the link goes last.** "And can't we use symlinks not checked into
source control to avoid conflicts during the transition period?  Like leaving the `settings/` folder in place with symlinks to the new
locations so that there's no conflict?" (2026-12-25, about 5:41 PM).

- **Which folders**: `legacy-hand-authored-pool/` to `pool/legacy/` (FR-009), `l7r/diagram/` to `map-data/` (FR-011), and `docs/settings/` to
  `.settings/` (FR-023), each with its files as they are. A folder whose content is spread over several homes, or deleted, takes no link:
  no one link can lead to it, and its files go with their readers as FR-003 has it.
- **The order**, each step a hand-in of its own:
  1. What a link cannot serve - code that asks git for the old path or compares its text - is taught the new path beside the old. It changes
     nothing while no such folder stands.
  2. The folder moves and the link takes its place, with no change of code. Only what the move itself breaks goes with it: relative links in the
     moved documents, and rows of a list that name a moved file by its size or path.
  3. The readers are changed to the new path, in any order, a crate at a time.
  4. The link goes, once `git grep` finds no live reader of the old path. Only then is SC-001 met for that folder.
- **The link is checked in, one a folder: the session's change to his words**, to be told to him. Tried on 2026-12-25 in a scratch repository, a
  move against work begun before it that edited one file and added another:
  - a checked-in link at the folder's old path merged clean both ways, the edit and the new file landing in the new folder;
  - an untracked link merged as well, but a work tree or a fresh clone that takes the move in has no link, so the old path reads nothing there;
  - a link for each file conflicted.
- **What still conflicts**: work begun before the move that deletes a file of the folder. Git stops on it, and the deletion is made again at the
  new path.
- **Untracked files under the old path**: git removes an ignored one, saying nothing, when the link comes in at its folder's place (tried
  2026-12-25). So each checkout that holds any is found first, and what must be kept is copied out and compared before the move is handed in.

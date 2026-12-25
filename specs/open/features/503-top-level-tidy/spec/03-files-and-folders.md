# Feature 503 - spec, part 3: files and folders

Part 3 of [`spec.md`](../spec.md), which lists every part. FR-003 (what must not be lost) binds each of these. Counts are `git grep`,
`git ls-files` and `wc` in this tree, 2026-12-22.

**FR-005 - The example secrets file goes, and a document says how to make the real one.** "as long as it's documented, then I think it can
just go" (9:55).

- `docs/process/container.md` says how to make `development-secrets.ini`: where it goes, its contents, and that git ignores it. That
  document is a choice: he said "our, like, deploy instructions or whatever", no document has that name, and a fresh container's setup
  starts from this one. [phase 1]
- The error in `rust/gate/crates/ci/src/ci/config.rs`, which tells the reader to copy the example, gives the contents instead - a `[github]`
  section with the key `codebuild_pat`, to be filled - and names the document. The example is deleted in the same landing. [phase 2]
- The rule in `.gitignore` that ignores the real file stays; its comment names the document.

**FR-006 - The root's `l7r-guard-permits.jsonl` is deleted.** "I agree that we can just delete" it (9:55). The guard keeps its permits in
the git directory (`rust/guard/command_rules/src/guards/guard_file_hooks.rs`), and that file is not touched.

**FR-007 - The dead leftovers go.** "deleting the dead leftovers is good, and cleaning up our .gitignore is good" (9:55).

- `.ruff_cache`, `.rust-ext` and `l7r/diagram/.gencache/registry_rows.json` are deleted from `/diagram`. All are untracked, so this is done
  there by hand, each after FR-003's reading. The root's own `.gencache` is in use by the Rust and stays.
- Their `.gitignore` lines go with them (FR-026).

**FR-008 - `.clones` goes, once what is still used has a new home.** "I'd love to get rid of .clones because that is kind of an old thing"
(9:55).

- **Still used: the session claim map, `.clones/.session-clones`.** Written by `rust/guard/upkeep/src/guards/clone_sync_hooks.rs`; read by
  `rust/guard/shared/base/src/session.rs`, `rust/guard/run_state/src/guards/stall_watchdog_hooks/pass.rs`,
  `rust/gate/crates/pages/src/runner/work.rs` and `scripts/hooks/lib/failed-open-log.sh`. It moves to the main checkout's `.tooling/`,
  untracked, as the proposal he answered said. Its writer and all its readers change together, and the entries of sessions then alive are
  carried over.
- **Named only as a fallback: `.clones/RESEARCH-CLAIMS.md`**, a sealed copy; the live sheet is in `.worktrees/`. The two places that name the
  old one (`rust/guard/shared/base/src/layout.rs`, `rust/gate/crates/pages/src/research_claims.rs`) are pointed at the live one.
- The rest (the `.render-sync.*` files, `.sync.lock`) and any other use the work finds are settled before the folder is deleted. Code that
  recognizes `.clones` in old transcripts and logs may stay (a choice): it reads a record, not the folder.

**FR-009 - `legacy-hand-authored-pool` moves to `pool/legacy/`.** "yes that should include moving legacy-hand-authored-pool into a new
pool/legacy/ directory" (9:55).

- The folder moves whole, behind a link (FR-027).
- The legacy maps stay frozen: no walk of `pool/` takes one for a live map, or `legacy` for a tier. `rust/gate/crates/pool/src/walk.rs`
  tells the two apart today by the root folder's name, and reads each folder in `pool/` as a tier.
- `.gitignore`'s rules for `pool/` match maps two folders down; the legacy maps will be three down, so their renders get a rule of their own.
- **The 39 untracked renders in `/diagram/legacy-hand-authored-pool`** (19 `.svg`, 19 `.png`, 1 `.html`) cannot be rebuilt, and `git mv`
  leaves them behind. They are moved in `/diagram` itself, a checksum of each taken before and compared after. A copy of all 39, compared and
  matching, stands outside the old folder before the move is handed in, since the link that takes the folder's place removes them (FR-027). The old copies are not deleted on the strength of another archive: the one `.gitignore` names
  (`/host-l7r-repo/diagram-render-archive/`) is not to be found from this container.

**FR-010 - The Makefile is split into includes, as its own separate task.** It "should be its own separate, like, task"; "Makefile includes
that could maybe be in a subdirectory", split "the same way we split up our Rust files or our tests", with "an index saying where things
live" (9:55).

- It is 2,015 lines and 331,795 bytes. The includes stand in `scripts/make/`, their index in that folder's `CLAUDE.md`: both are choices,
  since a folder at the root would add to what this feature tidies.
- No target changes its name or what it does.
- Every reader of the Makefile reads the includes too, or is shown not to need them, in the same task: 36 `.rs` files outside the tests
  hold the literal `"Makefile"`, and some scripts and agent files name it. A reader that opened the root file alone would miss each moved
  target and say nothing.
- The Makefile's `FILE_SIZE_OK` line goes with its reason, and the root file and each include stand under the project's 1,000-line bar.

**FR-011 - `l7r/` becomes `map-data/`.** "moving L7R into map data does seem like a good idea"; "I don't think we need a diagram subfolder";
"map data (map data -> map-data/) is a good name" (10:15).

- `l7r/diagram/` moves whole, behind a link (FR-027). Its readers follow, and `l7r/` goes with the link.
- What the Rust reads there (the pop-up and glossary texts, the building types) stands in `map-data/` with no `diagram` level. "you can use
  your best judgment" covers the arrangement inside it.
- `knobs.json` "would either go away completely or become part of our settings". The first choice is that it goes away: the session found
  that it sets nothing, being the deleted Python engine's list of knobs, still read by `rust/gate/crates/registry/src/conditions.rs` and
  `rust/mode_a/src/page/explain.rs`. Those readers ask the Rust's own registry instead. A value in it that is found to set something goes to
  `.settings/` (FR-023).
- `l7r/diagram/CLAUDE.md` loads itself today for `pool/` and `tests/` as well as its own folder, by the root file's account; what it tells
  a session stays reachable from each. About 275 files outside `specs/` and `docs/records/` name `l7r/diagram`.

**FR-012 - `scripts/` keeps its name, and its Markdown goes under `docs/`.** "If the only thing under scripts are actually scripts, then
that's great"; "Markdown files that are not like a CLAUDE.md should go under Docs. So yes, I would like to, uh, have builder instructions
go under Docs" (10:15).

- After it, the only Markdown under `scripts/` is `CLAUDE.md` files. The files that move are those of `scripts/container/`, the builders'
  brief and rules among them; the folder in `docs/` is the plan's to name.
- The programs that read them by path (the brief builder, `rust/gate/crates/task_brief/src/builder_brief.rs`, and the carry's
  `rust/gate/crates/land_carry/src/carry/overlap.rs`), and the container setup, change in the same landing.

**FR-013 - Every script is reviewed, and what is dead goes with its tooling.** "look through all of our scripts and see which of them we
actually still need, which we still use. Are any of them tied to like, processes and procedures that are still things that we care about?
Or are some of them just, like, dead or temporary or old, and we can get rid of them" (10:30).

- Each of the 58 tracked files under `scripts/` gets a verdict, with what was looked at: what calls it, which process it serves and
  whether that process is still wanted. The verdict is needed (kept), misplaced (moved) or dead, temporary or old (deleted). That little
  names a script is a first sign and no verdict; the session's list of 10:30 is such signs. [phase 1]
- A deletion takes with it what served only that script: its make target, its test, its fixture, the code that read it, its row in
  `scripts/CLAUDE.md`. [a documentation task where it is a deletion alone, the target, test, fixture and rows that name the script
  included (FR-002); phase 2 only where code must be rewritten]
- `scripts/gates/closed-before-375.txt`, which to him "screams "legacy"", goes with its reader in
  `rust/gate/crates/reviews/src/reviews/closing.rs` and its writer in `rust/gate/crates/cohort/src/close_check.rs`,
  once feature 498's closed folder can say which features were closed before the report existed. Until then it stays, or a finished feature
  would be refused for want of a report (a choice).
- **`scripts/measure/` goes.** "don't they usually become part of process decisions?" (10:30): a measuring script belongs to the decision or
  task it measured for. `inline-census.sh` counted for feature 449's port, which is finished: it goes with its target and
  `tests/hooks/census-guard-inputs.txt`. `callgrind.sh` is a general profiler; if the review finds it used it moves to another folder of
  `scripts/`, and if not it goes.
- `scripts/CLAUDE.md` says what is there afterwards. It lists a `record/` folder today that does not exist.

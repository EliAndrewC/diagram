# T01: what the root CLAUDE.md's sweep sends to other documents

Load this file when: you do T79, which puts these into the documents they belong to, or T52 for the last item. Each was found on 2026-12-22.

1. **`docs/process/worktrees/part-2.md` ("GATED") and `part-3.md` ("TWO ROUTES TO MAIN")**: both list the engine paths as `l7r/**/*.py`,
   `l7r/diagram/buildings/types.json`, `rust/**/*.rs`, `pool/*.json|*.svg|*.notes.md`. The code's list (`ENGINE_DIRS`,
   `rust/gate/crates/tree/src/delta.rs`) has no `.py`, and has also `Cargo.toml` and `Cargo.lock` under `rust/` and `.json` under
   `legacy-hand-authored-pool/`. The root's sentence, cut: "The delta picks the route: no engine code -> DIRECT; engine code
   (`l7r/diagram/buildings/types.json`, `rust/**/*.rs`, `pool/*.json|*.svg|*.notes.md`) -> GATED on a green `make done`." Its new place is these
   two, with the code's list.
   **T79: placed 2026-12-23**, and in `part-5.md`, which listed `.py` too. Part 2 also named `pyproject.toml` and the lockfiles as no engine
   code: the first is gone and `Cargo.lock` is engine code, so both came out.
2. **`docs/process/worktrees/part-3.md`, "Concurrent sessions: coordinating feature numbers"**: the root's sentences, cut, and not found elsewhere
   under `docs/`: "**A feature is REPOSITORY + number.** This repository's numbers continue from 132 (gm-assistant restarts at 200)."
   **T79: placed 2026-12-23**, at the head of that section.
3. **`docs/process/audits/building-before-review-clears.md`**: says its rule "is a line in the root `CLAUDE.md` ("Development workflow")". No such
   line stood there before this sweep, and none does now; that clause goes, and the pointer to `docs/process/feature-work.md` after it stays.
   **T79: done 2026-12-23**, the pointer naming its part 4, where the text is.
4. **`.gitignore`, for T52**: two comments (lines 24 and 135) send a reader to the root's "Parallel ..." and "Concurrent sessions" sections, which
   it does not have.

Cut from the root and already in its place, so nothing to move: the paths from before feature 329 and the status rule
(`docs/process/feature-work/part-4.md`), the rule on moving a check earlier (`docs/process/audits/check-tier-checks.md`), `make land-tooling`
(`docs/process/worktrees/part-3.md`), render-sync (`part-1.md` and `part-2.md` there).

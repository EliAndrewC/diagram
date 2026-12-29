# `land_carry`: a commit carried, main taken, a change ejected

The merge rules every hand-in, filing and landing uses. A file's head comment says what it settles, when it stops, and the case that
asked for it. Under `src/`:

| open | for |
|---|---|
| `carry.rs` | `make carry`, and which rule each kind of file gets. Start here when a merge stopped or resolved wrongly |
| `take_main.rs` | `origin/main` merged into `staging`; `take_main/copies.rs` where main holds copies of what the branch holds, `take_main/base.rs` for a merge that moves no branch |
| `eject_revert.rs` | a failing change reverted off a branch and its repair filed; `eject_revert/untick.rs` takes its tick and plan section back, `eject_revert/apart.rs` settles a file that stops a revert though nobody's work is in the way, `eject_revert/alone.rs` takes a change out for a caller that ejects nothing |
| `keep.rs` | a merge or revert left in a repair builder's tree with its conflict |
| `folded.rs` | the fix-up of a batch the lane ended, folded into the next one |
| `pull_archive.rs` | a merge of main stopped on a feature's archive, finished |

In `src/carry/`, the forms of the carry:

- `pick.rs`: one commit picked and committed. `apply.rs`: applied and left uncommitted, as a hand-in does.
- `relaid.rs` (498 T11): a commit cut before the features moved, written again in the new layout before either picks it; its
  `feature.rs` puts a task's line, section and tick in the task's own file, `store.rs` writes the git objects, `followed.rs` puts each
  task's file where its new base holds that task (S1548).
- `foresee.rs`: what `apply.rs` would stop on, asked with nothing applied.
- `resolve.rs`: the rules run over a stopped pick's paths. `paths.rs`: which path is a tasks file, which a plan.
- `taken.rs` and `taken/`: what the base already holds, dropped from a pick; a file added to a directory that has since moved.
- `deleted.rs`, `generated.rs`: a deletion, or a generated `refs.json`, accepted at the final check.
- `both_sides.rs`: lines both sides added at one place, both kept. `standing.rs`: whether HEAD holds the change already, an empty pick skipped.
- `overlap.rs`: the log line a carry writes about its conflicts.
- `pull_tasks.rs`, `pull_stubs.rs`: the same rules when git itself pulls main.

And its rules by file:

| the conflict is in | open |
|---|---|
| `specs/open/features/*/tasks.md` | `union.rs` first; `settled.rs` (ticked or withdrawn on one side), `boxes.rs` (the lines under a box), `once.rs` (a block laid twice), `rolled.rs` (a box moved into a part) |
| `specs/open/features/*/plan.md` | `sections.rs`; `sections/archived.rs`, `sections/known.rs` (two merge bases), `sections/opening.rs` |
| `specs/open/features/*/archive/` (`index.json`, `INDEX.md`, two parts of one number) | `rust/guard/shared/records/src/features/archive/merge.rs`, which `resolve.rs` calls first |
| the review ledger and other union files | `ledger.rs`, which also moves rows of a part past the size bar on to the newest |
| the process reviewer's notes | `notes.rs` |
| a `.jsonl` file | `records.rs` |
| a decision's `history.md` or `history/<nn>.md` | `history.rs` |
| a task's own file, a note folded in beside its plan section | `noted.rs` |
| prose, a comment or a help line | `words.rs` |
| lines both sides added at one place | `added.rs` |
| a page's checks brief, or a merge with two merge bases | `crossed.rs` |
| `docs/process/claims-index.json`, `claims-blocks.json` | `claims_rows.rs`; what each key becomes: `../process_claims/src/process/merge.rs` |
| any other file a tool writes as records under keys (`keyed.rs`'s `kind` lists them), and those files in every `git merge` | `keyed.rs`; a new file with no rule: `keyed/tests/tree.rs` |
| `specs/open/features/*/request.md`, the make-targets page, or an ident's `refs.json` or `ident.json` | `carry.rs` itself |

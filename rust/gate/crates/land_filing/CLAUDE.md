# `land_filing`: the filings onto `staging` and `develop`

<!-- PROCESS: FLOW_TEST_EXTENDED_WITH_LANE.lane_change_extends_flow -->
What the coordinating session and the page sessions put on the branches; a builder's work goes by `land_hand_in`. A file's head comment
says how it works and why. A changed filing extends the flow test's cases in `lane_flow/src/flow/tests/`. Under `src/`:

| open | for |
|---|---|
| `file_staged.rs` | `make file-staged`, its steps in order; each step's file is below |
| `fast_track.rs` | a filing of files under `specs/` alone put onto `develop` at once, and the promotion's merge of `develop` |
| `process_refs.rs` | the process decisions' `refs.json` written again when what they list moves |
| `guides.rs` | a gate crate's `CLAUDE.md` table past the size bar moved into `guide/` parts |

In `src/file_staged/`:

- The doors: `tick.rs` (`make tick`; `tick/lookups.rs` the lookups it makes standalone), `own_tree.rs` (`land --file-own`: a tree that the project files by a command of its own), `from_held.rs` (from a builder's held tree).
- What is committed: `gathered.rs` (the paths of a filing, gathered and committed), `done_rows.rs` (the arbiter's done rows), `new_files.rs` (a report's
  or a kept `docs/` file's first copy, untracked), `plan_rows.rs` (plan
  reviews' ledger rows).
- What refuses a filing: `md_size.rs`, `scale.rs` (a source file past the line bar), `register.rs` (the audit register), `coverage.rs` (the reviewer notes and their ledger).
- Staged work a filing takes and does not refuse: `withdrawn.rs` (a withdrawn task's move), `rolled.rs` (a roll-over).
- What is held back while the rest goes: `held.rs`, `held/closing.rs`; `kept_ref.rs` keeps the session's place beside it.
- A fix made by hand, stopped until its answers are kept: `hand_answers.rs`.
- What a tool committed that no filing has taken yet, filed alone: `kept_commits.rs`.
- Long files cut into parts: `rolled.rs` before the filing, `settled.rs` (plan.md, tasks.md, the archive and
  the review ledger) after its merge.
- How it reaches the tip: `moving.rs` moves the clone to the filed commit; `replay.rs`; `own_merge.rs` where that stops and the tree merged `staging` in itself; `carried.rs` for the session's uncommitted edits.
- What a stopped filing says: `stopped.rs`, `archive_stop.rs`.

In `src/fast_track/`:

- `specs_alone.rs`: whether a filing holds files under `specs/` alone, which, their merge onto `develop`, and why it waits.
- `refs.rs`: the idents' `refs.json` written from `develop`'s own tree with the filing laid, and from a merged one.
- `spec_files.rs` and `spec_files/`: the merge of plan.md and the archive's index on a tree, by `land_carry`'s rules.

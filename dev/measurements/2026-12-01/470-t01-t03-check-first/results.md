# 470 T01 and T03, checked first: both overtaken by 451 T285 (pool trees), T03 also by 464 T62 (tools from develop)

Load this file when: you are closing or reopening 470 T01 or T03, or weighing whether builders can still disturb one another's
files or builds.

Checked 2026-12-01 at about 15:40Z by the 470 T01 builder in `diagram-backlog-t270` (develop 4aa7fc61a4). The task lines carry
"check first: possibly done by 451 T285 (7af8a39d52: builders work in standing pool trees, not the shared clone)". Neither is built:
both shapes the lines describe need two builders in one working tree, and since T285 no two builders have shared one.

## The measurement: every builder edit since T285, by tree

The clone's event log (`/diagram/.clones/diagram-backlog/.git/l7r-events/*.jsonl`), every Edit and Write by a subagent (`by` set)
from 2026-11-26T15:20Z (T285's landing, 7af8a39d52 at 15:19Z) to this check: 5,047 edits.

| where | edits |
|---|---|
| a pool or auxiliary tree (`diagram-backlog-<b1..b3,t269..t271>`) | 4,324 |
| the session's clone's work tree (`diagram-backlog/`) | 251, every one under `specs/` (spec-amend's drafts); **0 Rust** |
| the clone's git dir (reports, handoffs) | 283 |
| scratch and `/tmp` | 189 |

- **Rust edits (`*.rs`): 3,267, every one in a pool tree** but 19 scratch files (`rs-edits-by-tree.txt`).
- **No two builders' edit windows overlap in one tree**: each (tree, agent, task)'s first-to-last edit window, 559 windows over six
  trees (`edit-windows-by-tree.tsv`), sorted by start; no window opens before an earlier different agent's window in the same tree
  has closed. The detector fires on a two-row fixture that overlaps (checked in the session).

## T01: a crate-wide `make format` reaches only the caller's own tree - DONE by T285

- **Why, in the code**: `make format` runs `$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh rust format`; the launcher's
  `TREE` is its own path cut at `/scripts/gates`, exported as `L7R_GATE_TREE`; `l7r-rust`'s `world_here`
  (`rust/gate/crates/rustc/src/rustc.rs`) roots the run there, and `format_crate` (`rustc/assertline.rs`) formats only the crate dir
  under that root. A pool tree is its own git worktree, held by one task at a time (`make builder-tree`), so the only uncommitted
  files a format can reach are the caller's.
- **Probe**: in `diagram-backlog-t270`, a misformatted line appended to `rust/gate/crates/pool/src/cache.rs`, then
  `make format CRATE=rust/gate/crates/pool`: the line was reformatted in this tree (`M` in its status), and the 156 `*.rs` files of
  that crate in the six other trees (`diagram-backlog`, `-b1`, `-b2`, `-b3`, `-t269`, `-t271`) kept their mtimes (an empty diff of
  path-and-mtime listings before and after). The file was restored; the tree's status clean.
- **Measured shape of the old finding** (a format touching a file another task's edits name): needs another task's edits in the
  caller's tree; 0 such edits since T285 (above).

## T03: one builder's non-compiling edit stops another builder's gate commands - DONE by T285, and by 464 T62 for the session

- **Why, in the code**: the gate launcher builds from `$TREE`'s sources into `~/.cache/l7r-cargo-target/<tree's name>`, both per
  tree, so a file that does not compile in one pool tree stops only that tree's build. The session's clone (the main worktree)
  under `hand-in-base` `staged` runs develop's last good build (`scripts/hooks/lib/tool-source.sh`, 464 T62; a develop that does
  not compile is stamped `failed` and `good` is kept), so even a broken file in the clone no longer stops its gate commands.
- **Measured** (the refusal "another builder in this tree is mid-edit", in this session's transcripts): since T285 it was printed
  in pool trees only for that tree's own holder (no tree had a second builder, above), and twice in the session's clone, both on
  2026-11-28 (22:22Z `rust/gate/crates/lane/src/runner/run.rs`, 23:51Z `rust/guard/shared/src/lane_log/write.rs`). Neither was a
  builder mid-edit there: both followed the session's own hand-in merges in the clone under `hand-in-base` `clone` (22:22Z
  `merge rc=1`; 23:51Z two merges leaving `write.rs` `UU` with conflict markers), which `staged` replaced at 2026-11-29T00:07Z; on
  that day both files were edited only in pool trees (b1, b2, t269, t270, t271). None since.
- **What would reopen it**: switching `hand-in-base` back to `clone` makes a hand-in's conflict land in the clone's work tree again;
  the tools from develop still keep the session's gate commands running (they do not build the clone).

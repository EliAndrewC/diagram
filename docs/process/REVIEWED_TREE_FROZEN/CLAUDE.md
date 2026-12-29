No engine edit lands in a tree that a running map review reads, or that a roll is running in

- `engine_edit_waits`: an Edit, Write or NotebookEdit of an engine path (one `karo-gate plan engine-edit` says yes to: Rust source
  and Cargo files, the pool's map files) is refused while a review or a roll holds its tree, a comment-only edit too. A doc, a test
  outside `rust/` or a script passes. No escape: draft the fix outside the tree and make it once they have returned, or stop the review.
- `review_unfinished`: a review holds from its dispatch until its `meta.json` says `finished`, its transcript ends on `end_turn`,
  or it is stopped and acknowledged. It counts however old or still it is. Only this session's map reviews count:
  settlement-review, building-review, glyph-check, size-audit and fix-check.
- `stalled_stopped_first`: a review waiting on a reply and unmoved for 300 s (`AGENT_STALE_S`, a GUESS, `AGENT_STALL_REPORTED`'s) is
  listed as stalled and still holds. `TaskStop` it, then run the `ack` command the refusal prints, exactly.
  For a review stopped before it is listed as stalled the refusal prints no command: run
  `scripts/hooks/agent-stall-hooks.sh ack <subagents dir> <id>` yourself, with the id from the refusal's `running:` line and the
  directory `subagents` under the session's transcript path less its `.jsonl`. It lets the review go at once, with no wait for the
  300 s.
- `own_tree_alone`: a review whose dispatch prompt says `Review tree: <tree>, a worktree at <commit>` holds that tree alone. One that
  names no tree, or a tree that is no worktree now, holds every tree the session owns.
- `roll_freezes_tree`: a Rust gate, cohort or work-budget roll holds the tree it runs in, whatever the reviews there read, until it
  ends, whoever started it; a roll in another tree does not.

# 461 close-out: boxes whose work already stands on develop (2026-11-29)

Re-verified on a tree at develop (ffa5ebc511); each commit is an ancestor of it. Method: read the file and line named.

| task | commit | evidence |
|---|---|---|
| T91 | b596ee0c4a (461 T81) | no `specs/*/queue.txt` has a `#!` line, and no reader of `order=queue` stands in rust/ outside a policy.rs doc line and a test string (policy.rs:32, policy/tests.rs:264); the ejected commit 1136054db4 (repair r1) is not in develop and r1 is not in `make lane`'s "repairs open" (r29, r30, r31, r32, r37), so it is no longer offered to builders |
| T99 | 13fbbdf1fc | rust/gate/crates/lane/src/runner/run.rs:725 and :763 - the landed minutes are the batch's, summed from its run lines (`ended_batch`) |
| T105 | d1c3c6333b | rust/guard/shared/src/builder_queue/policy.rs `Source::Repair` ranks by number; test `a_features_repairs_rank_by_their_number_never_as_text` (policy/tests.rs:212) puts r2 before r10 |
| T106 | 0dc0895f98 | "performance work first" is gone from rust/gate/CLAUDE.md, scripts/container/builder-brief.md, docs/guards.md, docs/process-decisions.md (grep: no hit); each names SCHED_OK |
| T112 | d537639b2e | tests/hooks/test-set-down-hooks.sh:176-183 - the prompt is appended when `.git/idle-listed/s14.json` stands, not after a 0.5 s sleep |
| T119 | c53d5856b6 (T104) | T104 is an ancestor of develop; T83 is still open, so the ordering the line asks holds |
| T154 | 03e28b5da5 (461 T152) | rust/guard/src/guards/clone_sync_hooks.rs:603-608 prints the standing lane hold at every coordinator prompt (`lane_hold::standing`) |
| T158 | 03e28b5da5 | rust/guard/shared/src/protocol.rs:73-115 - a printed text is said with a notice or rewrite, first among them; tests `a_printed_line_is_said_with_another_guard_s_notice_and_rewrite` and `a_stop_block_wins_over_a_printed_line_and_carries_it` (protocol/tests.rs) |

## Left out: T117 (not ticked)

2d76f3893d (461 T109, run.rs:857-865) stops the batch open on a "land: refused before the ticks" refusal after a green gate, so nothing is halved, ejected or pinned (the round arbiter's ruling on ask:lane-T301). But the line's own ask is "a ledger refusal should write or recarry and rerun, not halve": the not-halving is met, the write-or-recarry-and-rerun is not (the lane stops for an answer). Whether the stop stands in for the rerun is the arbiter's ruling, not mine to read into the box; it stays open.

## Withdrawn

T98 (a duplicate of T97 word for word) and T118 (its `#! order=queue` header went in T81; T82 made a queue's own order a tie-break).

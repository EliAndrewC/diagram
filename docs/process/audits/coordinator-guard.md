---
kind: adopted
title: the thin coordinator held by a guard, and the spec-amend agent
for: the coordinating session's context is spent on dispatching and on the GM, because its own spec and plan writing, code edits and carries are refused and routed to an agent, a builder or the lane
measured: 2026-11-28
measurement: the main session's 817 Bash, Edit and Write calls of 2026-11-28 (every event-log line of the day with no `by`, each call's input taken from the session transcript by its id) replayed through the built guard - 110 refused (49 writes of a spec.md or plan.md, 37 writes under rust/ or scripts/, 24 `make carry` in the clone), 707 passed; of the calls that wrote no held file, none was refused: 11 request.md appends, 27 `make task-add`, 12 port-talk notes, 5 tasks.md edits; every one of the 83 calls whose logged write is a held file was refused; one write was missed (a `git apply` of a plan.md patch)
command: bash tests/hooks/test-coordinator-hooks.sh (81 cases, 21 of them through the whole dispatcher; of the first 57, 28 fail against a guard that refuses nothing); make rust-test CRATE=rust/guard ONLY=coordinator_hooks; make guard-log GUARD=coordinator (its refusals and escapes); the replay, by hand - a day's main-session calls from the transcript piped through tests/hooks/coordinator-hooks.sh with COORDINATOR_ROOT naming the clone
falsifier: the escapes used as routine (COORDINATOR_EDIT_OK or CARRY_HERE_OK more than twice a day), or a spec-amend amendment taking more spec-fidelity rounds than the session's own took (ten rounds over two amendments on 2026-11-28)
threshold: three escapes in a day, or a median above five rounds an amendment over a week (both GUESS); PERMIT_SECONDS (600) is a GUESS knob
cost: one screen of the call's text on every main-session Bash, Edit and Write; where it names spec.md, plan.md, rust, scripts or carry, one read of the pool's registry and, for Bash, one walk of the command; each amendment one spec-amend dispatch (opus, high) with its reports under 300 words
last-audited: 2026-11-28
cadence-days: 7
covers: rust/guard/session/src/guards/coordinator_hooks.rs
covers: .claude/agents/spec-amend.md
covers: PERMIT_SECONDS
covers: rust/guard/session/src/guards/coordinator_hooks/doc.rs
covers: SMALL_LINES
covers: SMALL_BYTES
covers: standing orders of .claude/agents/spec-amend.md: the named request.md section read whole with the touched parts of spec.md or plan.md, reads in one message; make stale-terms and spec-lint run after writing; a verdict's every item applied with a Review history line and both checks re-run; a commit by pathspec; a report under 300 words in the fixed form
covers: rust/guard/tree_rules/src/guards/spec_commit_hooks.rs
---

461 T129. The GM, 2026-11-28: "anytime you say you'll do something differently, it should be presumed that you cannot \"simply just
remember to be correct in the future\" without structural tooling-based enforcement" - said after the coordinating session had
promised to stop writing spec amendments and carrying changes itself "starting now".

Weighed and not taken: the rule on every main session (a session with no builder pool has nobody to hand the work to, so a clone
with no pool passes, as pool-idle's rule does); a token inside the edited text as the Edit tool's escape (it would stand in the
spec), so a reason stated in a Bash command opens ten minutes for edits; rule `COORDINATOR_ONLY_ORCHESTRATES.carries` in the gate's carry beside `LAND_HERE_OK` (only
a hook's payload tells the main session from a subagent). 

NOT SEEN, and why: a write a program makes inside itself, whose paths no word of the command names - `make` and its recipes; `git apply` (the paths are in the patch, which may come on stdin), `git checkout <rev> -- <path>` and `git restore`, `git cherry-pick`, `git merge` and `git stash pop` (the paths are in git's objects: naming them means running git inside the hook on every such call); a formatter (`cargo fmt`); a script run by name; a path only a shell variable or a computed Python expression names; a Python literal naming a file not yet on disk. The guard reads none of the git forms rather than the two whose paths the command can spell (`apply <file>`, `checkout <rev> -- <path>`): the reader is also the event log's `writes`, and a guard that sees some git writes and not others reads as one that sees them all. Rule (c) holds the carry those repairs follow. The replay's one miss is of this kind: 2026-11-28 17:03:53Z, a `git apply` of a patch of 462's plan.md (461 T148 would see the git forms, if the escapes' counts show them used to go around the guard).

The write refusals name the repair of a carry's conflict as the escape's case (12 of the replay's 110 refusals were such repairs), and the spec refusal names a first spec and the Review history line as the agent's (8 of them).

474 T24 read spec-amend's file whole on 2026-12-02: its `standing orders` covers line is the file's steps that cost a dispatch time or tokens, condensed; the orders several agents share are audited together in `agent-standing-orders.md`.

**The spec agents' own-paths commit (467 T32, `rust/guard/tree_rules/src/guards/spec_commit_hooks.rs`).** A `git commit` by `spec-amend` or
`spec-cycle` is refused where it would carry a path outside its own feature's `specs/<feature>-*/` (and, for `spec-cycle`,
`docs/records/review-ledger.md`), naming the commit limited to its own paths; `SPEC_COMMIT_OK` the escape, recorded. Why: several cycles
commit in the one coordinating clone side by side (346, 358, 463, 467-474 on 2026-12-01), and a plain `git commit` sweeps in what
another cycle staged (0 of 85 spec-agent commits had yet, 470 T04's count: a guard against a race not yet seen). Falsifier: a
refusal of a commit that carried only its own feature's files (a false fire), or a spec-agent commit found carrying another
feature's paths; threshold one of either (GUESS). Its cost is one ask of git's staged paths on a spec agent's commit. Covered here
by 474 T40 (2026-12-02), after it reached main with no entry by the staged route.

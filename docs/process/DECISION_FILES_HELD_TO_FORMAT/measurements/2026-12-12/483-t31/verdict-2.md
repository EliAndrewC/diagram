process-format: COORDINATOR_ONLY_ORCHESTRATES - 16 finding(s) (second run, 2026-12-12, bundle /diagram/.git/l7r-process-format/20261212T053751Z/COORDINATOR_ONLY_ORCHESTRATES.md, after 483 T22)

terse_card: BROKEN - CLAUDE.md about 1.9-2.0 KB vs about 1-1.5 KB; surplus in other_writes' and small_doc_edits' inline lists and the escape preamble. FIX: trim to about 1.5 KB; small_doc_edits' exclusions as "not a quotation, generated file, pool notes or fixture".

decisions_weighed: BROKEN - history.md "## Rule `carries` in the gate's carry beside `LAND_HERE_OK`, or in the hook": no Taken bullet. FIX: add "- **Taken**: the hook, `carries` judged on the hook's payload."

decisions_weighed: BROKEN - history.md "## A small doc edit: ...", Rejected bullet: "and offering the route on a file refused for what it is (message-check failed that wording)" - a review outcome, not a reason. FIX: state the reason (the route offered on a file refused for its kind sends the session down a route it cannot use); drop the parenthetical.

no_always_true: BROKEN - why.md: "Why each part is built as it is:" FIX: cut.
no_always_true: BROKEN - CLAUDE.md Escapes: "a reason of two words, recorded" FIX: cut ("**Escapes**: `CARRY_HERE_OK` for `carries`, ...").
no_always_true: BROKEN - measurements/CLAUDE.md, the `make guard-log` bullet: "each run's `commands.txt` holds the calls as run." FIX: cut.

HOLDS: particular_reasons, behavior_named, task_share_thresholds.

no_duplication: BROKEN (11):
1. why.md escapes_separate "The repairs after a carry are writes, a different act from the carry, so each escape counts its own" = history's third entry Taken nearly verbatim.
2. why.md edit_permit restates the card's edit_permit rule and history's Rejected ("it would stand in the spec or file written").
3. why.md small_doc_edits: "a brief, a builder, its checks and a hand-in", "counts against the falsifier", "only an Edit states its old and new text", the exclusion list - all also in history's "A small doc edit" Weighed/Rejected; the card has the list a third time.
4. why.md scratchpad_reads "A file the Read tool read is re-attached whole after every compaction" = history "Scratchpad files" Rejected; "A subagent's Read passes: it ends at its report." repeats history's Taken and the card's main_session_alone.
5. why.md spec_and_plan_writes "the spec-cycle agent runs it to FAITHFUL and returns one line. A new feature's first spec and each Review history line are the agent's too." = history "An amendment's review loop" Taken.
6. why.md code_writes/other_writes "since a heredoc into docs/process/audits/ had passed where the Edit tool was refused" - an event, history's "The shell's writes" Rejected.
7. why.md main_session_alone "the gate's carry cannot, which is why carries is the hook's and not the carry's" = history's carries entry Rejected.
8. why.md git_writes "A guard that sees some git writes and not others reads as one that sees them all." = history "Git writes" Weighed.
9. why.md unbriefed_edits ", which the earlier STOP POINT rule mostly missed" summarizes history's "A hand-briefed builder" figure; history's Taken gives the same reason.
10. CLAUDE.md git_discards "the committed text put back" = why.md's reason = history's "The shell's writes" Taken (three times; rationale on the card).
11. (counted with 4) the subagent Read sentence.

Checked rules: none broken.

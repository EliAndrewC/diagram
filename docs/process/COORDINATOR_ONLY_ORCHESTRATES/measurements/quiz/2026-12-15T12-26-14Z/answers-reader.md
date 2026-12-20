## Q1
answer: The `archive_merge` rule refuses the Edit, because a write under a feature's `archive/` is refused while a merge is in progress (MERGE_HEAD). It has no escape, so the live COORDINATOR_EDIT_OK permit does not pass it. The session should not hand-resolve the archive. It should run `git merge --abort`, then `make archive-split F=477-lane-builder-followups`. A hand merge renumbers parts and can leave an index.json that is not JSON.
from: ident/CLAUDE.md, ident/why.md, ident/history.md

## Q2
answer: No. A part under `plan/` is held as `plan.md` is, under `spec_and_plan_writes`. `small_doc_edits` never passes a spec or plan, or a `plan/` part, so the Edit is refused. The refusal names the `spec-cycle` agent as the route for a spec or plan.
from: ident/CLAUDE.md, ident/why.md

## Q3
answer: No. `git merge` of a revision is a carry, held by the `carries` rule, and `COORDINATOR_EDIT_OK` covers the other rules but not `carries`. Each escape token opens its own rules alone, so the merge is refused whatever the reason's length. The escape for a carry is `CARRY_HERE_OK`. The intended route for a sync with main is `scripts/sync-with-main.sh sync-in`.
from: ident/CLAUDE.md, ident/why.md

## Q4
answer: `git checkout -- docs/records/guard-messages.tsv` passes, as a `git_discards` case. It puts the committed text back, and the file is one that `other_writes` holds (a make target's stray rewrite). The checkout of `rust/gate/crates/task_brief/src/builder_brief.rs` is refused. A discard of a code file is a git write that `code_writes` still holds, and the route is a builder (`make builder-brief`).
from: ident/CLAUDE.md, ident/why.md, ident/history.md

## Q5
answer: The Write is refused under `other_writes`. The small-doc-edit pass takes only an Edit, because only an Edit states its old and new text and so can be judged small. The cheap route is to redo the change as an Edit of the `.md` file. Three lines is within the 6-line and 1,200-byte limits, and no quotation changes.
from: ident/CLAUDE.md, ident/history.md

## Q6
answer: The main session's Read of the scratchpad file is refused by `scratchpad_reads`, whatever the offset or limit. The refusal tells it to read the file through Bash (`cat`, `sed -n`) instead, because the harness re-attaches what the Read tool read after every compaction. `SCRATCH_READ_OK` is only for an image. The builder subagent's Read of its brief passes, since a builder reads its brief with the Read tool by design and never lives through a compaction.
from: ident/CLAUDE.md, ident/why.md

## Q7
answer: Only a hook's payload tells the main session from a subagent (the missing `agent_id`). The gate's `make carry` cannot tell which session runs it, so the rule lives in a hook. A clone with no builder pool passes every rule because the session has no builders to hand the work to, and the rules would only block it.
from: ident/history.md, ident/why.md

## Q8
answer: Yes. One escape for both carries and writes was weighed and rejected. 12 of the replay's 110 refusals were conflict repairs, and they were shell writes (a script stripping the conflict markers). The Edit tool's permit does not cover shell writes, so one escape would need a second permit store read on every shell write. So there are two escapes, and each rule counts its own.
from: ident/history.md, ident/why.md

## Q9
answer: Building readers for them was weighed and rejected. Of the session's 506 Bash calls after T148 landed, none wrote a held file. There were 4 pulls up to date, a `reset --keep` of 1 free file, and one `git show | git apply` of a free file. They stay unread, and a write a program makes inside itself (a patch on stdin, for one) is not seen, because seeing it would mean running the program's logic in the hook on every call. The entry's Reopens is a diff and apply writing a held file its diff does not name. The T148 entry also reopens on a git form found writing a held file unseen.
from: ident/history.md, ident/why.md

## Q10
answer: Too loose at first. T273's bar judged the Edit's two strings line by line and let an added quotation through. A fragment of a `>` line without its `>`, a fragment of a quoted span without its marks, and a span wrapped over two lines all passed. Passing an added quotation was withdrawn with it. Too tight next. Refusing wherever `old_string` overlaps a quotation was rejected because it would refuse edits that leave every quotation's words whole. Counting quotes inside fenced code blocks or inline code was dropped in 477 T334, because a doc holding a quoted command or JSON was refused. Now the whole file's quotations are compared before and after, with whitespace runs normalized. A quoted span pairs only within its paragraph. A quotation changed, added or removed is refused, and a fence put around one removes it. Quotes in code spans or fenced blocks, and a straight-quoted value after `=`, are not quotations.
from: ident/history.md, ident/why.md

## Q11
answer: A builder briefed by hand edits the coordinator's tree, so judging at the edit sees every such builder, and a reader that makes no edit is never refused. Judging by the dispatch record or prompt was weighed and rejected, and no source records why. The commit took the option with no reason against either.
from: ident/history.md, ident/why.md

## Q12
answer: The falsifier, from the first entry's Reopens, is escapes (`make guard-log GUARD=coordinator`) above 10% of the last 50 landed tasks, each escape counted as a task. The other trigger is over a quarter of the agent's last 20 amendments taking more than five review rounds. Both figures are GUESSes. The measurement since 2026-11-28 (483 T06) is 663 firings, of them 187 refusals and 476 escapes (253 `coordinator-edit-ok`, 181 `carry-here-ok`). It has not yet been weighed against the Reopens (483 T10). So whether the decision is reopened cannot be told from these files.
from: ident/history.md, ident/measurements/results/2026-12-09T15-33-17Z/counts.tsv

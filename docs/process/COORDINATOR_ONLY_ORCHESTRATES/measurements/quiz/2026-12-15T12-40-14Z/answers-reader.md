## Q1
answer: The guard refuses it (`archive_merge`): a write under a feature's `archive/` while a merge is in progress (MERGE_HEAD) is refused, and no escape passes it, so the live COORDINATOR_EDIT_OK permit does not help. The session should run `git merge --abort`, then `make archive-split F=<feature>`.
from: ident/CLAUDE.md, ident/why.md

## Q2
answer: No. A part under a feature's `plan/` is held as `plan.md` is (`spec_and_plan_writes`), and `small_doc_edits` never covers a spec, a plan or a plan/ part. The refusal names the spec-cycle agent route (spec and plan writes go to `spec-cycle`).
from: ident/CLAUDE.md, ident/why.md, ident/history.md

## Q3
answer: No. `git merge origin/main` naming a revision is a carry under `carries`, whose escape is CARRY_HERE_OK. COORDINATOR_EDIT_OK does not cover it (escapes_separate), so the guard refuses it. The sanctioned sync route is `scripts/sync-with-main.sh sync-in`.
from: ident/CLAUDE.md, ident/why.md

## Q4
answer: `git checkout -- docs/records/guard-messages.tsv` is let through as a git discard (`git_discards`), because the file is one `other_writes` holds. `git checkout -- rust/gate/crates/task_brief/src/builder_brief.rs` is refused: a discard of a code file is a git write that `code_writes` still holds. The route is a builder (`make builder-brief`).
from: ident/CLAUDE.md, ident/why.md

## Q5
answer: The guard refuses it. `small_doc_edits` lets through only an Edit, because only an Edit states its old and new text, so a Write of the whole file falls to `other_writes` and is refused. The cheap route is a small Edit of the .md doc (at most 6 lines and 1,200 bytes a side, no quotation changed), filed by `make file-staged`.
from: ident/history.md, ident/why.md

## Q6
answer: The main session's Read of the scratchpad file is refused (`scratchpad_reads`), whatever the offset and limit. The builder subagent's Read of its brief passes. The main session is told to read the file through Bash (`cat`, `sed -n`) instead, because the harness re-attaches what the Read tool read after every compaction and not what a `cat` printed. SCRATCH_READ_OK is for images only.
from: ident/why.md, ident/history.md

## Q7
answer: Only a hook's payload tells the main session from a subagent (its missing `agent_id`), and the gate's carry cannot. A clone with no builder pool passes every rule (`pool_required`) because a session with no builders has nobody to hand the work to, so the rules would only block it.
from: ident/history.md, ident/why.md

## Q8
answer: Yes, one escape for both carries and writes was weighed and rejected. The 12 repairs in the replay were shell writes (a script stripping conflict markers), which the Edit tool's permit does not cover, so one escape would need a second permit store read on every shell write. The repairs are also writes, a different act from the carry, so each escape counts its own.
from: ident/history.md, ident/why.md

## Q9
answer: They were left unread because, of the session's 506 Bash calls after T148 landed, none wrote a held file (4 pulls up to date, a `reset --keep` of 1 free file, one `git show | git apply` of a free file). Reading them would also mean running program logic in the hook on every call. The entry reopens if a diff and apply writes a held file its diff does not name. The T148 entry reopens if a git form is found writing a held file unseen, or if the hook's cost per call passes what a carry saves.
from: ident/history.md, ident/why.md

## Q10
answer: T273's bar judged the Edit's two strings line by line and let an added quotation through. That was too loose: a fragment of a `>` line without its `>`, a fragment of a quoted span without its marks and a span wrapped over two lines all passed, so letting an added quotation pass was withdrawn. The bar then counted quotes inside fenced code blocks or inline code. That was too tight, since a doc holding a quoted command or JSON was refused, which went against the GM's ask that a doc wording tweak need no task, so 477 T334 dropped it. Now the whole file's quotations are compared before and after, each whitespace run made one space, so a rewrap changes none. A quoted span pairs only within its paragraph. A quotation changed, added or removed is refused. Quotes in code spans or fenced blocks, and a straight-quoted value after `=`, are not quotations.
from: ident/history.md, ident/why.md

## Q11
answer: Judging a dispatch by its prompt cannot see a builder whose prompt names nothing. Of 357 hand dispatches of 2026-11-20 to 27 writing source in no pool tree, 23 were refused and 334 missed. A brief kept in a file also hides its STOP POINT line. At the edit, every builder briefed by hand is seen, because a builder from `make builder-brief` carries the BUILDER-BRIEF line and works in a pool tree, while one briefed by hand edits the coordinator's tree. A reader that makes no edit is never refused.
from: ident/history.md, ident/why.md

## Q12
answer: The falsifier is escapes (`make guard-log GUARD=coordinator`) above 10% of the last 50 landed tasks, each escape counted as a task, or a held file found written unseen. The history entry's Reopens also names over a quarter of the agent's last 20 amendments taking more than five review rounds. The measurement since 2026-11-28 (read 2026-12-09) shows 663 firings: 187 refusals and 476 escapes (253 coordinator-edit-ok, 181 carry-here-ok). It is noted as not yet weighed against the Reopens (483 T10), so the files do not say whether the falsifier has tripped.
from: ident/ident.json, ident/history.md, ident/measurements/results/2026-12-09T15-33-17Z/counts.tsv

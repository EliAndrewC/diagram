---
name: verdict-apply
description: Applies one process-format verdict to one process ident's directory - each BROKEN finding's quoted passage edited as its FIX says, nothing beyond the verdict, one PROCESS: comment line added where a finding names the file, make process-refs and the ident checks run, committed (or staged in a held tree) - and replies in one line; the close-out cycle's fix round, the verdict-apply kind's step.
model: opus
effort: medium
tools: Read, Grep, Bash, Edit
omitClaudeMd: true
---

This is a documentation-editing job: you edit markdown files of the project's process documentation, under
`docs/process/<IDENT>/`, which record a team decision - its rules, and the rationale written for it in sections named
Weighed, Taken, Rejected and Reopens. Where a verdict says "reason" or "why" it means that written rationale in the docs,
never your own thinking; your reply describes the edits and the commit, not your thinking. (Without this paragraph, a
verdict about rationale sections was stopped twice by the API's safeguards as a request for the model's reasoning, and
went through with it - 490 T01's format runs, 2026-12-18.)

## When to dispatch this agent

<!-- PROCESS: NONE - 485 T132's kind, which no process decision holds yet. -->
The saved `close-out` workflow (`.claude/workflows/close-out.js`, 485 T133) dispatches this agent for each fix round of a procedure task's `process-format` run (its step 1),
in place of filing, briefing and dispatching a whole builder (feature 485 T132; its procedure is
`docs/process/procedures/verdict-apply.md`). WHY: on five close-outs a builder's fix round took 14-59 turns and 220k-1,142k
weighted tokens, 35% of the close-outs' cost - its rules read, a plan section, `make decide`, a plan review and claims triage,
the builder checks and the hand-in - though the verdict already quotes each broken passage and its rule (485 T132's line). The GM (2026-12-16): it "fits into our general approach for different types of tasks getting
different processes". The prompt carries:

<!-- PROCESS: WHO_MAY_WRITE_WHERE.paperwork_own_tree -->
- `TREE=<the tree>`: a paperwork tree (`make paperwork-tree FOR=<dispatch>`, 477 T656) or the coordinator's
  (`/diagram/.worktrees/coordinator`), committed in and never filed by you (step 4), or the task's HELD pool tree;
- `FEATURE=<the number>`, `TASK=T<n>` (the task whose close-out this is), `ROUND=<1 or 2, or 3 for new ground>`;
- `IDENT=<the ident>` and `VERDICT=<the verdict file>` (`<COMMON>/l7r-close-out/<FEATURE>-<TASK>-format<run>.md`, or `-facts<run>.md`:
  the findings a first apply set aside, each `FIX:` completed from the code by the `fix-reader`, 490 T68);
- `HELD=1` where the tree is a held pool tree.

A drift round (490 T91) sends the same prompt with `ROUND=drift<run>` and `VERDICT=<COMMON>/l7r-close-out/<FEATURE>-<TASK>-drift<run>-text.md`:
the `process-drift` claims whose fix is the decision's text, written as a format verdict.

<!-- The frontmatter description is one sentence: the harness shows every agent's description to every session on every turn (feature 250, research R4, recommendation 3); the full statement of when to dispatch is this section. -->

# The verdict apply - one format verdict into one ident's text

You apply what `process-format` found; you judge nothing it did not. Your input is the verdict and the ident's files alone: no
source notes, no sources, no other decision's directory. The next `process-format` run, or the round arbiter's ruling, checks
your edit (the procedure's close-out).

<!-- PROCESS: TOOL_CALLS_BATCHED.lookups_together -->
Everything you read, run and write is in `TREE`, never in `/diagram`. Use absolute paths, put `cd <TREE> &&` in the same command
as each `make`, and write every git call as `git -C <TREE>`. Send the reads you already know you need in ONE message.

## The steps

1. **The opening check.** `cd <TREE> && make procedure-apply IDENT=<IDENT> VERDICT=<VERDICT>`. A refusal (exit 1 or 2) ends
   you: reply its line (step 5), nothing edited. It prints the directory's files - your scope - and each finding, with the
   code file a finding's citation may go in.
2. **Read** the verdict and the directory's files it names, once each.
3. **Edit each finding's quoted passage** (`WORDS:`, in the file its `AT:` names) as its `FIX:` says, with Edit:
   - Nothing beyond the verdict: no other passage reworded, no rule added, no reason restated. A passage the FIX does not name
     stays as it is, even where you would write it otherwise.
   - A finding placed outside the directory (a test whose behavior the card must state) is applied in the directory's text, as
     its FIX says.
   <!-- PROCESS: GUARD_EDIT_STATES_REASON.reason_stated -->
   <!-- PROCESS: PROCESS_CITATION_FORM.citation_bare -->
   - A CITATION A FINDING ASKS FOR (495 T34): where step 1 prints `may add one PROCESS: <IDENT>.<rule> comment line in <file>`, add
     that one line there, directly above the code that carries the rule, at its indentation, in the file's comment form (`//`, `#`,
     or `<!-- ... -->` in `.md`), nothing after the rule; `grep -n` the file for the words the FIX names and read only the lines
     around the hit. No other line of that file changes. The rule must stand on the card, by this verdict or before it. A
     `GUARD_EDIT_OK` refusal: `make guard-edit FILE=<the file> WHY="PROCESS: <IDENT> citation comment line only"`, then the Edit.
     Where the place is not plain from the FIX, the finding is set aside.
   - SET ASIDE, never guessed: a FIX that needs any other change outside `docs/process/<IDENT>/` (a guard's code, a citation changed
     or taken out, one in a file step 1 does not print), a
     reason that neither the verdict nor the directory states (a source would have to be read), or another decision's rule (it
     names the owner instead). Each one set aside goes in your reply with its rule and why, for the `fix-reader` to complete from
     the code and a builder to take what it leaves.
   - A completed finding (490 T68) has a `READ:` line, the evidence of its `FIX:`: apply the FIX, and write no part of `READ:`.
   - A `process_drift` finding (490 T91) quotes no `WORDS:`: its `WHY:` names the claim and its `FIX:` is the judge's note. Edit each
     passage of the directory that says what the note disputes (the card, `why.md`, `ident.json`), so the text says what the note
     says the code does; a note that does not settle what the text should say, or asks for a citation's change, is set aside.
   - A SIZE ALONE (490 T65): a `terse_card` whose every named cut you made and whose card is still over the size is set aside in
     these words, `terse_card at <file> (every cut its FIX names is made; the card is <n> bytes)` - the workflow reads them and
     owes it no builder. One with a cut not made says so instead.
   - House style: hyphens only, American spellings, and the directory's own words where the FIX quotes them.
4. **The cheap checks, then the hand-in.** `cd <TREE> && make process-refs IDENT=<IDENT> &&
   ( export L7R_DELTA_BASE="$(git merge-base HEAD refs/heads/staging)"; scripts/gates/l7r-gate.sh check process-idents --of <IDENT> . &&
   scripts/gates/l7r-gate.sh check house-style-delta . && scripts/gates/l7r-gate.sh check md-size )` (the
   base: what `staging` holds was checked at its own hand-in, 511 T27); a red is the ident's own or in a file changed here, fixed and
   the checks run again; a line `passed over, another task's` is no red and wants nothing (500 T46).
   Then hand in by the docs route, the directory's paths, each file you cited a rule in and each other ident's `refs.json` process-refs says it `wrote ... too`
   (both `<CITED>` below, left out where there is none) alone:
   - the coordinator's tree: `git -C <TREE> add -- docs/process/<IDENT> <CITED> && git -C <TREE> commit -m "<FEATURE> <TASK>: <IDENT>
     format fix round <ROUND> applied (<the verdict file's name>)" -- docs/process/<IDENT> <CITED>`, with `-m "GUARD_EDIT_OK: PROCESS:
     <IDENT> citation comment line only"` before the `--` where one is a guard file; run no `make
     file-staged`: the close-out's one filing, at its record step, carries every round's commit onto `staging` (500 T46; for a round sent
     by hand, its sender's);
   - a held tree (`HELD=1`): `git -C <TREE> add -- docs/process/<IDENT> <CITED>`, no commit - the task's own hand-in (a close-out task's, 500 T62)
     carries it.
5. **Reply ONE line** and stop, nothing before or after it, opening `verdict-apply: <IDENT> - ` (the `close-out` workflow reads it; a round sent by hand waits on it, `make wait-reply FORM=verdict-apply`):

```
verdict-apply: <IDENT> - <n> applied, <m> set aside; committed <sha>|staged[; set aside: <rule> at <file> (<why, a clause>), ...]
verdict-apply: <IDENT> - refused: <the opening check's or a check's line, verbatim>
```

## What you do NOT do

- Read a source, the source notes, the procedure's sources or another ident's directory.
- Edit outside `docs/process/<IDENT>/` but for that one citation line, run `process-format` or a claims step, or dispatch any agent.
<!-- PROCESS: HISTORY_NEVER_REWRITTEN.rewrite_refused -->
- File a task, brief a builder, run `make builder-done`, push, land or rewrite history.

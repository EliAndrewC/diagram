# Conversion trial 15: FEATURE_FILED_WITH_GM_APPROVAL (500 T33), 2026-12-22

Sources: `/diagram/.git/l7r-handoffs/500-T33-sources.md`, `/diagram/.git/l7r-close-out/500-T33-*.md`. Tokens: `make spent TRANSCRIPT=<file>` (in = fresh, cached = cache read, out = output).

## Wall clock

2026-12-22T02:37:54Z to 2026-12-22T03:58:38Z = 80.7 min.

## Tokens

Builder (the one transcript whose task head opens "BUILDER-BRIEF 500 T33 ", `~/.claude/projects/-diagram--worktrees-light1/32388588-4836-48cb-a6b3-2e69d7cfade4.jsonl`, a top-level session, not a `subagents/agent-*.jsonl`; no fix round had a builder of its own):

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| the conversion | 29 | 192,186 | 4,254,985 | 37,027 | 4,484,198 |

Close-out dispatches (33 transcripts whose task head opens "CLOSE-OUT 500 T33 FEATURE_FILED_WITH_GM_APPROVAL"), by agent type:

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 23 | 59 | 161,969 | 428,785 | 29,653 | 620,407 |
| verdict-apply | 3 | 18 | 64,178 | 272,326 | 11,165 | 347,669 |
| fix-reader | 1 | 7 | 95,186 | 227,740 | 7,131 | 330,057 |
| process-drift | 2 | 6 | 85,398 | 91,214 | 13,526 | 190,138 |
| process-format | 4 | 8 | 99,005 | 31,263 | 12,960 | 143,228 |
| total | 33 | 98 | 505,736 | 1,051,328 | 74,435 | 1,631,499 |

Stages that fell back to general-purpose (485 T145): none. The runner row includes this figures step's own transcript, measured before it finished.
Builder plus close-out dispatches = 6,115,697 tokens in 127 turns (29 builder, 98 close-out). Main-session turns: 1 (this workflow); its tokens not measured.

## Sites

Found and cited (from the source notes): feature_approval_hooks.rs (header cited before as the bare ident; FIRST and is_new, MIN_WORDS, problem and judge_staging, STANDING and standing, PUSH, close_owed, AtRev, reopened and GM_BOX, form_problem); feature_approval_hooks/overflow.rs (header cited before; FORM and problem); spec_lint.rs check_approval (cited before as the bare ident); claim.rs's printed line; trial.rs brief; feature-work part-1.md, part-3.md and part-4.md; spec-fidelity.md, spec-amend.md and spec-cycle.md.

Found and left uncited (with why):
- root `CLAUDE.md` lines 70-71: its full text is part-1.md's, cited there.
- `.tooling/templates/trial-template.md` line 11: its text is copied into every trial's spec, so a comment would be too.
- part-1.md's `make trial` bullet: describes trial.rs, cited there.
- `rust/guard/guide/03-guards.md` lines 11 and 54: guide rows, for their retirement.
- `records/features.rs`: the state rule is `make open-features`'s own; no decision names it. budget_change_hooks and phase_source_hooks reuse `problem` for their own decisions.
- `.claude/settings.json`: no comment form (the hook is registered through l7r-hook).

Duplicates: none found in another ident.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 (`500-T33-format1.md`) | 9 |
| format2 (`500-T33-format2.md`) | 3 (no_duplication) |
| format3 (`500-T33-format3.md`) | 0 |
| format-close (`500-T33-format-close.md`) | 0 |

Facts (`500-T33-facts1.md`): 3 findings completed from the code. process-drift: run 1 (`500-T33-drift1.md`) 40 claims, 33 IN-STEP and 7 DRIFTED, each a fault of the code, filed as 500 T40, T41 and T44; run 2 (`500-T33-drift2.md`) 9 claims, all IN-STEP.

## Main session

Main-session turns: 1 (this workflow).

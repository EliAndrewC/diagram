# Conversion trial 17: EXPENSIVE_RUN_NOT_REPEATED (500 T58), 2026-12-22

Sources: `/diagram/.git/l7r-handoffs/500-T58-sources.md`, `/diagram/.git/l7r-close-out/500-T58-*.md`. Tokens: `make spent TRANSCRIPT=<file>` (in = fresh, cached = cache read, out = output).

## Wall clock

2026-12-22T05:36:58Z to 2026-12-22T08:11:42Z = 154.7 min.

## Tokens

Builder (the one transcript whose task head opens "BUILDER-BRIEF 500 T58 ", `~/.claude/projects/-diagram--worktrees-light5/3daa7320-8a74-4957-a3ea-f53065239fc7.jsonl`, a top-level session, not a `subagents/agent-*.jsonl`; no fix round had a builder of its own):

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| the conversion | 50 | 247,073 | 9,465,655 | 51,494 | 9,764,222 |

Close-out dispatches (31 transcripts whose task head opens "CLOSE-OUT 500 T58 EXPENSIVE_RUN_NOT_REPEATED"), by agent type:

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 22 | 62 | 143,595 | 459,507 | 27,804 | 630,906 |
| verdict-apply | 3 | 27 | 144,045 | 443,337 | 13,619 | 601,001 |
| fix-reader | 1 | 7 | 49,538 | 155,942 | 4,340 | 209,820 |
| process-format | 4 | 8 | 97,989 | 31,058 | 11,676 | 140,723 |
| process-drift | 1 | 3 | 55,182 | 53,904 | 7,788 | 116,874 |
| total | 31 | 107 | 490,349 | 1,143,748 | 65,227 | 1,699,324 |

Stages that fell back to general-purpose (485 T145): none. The runner row includes this figures step's own transcript, measured before it finished.
Builder plus close-out dispatches = 11,463,546 tokens in 157 turns (50 builder, 107 close-out). Main-session turns: 1 (this workflow); its tokens not measured.

## Sites

Found, cited and left uncited (the source notes' list, verbatim):

- measure_hooks.rs: header ident cited before; the ten rule citations are new.
- Makefile `done` (help text: once at the end; the `gate-preflight-red` mark): green_gate_cadence, red_rerun_free. New.
- rust/gate/crates/land_run/src/ticks.rs (the landing's warning tells a session to use MEASURE_OK): reasoned_escape. New.
- docs/process/iteration-loop.md (full test bed once), efficiency-tooling/part-2.md (the guard's row), part-3.md, part-4.md, docs/guidance/engine/loop.md: new.
- Uncited: root CLAUDE.md line 89 (carried in efficiency-tooling part-3/part-4); l7r/diagram/CLAUDE.md line 78 (outside the folders citations are read from).
- Left: iteration-loop.md "Docs-only diffs skip the gate" and loop.md "NEVER re-run what `make done` just ran" - a verified gate's reuse (PUSH_NEEDS_GREEN_GATE) and one test file, no rule of this card.
- Guide row for the retirement: rust/guard/guide/03-guards.md line 13.

Sites missed (found later by a check or a review): none recorded.

Duplicates: none found (the source notes; the escape's reason floor is GUARD_ESCAPE_STATES_REASON's and the logging of every firing is GUARD_FIRINGS_LOGGED's, each pointed to).

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 (`500-T58-format1.md`) | 12 |
| format2 (`500-T58-format2.md`) | 1 (no_duplication) |
| format3 (`500-T58-format3.md`) | 0 |
| format-close (`500-T58-format-close.md`) | 0 |

Facts (`500-T58-facts1.md`): 2 findings. process-drift: run 1 (`500-T58-drift1.md`) 19 claims, 12 IN-STEP and 7 DRIFTED, the text standing and the code to follow, filed as 500 T81, T82 and T83. The builder filed 500 T68 (three faults of the guard).

## Procedure changes

None named in the source notes.

## Main session

Main-session turns: 1 (this workflow).

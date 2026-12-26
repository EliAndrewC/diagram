# Conversion: IDENT_SPLIT_WHEN_OVERGROWN (522 T70), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/522-T70-sources.md`, `/diagram/.git/l7r-close-out/522-T70-*`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T11:35:36Z to 2026-12-24T12:25Z = 50 min. It is elapsed time, idle time included.

## Tokens

The builder's session is a top-level transcript of the `light6` tree, not a subagent one; its brief line reads `KIND=fix`. It is
the one builder transcript found whose task head opens `BUILDER-BRIEF 522 T70 `.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| 6a394e50 | 24 | 130,401 | 2,402,773 | 20,748 | 2,553,922 |

Close-out dispatches, by agent type, in the 1 workflow run (`wf_fa02e2ce-526`); this figures step is counted only as far as it
had run when measured. Stages that fell back to general-purpose: none.

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 21 | 49 | 100,038 | 349,834 | 19,165 | 469,037 |
| verdict-apply | 3 | 15 | 26,387 | 166,597 | 5,919 | 198,903 |
| fix-reader | 2 | 8 | 38,815 | 121,137 | 5,146 | 165,098 |
| process-format | 3 | 6 | 50,273 | 40,142 | 8,592 | 99,007 |
| process-drift | 1 | 4 | 13,216 | 46,547 | 2,146 | 61,909 |
| total | 30 | 82 | 228,729 | 724,257 | 40,968 | 993,954 |

Builder plus close-out dispatches = 3,547,876 tokens in 106 calls. Main-session turns: 1 (this workflow).

## Sites

3 citations in 3 files (`refs.json`, as the close-out left it), none cited before. Found and left uncited (the source notes):

- `overgrown_split` and `session_judges`: no code or instructing doc carries them.
- `ident.json`'s trigger: it has no comment form.

## Verdicts' findings per run

| run | verdict file | findings |
|---|---|---|
| process-format 1 | `522-T70-format1.md` | 2 |
| process-format 2 | `522-T70-format2.md` | 0 |
| closing run | `522-T70-format-close.md` | 2 |
| closing run, the new-ground findings sorted out of it | `522-T70-format-close-new.md` | 2 |

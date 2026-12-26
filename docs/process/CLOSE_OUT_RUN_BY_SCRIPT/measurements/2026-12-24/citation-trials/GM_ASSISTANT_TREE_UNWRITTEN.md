# Conversion: GM_ASSISTANT_TREE_UNWRITTEN (522 T06), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/522-T06-sources.md`, `/diagram/.git/l7r-close-out/522-T06-*`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T07:23:56Z to 2026-12-24T11:33Z = 249 min.

## Tokens

The builder's session is a top-level transcript of the `light1` tree, not a subagent one (its brief `KIND=fix`).

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| 435fd71f | 31 | 161,799 | 4,056,668 | 31,089 | 4,249,556 |

Close-out dispatches, by agent type, in the one workflow run (`wf_84d39b64-d3c`); this figures step is counted only as far as it
had run when measured. General-purpose stand-ins: none (the stages that fell back: none).

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 24 | 57 | 120,612 | 431,216 | 23,546 | 575,374 |
| fix-reader | 2 | 10 | 93,114 | 281,273 | 8,268 | 382,655 |
| verdict-apply | 4 | 20 | 40,611 | 242,888 | 8,195 | 291,694 |
| process-format | 4 | 8 | 78,610 | 47,750 | 13,555 | 139,915 |
| process-drift | 1 | 4 | 17,672 | 51,748 | 2,806 | 72,226 |
| total | 35 | 99 | 350,619 | 1,054,875 | 56,370 | 1,461,864 |

Builder plus close-out dispatches = 5,711,420 tokens in 130 calls. Main-session turns: 1 (this workflow).

## Sites

7 citations in `rust/guard/tree_rules/src/guards/gm_tree_hooks.rs` (`refs.json`), beside the rules its tests name. Found and left
uncited (the source notes): `rust/guard/shared/tree_walk/src/tree/class.rs` (`TREE_DIRS`, `a_record`; the shared reader, which
speaks of this repository's checkout); the root `CLAUDE.md` line 21 (wider than this rule, loaded at each launch);
`rust/guard/guide/03-guards.md` line 45 (descriptive, for the guides' retirement). The pointer rule `git_writes_left` belongs to
`HOST_REPO_NO_GIT_WRITES` (old layout), its site `repo_safety_hooks.rs` not cited here. No duplicate rule found.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 7 (no_duplication 2, reasons_sourced 2, scope_and_reason 2, no_always_true) |
| format2 | 2 (behavior_named, no_duplication) |
| format3 | 0 |
| format-close | 1 (no_duplication) |

process-drift: run 1, 7 claims, 5 IN-STEP, 2 DRIFTED, both faults of the code, filed as 522 T74 and 522 T75.

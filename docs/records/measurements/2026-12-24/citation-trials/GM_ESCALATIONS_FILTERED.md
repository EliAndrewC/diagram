# Conversion: GM_ESCALATIONS_FILTERED (522 T07), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/522-T07-sources.md`, `/diagram/.git/l7r-close-out/522-T07-*`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T07:58:52Z to 2026-12-24T10:53Z = 175 min.

## Tokens

The builder session is a top-level transcript of its tree (`light1`), not a subagent one.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| c7d582b0 | 38 | 250,653 | 7,113,729 | 46,719 | 7,411,101 |

The close-out task's own session (7c21b59c, `light7`, briefed as 522 T98, which the source notes name for both fix rounds) opens
no 522 T07 brief and is not in the totals: 11 calls, 469,660 tokens when measured.

Close-out dispatches, by agent type; this figures step is counted only as far as it had run when measured. General-purpose
stand-ins: none.

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| fix-reader | 4 | 20 | 245,939 | 1,046,594 | 26,020 | 1,318,553 |
| close-out-runner | 33 | 82 | 219,556 | 681,170 | 50,122 | 950,848 |
| verdict-apply | 7 | 31 | 122,374 | 445,130 | 18,483 | 585,987 |
| process-drift | 3 | 9 | 178,828 | 164,286 | 23,560 | 366,674 |
| process-format | 4 | 8 | 158,936 | 54,466 | 28,896 | 242,298 |
| round-arbiter | 1 | 4 | 20,951 | 42,830 | 2,954 | 66,735 |
| claims-triage | 1 | 2 | 9,186 | 10,771 | 954 | 20,911 |
| total | 53 | 156 | 955,770 | 2,445,247 | 150,989 | 3,552,006 |

Builder plus close-out dispatches = 10,963,107 tokens in 194 calls. Main-session turns: 1 (this workflow).

## Sites

34 citations (`refs.json`: `escalation-check.md` 5, `Makefile` 2, `part-4.md` 1, `escalation-check-promise.md` 1, `escalation_hooks.rs` 14, `owed.rs` 6, `promise.rs` 2, `ledger.rs` 3). Found and left uncited (the source notes): `gm_ready.rs` (a bare citation above an exit is
refused), named in 522 T94; the sites of `GM_REVIEW_AFTER_LANDING`, left to it (522 T08): the kept question named at the Stop,
`gm_review.rs`, `arbiter.rs`'s `for_gm`, `gm_later.rs`, `make gm-question` and `gm-escalated`, `round-arbiter.md`,
`feature-work` part-2 and part-4's one door; mentions that are no site: `research-doctrine` part-1 and part-4,
`spec-fidelity-verify.md`, `spec-fidelity-mode-2.md`, `budget_change_hooks.rs`'s message and the root `CLAUDE.md`'s line on the
one door. The guide rows in `rust/guard/guide/06-guards-more.md` and `08-guards-end.md` are left for the later retirement. The
drift fix round turned the citations in `promise/defer.rs`, `estimate.rs` and `underway.rs` into `PROCESS: GUESS` (522 T94).

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 25 (old_rules_kept 6, reasons_sourced 6, no_duplication 3, scope_and_reason 3, task_share_thresholds 2, rules_testable 2, decisions_weighed, history_on_change, measurement_recorded) |
| format2 | 1 (history_on_change) |
| format3 | 1 (no_duplication), on new ground |
| format-close | 2 (old_rules_kept 2), both listed as on new ground |

process-drift: run 1, 37 claims, 7 DRIFTED, 3 MISLABELED, 2 CANNOT-TELL; run 2, 34 claims, 5 DRIFTED; run 3, 4 claims, 3 DRIFTED.

# FEATURE_FILED_WITH_GM_APPROVAL: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T13 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/process/guards/07-guard-table.md` at 9446630e5e, its relative links rewritten for this directory: the row opening "**a feature is filed only with the GM's approval** (GM 2026-" (line 7). Cited by `rust/guard/shared/src/guards/feature_approval_hooks.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 36 of `docs/process/guards/10-old-claude-md.md`. How each came here (part-line: why): 10-36: cited: feature-approval-hooks.sh is now feature_approval_hooks.rs.

| guard | what it does | escape |
|---|---|---|
| `feature-approval-hooks.sh` + spec-lint check 6 | a `git add` or commit staging a NEW feature (377 on) whose `spec.md` lacks the GM's `**Approved**:` line, or quotes words the GM did not write in this session (feature 377; a gm-assistant request may quote his 10-18 standing words, 428); a `sync-with-main.sh done/push` landing a closed feature OPEN without one added (any number); the push re-checks the line's form | none - the GM's approval |

## 2026-12-18: an overflow feature needs no new approval (489 T53)

The GM, 2026-12-18 (`specs/489-lane-builder-followups-2/request.md`, "2026-12-18: overflow features need no new approval"), after approving 492 to 495 by hand: their four spec cycles had been refused at commit and 153 tasks waited about 4 hours for his answer. The overflow line and its evidence are in `rust/guard/shared/src/guards/feature_approval_hooks/overflow.rs`.

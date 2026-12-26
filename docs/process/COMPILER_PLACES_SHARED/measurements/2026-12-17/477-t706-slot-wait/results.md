# 477 T706: the correctness tier's slot waits, before its fix

Measured 2026-12-17 ~06:45Z by 477 T706's builder (pool tree b4): `python3 -I slotwait.py 2026-12-16T12:00 2026-12-17T03:38 2026-12-17T06:45`
over `<git common dir>/l7r-events/*.jsonl` (`out.txt`). Each `Phase` line of step `slot-wait` from the check tree
(`/diagram/.worktrees/check`, make `check-tier`), its span t0..t1; a line with a `crates` key is a cargo call of the checks
(`slot.rs`), one without it a tool build (`build-slot.sh`); split at 03:38Z, when 477 T676's critical slot first served the tier.

| window | cargo waits | tool-build waits |
|---|---|---|
| 2026-12-16T12:00Z to 2026-12-17T03:38Z | 14, 8.5 min, max 135 s | 49, 97.7 min, max 658 s |
| 2026-12-17T03:38Z to 06:45Z (15 snapshots, check-2984..2998) | 0 | 20, 32.9 min, max 362 s |

What it settles: after T676 every minute of the tier's slot wait was its tool builds', which `build-slot.sh` let wait in the
counted slots alone - check-2996's 300+ s behind a builder's pre-warm and tool build among them. 477 T713 takes the after half.

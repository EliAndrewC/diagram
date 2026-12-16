# 477 T658 (1): how many lane reds and fix-up rounds formatting cost, 2026-12-09 to 2026-12-16

Measured 2026-12-16 ~21Z by 477 T658's measurement builder, read-only over the git common directory `/diagram/.git`. The task
line (the GM, 2026-12-16, on cargo fmt: "basically on every commit, and certainly like not in a way where we have to remember to
run it") asks first how many batch reds and fix-up rounds were formatting-only since 2026-12-09, and their minutes.

## Figures

| what | figure | how got |
|---|---|---|
| lane attempt logs written since 2026-12-09 | 1,337 | `find /diagram/.git/l7r-lane/attempts -name '*.log' ! -name '*arbiter*' -newermt 2026-12-09` |
| the gate's `rust format --check` step in them | 160 runs: 159 green, 1 RED | `grep -h '== static: rust format --check ==' <those logs>` |
| its time | 3,077 s over 160 runs, mean 19.2 s, max 278.1 s | the same lines' trailing seconds summed |
| per-crate `rust-checks: format` lines | 10,553 unchanged (kept), 319 clean, 1 FAILED | `grep -h 'rust-checks: format'`, cut at ` on ` |
| batches formed / landed since 2026-12-09 | 221 / 220 | `lane.jsonl` events `batch`, `landed` |
| fix-up repairs since 2026-12-09 | 68, units: 193 cover-run, 174 lint, 5 push-checks, 1 interface, **1 format** | `repairs.jsonl`, `kind == fixup`, units by their check word |
| **formatting-only reds / fix-up rounds** | **0 / 0** | the one format unit's repair (r523) also held lint in 6 crates and coverage |
| reds with a format unit at all | 1: lane-481 attempt 1 (2026-12-14 21:33Z), fix-up r523 | `grep -l 'format FAILED'` over every attempt log: lane-481-1 and lane-324.beside-1 (2026-12-08, before the window) |
| lane-481's red attempt / its fix-up | 21.5 min (21:33:30Z to 21:54:58Z) / 140.6 min (21:54:58Z to 00:15:35Z) | `lane.jsonl` `batch`, `fixup`, `fixed` lines of lane-481 |
| minutes formatting alone cost | ~0: the same attempt was red for lint (`rust lint`, 863.5 s RED) and cover (1,193.2 s RED), so the fix-up ran anyway; its `make lint-fix` applies the format in the same step | lane-481-1.log's step lines |
| where the unformatted lines came from | 90f1884a89 (477 T515), "Handed in by hand under the round arbiter's ask:t515-hand-in (route b)": a commit made by hand, past `make builder-done` and so past `make builder-checks`' format | `git log --all -S'<the unformatted line>'` over `lane/src/dispatch/silent/tests.rs`, then `git show <c>:<path>` per commit |
| builders' `builder-checks` format step since 2026-12-09 | 13,721 crate runs, 980 s total (mean 0.07 s); **180 rewrote an unformatted edit** (exit 1) | `l7r-events/*.jsonl` `Phase` lines, `step == format`, `make == builder-checks` |
| `make format` run by hand since 2026-12-09 | 209 runs (`tool-usage.jsonl`), 40 with a Phase line, 47.0 s | `tool-usage.jsonl` `tool == format`; `l7r-events` `make == format` |
| hand commits on `staging` since 2026-12-09 touching `.rs` | 8 of 479 `.rs`-touching commits say "by hand" | `git log staging --since=2026-12-09 --no-merges -i --grep='by hand' -- '*.rs'` |
| `core.hooksPath`, `.git/hooks/` | unset; no live hook (samples only) | `git config --get core.hooksPath`; `ls /diagram/.git/hooks` |

## Reading

Formatting cost the lane nothing measurable in the window: one red in 160 gate runs carried a format unit, and that batch was red
for lint and coverage beside it, so no fix-up round and no minute was formatting's alone. Builders' edits are unformatted often
(180 crate runs in 7 days) but `make builder-checks` applies the format before every hand-in, in 0.07 s a crate. The one escape
was a commit made by hand past `make builder-done` - the path a git pre-commit hook covers and no make target does, beside the
session's own commits and the 209 hand `make format` runs that "remember to run it" costs.

So the hook's case is the GM's ask (no remembering, every commit), not lane minutes; its cost to price is milliseconds a commit.
The gate's `rust format --check` (mean 19.2 s a run) stays: a hook can be skipped (`--no-verify`, a tree without the setting),
and the check is what holds the lane to formatted code (the lever declined in `docs/process/audits/format-check-kept.md`).

## Levers

- The pre-commit hook itself, parts (2) to (4) of the task line: filed as the open rest of T658 (the report names its id).
- Dropping the gate's format check once the hook stands: declined, `docs/process/audits/format-check-kept.md`.

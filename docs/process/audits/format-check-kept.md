---
kind: declined
title: dropping the lane gate's rust format --check once a git pre-commit hook formats every commit
for: 477 T658, a pre-commit hook formatting each commit's staged Rust files; measured first: how many lane reds and fix-up rounds were formatting-only since 2026-12-09
measured: 2026-12-16
measurement: docs/process/RUST_FORMATTED_ON_COMMIT/measurements/2026-12-16/477-t658-format-reds/record.md - 2026-12-09 to 2026-12-16, 160 gate runs of rust format --check (159 green, 1 RED, 3,077 s, mean 19.2 s), 68 fix-up repairs of which 1 held a format unit beside lint and coverage reds: 0 formatting-only reds or fix-up rounds; the one escape a commit made by hand past make builder-done
command: grep -h '== static: rust format --check ==' over the lane's attempt logs since the window's start; repairs.jsonl's fixup units by check word
falsifier: what would reopen it - the format check red in 0 of 50 consecutive gate runs once the hook stands in every tree, and no commit made with the hook skipped in that span
threshold: 0 reds in 50 gate runs with the hook in force (GUESS)
cost: none: not built (the check stays, 19.2 s a gate run measured)
last-audited: 2026-12-16
cadence-days: 30
---
477 T658 asked for a git pre-commit hook that formats each commit's staged Rust files, so no one has to remember to. Measured
first, formatting cost the lane nothing alone in 7 days: one red of 160 gate runs carried a format unit, red for lint and coverage
too. Once the hook stands the gate's format check could look redundant; it is kept, because a hook is skipped by `--no-verify` or
a tree without `core.hooksPath`, and the one escape measured was such a commit made by hand.

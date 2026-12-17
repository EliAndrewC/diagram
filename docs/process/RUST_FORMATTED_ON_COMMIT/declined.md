# RUST_FORMATTED_ON_COMMIT: declined

## Dropping the lane gate's `rust format --check` once the hook stands

Declined 2026-12-16 (477 T658): the check costs 19.2 s a gate run, mean of 160 runs, and a hook is skipped by `--no-verify` or a
tree without `core.hooksPath`; the one escape measured was such a commit made by hand. What would reopen it: the format check red
in 0 of 50 consecutive gate runs once the hook stands in every tree, and no commit made with the hook skipped in that span. Its
audit entry: `docs/process/audits/format-check-kept.md`.

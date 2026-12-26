---
kind: adopted
title: the push refuses a new reference to a feature or a task by its path (498 T09)
for: features and tasks move between folders as they open and close, so a path written in a text or in code breaks at the move; a number does not
measured: 2026-12-23
measurement: the check's rule replayed over develop's 1,348 commits from 2026-12-22 (no merges): 150 of them (11%) wrote 699 new references, most in the briefs of research features and 62 in the reviewer notes' pointers to the GM's words, which every reader now takes by number too
command: python3 -I docs/process/FEATURE_NAMED_BY_NUMBER/measurements/2026-12-23/498-t09-new-path-references/replay.py 2026-12-22 (a copy of the rule, each commit read alone); its output beside it, results.txt
falsifier: a refusal of a line that names nothing by path or that 498 FR-009 leaves as written, or a fix-up that cannot answer the refusal in one pass
threshold: 2 of the last 50 landed tasks refused so reopen what is left as written; more than half of them in a batch red by it, counted after the guidance says the rule, moves it to the first tier (both GUESSES)
cost: one git diff over the batch, once at the landing; no step of any builder's
last-audited: 2026-12-23
cadence-days: 30
covers: push check spec-paths
---

<!-- PROCESS: FEATURE_NAMED_BY_NUMBER.number_not_path -->
The spec of 498 (FR-007) asks for the check and names its exceptions. It stands in the push's table alone, not in `make builder-checks`:
a step every builder pays for starts at no (`docs/process/builder-step-checklist.md`), and a reference found at the landing breaks
nothing before it is mended. Its refusal names each reference with the words to write in its place, so the batch's one fix-up answers it
rather than an ejection (`lane_base`'s `FIXABLE`). What it reads and what it leaves is told at the top of
`rust/gate/crates/checks/src/checks/spec_paths.rs`.

The guidance says the rule since 2026-12-23 (498 T25): root `CLAUDE.md` and
`docs/instructions/page-session-rules.md`, and the briefs of F520 and F521, which the next research feature's are copied from. The tasks
the threshold names are counted from there.

The builders' file lost its line the same day (2026-12-24 UTC): `builder-step-check` refused it, since this check names each reference
with its replacement and one fix-up mends a batch. The threshold's second share, of builders' own references, reopens it.

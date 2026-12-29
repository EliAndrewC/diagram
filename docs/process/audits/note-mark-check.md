---
kind: adopted
title: the adversarial note-mark check of the process reviewer's notes - the note-mark-check agent, its bundles and its rulings
for: a note marked as addressed is read again, beside the evidence its mark names, by an agent that did not set the mark, so an answer claimed but not given is found and what is left of a note is said
measured: unmeasured
first-audit: the first wave over notes really marked full or unmeasured (none stood before 530 T09's store) - per bundle the agent's tokens and minutes, its rulings by kind, and for each PARTIAL or MISSED whether the session acted on it (another mark set, a decision amended) or dismissed it
measurement: none yet; the mechanism is tested on fixtures alone (`make rust-test CRATE=rust/gate/crates/review_ledger ONLY=reviews::coverage`), a bundle, a stand-in reply and the record's lines
command: make coverage-bundle; the agent's replies recorded by make coverage-checked FILE=<reply>; the rulings on the marks as they stand counted by make note-marks, every ruling a line of kind ruling in l7r-note-marks/marks.jsonl of the git common directory
falsifier: over its first 30 rulings, fewer than 1 in 10 a PARTIAL or MISSED the session acts on (the check finds nothing the author missed), or more than half of its PARTIAL and MISSED rulings dismissed on reading (it cries wolf); or a reply refused for its form on more than one bundle in five (the form costs more than it holds)
threshold: 1 in 10 acted on, half dismissed, 1 in 5 refused - all GUESSES; BUNDLE_ITEMS 8 a bundle a GUESS (no other size tried); opus at high effort a GUESS tier, no lower tried
cost: one opus agent at high effort a bundle of 8 items, each bundle holding its items' words and the evidence they name once; run only when the session asks
last-audited: never
cadence-days: 30
covers: .claude/agents/note-mark-check.md
covers: BUNDLE_ITEMS
covers: standing orders of .claude/agents/note-mark-check.md: the bundle alone read, once, whole; every item ruled CAPTURED, PARTIAL or MISSED with a WHY quoting both sides; a PARTIAL says LEFT, what the evidence does not speak to; the fixed reply form opened by the bundle's path, recorded by make coverage-checked
---

479 T04 (spec FR-005, SC-003; plan D3, D7). The GM, 2026-12-07, `F479/request.md`, "The GM's request". Informal (FR-005): run when
asked, read by no gate. Since 530 T09 it reads the marks of `make note-mark`, and a ruling stands beside the mark it judged
(`docs/process/REVIEWER_NOTE_NEVER_LOST/`, `coverage_judged_when_asked`).

Weighed and not taken: `quote-check` or `impl-drift` in its place (their verdicts and reading differ - FR-020's test for a new agent,
D7); the `check-wave` Workflow (its WAVE JOBS list is the GM's and its additions his, `agent_waves.rs`; the bundle's dispatch lines
are plain Agent calls sent in one message instead).

**How far two runs agree**, observed 2026-12-27, method: ten notes, each on the same mark, judged at 18:27 and at 18:30 UTC by two agents a
run (`make note-marks NOTE=<id>`; 530 T26). They agree on 8. RN-123 went from `CAPTURED` to `PARTIAL`, RN-255 the other way, and in both the run that
ruled `PARTIAL` named one concern that the other took as met. Ten notes are few, and 530 T21 landed
between the two bundles: it reworded a sentence on a card RN-255 rests on, not the one in dispute.

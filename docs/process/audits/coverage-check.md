---
kind: adopted
title: the adversarial coverage check of the process reviewer's notes - the coverage-check agent, its bundles and its rulings
for: a note ledgered COVERED is read again, beside the decision that claims it, by an agent that did not write that decision, so coverage claimed but not given is found and a passage holding several concerns is split on a recorded ruling
measured: unmeasured
first-audit: the first wave over real COVERED items (none today: the ledger's 184 rows are all UNCOVERED, 479 T02) - per bundle the agent's tokens and minutes, its rulings by kind, and for each PARTIAL or MISSED whether the session acted on it (a split, a return, a decision amended) or dismissed it
measurement: none yet; the mechanism is tested on fixtures alone (`make rust-test CRATE=rust/gate/crates/reviews ONLY=reviews::coverage`), a bundle, a stand-in reply and the record's lines
command: make coverage-bundle; the agent's replies recorded by make coverage-checked FILE=<reply>; the rulings counted from docs/process/coverage-rulings.jsonl by ruling
falsifier: over its first 30 rulings, fewer than 1 in 10 a PARTIAL or MISSED the session acts on (the check finds nothing the author missed), or more than half of its PARTIAL and MISSED rulings dismissed on reading (it cries wolf); or a reply refused for its form on more than one bundle in five (the form costs more than it holds)
threshold: 1 in 10 acted on, half dismissed, 1 in 5 refused - all GUESSES; BUNDLE_ITEMS 8 a bundle a GUESS (no other size tried); opus at high effort a GUESS tier, no lower tried
cost: one opus agent at high effort a bundle of 8 items, each bundle holding its items' words and every file of the idents they name once; run only when the session asks
last-audited: never
cadence-days: 30
covers: .claude/agents/coverage-check.md
covers: BUNDLE_ITEMS
covers: standing orders of .claude/agents/coverage-check.md: the bundle alone read, once, whole; every item ruled CAPTURED, PARTIAL or MISSED with a WHY quoting both sides; a PARTIAL says SPLIT: DISTINCT with two or more verbatim CONCERN lines, or SPLIT: ONE; the fixed reply form opened by the bundle's path, recorded by make coverage-checked
---

479 T04 (spec FR-005, SC-003; plan D3, D7). The GM, 2026-12-07: "some informal adversarial sub-agent review process that goes back
later and then looks at the original process reviewer notes, and then for each annotation, checks". Informal (FR-005): run when
asked, read by no gate; the rulings feed the ledger's splits (D3), which `l7r-gate check process-coverage` (479 T03) holds to the
ruling's `concerns`.

Weighed and not taken: `quote-check` or `impl-drift` in its place (their verdicts and reading differ - FR-020's test for a new agent,
D7); the `check-wave` Workflow (its WAVE JOBS list is the GM's and its additions his, `agent_waves.rs`; the bundle's dispatch lines
are plain Agent calls sent in one message instead).

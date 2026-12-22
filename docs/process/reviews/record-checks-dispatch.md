# When `quote-check` and `record-format` are dispatched, and on what model

Load this file when: you are about to dispatch either agent, or weigh its model or effort. Each paragraph stood in the agent's own file,
which the agent reads on every dispatch and this only the session needs (500 T66).

## `quote-check`

Use on the units `make record-owed` names - a note new or changed, a block carrying it reworded, new unmarked prose (feature 311, GM 2026-10-02: a check runs only where the words it reads changed, and the push refuses one owed and unanswered) - before its feature lands (`research/CLAUDE.md`, "A reference QUOTES", GM 2026-09-06); the session records each answer with `make record-checked`. Judgment about support and translation on Opus at medium effort, after `make quote-verbatim` has done the character-for-character part with no model (tier table, GM 2026-09-19); it never decides a rule, it reports what the page says and what the text asserts.

## `record-format`

Use on the questions `make record-owed` names (their visible words changed - feature 311, GM 2026-10-02: a check runs only where the words it reads changed), before their feature lands, beside quote-check where both are owed; the session records each answer with `make record-checked`. Verification, not judgment about the map - Opus at medium effort, handed `make record-prepass` (tier table, GM 2026-09-19: medium held on recorded runs at about half the input; Sonnet, at medium and at high, missed the findings no pattern can find); it never decides a rule and never edits, it reports what a reader would see.

Why it is on Opus, at medium effort: Sonnet was
tried on recorded runs with this pre-pass in hand, at medium and then at high effort -
`specs/251-tiered-subagent-checks/research.md` R5 and R7 - and both times it found what the patterns found and
the stray markup, and MISSED what only reading finds: a session note
worded as prose, the one history passage left on a page, a sentence contradicting the clause before it, a
drawing term with no definition. Those are this agent's whole reason, so the model stayed. Opus at MEDIUM found every one of them on
the same two cases.

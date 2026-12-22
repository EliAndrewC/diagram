# Invoking a review agent

**Load this file when:** You are about to launch a review check - `glyph-check`, `settlement-review`, `fix-check`, `building-review`, `size-audit` - or a feature asks which one is owed.

The repository's review process; the short always-on version is in the root [`CLAUDE.md`](../../CLAUDE.md).

## Parts

This file is split by its own headings into 2 parts, each within the 20,000-byte bar (484 T05); a section is read in the part that holds it:

- [part-1.md](reviews/part-1.md): WHICH review is owed: its OCCASION (feature 294, GM 2026-10-01); Invoking a review agent: launch it EARLY, in the background, and never wait on it; WHAT GOES TO THE GM, AND WHAT DOES NOT (GM 2026-09-12)
- [part-2.md](reviews/part-2.md): A finding OUTSIDE the delta is still yours to fix; No review is held at a turn's end (feature 383); `impl-drift` is owed by the claims index, not by an occasion (feature 316)

Beside them, each a section of an agent's own file, read by that agent alone (500 T45):

- [spec-fidelity-mode-2.md](reviews/spec-fidelity-mode-2.md): `spec-fidelity`'s review of a whole specification
- [round-arbiter-hour.md](reviews/round-arbiter-hour.md): `round-arbiter`'s step back over an hour of work
- [escalation-check-promise.md](reviews/escalation-check-promise.md): `escalation-check`'s ruling on a promise the session made the GM (500 T66)

And one the session alone reads: [record-checks-dispatch.md](reviews/record-checks-dispatch.md), when `quote-check` and `record-format` are
dispatched and why on their model (500 T66).

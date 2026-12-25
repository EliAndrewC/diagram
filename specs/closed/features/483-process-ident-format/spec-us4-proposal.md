# Feature 483: User Story 4 - 482's proposal, written not built

Load this file when: writing, handing over or reading 482's proposal for `docs/process/coverage-sources.md`
(`coverage-sources-proposal.md`).

Part of `spec.md`, moved out of it whole (468 T281, make quick's md-size bar: spec.md was 20,026 bytes); spec.md's User Stories list
it, and its requirements and success criteria stay in spec.md.

### User Story 4 - 482's proposal, written not built (Priority: P2)

The GM reads, beside the pilot, a short written proposal, not built ("The overnight plan"), for `docs/process/coverage-sources.md` (482: hand-written, 35,082 bytes at 0a223fff90
by `wc -c`; "The items kept elsewhere" restates coverage.jsonl by hand; "Every matched line outside the notes" is a pasted grep).

**Acceptance Scenarios**:

1. **Given** 482's open questions, **When** the proposal is written, **Then** it answers each: the format he wants; whether each
   section becomes its own generated file or a make target prints it on demand and nothing is stored; and whether the same
   treatment applies to other hand-kept lists of references (481 handles docs/guards.md).
2. **Given** the proposal, **When** the pilot is handed over, **Then** it sits in 483's feature folder beside the pilot's note, and
   nothing it proposes is built before his direction.

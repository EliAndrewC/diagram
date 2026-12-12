# Feature 483: User Story 1 - The pilot ident, restyled (Priority: P1)

Part of `spec.md`, moved here whole and unchanged on 2026-12-12 to make room under 484's 20,000-byte bar for the 2026-12-12
amendment's requirements (`spec-2026-12-12.md`), as US2 was.

The GM opens `docs/process/COORDINATOR_ONLY_ORCHESTRATES/` in the morning and finds the layout proposed for every ident, filled in for
this one, beside a note of what was moved where.

**Acceptance Scenarios**:

1. **Given** the pilot's directory, **When** it is restyled, **Then** it holds (the talk-through's answer C and "The overnight
   plan"): `CLAUDE.md`, a terse rule card opening with the ident's one-line summary word for word ("The citation summary"), then the
   rule (1-3 sentences), enforced by (bullets), escape (when fair), and trigger; about 1-1.5 KB and never holding the rationale (answer A); `ident.json` with a `summary`; `why.md`; `history.md`; and its `measurements/`, which 484 T10 moved
   into the folder. decision.md is gone, split into CLAUDE.md and why.md (answer C).
2. Superseded 2026-12-09 by US5 scenario 4.
3. Superseded 2026-12-09 by US5 scenario 9.
4. **Given** material about this ident tracked outside its directory (the GM: "Perhaps even pull in some things that are currently
   being tracked elsewhere"), **When** the pilot looks at the candidates the talk-through's answer D names (the ident's entry in
   docs/process/process-decisions.md, its rows in docs/gm-rulings.md and docs/process/audits/, and the arbiter rulings that name it),
   and a search for the ident's name over docs/, dev/ and specs/ (the spec's choice, to catch what D did not name), **Then** each is
   either moved into the directory or pointed to from it, and the note lists each with how much exists and why it was moved or
   pointed to (answer D: "the pilot will show ... whether moving it or pointing to it is better"); a hit in a request.md, his words,
   is never moved.

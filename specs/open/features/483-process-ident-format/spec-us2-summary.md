# Feature 483: User Story 2 - The summary on every citation (Priority: P1)

Part of `spec.md`, moved here whole and unchanged on 2026-12-11 to make room under 484's 20,000-byte bar for the 2026-12-11
amendment's requirements (`spec-2026-12-11.md`), as US3 was. US9 scenario 1 amends its story sentence and scenario 4: the lines are bare, the split stands.

A builder editing a file that cites an ident sees the rule in one line beside the citation, without the ident's CLAUDE.md loading.

**Acceptance Scenarios**:

1. Superseded 2026-12-15 by US9 scenario 1.
2. **Given** an ident.json with no `summary`, **When** the check runs, **Then** it passes the ident and its citations as today.
   EXCEPTION (this spec's, for `spec-fidelity` to rule on): the summary is optional until the rollout gives every ident one (the
   other 103 idents' summaries wait for the GM's review, "The overnight plan").
3. Superseded 2026-12-15 by US9 scenario 3.
4. **Given** a citation naming several idents (an upper bound: 50 lines at 0a223fff90 hold `PROCESS:` and a later comma, `git grep
   -h 'PROCESS:' -- rust scripts .claude Makefile mk tests | grep -c 'PROCESS:[^,]*,'`, prose and string literals among them), **When** one of its idents has a summary, **Then** the make target splits off
   that ident onto its own citation line carrying its summary, and the rest stay on the original line (the spec's choice: one
   summary per line keeps the check a match on one line). The pilot's citation, `` //! PROCESS: `COORDINATOR_ONLY_ORCHESTRATES`,
   `WHO_MAY_WRITE_WHERE` `` in `rust/guard/src/guards/coordinator_hooks.rs`, becomes two lines, the second bare.
5. **Given** a new-layout ident with a summary, **When** the check runs, **Then** its CLAUDE.md's first line carries the summary
   word for word, or it is refused (the card opens with the summary, "The citation summary"; that the check holds it there too is
   the spec's choice).

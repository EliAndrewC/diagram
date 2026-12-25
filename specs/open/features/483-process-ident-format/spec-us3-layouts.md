# Feature 483: User Story 3 - The tooling reads both layouts (Priority: P1)

Part of `spec.md`, moved here whole and unchanged on 2026-12-10 to make room under 484's 20,000-byte bar for the 2026-12-10
amendment's requirements (`spec-2026-12-10.md`).

While the pilot waits for review and the rollout runs in waves, 103 directories keep the old layout and at least one has the new.
check-process-idents accepts both layouts during the rollout, and the process claims' fingerprint and the process-drift bundle follow
both ("The overnight plan"). Answer C says the claims are "bundled with" each cited ident's decision.md as well as fingerprinted on
it; the triage bundle in `rust/gate/crates/claims/src/claims/process/bundles.rs` reads decision.md's changed blocks too, so the
spec reads C's "bundled with" as taking in the triage bundle, and it follows both layouts as well (the spec's reading). The
`process-drift` and `claims-triage` agent contracts (`.claude/agents/process-drift.md`, `.claude/agents/claims-triage.md`) tell
the agents reading those bundles to judge against decision.md, so they name both layouts too. The list is what
`git grep -n 'decision\.md' -- rust scripts .claude Makefile mk tests` turned up at 315d1803df that reads the file by name: the
check (`ident.rs`), `found::decision` (`found.rs`, used by the fingerprint and both bundles) and those two agent contracts. Docs
that only describe decision.md (`docs/guards/CLAUDE.md`, `docs/process/process-idents.md`) wait for the rollout; the process
self-assessment, `scripts/land-tooling.sh` and the coverage check go by the folder, not the file name.

**Acceptance Scenarios**:

1. **Given** an ident directory holding `decision.md`, **When** check-process-idents runs, **Then** it is read as the old layout
   (decision.md, ident.json, history.md required), as today.
2. **Given** one holding `CLAUDE.md` and `why.md` and no decision.md, **When** the check runs, **Then** it is read as the new layout
   (CLAUDE.md, ident.json, why.md, history.md required; the optional files as today).
3. **Given** one holding decision.md beside CLAUDE.md or why.md, or neither layout's required files, **When** the check runs,
   **Then** it is refused, naming the two layouts.
4. **Given** a new-layout ident cited by code, **When** the process-claims fingerprint is taken, **Then** it reads CLAUDE.md's and
   why.md's blocks, in that order, folded as decision.md's are, in place of decision.md's; and the triage bundle and the
   process-drift bundle copy CLAUDE.md and why.md where they copy decision.md for an old-layout ident.
   EXCEPTION (this spec's, for `spec-fidelity` to rule on): two layouts are accepted until the rollout ends ("The overnight plan":
   "during the rollout"); the rollout's amendment says when the old one is refused.

# `docs/guidance/process/guards/` - where to find what the guards enforce (feature 481, FR-007)

**Load this file when:** a guard blocked or rewrote a command and its message did not settle the question, you are adding or
changing a guard, or you are auditing what the guards cost (`make audit`).

- **What is enforced** is printed, written nowhere: `make guards` lists each file citing a process ident by `PROCESS:`, its
  idents, and what each ident's `ident.json` gives (label, values, triggers, enforcement, self-assessment, retired).
- **A guard's rule, ruling and why** stand in the `decision.md` of each ident its source cites, under
  `docs/process/<IDENT>/` (its rows under `## Its guards`, a knob's under `## Its knobs`), and what it said before in that
  ident's `history.md`. The ident format and the citation rule are `docs/process/process-idents.md`'s.
- **Writing a guard**: [`rust/guard/CLAUDE.md`](../../../../rust/guard/CLAUDE.md). A new guard cites the ident of the decision it
  enforces and records its rule there, as `docs/process/process-idents.md` ("The rule") asks.
- **What moved to no decision** (the old root CLAUDE.md guard table's rows covering none):
  [`specs/481-guard-process-idents/archive/old-claude-md-guards.md`](../../../../specs/481-guard-process-idents/archive/old-claude-md-guards.md).

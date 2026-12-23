# `docs/process/guards/` - finding what a guard enforces

**Load this file when:** a guard blocked or rewrote a command and its message did not settle the question, or you are adding, changing
or auditing a guard.

- **Which decision a guard enforces**: `make guards` prints each file citing an ident by `PROCESS:`, with the ident's values,
  triggers and enforcement.
- **The rule and its reason**: `docs/process/<IDENT>/`, in `CLAUDE.md` and `why.md`, or in `decision.md` where the ident has not been
  converted; what it said before is in `history.md`.
- **Writing a guard**: [`rust/guard/CLAUDE.md`](../../../rust/guard/CLAUDE.md). A new one cites the ident of its decision and records
  its rule there ([`process-idents.md`](../process-idents.md), "The rule").
- **What guards cost**: `make audit` counts every guard's firings; `make guard-log GUARD=<name>` lists one's.
- **A rule from the old root table that became no decision**:
  [`old-claude-md-guards.md`](../../../specs/481-guard-process-idents/archive/old-claude-md-guards.md).

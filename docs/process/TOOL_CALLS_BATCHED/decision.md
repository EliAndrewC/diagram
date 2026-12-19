# TOOL_CALLS_BATCHED: tool calls a session knows it needs are batched

## The decision

Lookups a session already knows it needs go together, as parallel tool calls: a run of single bare reads is refused, with a free notice one turn before.

## Its guards

| rule | mechanism |
|---|---|
| batching: a run of single-call recon turns is blocked, and the WARNING comes one turn before the block, free, because at its peak this was the loudest guard in the repository and every firing spends the round trip it exists to save. The notice speaks on ANY single-call turn at or above one below the bar (2026-09-26: at exactly one below, a session that folded stayed loaded and heard nothing before the block), a folded or backgrounded command included, even though (GM 2026-09-26, option A) only a bare single read FILLS the window - what counts is what can be blocked; the block keeps its shape test, because a folded command is never the right thing to refuse | [`rust/guard/tree_rules/src/guards/batching_hooks.rs`](../../../rust/guard/tree_rules/src/guards/batching_hooks.rs) |

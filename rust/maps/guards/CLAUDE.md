# `rust/maps/guards` - the map project's guards on tool calls

The map project's program `l7r-maps-guards`, which `l7r-guard` starts by the project's list of guards with a hook's input. It answers by the
hook protocol; develop's refresh builds it and keeps it. It builds on `rust/guard/shared/` alone, no crate of the gate.

**The files of `src/guards/` are links** to those in `rust/guard/run_state` and `rust/guard/tree_rules`, with which `l7r-guard` still judges: edit
them there. The program is asked at `SubagentStart` alone, which none of them judges, so that no call is judged twice.

| open (under `src/`) | when |
|---|---|
| `lib.rs` | which guards it asks and in what order, and how a write kept till the call has passed is handed back (`onPass`) |
| `guards/` | a guard; what each does is a row of [`rust/guard/guide/`](../../guard/CLAUDE.md) |

# `rust/maps/guards` - the map project's guards on tool calls

The map project's program `l7r-maps-guards`, which `l7r-guard` starts by the project's list of guards with a hook's input. It answers by the
hook protocol; develop's refresh builds it and keeps it. It builds on `rust/guard/shared/`, on `rust/maps/record/` (the blocked sites and the attempts log) and, for the list of engine paths alone
(`l7r_gate_tree::delta`), on one crate of the gate.

It is asked at `PreToolUse` and `Stop`. A suite's call of one guard (`l7r-guard --only <guard>`) reaches it with that name on its input.

| open (under `src/`) | when |
|---|---|
| `lib.rs` | which guards it asks and in what order, and how a write kept till the call has passed is handed back (`onPass`) |
| `guards/` | a guard; what each does is a row of [`rust/guard/guide/`](../../guard/CLAUDE.md) |
| `worst.rs` | the messages that grow with a list, at their longest, which `make guard-messages` holds to a budget |

# `rust/maps/guards` - the map project's guards on tool calls

The map project's program `karo-maps-guards`, which `karo-guard` starts by the project's list of guards with a hook's input. It answers by the
hook protocol; develop's refresh builds it and keeps it. It builds on `rust/guard/shared/`, on `rust/maps/record/` (the blocked sites and the attempts log) and, for the list of engine paths alone
(`karo_gate_tree::delta`), on one crate of the gate.

It is asked at `PreToolUse` and `Stop`. A suite's call of one guard (`karo-guard --only <guard>`) reaches it with that name on its input.

| open (under `src/`) | when |
|---|---|
| `lib.rs` | which guards it asks and in what order, and how a write kept till the call has passed is handed back (`onPass`) |
| `guards/` | a guard; what each does is a row of [`rust/guard/guide/`](../../guard/CLAUDE.md) |
| `guards/check_bundle_hooks/` | what a check's dispatch is held by here, before `checks-hooks` of `karo-guard` puts it to the check state: a stage's work-budget rounds (`budget.rs`), and a footnote whose fix keeps failing (`fixloop.rs`, its counts in `quote-flags.json` of the git common directory) |
| `worst.rs` | the messages that grow with a list, at their longest, which `make guard-messages` holds to a budget |

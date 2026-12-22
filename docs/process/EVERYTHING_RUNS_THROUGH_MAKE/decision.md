# EVERYTHING_RUNS_THROUGH_MAKE: everything runs through make

## The decision

Every engine run, check and tool is started through its `make` target, never by its entry point, a bare cargo or a binary: an entry point a target wraps is rewritten to the target, and the rest refused naming what is wrapped.

## Its guards

| rule | mechanism |
|---|---|
| everything runs through `make` | [`rust/guard/command_rules/src/guards/make_only_hooks.rs`](../../../rust/guard/command_rules/src/guards/make_only_hooks.rs) + the gate binaries' own check (`rust/gate/crates/ci/src/ci/via_make.rs`; the Python's `l7r/diagram/_invocation.py` left with feature 449 T222). An engine entry point a make target wraps is rewritten to that target (`python3 -m l7r.diagram.switches show` -> `make switches`), the table DERIVED from the Makefile's one-line `$(SWITCH)` and `$(RUN).<module>` recipes at hook time - since T222 the switches alone: render-sync, the last `$(RUN)` recipe, runs the Rust, and `RUN` left the Makefile with it, so every other `python3 -m l7r.diagram.<module>` is refused naming what is wrapped. The bare-pytest branch - a targeted run REWRITTEN to `make test-file` (GM 2026-09-07), the rest refused with the token named - left with pytest and its targets (feature 449 T213) |

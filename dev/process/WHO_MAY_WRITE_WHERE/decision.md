# WHO_MAY_WRITE_WHERE: who may write where

## The decision

Who may write, where and by which road is one decision: the coordinating session orchestrates and does not build, a builder writes only in the pool tree it was given, and every run goes through `make`. The make-only, coordinator-edit and builder-tree guards all serve it, each also keeping its narrower ident (`EVERYTHING_RUNS_THROUGH_MAKE`, `COORDINATOR_ONLY_ORCHESTRATES`, `BUILDER_TREES_FROM_POOL`; 481 T20).

Label `RULED`: the GM's words stand in `specs/481-guard-process-idents/request.md` (2026-12-07, the proposal he approved, item 2: "the coordinator-edit, make-only and builder-tree guards all serve 'who may write where'").

## Its guards

| rule | mechanism |
|---|---|
| everything runs through `make` | [`rust/guard/src/guards/make_only_hooks.rs`](../../../rust/guard/src/guards/make_only_hooks.rs) + the gate binaries' own check (`rust/gate/crates/ci/src/ci/via_make.rs`; the Python's `l7r/diagram/_invocation.py` left with feature 449 T222). An engine entry point a make target wraps is rewritten to that target (`python3 -m l7r.diagram.switches show` -> `make switches`), the table DERIVED from the Makefile's one-line `$(SWITCH)` and `$(RUN).<module>` recipes at hook time - since T222 the switches alone: render-sync, the last `$(RUN)` recipe, runs the Rust, and `RUN` left the Makefile with it, so every other `python3 -m l7r.diagram.<module>` is refused naming what is wrapped. The bare-pytest branch - a targeted run REWRITTEN to `make test-file` (GM 2026-09-07), the rest refused with the token named - left with pytest and its targets (feature 449 T213) |

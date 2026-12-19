# `rust/gate/crates/cohort/` - the `cohort` crate

This crate's rows of the gate's module table, split out of `rust/gate/CLAUDE.md` (477 T110) so a session working in one
crate loads its own entries alone. The index - every crate, what each builds on, how the binary and its checks are put
together - stays `rust/gate/CLAUDE.md`; a path a row names bare is under this crate's `src/` unless it says otherwise.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `cohort` | `cohort` (the landing cohort, the seed report, the room table, T068), `push` (`push-checks`, `push-gate`, T067; `push-checks --every`, the run that says every refusing row, which `make land`'s first pass asks, 451 T307 part 2), `open-features` (`open_features.rs`: the report, `--check`, the work budget's view; the state rule is the guard's `l7r_records::features`, T118), `close-check` (`close_check.rs`, the closing check's command line and push form over `reviews::closing`, T127), `make-docs` (`make_docs.rs`, `make docs` and the page's check, which the push's row and the land's first pass ask in process, T135); the push's record and glossary rows ask the `research` crate's checks in process (T148) | core, tree, plan, reviews, research |

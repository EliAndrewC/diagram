# `rust/gate/crates/registry/` - the `registry` crate

This crate's rows of the gate's module table, split out of `rust/gate/CLAUDE.md` (477 T110) so a session working in one
crate loads its own entries alone. The index - every crate, what each builds on, how the binary and its checks are put
together - stays `rust/gate/CLAUDE.md`; a path a row names bare is under this crate's `src/` unless it says otherwise.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `registry` | the map's vocabulary (T149, phase 4's S6, `ask:449-phase4-slices` Q5): the kinds of `l7r/diagram/interactive/classes/` and `compound_kinds/` as a Rust table (`kinds.rs`, shown equal to the Python classes by a test over the real tree), each kind's modal read from its Markdown file under `assets/modals/` and its refusals (`about.rs`, `_base.py`'s machinery), `items.rs` (a pop-up's Guesses reference `{NNNN#id}` filled from its tag, the item found on the one other question that tags it once moved, and every page it read told to Mode A's generation cache, 451 T187, T200), `conditions.rs` and `choices.rs` (`conditions.py`, `choices.py`), and its readers: `check entry-headings` (`headings.rs`), `record open-questions` (`open_questions.rs`, `make open-questions`), `registry dump` and `registry silent` (`cli.rs`: the library's reading of a tree, which the slice's differential compares with the Python's, and `make audit`'s list of declared silences); | core, research |
|  | `testkit` (a feature) every kind's file in a scratch tree. The Python registry, `conditions.py` and `choices.py` stay, frozen, the implementation for the page writer, the Mode A sheets and the pipeline until S7, S11 and S12 |  |

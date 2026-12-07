# `rust/gate/crates/record/` - the `record` crate

This crate's rows of the gate's module table, split out of `rust/gate/CLAUDE.md` (477 T110) so a session working in one
crate loads its own entries alone. The index - every crate, what each builds on, how the binary and its checks are put
together - stays `rust/gate/CLAUDE.md`; a path a row names bare is under this crate's `src/` unless it says otherwise.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `record` | `record <verb>`'s dispatch (`record site`, `site-stale`, `check`, `glossary`, `footnote-census` and `source-tags-contract` the `research` crate's `tools`, T148; `record archive` the `archive` crate's, T146; `record uncited` the `uncited` crate's, T147, handing it `reserve::reserve_uncited`; `record semantic` and `record search` the `semantic` crate's, T138; `record entry-owed` the `owed` crate's and `record open-questions` the `registry` crate's, T149), and `canon`, `money-conversions`, `found`, `fragment-move`, `stale-terms`, `merge-answers` (`state-sync.sh`'s restore; `pull-queue.sh`'s until 476 T59) (T79-T81); | core, downloads, bundle, owed, trials, pages, research, registry, archive, uncited, semantic |
|  | `scripts/record_door.py`, the door, left with its last caller (T149); |  |
|  | `apply-edits` (`apply_edits.rs`, its settling `apply_edits/round.rs`), `reserve` (`reserve.rs`), `sources` and `attempts` (`sources.rs`) (T145; the page cache's door `sources put` and `attempts add`'s `--root` and `--print` retired with `uncited.py`, T147, which also deleted `attempts.py` and `reserve-prefix.py`; `sources.py` and `archive.py` deleted with S4, T138) |  |

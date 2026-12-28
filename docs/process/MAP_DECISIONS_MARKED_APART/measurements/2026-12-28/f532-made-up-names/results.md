# Made-up names no longer taken for ties (F532 T08, 2026-12-28)

**Answer.** All 16 ties of T06's day that were made-up names are gone, and no file of the 8 it stopped for nothing else is stopped now. Nine real ties that the
old list hid are told.

Method: `make split-count TIES=paths` and `TIES=words` by the kept build before the change and by the tree's own after it (`L7R_GATE_OWN_BUILD=1`), the two lists
compared line by line; and T06's own command over the same day, `L7R_DELTA_BASE=461c8c90bf L7R_GATE_OWN_BUILD=1 scripts/gates/l7r-gate.sh check split-ties --delta <tree>`,
compared with its `ties.txt`.

| | before | after |
|---|---|---|
| new ties of the day, `rust/gate/crates/split/` left out | 171 | 156 |
| of them T06's 16 made-up names | 16 | 0 |
| ties of the kind `paths` in the whole tree | 4706 | 3845 |

- 870 lines went from the kind `paths`. Of their names, those of a feature's folder were each looked up in the tree: none is there. The rest are the names newly under
  `not files`, each read where it stands: 74 `.gitignore`, 43 `.gitattributes`, 7 `ledger.md`, 6 `rulings.md` and 15 others.
- 9 lines came: `map-data/interactive/assets/choices.json` 5 times, `rust/gate/crates/pages/src/runner/work.rs` twice, a `cases.json` of the research crate and a
  `reply.md` under `tests/fixtures/`. Their ends stand under `not files`, which hid the folder before them.
- The day's 156 also hold what the word `glossary`, listed after T06's count, now finds, and lack what left the code since.

**Tried and dropped**: a file's bare name passed wherever only files under `specs/` bear it. It took 980 lines, real ties among them: `measure/spec/inventory.rs` names
four research files of a closed feature so.

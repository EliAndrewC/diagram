# The stops left on a decision's history or `ident.json` after S1280 (2026-12-28, S2527)

**Asked**: which of the stops S2210's figure counts no rule settles yet, and whether merging every list of an `ident.json` by entry loses one.

**Population**: every no-commit carry the event log calls `stopped`, 2026-12-26T00:59Z to 2026-12-29T02:36Z: 332, listed by
`../s1280-stopped-carries/cases.sh`. Not sampled; a task stopped several times counts each time.

**Method**: `replay.rs.txt`, put in the carry's crate as a test module. `replay` asks each of `carry/foresee.rs`, which applies nothing. `whole`
merges each conflicted `ident.json` and counts, over its five lists, the entries lost, brought back, doubled, and made by the merge (`idents.tsv`).

**Before this change**, over the 120 stops from 2026-12-28T00:00Z (S1280 in the code), three name one of these files as a cause:

| task | file | why | now |
|---|---|---|---|
| S1805 | history | one entry rolled over by both, into parts of two numbers | stops |
| S2292 | `ident.json` | a line of `enforcement` reworded beside one added | merges |
| S2532 | `ident.json` | one look, two figures, each reworded by one side | merges |

Of the 19 that came after S1280 landed (20:42Z), none does. S2292's and S2532's hand-ins stop still, on Rust sources of their own.

**With it**, over all 332: 62 of 63 `ident.json` conflicts merge. 61 lose, bring back, double and make nothing; the other is S2532's, whose one look
is made of both sides' two, as meant. The one that stops is T15's, two answers to one figure. Of the histories, T24's stops too, one entry
changed on both sides.

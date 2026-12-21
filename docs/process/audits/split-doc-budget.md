---
kind: adopted
title: the packing budget of a split document's parts (split_doc.rs BUDGET, 18,500 bytes)
for: a .md document split by rust/gate/crates/core/src/split_doc.rs lands each part within the 20,000-byte md-size bar (484 plan D5) with its four-line header and link rewrites added, so no part is refused by check md-size and the split is never run twice
measured: unmeasured
first-audit: check md-size --report over every part a split wrote (docs/guidance/maps/buildings/, building-programs/, research/to-download/ and the archive's parts): the largest part's bytes against the 20,000-byte bar, and the parts count against a budget of 19,500
measurement: none yet - 18,500 is 484 T05's GUESS: 1,500 bytes of room under the bar for a part's header (its title line, a blank, one line naming the head, a blank) and the `../` its links gain
command: scripts/gates/l7r-gate.sh check md-size --report, then the part sizes under each split document's <stem>/ directory (wc -c)
falsifier: no part ever comes within 1,000 bytes of the bar, so a budget of 19,500 would cut fewer parts and read the same documents in fewer files; or a part past the bar, so the room is too small
threshold: the largest part more than 1,000 bytes under the bar across every split document, or any part over it (GUESS)
cost: none at run time; a document cut into a part or two more than a larger budget would cut it into, each a file a reader may open
last-audited: never
cadence-days: 60
covers: BUDGET
covers: MD_SIZE_CAP
---
`BUDGET` in `rust/gate/crates/core/src/split_doc.rs` is the size the splitter packs a part's sections to, under the bar `BAR`
(20,000 bytes, 484 plan D5) by the room a part's header and its links' `../` take. It is a threshold of the md-size bar's own
mechanism, not a cost-bearing optimization; this entry records it because the audit register's delta check names every numeric
constant a change adds (written by the fix-up of batch lane-333, repair r405). Weighed: packing to the bar itself, which a
header would push a full part past.
`MD_SIZE_CAP` in `rust/gate/crates/tree/src/checks.rs` is that bar itself, `check md-size`'s 20,000 bytes, moved there from
`md_size.rs`'s `CAP` by 499 T91 so the decision quiz reads it too; it is named here because the move made it a new constant to
the delta check (499 T79 repair r684).

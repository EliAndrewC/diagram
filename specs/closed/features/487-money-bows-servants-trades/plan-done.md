# 487-money-bows-servants-trades - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-14 -->
### T08 (feature 413's backfill.md, appended to by every money write session, had no roll-over, so md-size refused each session's filing at 108,952 bytes, observed 2026-12-14, method: the task line's record of 487's S1/C1 queue run-ead0cd69)

- **Approach**: a third `l7r_shared` `archive::series::Series`, `archive/backfill_parts.rs` (487 T08) over feature 413's `backfill.md` alone: its units the column-0 `- <stem> | <amount> | <reason>` lines (a fenced `- ` line none), moved whole and in order into `backfill/<nn>-<first>-to-<last>.md` parts as a tasks.md's blocks are (477 T330), the file read back byte for byte by `full`; its `write` rolls 413's directory only (311's `backfill.md` is another record, 3,386 bytes, measured 2026-12-14 (wc -c)). The reader, the record crate's `money.rs` `passed_over`, reads `backfill_parts::full`, so a line in a part still passes its amount over. The appender is a session's hand edit filed by `make file-staged`, so the filing rolls it as it rolls a tasks.md: `rolled.rs`'s `rolled` (the file the filing commits, in its commit) and `carried`'s `ROLLS` (one a clone's commit carried, in a commit of its own), and `SERIES` for `only`'s roll-over sparing. `docs/settings/md-rolling.jsonl` declares the file and its parts `rolls: true` (487 T08); its `md-size-baseline.jsonl` row (107,986 bytes) is dropped; the file rolled here once by `backfill_parts::write` into 11 parts of at most 9,984 bytes with backfill.md at 10,562, measured 2026-12-14 (the writer's list of parts, then wc -c), read back whole equal to the file before, measured 2026-12-14 (a one-off test asserting `full` against the text read first); `make money-candidates` on the rolled tree says `0 amount(s) owed a decision`, as before, measured 2026-12-14 (make money-candidates). backfill.md's head gains one paragraph: a new line goes at the file's end, an old one is changed in its part. Red first, measured 2026-12-14 (make rust-test ONLY= each, the old land and record code): the land test failed (its filing refused by md-size at 25,003 bytes, as the queue run was) and so did the money test (the part's amount owed, exit 1 not 0); the shared series' own tests are new code.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T08 Approach (checklist part A)

1. **The goal, in the world.** A money write session appends its passed-over lines and files them; the filing goes through, backfill.md and every part within the md-size bar, and `make money-candidates` still names every passed-over amount.
2. **The constraints.** 484's md-size bar (`archive::MD_BOUND`) and its rolling rows; the series' rules (477 T238, T330): whole units, in order, read back byte for byte.
3. **Where each comes from.** O: the queue run's refusal (run-ead0cd69) and the file's size the task line records; G: none new.
4. **Do they describe the world here?** The file stood at 107,986 bytes in this tree before the head note, measured 2026-12-14 (wc -c); nothing owed after the roll, measured 2026-12-14 (make money-candidates).
5. **The order.** No other task depends on it; the queued money sessions' next filing takes it.
6. **The exits.** Green: the new tests and `make builder-checks` over the crates changed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: the tasks.md series fitted as it stood.
8. **The budget.** One landing.
9. **Done, measured.** The land test's filing rolls backfill.md past the bar both ways and files; the real file rolled, 0 owed.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A money write session's filing was refused (no page reaches the record until it files); nothing on the map changes.

**Found and left?** none. A part's name runs from its first line's question number to its last's (`03-0275-to-0037`), the lines standing in the file's own order, not the numbers': the name is for the eye, the list in backfill.md the order, as a tasks part's is.

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-22 -->
### T01 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D5, D6; FR-001 to FR-008.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** Queue 1 in the pages tree (`make page-session BRIEF="<s1-write.md> <c1-check.md>"`): S1 writes, then C1 checks and applies; before the reply on #26.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the new question; `make record CHECK=1` passes.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-24 -->
### T02 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D2; FR-007, FR-008.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** S1's second item, in queue 1, after S1 reads 0263's `units-decision` note; C1 checks 0263's owed units.
6. **The exits.** Green: landed, or 0263 left with the handoff's reason. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make record-owed` names no unit of 0263; the handoff says what changed in 0263 or why nothing did.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** 0263's readers see its 1736 wages beside the bow and arrow prices in one unit, where Gao's page bears the rate; nothing else of 0263 moves.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-24 -->
### T03 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D7; FR-001, FR-002, FR-006.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue 1 lands.
6. **The exits.** Green: the reply posted on #26. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #26: every part and figure of US1 with a fragment file, a verdict and what is still open.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-24 -->
### T04 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D3, D5, D6; FR-001 to FR-009.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** First the comment on #27 naming 0115 and what it holds for Q1 and Q4; then briefs s2-write.md and c2-check.md, in the shape of s1-write.md and c1-check.md, naming queue 1's new keys; then queue 2 in the pages tree: S2 (S2b and C2b where the key cap sends them), then C2.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the four new questions; `make record CHECK=1` passes; no session over four questions or ten new keys.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-24 -->
### T05 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D7; FR-001, FR-002, FR-006, FR-009.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue 2 lands.
6. **The exits.** Green: the reply posted on #27. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #27: every part and figure of Q1-Q4 with a fragment file, a verdict and what is still open; 0115 named.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-24 -->
### T06 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D4, D5, D6; FR-001 to FR-008.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** Briefs s3-write.md and c3-check.md, in the shape of s1-write.md and c1-check.md, naming queue 1's new keys and having S3 read queue 2's from the handoff before reserving; then queue 3 in the pages tree: S3, then C3.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the four new questions; `make record CHECK=1` passes.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-24 -->
### T09 (spec-fidelity, round 1 of the queue 2 and 3 briefs, 2026-12-14: a live-in groom S3 finds had no step carrying it into #27 Q1, which the spec's edge case and D4 send it to)

- **Approach**: S3's brief routes a samurai household's live-in groom to its handoff under "For #27 Q1" and leaves #27 Q1's question alone (S3's brief already fills FR-004's cap on a write session's questions). After C3, the coordinating session reads that section: where it names one, it writes `briefs/s3c-write.md` (one item: the groom's figure added to #27 Q1's question, Japan then China, its verdict by the same rules) and `briefs/c3c-check.md`, in the shape of `s1-write.md` and `c1-check.md`, and runs them in the pages tree before T07; where it names none, T09 is ticked saying so. T07's reply on #28 names the change to #27 Q1, as D2's change to 0263 is named on #26.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T09 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D4; FR-001, FR-003, FR-004; the spec's edge case on the live-in groom.
3. **Where each comes from.** The FRs and the edge case, from `request.md` (#28 Q2: "asked separately").
4. **Do they describe the world here?** Yes.
5. **The order.** After C3; before T07.
6. **The exits.** Green: landed, or ticked with S3's handoff naming no live-in groom. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make record-owed` names no unit of #27 Q1's question; `make record CHECK=1` passes.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-24 -->
### T10 (the round arbiter's 0364 ruling of 2026-12-14, briefs/c2-checks.md: queue 2's leftovers, filed as rows)

- **Approach**: 0364's note on the Iseya boys quotes the diary's entries for the other four boys (documents 7 and 8 of Okazaki 2020), in place of a comment that they say "the same"; fukui-1869-oku-jochu-teate's write-up drops "August 2021" and "one retired lord", which the sheet does not print; Morisada's book 4, koma 41, is read again on its page image for a particle after "half-yearly service". isoda's wording was mended with 504 T08.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T10 Approach (checklist part A)

1. **The goal, in the world.** A reader of 0364 can see in the diary's own words that each of the five boys was given a robe.
2. **The constraints.** D3; FR-003, FR-005 to FR-008; research/citing.md.
3. **Where each comes from.** R: Okazaki 2020, documents 7 and 8; R: the Fukui archives' sheet; R: Morisada's manuscript, koma 41.
4. **Do they describe the world here?** Yes: an Edo pawnbroker's diary, late in the period.
5. **The order.** After queue 2's pages stand; before the close.
6. **The exits.** Green: on staging with its checks answered. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** source-reader READ, translation-check FAITHFUL, record-format clean, source-applicability HONEST, all 2026-12-24; the originals match the paper's text layer; koma 41 shows no particle, so the quotation stands.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The robes rested on a comment no reader sees, and two phrases of the Fukui write-up on nothing the sheet prints.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-24 -->
### T07 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D7; FR-001, FR-002, FR-005, FR-006; the reply names any change T09 made to #27 Q1.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue 3 lands and T09; the feature's last task before the GM review.
6. **The exits.** Green: the reply posted on #28 and `make impl-check F=487` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #28; SC-002: `make impl-check F=487` reports nothing missing.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no


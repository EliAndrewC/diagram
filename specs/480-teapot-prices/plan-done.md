# 480-teapot-prices - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-07 -->
### T03 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T03 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: archived 2026-12-14 -->
### T08 (the pages tree's 480 S2/C2 commits refused by make file-staged on md-size)

- **Approach**: the pages tree's five 480 commits (observed 2026-12-13, method: `git log` of the pages tree past its merge base with `staging`; 1ed554a01d, f061fe361e, 4cdd4c4a11, 1658f1512c, d5e60e689a) are applied
  uncommitted onto `staging`'s tip in pool tree b2 (`git cherry-pick -n`) and handed in as this task's one commit, so they reach
  `staging` without the pages tree's own file-staged. Their one conflict: f061fe361e appended download entry 338 (Otsukawa's
  諸品直段書上帳, the Handa city history) to `research/to-download.md`, which `staging` no longer has (477 T202 rolled it into
  `research/to-download/part-NNN.md`). The entry is carried whole to the end of the last part, `part-026.md`, and the old file
  stays deleted. The handoff's line "added to research/to-download.md as 338" names the part instead.
  Red, observed 2026-12-13, method: `git show d5e60e689a:research/to-download.md | wc -c` is 402,335 bytes, past the 20,000-byte
  bar (the task line's figure). Green, observed 2026-12-13, method: `part-026.md` reads 15,928 bytes (14,265 before) and 338 is
  the next number after its 337; `l7r-gate.sh check md-size` names no file of this change; `make record CHECK=1` builds cleanly
  (4,471 pages); `check house-style-delta` passes. No crate changed, so no `make builder-checks`.
  The pages tree itself is not synced here: the brief confines this builder to b2. Its five commits stand on `staging` through
  this hand-in (observed 2026-12-13, method: the same `git log`), so its next sync drops them as already present.

### T08 Approach (checklist part A)

1. **The goal, in the world.** 480's S2/C2 research work (the 0359 page, its notes and originals, the Tokoname museum source,
   the archive copy, the attempts log, the briefs) stands on `staging`, so 480 T02 can run.
2. **The constraints.** The download list's parts each within the 20,000-byte bar (477 T202); an entry's number is the next
   after the list's last (`make download-add`).
3. **Where each comes from.** G: the task line. O: the byte counts above.
4. **Do they describe the world here?** Yes: `part-026.md`'s last entry is 337, measured 2026-12-13 (grep of its `### ` headings).
5. **The order.** Before 480 T02.
6. **The exits.** Green: the hand-in commits on `staging`'s tip. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** md-size names no file of the change; the record builds.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The finding: 480 T02 cannot run while the S2/C2 work is off `staging`.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-14 -->
### T07 (the round arbiter's accept of quote-check round 3 on 0359, 2026-12-13: its leftovers)

- **Approach**: three note fixes on 0359, each checked against the source as archived (2026-12-14, this builder's reads):
  - King's year: the archived Gutenberg text (`make source-pages`, 28 parts, grepped for `1909` and `Moji`) dates no year for the
    Moji-Nagasaki ride; its only dated passages are the Tsingtao market ("May 23rd, 1909") and the Dalny exports ("in 1909").
    So the year is dropped from the page (the arbiter's second option): the sentence says the book is of 1911 and the sen is a
    Meiji sen, with the reason in an HTML comment.
  - Takabe p. 161: the archived PDF (`f8ff8759e347`, PDF p. 11) HAS a text layer for the bill (`pdftotext -f 11 -l 11`): its
    close prints 匁○四厘 with ○ (U+25CB) and the unit price 五〇 with 〇 (U+3007), exactly as the note quotes them. The note's
    comment now records the bill checked against the text layer, so the circle is verified, not "unverified".
  - Oishi 2#5: the text layer of p. 70 (the GM's copy, PDF p. 2) prints the fullwidth ， (U+FF0C), confirmed against the page
    image at 200 dpi. The same check found the stored original ending 「というものである」 where the page image and the text layer
    both read 「というのである」: the original corrected (fixed here); the translation ("prices were now to be lowered") is
    unchanged in meaning.

### T07 Approach (checklist part A)

1. **The goal, in the world.** A reader of 0359's notes meets quotes that match their sources character for character, and no
   year the cited passage does not give.
2. **The constraints.** research/CLAUDE.md: a reference quotes what it rests on, verbatim; nothing quoted from memory; the
   arbiter's ruling of 2026-12-13 (`specs/480-teapot-prices/arbiter.jsonl`, `round:quote-check|q:0359@3`).
3. **Where each comes from.** G: the GM's feature 194 rule (a reference quotes what it rests on); the arbiter's "what" field
   for the two leftovers; O: none.
4. **Do they describe the world here?** Yes: King's ride is undated in his text, so the year rested on no quote.
5. **The order.** Sources read first (archive, then text layer, then page image), then the edits, then `make record CHECK=1`.
6. **The exits.** Green: `make record CHECK=1` builds clean (4471 pages, measured 2026-12-14 (its own output line)). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make record CHECK=1` clean; `grep -c 1909` on the page is 1 (the HTML comment alone).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A reader sees no year the source does not give for King; the Oishi original now matches the page it
    quotes (quote-check VERBATIM would refuse 「というものである」).

**Found and left?** - Oishi 2#5's original read 「というものである」 against the page's 「というのである」: fixed here.

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-14 -->
### T10 (lane-470's record gate on 0359, 2026-12-14: quote-check's and source-reader's EDITs owed)

- **Approach**: the two EDITs the checks returned, applied word for word to
  `research/questions/0359-what-did-a-teapot-cost-in-edo-japan-plain-to-fine.html`, then both checks recorded on the bundles
  they read (2026-12-14, this builder's commands):
  - quote-check (bundle `/tmp/l7r-check/q-0359-quote-check`, 2 VERBATIM 2 SUPPORTS): 'The soil scientist F. H. King (' to
    'F. H. King (' - no quoted source gives King's profession, so the page no longer states one.
  - source-reader (bundle `/tmp/l7r-check/key-oishi-1966-tenpo13-bukka-kakiage-whole`, 5 READ): 'and goods sold in silver were
    not to be surveyed;' to 'and goods sold in silver did not need to be surveyed;' - the order's 不及 is an exemption, not a
    ban, as the note's own translation already says ("need not be surveyed").
  - `make record-checked CHECK=quote-check BUNDLE=... RESULT="2 VERBATIM 2 SUPPORTS"` answered
    quote-check:0359#king-1911-farmers-forty-centuries and #oishi-1966-tenpo13-bukka-kakiage-2; `make record-checked
    CHECK=source-reader BUNDLE=... RESULT="5 READ"` answered source-reader:0359#oishi-1966-tenpo13-bukka-kakiage-2.
  - Still owed, the session's record round (check dispatches, no defect): quote-check:0359#oishi-1966-tenpo13-bukka-kakiage, the
    Oishi edit being in a block carrying that note (`FIXED_BY=` refused: the claim's sentence changed), and record-format:0359,
    owed before this task (`make record-owed Q=0359 BETWEEN="origin/main HEAD"`).

### T10 Approach (checklist part A)

1. **The goal, in the world.** A reader of 0359 meets no profession for King that no quote gives, and reads the silver-goods
   clause as the exemption Oishi's quoted order states.
2. **The constraints.** research/CLAUDE.md: every statement rests on a quoted source; the two checks' EDITs as the task line
   gives them, word for word.
3. **Where each comes from.** R: the quote-check and source-reader replies on 0359 (the task line); O: `make record-owed Q=0359`.
4. **Do they describe the world here?** Yes: the King note's quote names no profession; the Oishi note translates 不及 as
   "need not be surveyed".
5. **The order.** The two edits, then `make record-checked` for each check, then `make record CHECK=1`.
6. **The exits.** Green: `make record CHECK=1` builds clean (4474 pages, measured 2026-12-14 (its own output line)). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make record CHECK=1` clean; `make record-owed Q=0359` shows the three units the task names answered.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The page stated a profession no quote gives and a ban the source states as an exemption.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-24 -->
### T04 (record-format's rounds 1 and 3; the round arbiter's batch ruling on q:0359, 2026-12-07)

- **Approach**: the Takashimaya block of 0359 names 火色 and its reading, hiiro, ahead of the museum's description that stands there already; the Mikiya and Hiroseya blocks point back to that description, as 'perhaps' the same ware, since neither Takabe nor the museum joins the two.

### T04 Approach (checklist part A)

1. **The goal, in the world.** A reader of a wholesaler's bill knows what a fire-colored kyusu was.
2. **The constraints.** D1; FR-001, FR-002, FR-005 to FR-007; research/citing.md.
3. **Where each comes from.** R: 0359's notes tokoname-tounomori-kiso-chishiki-kohen (the ware and its reading), takabe-2012-tokoname-ryutsu-2 and -5, takabe-2014-tokoname-kama (the bills).
4. **Do they describe the world here?** Yes: late Edo Japan, Tokoname and the wholesalers it sold to.
5. **The order.** After T01's page stands; T04, T05 and T06 together, the page being one.
6. **The exits.** Green: on staging with its checks answered. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make record-owed` names no unit of 0359: quote-check 8 SUPPORTS and 1 grounds note, record-format 0/0/0, 2026-12-24.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** A reader of 0359 meets the term explained at each bill, not at the first alone.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-24 -->
### T05 (a style point record-format passed on; the round arbiter's batch ruling on q:0359, 2026-12-07)

- **Approach**: the translation of 諸民 in the note oishi-1966-tenpo13-bukka-kakiage-2 #5 is 'the commoners' response'; it was found so already on 2026-12-24, and nothing was left to edit.

### T05 Approach (checklist part A)

1. **The goal, in the world.** The Edo townspeople whose response Oishi weighs are called what they were, commoners.
2. **The constraints.** D1; FR-001, FR-002, FR-005 to FR-007; research/citing.md.
3. **Where each comes from.** R: Oishi 1966, p. 70, as the note quotes it.
4. **Do they describe the world here?** Yes: Edo in the Tenpo reform.
5. **The order.** After T01's page stands; T04, T05 and T06 together, the page being one.
6. **The exits.** Green: on staging with its checks answered. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The note on staging reads 'the commoners' response' (read 2026-12-24).
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** A reader does not take 諸民 for samurai, whom the house style calls people.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-24 -->
### T06 (record-format's EDIT; the round arbiter's batch ruling on q:0359, 2026-12-07)

- **Approach**: 0359's Yixing block says that Zhang Dai prices a clay pot or a pewter ewer, just off the maker's hands, at five or six "gold", as the quoted passage does.

<!-- plan-archive: archived 2026-12-24 -->
### T01 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1; FR-001, FR-002, FR-005, FR-006, FR-007.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** S1 writes, then C1 checks and applies; before the reply.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001, SC-002, SC-003.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-24 -->
### T02 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D2; FR-001, FR-003, FR-004.
3. **Where each comes from.** The FRs above, from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** After the question task lands.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001, SC-002.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no



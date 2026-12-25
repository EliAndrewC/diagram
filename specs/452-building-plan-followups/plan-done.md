# 452-building-plan-followups - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-11-24 -->
### T007, T008, T009, T010, T011, T012, T013, T014, T015, T21, T23 (bundle)

Why: each names a sentence of `docs/buildings.md`, `docs/building-programs.md` or a sheet's notes that tells its reader something untrue of the page it cites or the sheet as drawn (the restatement audit of 2026-11-24, `/home/agent/.claude/jobs/c6fd72d1/tmp/restatement-audit.md`, each item re-read against the file and the page before any edit, 2026-11-24).

- **Approach**: no drawing, generator or audit code changes and no research page is edited; every edit restates a claim, a procedure bullet, a pop-up's Guesses bullet or a note to its page or its sheet (constitution XIV: a claim the code does not match where the outcome is fine is fixed by restating the claim). Each figure observed 2026-11-24, method: the file and the page read at HEAD 00532639e5, the svg's rects at 3 px = 1 ft.
  - T007: `docs/buildings.md` Side gate bullet - the Kochi cart gate dropped, Himeji's Kurumamon alone, as 0082's drawing page ("How wide is a cart gate?") has it (`grep -c Kochi` on that page: 0).
  - T008: no edit. The garden row was already restated (the inner_garden row reads "Both forms are taken as accurate ... each plan takes one of the two"). The latrine and privy rows' "no source gives a samurai house's privy's size, so it takes the smallest farm privy counted" is true of the record: the row is RENDERED from the Guesses bullet of `l7r/diagram/interactive/assets/modals/sheet/latrine.md`, whose About gives the farm privies counted in one village in 1885, the smallest of them the size the row takes (research 0047's count). The sentence the finding set it against, 0101's drawing page's "No source we read gives a privy's size", is the wider one, and narrowing it to a samurai house's privy is a page session's. The bullet was restated and then put back to its own words after the modal-form round of 2026-11-24 found the restatement contradicting the pop-up's About.
  - T009: the county example's two research strings (`county-magistracy-example.compound.json`) and four places in its notes cite 0331, 0097's drawing page and 0096's drawing page in place of "research-pass 2026-11-23"; the seat sentence restated to what 0331 says of Sakai and Sayama (its "side or rear parts, apart from the gate" is on no page). The strings reach no svg or page (`grep -rl "not yet on a page" pool/` named the json and the notes only).
  - T010: two of its three claims were already restated (the official study's seat and the office hall carry the mirror and the GUESS); the staff housing knob's claim now cites 0331 for the on-grounds and in-town forms and 0097 for the family rowhouse. Knob 5's option (c) is carried by 0331 (Sano's stipended men in the four towns; Omori's official in a house of his own), so its prose stands.
  - T011: the grave markers claim labeled CONVENTION at 0235's drawing page's item `rows-low-grave-markers` (tagged CONVENTION), the ~2 by 1 ft a GUESS (the page gives 9 ft spacing and no marker's size).
  - T014: observed 2026-11-24, method: the county svg's rects - barracks 66 x 180 px (22 x 60 ft), junior retainers' quarters 144 x 72 px (48 x 24 ft, as 0097's drawing page says), and the barracks claim's stale "24 x 67 ft" restated to both.
  - T015: one edit - the round-trip notes' Result paragraph, "Coverage 36%, perimeter-hugging 61%", marked as measured then, with today's 33% and 66% (`make pack-audit ARGS=pool/magistracies/ochiba-roundtrip-test/ochiba-roundtrip-test.svg`, 2026-11-24). Its other items need no edit: Hayakawa's T276, T299 and T312 entries and the round-trip's lines 100-118 are dated log entries, true when written, standing under the T367 and T392 entries that supersede them (several already say so); Hayakawa's svg comment already carries "Since 449 T367"; Ubame's "the room behind the dais" is off by the dais's short run past one partition (449 T380's N1, a nit); the workshop's open form is labeled a GUESS at `docs/buildings.md`'s workshop colonnade claim.
  - T21: the guest row's "a generated plan gives it the front row's room left beside the reception" is true of the round-trip sheet (its `guest quarters` room in the residence's front row) and untrue of the county example (a guest house of 40 x 42 ft, observed 2026-11-24, method: its svg's 120 x 126 px rect and its spec), restated to both at its source, the Guesses bullet of `modals/sheet/guest-quarters.md`, and the table regenerated.
  - T23: three claims that named "a departure the code keeps until feature 417 T33" where nothing keeps one. Genkan porch: `layout.rs` `GENKAN = (12.0, 9.0)`, the size 0104's drawing page gives; Ochiba's hand-drawn 30 x 18 px (10 x 6 ft) is that page's GUESS; claim and bullet (its "~40x14") restated. Strongroom role: no page puts coin in a records storehouse and no mark on a sheet draws the role (`grep -rn -i strongroom pool/magistracies docs rust/mode_a/src` finds only the doc and one Ochiba log line); labeled a bare GUESS in the claim and the bullet. Kitchen garden at the dwelling: Hoshigaoka's bed stands on open ground below the forecourt since feature 283 (its notes), as 0109's drawing page says (the page's GUESS); claim and bullet restated.
  - T012 (ruled by spec-fidelity, 2026-11-24, spec.md Decisions Recorded): a claim restatement, FR-004's default path, and no sheet changes unless T012's source-applicability check rules otherwise: that check (the `source-applicability` agent, on 0220's household-shrine source and its "of stone or wood" against the hall the sheets draw) runs after this section's verdict and before the task lands, and if it rules that the two materials apply to the drawn shrine, FR-004's other branch is taken - the material a knob rolled per sheet and the sheets redrawn, in a drawing task filed then, this restatement not landing as the answer. Answered 2026-11-24 (the `source-applicability` agent, on the bundle `make check-bundle Q=0220` wrote and the article read live): DOES NOT APPLY - the article's 石造か木造 modifies 小祠, the small shrine, alone, and its sentence on the hall of a carefully kept one gives no material and neither form a size, so the source supports no material knob and the wood stays a GUESS; the default path stands. Its three EDITs to the record (the source's write-up `research/sources/010-works-cited/4960-jawiki-yashikigami.html` stating that limit and that it names no office's shrine, and 0220's drawing page saying an office's shrine follows the household page by analogy) are a page session's, reported, not made here. The claim now cites 0218's drawing page for the one modest shrine and 0220 for the hall form, the wood a GUESS (0218 gives no material; 0220's "of stone or wood" is the small shrine's); the 'Modest shrine' bullet says the same. The sheets' shrines measured 2026-11-24 on their svgs and specs: 11 x 7 ft (Hayakawa), 18 x 14 (the county example), 24.7 x 17.3 (Ubame), 30 x 26 (Ochiba), 37 x 31 (the round trip), each a building with a door.
  - T013 (ruled the same day): the drawing procedure changes, no sheet is redrawn. The 'Grave markers' bullet and a new claim carry the taller memorial stone or two and the six stone jizo at the entrance from 0235's drawing page; no Mode A sheet or generator draws a burial ground (`grep -rn 'data-kind="burial ground"' pool/country-shrines pool/magistracies`: none; `grep -rn -i "burial\|jizo" rust/mode_a/src`: `audit/mapmatch.rs`'s site mapping only; Hoshigaoka's lies west of its frame, outside it, as its notes record).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the restatements | n/a - no code | n/a - no drawing | none: no svg, png or page of the pool moves (`git status --short pool/` names two notes files and one compound.json's research strings) | n/a |

### T007, T008, T009, T010, T011, T012, T013, T014, T015, T21, T23 Approach (checklist part A)

1. **The goal, in the world.** A reader of the Mode A procedure, the program tables, a pop-up's Guesses or a sheet's notes is told what the record's page and the sheet as drawn hold: no cart gate no source has, no guessed size given as a page's, no departure "the code keeps" that nothing keeps, no pass no reader can open.
2. **The constraints.** FR-004 (claims and docs restated to their pages, labeled as the record labels them), FR-005 (notes say what the drawing does), FR-006 (no Mode B map moves); constitution XIV (a wrong outcome is fixed, a difference is restated); the research rules' labels (a GUESS names the drawing page that records it, or nothing; a CONVENTION names its tagged item); no research page is edited here (a page session's) and no drawing or generator code.
3. **Where each comes from.** G: the GM, 2026-11-24, moving the 17 follow-ups into this feature (`request.md`). R: 0082, 0097, 0101, 0104, 0109, 0218, 0220 and 0235's drawing pages, 0096's drawing page, 0100, 0123 and 0331. O: the measurements in the Approach above, each dated 2026-11-24 with its method.
4. **Do they describe the world here?** Each sentence was read beside its page and its sheet before it was edited (2026-11-24, method: the file at HEAD, the page's text with its tags stripped, the svg's rects); where the audit's reading did not hold it is said under Found and left.
5. **The order.** After the reading; before the claims' impl-drift round, the two pop-ups' checks and the closing checks. T001-T006 and T016-T20 are other sessions' and untouched.
6. **The exits.** Green: `make claims-owed` lists no form error and each restated claim carries an impl-drift verdict; T012's source-applicability check answered, ruling that 0220's two materials do not apply to the drawn hall (if it rules they apply, T012 leaves this bundle for FR-004's knob-and-redraw branch); the two pop-ups' checks answered; `make closing-checks` green for this bundle's files. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None - nothing is placed or searched.
8. **The budget.** One landing.
9. **Done, measured.** `make claims-owed` after the edits, 2026-11-24: no `claims-form` line; the owed claims are the restated ones (staff housing knob, genkan porch size, barracks, tax archive strongroom role, grave markers, jizo at the burial ground's entrance, kitchen garden at the dwelling, modest compound shrine), each to be judged by `impl-drift`.
10. **Before moving a constant.** n/a - no constant moves.
11. **Before fitting things into room.** n/a - nothing is placed.
12. **Before any fix.** Nothing on any map or sheet reads differently: every item is a claim, a procedure sentence, a pop-up's Guesses bullet or a note restated to its page or its sheet (constitution XIV). A reader of the pop-ups for a privy and for guest quarters reads one changed sentence each.

**Found and left?**
- The audit's attribution of the strongroom role to an Ubame svg comment (its line 181) and to "two offices keeping coin elsewhere" on 0100 did not hold: `grep -rn -i strongroom pool/` finds no svg, and 0100 names no office's coin; the one office the record has keeping its money is Pingyao's, in an end bay of its great hall (0123's originals). Not a defect: the claim says so now. fixed here
- The audit read the building-programs rows' source as the doc; they are rendered from the pop-ups' Guesses bullets (`modals/sheet/latrine.md`, `guest-quarters.md`), so T21's edit is the guest quarters pop-up's too and owes its modal rounds. fixed here
- The audit's T008 latrine edit did not hold (the Approach above): not a defect in the row; 0101's drawing page's wider sentence is a page session's, reported, not edited here.
- The staff housing knob (T010): impl-drift, 2026-11-24, found form (b)'s married households a GUESS (0097's count fits a single man as well as a family) and form (c)'s fit to a wealthy posting unclaimed; both labeled. fixed here
- The county notes' service-gate line cited "research-pass 2026-11-22" for a distance its own sentence says 0093 does not give; the citation of the pass dropped. fixed here
- 0218's drawing page says "one modest shrine" and gives no form or material for it; not a defect: the ruling above owes no page edit, the hall form and its GUESS standing in `docs/buildings.md`'s claim.

- impl-drift, 2026-11-24, on the restated strongroom claim: its account named Pingyao as the one office keeping money where 0123 has Wuyang's and Fenzhou's too, and said Takayama's store "held records only" where 0100 gives its name and floor alone; both restated. fixed here
- impl-drift, 2026-11-24, on the restated shrine claim: the hall FORM is fixed where 0220 gives the small shrine as the commoner household form. Not fixed here: it is a drawing and applicability question, outside this bundle's files and its no-drawing scope, and spec-fidelity's ruling of the same day set it apart from T012's material. Filed as T24; lands before T004.

**Performance work?** no


<!-- plan-archive: archived 2026-12-25 -->
### T26 (page session P7's cascade, 2026-11-24: two new guesses of 0097 reached no pop-up, and one pop-up sentence had no source)

- **Approach**: words only, no map moves. `sheet/barracks` holds the longest length drawn (`barracks-length-ceiling`, a GUESS of 0097's drawing page) since 6557ee05b7. The shortest rows are drawn as `retainers' quarters`: the county plan's is 48 ft long and Ubame's about 45 ft (measured 2026-12-24 (the county's .compound.json; Ubame's SVG rectangle over its printed scale)). So the guess on length, both its ends, goes on that pop-up. `sheet/karo-s-house` names 0106's drawing page, not 0097's, and owes neither. `sheet/guest-quarters` keeps its sentence on the alcove, now backed by a finding in 0104, whose notes cite `chibamuse-various-buildings` and `shiroishi-koseki`.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the words | n/a | n/a | none | n/a |

### T26 Approach (checklist part A)

1. **The goal, in the world.** A reader of a sheet's pop-ups is told which lengths of a staff row are guessed, and nothing unsourced about a guest room.
2. **The constraints.** The research record's rules; M9, M11 and M14 of `docs/guidance/maps/modals.md`.
3. **Where each comes from.** R: 0097's drawing page, 0104, 0170. O: the drawn lengths, off the sheets.
4. **Do they describe the world here?** Yes: both archived pages were read, observed 2026-12-24, method: their saved text opened and quoted.
5. **The order.** Apart from T29, which rewords 0097's item `row-of-48-ft` in another tree: this bullet is written out and refers to no item.
6. **The exits.** Green: `make record-owed` names no unit of the changed words. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make record CHECK=1` passes, and the checks on 0104 and the two pop-ups are answered.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** A reader saw a drawn length with no word that it was guessed, and a sentence no page supported.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-25 -->
### T001 (449 T386, building-review 2026-11-23: the county sheet's menservants' room had no headcount)

- **Approach**: words only, no map moves. `0331` (where an office's staff lived) gains a list on the menial staff: counts for some domains' branch offices, the menservants' room at Joge, the runners' rooms by the gates at Jiexiu and Chaoxian. Whether menservants lodged as families or as single men, and how many to a room, no page read says: one dated absence note.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the words | n/a | n/a | none | n/a |

### T001 Approach (checklist part A)

1. **The goal, in the world.** A reader learns what is recorded of where an office's menservants lodged, and what is not.
2. **The constraints.** The research record's rules (`research/CLAUDE.md`).
3. **Where each comes from.** R: 0331 and the sources its notes quote. O: none.
4. **Do they describe the world here?** Yes: every passage was read on its archived copy, observed 2026-12-24, method: `briefs/qa-handoff.md`, Session R1.
5. **The order.** After the research pass of 2026-11-24; before the GM's word on the sheet (T030).
6. **The exits.** Green: `make record-owed` names no unanswered record unit of the changed words. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make record-owed` names no unanswered record unit of 0331, and its checks are in `briefs/c1-checks.md`.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** A reader of 0331 was told nothing of the menservants.

**Found and left?**

- the county sheet's menservants' room states no headcount: not a defect, since no page read gives a number to hold it to. The choice of what to draw is T030's, the GM's.

**Performance work?** no


<!-- plan-archive: archived 2026-12-25 -->
### T002 (449 T387, building-review 2026-11-23: three lodging doors on the county sheet's hearing court)

- **Approach**: words only, no map moves. A new question, `0580`, says what stood around a hearing court and who could watch, since `0099` would have passed the record's size cap. `0099`'s drawing page labels lodging doors facing the court a GUESS (`lodging-doors-facing-court`), and the county sheet's pop-up for those lodgings, `sheet/retainers--quarters`, carries that guess on its Guesses tab and names `0580` and `0099`'s drawing page. The sheet's drawing stays as it is until the GM's word on T030.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the words | n/a | n/a | none | n/a |

### T002 Approach (checklist part A)

1. **The goal, in the world.** A reader learns what closed a hearing court in, in China and in Japan, and that no page read shows junior officials' own doors on one.
2. **The constraints.** The research record's rules (`research/CLAUDE.md`).
3. **Where each comes from.** R: 0580, 0099 and the sources their notes quote. O: none.
4. **Do they describe the world here?** Yes: every passage was read on its archived copy and the two Edo plans as images, observed 2026-12-24, method: `briefs/qa-handoff.md`, Session R1.
5. **The order.** After the research pass of 2026-11-24; before the GM's word on the sheet (T030).
6. **The exits.** Green: `make record-owed` names no unanswered record unit of the changed words. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make record-owed` names no unanswered record unit of 0580 or 0099 and no unanswered form or research check of `sheet/retainers--quarters`; the pages' checks are in `briefs/c1-checks.md`.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The sheet draws lodging doors on the court with no word that it was guessed.

**Found and left?**

- the county sheet's lodging doors that face the court with no screen: not a defect, since the page labels them a GUESS and no source read forbids them. The choice of what to draw is T030's, the GM's.

**Performance work?** no



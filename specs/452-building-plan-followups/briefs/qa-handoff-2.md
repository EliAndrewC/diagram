# 452, queue A - handoff, part 2

## Session R4 (2026-12-24): T28's three rules (0019, 0060, 0029)
- SECTION=0019/how-our-maps-draw-polders-weitian-waju (the fringe's block, item `reed-fringe-west-flank`, ATTESTED; the strip-depth block shortened, its GUESS kept)
- SECTION=0027/polder-dikes-what-they-were-made-of-how-big-and-what-grew-on-them (two new blocks: the Wanchun foreshore's reckoning, moved from 0019's drawing page, which would have passed its cap; and Qian Yong on reeds). A fourth question, not in the brief.
- SECTION=0060/how-our-maps-draw-field-drains-akusuiro (items `drain-head-width`, GUESS, and `drain-head-floor`, CONVENTION)
- SECTION=0029/how-our-maps-draw-farmhouses-minka (item `yard-beds-turn-with-house`, GUESS)
**Verdicts.**
- Reeds by a polder's dike. On the water side: ATTESTED ONLY FOR the plan for a great official polder, Wanchun, 1061. By the dike of ordinary low fields around Lake Tai: ATTESTED as advice, early 1800s (Qian Yong, ch. 4, 水學: 「茭蘆以衛之」), the side not said. That the reeds show which side holds water back is ours: a GROUNDS note. Japan's waju: SILENT.
- A paddy drain's width at its head: SILENT, China and Japan; the 1.2 ft is a GUESS with its absence note.
- "A homestead was laid out as one piece": the sentence is gone. One plot of house, yard and a few beds: ATTESTED for medieval Japan (Heibonsha entry). Bed and sheds square to the house: ATTESTED ONLY FOR two farmsteads surveyed in 1950 and 1954 (Sato 1962, figs. 9 and 13, read as images by this session). Before 1868: SILENT, so a GUESS with its absence note.
**New keys:** none. Registry entries edited: `qian-yong-lvyuan-conghua` (its passage on dikes, a limit, `Used for:`), `sato-1962-haichi` (a limit, `Used for:`), `kotobank-yashiki` (`Used for:`).
**Searches run:** `make research-search` KEY=452a-r4-0019, 452a-r4-0060, 452a-r4-0029, the first batch of each read (99, 158 and 57 lower-ranked sources not printed); one web pass, a search a question, no page opened. No archive search is owed.
**Checks run:** none by an agent. `make quote-verbatim` on 0019, 0027, 0029, 0060: of this session's quotations one is NOT-CHECKED, `sato-1962-haichi`'s caption of fig. 13 (0029.drawing), broken over two lines of the text layer. Read here on the image: archive e0/e0a1431ab767, PDF page 15; fig. 9 is on PDF page 13.
**Checks owed (C1; its brief may not name 0027):** quote-check and record-format on what `make record-owed` names of 0019.drawing, 0027, 0029.drawing and 0060.drawing; source-applicability on the three entries above; translation-check on the new pairs in 0019.drawing, 0027 and 0029.drawing.
**The claims sheet.** The `coordinator | 449` row of 2026-12-02 holds 0019 and 0027; not released. No page tree has touched any of the four questions.
FOR THE CASCADE:
- `rust/phases/src/driver/polder.rs` line 117 (STRIP_DEPTH): says the page records no depth; it labels the 280 ft a GUESS (`reed-strip-depth`). Line 413 and `rust/phases/src/waterward.rs` lines 43 and 555 (the reed strips) can cite `0019#reed-fringe-west-flank`.
- `rust/phases/src/field/channels.rs` line 56 (DRAIN_W): the 1.2 ft head is now a GUESS (`0060#drain-head-width`); `rust/phases/src/driver.rs` line 78 names it too. This session found no 1.5 ft floor on a channel in `rust/phases` by grep, only on the bund, while 0060's and 0068's drawing pages and pop-up `hamlet/drainage-ditch` say a hamlet map has one: to settle in the code or on the pages. No sheet was measured.
- `rust/parked/src/homesteads/bundle.rs` (homestead turns as one piece): now a GUESS (`0029#yard-beds-turn-with-house`). It is in `rust/parked`; no claim on it stands in `rust/phases`.
- Pop-ups: `hamlet/farmhouse` may want the yard-and-beds GUESS; `hamlet/drainage-ditch` and `choice/water_sink--pond` the 1.2 ft GUESS; `hamlet/perimeter-dike` Qian Yong's reeds; `choice/field_archetype--polder_grid` says no source says what lay outside a polder, which Wanchun's planned willows and reeds bear on.
IMPLEMENTATION-CHECK LINES: no new question.
FOR A CORRECTION TASK:
- 0019 (findings page), "What lay outside the dike?": "no page we read says what lay outside a polder". The Wanchun plan, cited on 0027, does for one great polder: a hundred paces of willows and reeds. Not mended: the page has about 50 bytes left under its cap.
HELD, FOR THE DRAWING: none. FOR THE MERGE: none. WAITS ON: none.
**Leads not followed:** Buck's plan of a farmstead near Nanking, 1928 (`Chinese Farm Economy`, fig. 1, archive b6/b647a7ae9f1a): its drawing was not looked at.

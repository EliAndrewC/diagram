# Tasks - feature 480, what a teapot cost, plain to fine

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

The question task is `research: physical` with its five boxes; the rest are `research: rendering`.

## Occasions

- none: no map, sheet, glyph or placement changes

## Tasks

- [ ] T01 S1+C1: teapots, plain to fine (D1; FR-001, FR-002, FR-005, FR-006, FR-007)
      research: physical
      - [ ] research pass  - [ ] source-reader confirmed  - [ ] quote-check confirmed  - [ ] source-applicability confirmed  - [ ] recorded and cited
      verify: `make record-owed` names no unit of the new question; `make record CHECK=1` passes
- [ ] T02 The implementation check, the reply on #25 and the report (D2; FR-001, FR-003, FR-004)
      research: rendering
      verify: `make impl-check F=480` reports nothing missing; the reply is on diagram#25
- [ ] T04 0359: gloss 'fire-colored' (火色, hiiro) inline in the Takashimaya, Mikiya and Hiroseya blocks - raised by record-format rounds 1 and 3, filed as a row by the round arbiter's batch ruling on q:0359 (2026-12-07)
      research: rendering
- [ ] T05 0359: reconsider 'the people's response' for 諸民 in oishi-1966-tenpo13-bukka-kakiage-2 #5 (the house style keeps 'people' for samurai; 諸民 is the commoners at large) - a style point record-format passed on; translation-check found #5 faithful; filed as a row by the round arbiter's batch ruling on q:0359
      research: rendering
- [ ] T06 0359 Yixing section: Zhang Dai's price line says 'a pot ... fetched five or six gold, so that the clay or pewter and its price weighed the same' - pewter arrives unannounced; record-format's EDIT: 'a clay pot or a pewter ewer, just off the maker's hands, fetched five or six "gold"' (Zhang prices 'one pot or one ewer'); filed as a row, not applied, since applying re-owes every check (477 T123) and lane-280 waits
      research: rendering
- [ ] T07 [kind: docs/map] 0359 leftovers from the round arbiter's accept of quote-check round 3 (2026-12-13): King's 1909 needs a quoted place or the year dropped; Takabe p. 161's circle character recorded unverified until a text layer is read; Oishi 2#5's fullwidth comma confirmed against the p. 70 text layer
      research: rendering
- [ ] T08 [kind: local/tooling] the pages tree's 480 S2/C2 commits (d5e60e689a and four before it) never reach staging: make file-staged refuses them on md-size - the pages tree is 6 days behind develop and its S2 appended download entry 338 (Otsukawa's 諸品直段書上帳) to research/to-download.md, which develop rolled into research/to-download/part-NNN.md (477 T202) and which now reads 402,335 bytes: sync the pages tree onto develop, carry entry 338 into the list's last part, and file the five commits so 480 T02 (the implementation check and the reply on #25) can run
      research: rendering
- [ ] T09 [kind: mechanism/tooling] planhold (rust/guard/shared/src/checks/planhold.rs) wrote a stale hold's text into a tree re-dispatched to another task: 477 T468 r507's held plan section (66 lines, +5,612 bytes, 56-t468-to-t470.md to 21,923 bytes, past md-size) was written back into pool tree b2 after every Bash call of 480 T08's builder on 2026-12-13, though r507 was answered moot and b2 freed - its review agent never returned; a hold should die with its tree's release (observed 2026-12-13, method: git status and wc -c across the pool trees)
      research: rendering
- [ ] GM review (make gm-reviewed F=480) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)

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
- [ ] T09 [kind: mechanism/tooling] planhold (rust/guard/shared/src/checks/planhold.rs) wrote a stale hold's text into a tree re-dispatched to another task: 477 T468 r507's held plan section (66 lines, +5,612 bytes, 56-t468-to-t470.md to 21,923 bytes, past md-size) was written back into pool tree b2 after every Bash call of 480 T08's builder on 2026-12-13, though r507 was answered moot and b2 freed - its review agent never returned; a hold should die with its tree's release (observed 2026-12-13, method: git status and wc -c across the pool trees)
      research: rendering
- [ ] T10 [kind: docs/map] apply the two check EDITs owed on 0359 (lane-470's record gate): quote-check (bundle /tmp/l7r-check/q-0359-quote-check, 2 VERBATIM 2 SUPPORTS) - in 'What did a teapot cost after 1868?' replace 'The soil scientist F. H. King (' with 'F. H. King (' (no quoted source gives his profession); source-reader (bundle /tmp/l7r-check/key-oishi-1966-tenpo13-bukka-kakiage-whole, 5 READ) - replace 'and goods sold in silver were not to be surveyed;' with 'and goods sold in silver did not need to be surveyed;' (不及 is an exemption, not a ban); then make record-checked CHECK=quote-check and CHECK=source-reader with those results
      research: rendering
- [ ] GM review (make gm-reviewed F=480) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)

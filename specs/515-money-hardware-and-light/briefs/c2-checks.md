# 515, session C2: the checks on queue b's nine questions

Questions: 0490, 0491, 0501, 0506, 0519, 0520, 0524, 0525, 0528, and their 49 registry entries.

## Round 1 (done, recorded, applied; commit 3c28cbdf7e)

- intro-check: 9 questions - 8 NO-INTRO-NEEDED, 1 INTRO-OK (0524), 0 to fix.
- translation-check: 0490 109 pairs (5 LOOSE); 0491 53 (4 LOOSE); 0501 22 (all FAITHFUL); 0506 44 (4 LOOSE); 0519 72 (1 WRONG); 0520 59 (6 LOOSE, 1 WRONG, 1 CANNOT-TELL); 0525 22 (1 LOOSE, 1 WRONG); 0528 63 (12 LOOSE). Every WRONG corrected.
- record-format, VOCABULARY findings (0 SESSION NOTE, 0 HISTORY): 0490 5, 0491 5, 0501 9, 0506 6, 0519 7, 0520 5, 0524 4, 0525 5, 0528 8.
- source-applicability: 49 keys, 0 NOT-APPLICABLE, 1 APPLICABLE, 48 WITH-LIMITS; a limit was missing in 22 entries and overstated in 1, and 10 tags were wrong.
- quote-check, SUPPORTS/PARTIAL (0 DOES-NOT-SUPPORT): 0490 28/16, 0491 21/8, 0501 6/5, 0506 12/7, 0519 13/7, 0520 18/13, 0524 2/3, 0525 6/5, 0528 31/9.
- Edits: 232 blocks, 0 refused, 1 skipped (quote-check's wording of 0528's wage-1290s; translation-check's stands). The findings with no edit were fixed by hand. `make record`, `CHECK=1`, `make glossary`, `question-sizes` (0 over) and `money-candidates CHECK=1` (0 owed) all passed.

## PAUSED 2026-12-23

The GM is holding research; this session stopped between rounds.

DONE: round 1, above. Then 0490 back under its size cap (c3d63bad63) and develop merged (4ea1da9f7d), after which `make record CHECK=1` builds cleanly. The tree is committed.

HALF DONE: round 2. Its bundles are built and NO agent has been sent. No verdict of round 2 exists.
- Bundles: `/tmp/l7r-check/515b-r2-<n>-<check>` with check `record-format` (all nine), `translation-check` and `quote-check` (all but 0524), and `/tmp/l7r-check/515b-r2-sa` (11 keys). The page images are inside them; 0528's quote-check has the database's records as served.
- Owed list: `/tmp/l7r-check/515b-c2/owed-r2b.log`, written before the merge. It also lists source-reader notes, which have no bundle of their own: 0490 contract-oil-1812 edo-1846 oishi-oil retail-1842 sendai-oil-1784 todaiji-890s wanping-oils; 0501 guard-oil; 0506 oishi-fish-oil pupa-oil sesame-cask water-oil-name; 0519 contract-1812 guard-posts militia-lanterns police-1871 wanping-lanterns; 0520 box-1829 box-1834 honjo-brazier militia-brazier narumi-boatmen-2 sulfur toji-braziers toji-striker toji-wages yoshii-steel; 0525 dazaifu-andon militia-lanterns narumi-boatmen tango-stone; 0528 song-wage. The same question's quote-check bundle holds their images. They are recorded with `make record-checked CHECK=source-reader Q=<n> NOTES="<notes>"`.
- 0435 and 0436 (ruiju-kinsei-fuzokushi-jo) in that list are another feature's.

NEXT ACTION for a fresh session:
1. If the bundles in /tmp are gone, or `make record-checked` calls one stale, run `make record-owed UNANSWERED=1` once and rebuild them (`make check-bundle Q=<n> FOR=<check>`; for the entries, `KEYS="..."`).
2. Send round 2's agents in the foreground in one message, one per question's bundle: quote-check 8, translation-check 8, record-format 9, source-applicability 1, source-reader 7. Four or more of a type need `WAVE_OK: headless page session, no Workflow tool` in the prompt.
3. Record each verdict BEFORE applying its edits: `make record-checked CHECK=<check> BUNDLE=<dir> RESULT="<counts>"`. Then `make apply-edits` on each reply by itself, so that its units settle. Leave out any EDIT that is not wanted: a reply run again puts a rejected edit back in, as happened here (undone, and saved in `/tmp/l7r-check/515b-c2/replay-undone.patch`).
4. `make record CHECK=1`, `make record`, `make glossary`, `make question-sizes` (0490 stands a few bytes under its cap), then commit. A third round on a subject goes to `make arbiter-bundle TRIGGER="round:<check>|q:<n>@3"` first.
5. Add round 2's lines here and finish with the two lines below as the last ones.

FOR THE MERGE: the lists in `qb-handoff.md`, `qb-handoff-2.md` and `qb-handoff-3.md` stand, with their WAITS ON items (`chikkyo-yohitsu-ndl`, `edo-gaol-accounts-ndl`, and feature 507's re-papering question). develop as merged in 4ea1da9f7d may hold some of those entries already: check each before acting. C2 changed two shared glossary terms, `Kamakura period` and `white oil`, and added `yoseba`, which cites no source.

STILL OWED: round 2 of the checks, above; archive searches KEY=515c-1 (0490, 0501, 0506, 0528), 515c-2 (0491, 0528), 515d-1 (0519, 0525), 515d-2 (0520), on launch.md's HOLD, every SILENT staying PROVISIONAL until they run; `make page-check` for the new glossary terms 37940 to 38220.

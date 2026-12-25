# 521 queue C: check session C3

Load this file when: you merge or go on with queue C (diagram#64 and #65), after `qc-handoff.md` and `qc-handoff-2.md`.

## Round 1, 2026-12-24 (0577, 0578, 0581, 0582, 0583, 0584)

- intro-check, six questions: NO-INTRO-NEEDED 6.
- quote-check, 154 notes: no DOES-NOT-SUPPORT; 43 PARTIAL, all given a passage, a gloss or a narrower sentence. Characters restored as printed: Sakai's full-size kana, Kumazawa's old forms, Okura's repeat marks, the cow sign of `qingdai-niuzu-1987`.
- translation-check, 257 pairs: 230 FAITHFUL, 18 LOOSE, 1 WRONG, 8 CANNOT-TELL (an original shorter than its English), all mended. Not applied: "cows" to "oxen" in the Kong estate's list of 1651, because the page prints a sign built of two parts that reads as cow.
- source-reader: 0578 (5 notes), 0581 (3), 0583 (3), 0584 (2): every quotation READ; two wordings CONTRADICTED and mended: Kogure lies northwest of Edo, and the 1822 deed of 0581 is a subcontract under a headman.
- record-format, 116 words ruled on: 34 VOCABULARY, mended; seven glossary terms added, two terms given a second sense (`Seki`, `seed`).
- source-applicability, 42 write-ups: 18 lacked a limit, 2 overstated, 1 inaccurate, 5 had a wrong tag; all mended. None NOT-APPLICABLE.
- Corrected by the checks: the dealers' 29 or 30 monme for sardines in 1743 is for half a year (0577); a tan's 6.4 to of rice is the year's work without the tax (0577); a festival ox of 1811 is set against both Edo wages now, not Kyoto's (0582); ox prices jumped with the debasement of 1736 (0582).
- round-arbiter: round:source-reader|q:0577@4, ruled continue: one last reading of six notes after these fixes, then closed.
- Entry `osaka-shi-shi-1-ndl` edited here, as `qc-handoff.md` words it: no tree holds a change of its own to it, only merge commits.

## Round 2, 2026-12-24 (what round 1's fixes had moved)

- source-reader, 0577 (17 notes, the last reading round 1's arbiter allowed): 15 READ, 2 CONTRADICTED and mended: the sardine dealers of 1743 blamed new dealers in Kii, Izumi, Harima and Hyogo, not dealers nearer the shore; the return of 1720 has the night soil and ash brought from Edo. 0582 (12): all READ, 7 worded closer. 0583 (1) and 0584 (6): READ.
- quote-check, 0577, 0582 and 0584: no DOES-NOT-SUPPORT; 5 PARTIAL and 2 assertions without a footnote, all given a passage.
- translation-check, 281 pairs: 277 FAITHFUL, 3 LOOSE, mended, 1 WRONG, not applied: "cow" in the Kong estate's list again. The original's built sign was dropped from the bundle as if it were a tag; it is escaped now.
- record-format, 137 words ruled on: 1 VOCABULARY, mended.
- source-applicability, 24 write-ups: all APPLICABLE-WITH-LIMITS; 7 lacked a limit, 1 was inaccurate (the author of `suda-2021-shimogoe` is Suda Koki), 3 had a wording to mend; all mended.
- Added by the session, each on a page image or in the archived text: frame 35 of `daming-huidian-ndl-2545554` (1,000 copper cash at 80 strings, so its strings are of paper money), the Koriyama order of 1724 behind the Omi returns, and `kotobank-fudo-chushinan` for the date of the Suo survey.
- Recorded wider than read: the source-reader bundles of 0578, 0581 and 0584 in round 1, and of 0577 and 0582 in round 2, were recorded for all their notes; the readers read the owed ones, and earlier sessions had read the rest.

## Last pass, 2026-12-25 (what round 2's fixes had added, as the round arbiter narrowed it)

- round-arbiter: ask:521c-c3-r2-own-edits, ruled continue: one last read of the quotations no check had seen, every other unit accepted. The rounds past the cap (translation-check and source-reader of 0577, 0582, 0584) were then ruled continue as one batch, which `make arbiter-ruled` took.
- source-reader: 6 claims READ in 0577, 0582 and 0584. The survey of Suo is tied to its volumes now by the National Diet Library's catalog heading, quoted in both pages.
- translation-check, 12 pairs: 11 FAITHFUL, 1 LOOSE, mended: "cow" for the web text's broken sign stands, and the note of `qingdai-niuzu-2` says it is a reading.
- **0585 is new**: 0577 came out 18 bytes over the 20,000-byte cap, so its China section moved whole to `0585-what-did-fertilizer-for-a-mu-of-rice-or-cotton-cost-in-china`, a moved link left behind. intro-check: NO-INTRO-NEEDED; quote-check, 9 notes: 3 SUPPORTS, 4 PARTIAL, 3 assertions unfootnoted, all mended; record-format: 1 VOCABULARY, mended. Its source-reader and translation-check are recorded with a REASON: its notes were read under 0577, the one on the year 1639 under 0025.
- Accepted under the arbiter's ruling, their last wording read by no check: quote-check and record-format of 0577, 0578, 0582, 0583 and 0584, and ten source write-ups. 0585's own mended words are recorded with a REASON too.
- Built after the last edit: `make record CHECK=1` clean, 0 questions over the cap, 0 money amounts undecided.

FOR THE MERGE: (1) qc-handoff.md's two entry items, osaka-shi-shi-1-ndl and nerima-rekishihen-noka-keiei, are done in this tree. (2) Question 0585 is new, and specs/413's backfill.md has its two lines. (3) Glossary: Seki and seed have a second sense, seven terms are new (40360 to 40420). (4) WAITS ON fuse-choshi-ndl-1213801, only in pages5: Kawachi 1754, cotton seed 2.5 kan a tan, for 0578 (https://dl.ndl.go.jp/pid/1213801/1/52). FOR A CORRECTION TASK: 0174: the farmers' petition of 1789-90 gives sums (Kumazawa, pp. 61 and 68), and no price was ever ordered; 0369 says no price for a farm ox was found in China and gives Osaka's 250 monme undated, 0582 has both; 0260: a horse by the day was 32 monme in 1843 (shichu-gosankei-237-ndl, 2588429/17); 0372: an ox stood five or six years in Settsu, 1792, and 0582 has who hired out oxen; 0101 and 0174 should point to 0581 for Edo and 0584 for Kyoto, Osaka and the castle towns; the public link of abele-2018-kawata opens an item page without the passage, which was read in the GM's copy (footnote 225, p. 132); the archived copy of kotobank-fudo-chushinan is an Internet Archive outage notice, and the site answers the archiver with an empty page, though a live fetch reads it. A lead not followed: Qimin yaoshu, chapter 2, seed rice at 3 sheng a mu. Tooling: rust/guard/shared/check_rounds loses proposed edits when several replies return together; make check-bundle strips an original's own angle brackets as a tag unless they are escaped (0283 and 0292's notes hold some).
STILL OWED: no archive search (the handoffs' KEY=521c searches all ran 2026-12-24); make page-check for the seven new glossary terms (meisaicho, Nomi-gun taue-tsuke tsuchikai hakari, milk vetch, Kuroda house, Sengoku Mikawa no kami, cleaning money, jobber) and the changed Seki and seed; a true archived copy of kotobank-fudo-chushinan; make record-owed lists nothing of the seven questions or their sources (its 7 left are 0483, 0485, 0519, 0537 and 0579, other queues'); no arbiter ruling was refused.

Queue C's first half filed from pages2, 2026-12-25 (T03): the merge of 5f280b6fbc onto staging's base, the glossary assembled anew. The frames its notes cite are kept as full images in `l7r-handoffs/kept/sources/<key>/`. The WAITS ON is free now: `fuse-choshi-ndl-1213801` is on staging (T09 writes Kawachi 1754 into 0578). IMPLEMENTATION-CHECK LINE for T13, not in the handoffs: 0585: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'fertili[sz]er (price|cost)|bean cake' l7r pool.
Closed out in pages2, 2026-12-25: staging merged again; make page-check run for the glossary terms; the corrections above are F521.T14 now; kotobank-fudo-chushinan was asked of the archive once more and still comes back as an outage notice, so its true copy is the one thing owed.

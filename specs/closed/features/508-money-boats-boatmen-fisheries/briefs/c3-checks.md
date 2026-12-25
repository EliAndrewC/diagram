# Checks of queue c (0411, 0412, 0413, 0414, 0420, 0429 and their 27 registry write-ups), session C3, 2026-12-22
- quote-check: round 1, 143 notes on six questions, the scans read on their page images: 2 DIFFER from the page, 1 claim in part unsupported (Kamo's rises, 0420), 43 PARTIAL; round 2, 153 notes: 0 DOES-NOT-SUPPORT, 12 PARTIAL, one word misread (0420, 豪富).
- translation-check: round 1, 271 pairs on five questions: 16 LOOSE, 1 WRONG (0413, a fee); round 2, 332 pairs: 5 LOOSE. 0429's sources are in English.
- source-reader: round 1, thirteen sources: 1 CONTRADICTED (0411, Guangdong's net is not the largest), 2 NOT-FOUND (a word each); round 2, sixteen sources, 67 notes: 2 CONTRADICTED in part (0411, the basket; 0414, "copper").
- source-applicability: round 1, 27 keys, all APPLICABLE-WITH-LIMITS, 18 missing a limit, 4 kind tags wrong; round 2, the one new key `l7r-food-purity`, APPLICABLE.
- record-format: round 1, six questions, words flagged and VOCABULARY findings: 0411 27 and 5, 0412 32 and 6, 0413 11 and 8, 0414 18 and 4, 0420 6 and 5, 0429 61 and 9; round 2: 28 and 3, 25 and 1, 12 and 2, 15 and 0, 10 and 3, 54 and 2. No SESSION NOTE and no HISTORY in either round.
- intro-check: round 1, six questions, 4 INTRO-OK and 2 INTRO-FIX (0411, 0429, both applied); round 2, 0411, 0414 and 0429, INTRO-OK.
- Every finding of both rounds is applied, by the checkers' own edits or by hand. `make record`, `make record CHECK=1`, `make glossary`, `make question-sizes` (none of the six over its cap) and `make money-candidates CHECK=1` pass.
- round-arbiter: two rulings (508 `arbiter.jsonl` in the coordinator tree). `ask:508c-third-round`, continue: one narrowed third round of quote-check (0413 lees-use) and translation-check (twelve passages on nine notes), the rest accepted as they stand, record-format among them. It went in as an `arbiter-ask` because the dispatch counter held no rounds of these checks and refused `round:<check>|q:<n>@3`. The batch on source-reader for 0413 and 0414, accept.
- The narrowed round: quote-check, 1 note, PARTIAL for the words "pressed for oil", a third passage of the same paper added, its translation the check's own; translation-check, the twelve passages named FAITHFUL (and seven more, judged by a miscount). Source-reader also read 0411's guangdong-deep-net and 0414's l7r-food-purity, both READ, and narrowed one sentence of 0411 to sea nets. Source-applicability, second round on seven write-ups: 3 missing a limit, applied.
- Accepted on the arbiter's word and recorded by REASON=, not by a reading: quote-check on 0411 great-net-silent (narrowed in the source-reader's own words: the ruling's rule covers it, its list does not name it); translation-check on 0411 guangdong-deep-net, hai-basket, kujukuri-1798; 0412 koga-shed, tsuro-late; 0413 ezo-ishikari, kelp-1761, kujukuri-1807; 0414 kujukuri-1851-price, kujukuri-1865-price, noto-mackerel; 0420 kumo-first-bonito; record-format on 0411 to 0414 and 0420; source-reader on 0413 lees-use and on 0414 tokuyama-1861's paper rate.
- Leads, for a later session: Noto's 21 monme of 1755 (0414) may be Kaga's silver notes and not coin, unconfirmed; Tokuyama's price lists of 1819 and 1833 are in NDL 950887, p. 145, its currency on pp. 146 and 265; an encyclopedia page says Sendai's square coin was iron, and 0414 leaves its metal unnamed.

FOR T08: none.
FOR T09 (0301): its sentence that no recorded price of fish in a Japanese city was found is no longer true. 0420 and 0414 now hold, or their sources hold:
- Yamagata 1841-42 (NDL 969719, frames 45-46), high prices and their ceilings, in monme: sardine 0.07 and 0.06, large carp 10.5 and 8, first bream 25 and 15, salmon 20 and 15, bonito 9 and 6.
- Edo, the 12th month of 1864 (NDL 2578229, frame 34): a salted salmon 1 bu 2 shu or 1 bu, a slice 32 mon, young yellowtail 380 mon if the count is one, with rice at 4.5 go for 100 mon.
- Edo 1864, live bream (NDL 2587569, frame 151): the town's price 7 to 55 monme, the regular price 2.45 to 5.85.
- Edo 1781-89, bonito (NDL 2545197, frame 7): 2 ryo 2 bu for the first, 200 mon in autumn, a recollection of 1846.
- Edo, dried bonito, 1842 and 1848 (NDL 2548856, frame 163; 2548857, frame 300): 10 kan at 280 to 200 monme, then 265 to 200.
- Kyoto before 1866 (NDL 2540601, frame 13): salted bream 3 monme, carp 13.5; the later rises 2, 1.5 and 1.5 tenths.
- Sakai 1842, a port beside Osaka, as under FOR THE MERGE.
FOR A CORRECTION TASK: none.

FOR THE MERGE: (the handoff's, `qc-handoff.md` lines 89-91 and `qc-handoff-2.md` lines 65-70 and 145-148, where the passages stand in full, and this session's)
- Links once queue A lands: 0399 and 0401 are not in this tree. 0401 can name 0411 for the hatte outfit (600 to 700 ryo), the seine boats' timber (1807), the hemp (1808-65) and the Izu net shares (1862, 1866), and 0412 for the whalers' hemp (1856) and 222 oars. 0411 and 0412 can name 0425 and link 0399 and 0401.
- `uchiura-gyomin-shiryo-1884975` was reserved here; queue A cites the same volume. Keep one entry.
- Sakai 1842, `sakai-nesage-1842-ndl` (queue A): `qc-handoff-2.md` line 66 has ready words for 0420, "And before the great rise?"; the verdicts of 0420 and 0414 and the note city-fish-silent change with it.
- Izu's live bream, `izu-gyomin-ndl-1461544` (queue A): the handoff's next line has ready words for 0414, "What did fish cost where it was landed?".
- Howell, `howell-1995-capitalism-from-within` (pages3): the handoff has ready words for 0411 on Ezo's leases, a loan and a debt.
- `shen-bang-wanshu-zaji` (pages6): search its text for the fish a Beijing county bought in the 1590s.
- `daqing-huidian-zeli-047` (queue B's checks file): yearly dues on Chinese fishing boats, Zhejiang 0.2 to 4.88 taels, a lead for 0411's China part.
- The glossary terms `fathom` (31200) and `scull` (31120) are in pages8; 0411 says "ken" and "long oars" and needs neither.
- The generated `glossary.json` and `glossary-variants.txt` will conflict: take either side, then `make glossary` and `make record`.

At the landing, 2026-12-23:
- Three day counts that divided a price in one silver by a wage in another (the fault of T10) are reckoned by the pure silver in the coin: 0412, Tosa's whale of 1693-1712, some 5,400 days and not 3,400, its two sums unmarked because their years cross the recoinages; 0413, Uwajima's bale of 1732, about 20 and not 12; 0414, Aburakawa's salmon of 1726, over four fifths of a day and not under half. The day counts of 0411 and 0420 were looked through and hold none.
- quote-check on the three arithmetic notes: 3 SUPPORTS, one comment corrected. record-format on the three pages' changed passages and prepass words: no finding.
- A fault of the landing's own: those three quote-check readings were first entered for all 81 notes of the three pages. The other 78 were not read. 58 have their earlier result back; for 20 the earlier result was not kept, and their record says that they were not read again.
- None of the additions under FOR THE MERGE is written in yet.

STILL OWED: the provisional archive searches 508c-1, 508c-2, 508c-3 and 508c-4 (the HOLD in `launch.md` was still on, so none ran and every SILENT that rests on them stays PROVISIONAL); `make page-check` for the new glossary terms (31720 to 31950, 33200 to 33220, and Taiji's second sense in 13020); the review-ledger rows for these passes, written at the merge (`make ledger-owed`); the twenty units left to the arbiter's accept, named above, if a reading is wanted. No ruled round is still refused in this tree.

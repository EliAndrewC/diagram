# 514 queue C - what the checks said (session C3), 2026-12-23
Rounds: 1 (commit 47022ecb86), 2 (752517b361), and one last narrow round the round arbiter allowed (ask:514c-third-round, round:quote-check|q:0486@4 accept). No DOES-NOT-SUPPORT and no invented passage in any round.
intro-check, all seven: 6 INTRO-OK, 1 INTRO-FIX; applied.
record-format 0476: 6 then 3 VOCABULARY; applied.
record-format 0477: 3 then 5 VOCABULARY; applied, but for the bannerman, where translation-check's wording (a transport soldier) was taken.
record-format 0483: 1 then 1 VOCABULARY; applied.
record-format 0485: 7 then 0 VOCABULARY; applied.
record-format 0486: 8 then 0 VOCABULARY; applied.
record-format 0487: 1 then 1 VOCABULARY; applied.
record-format 0489: 5 then 7 VOCABULARY; applied.
translation-check 0476: 62 pairs, 2 LOOSE; then 72, 1 LOOSE; applied.
translation-check 0477: 34 pairs, 3 LOOSE, 1 CANNOT-TELL; then 46, 1 LOOSE; the last 7 FAITHFUL.
translation-check 0483: 14 pairs, 2 LOOSE; then 18 FAITHFUL.
translation-check 0485: 26 pairs, 5 LOOSE; then 28 FAITHFUL; the last 4 FAITHFUL.
translation-check 0486: 68 pairs, 9 LOOSE; then 74 FAITHFUL; the last 14 FAITHFUL.
translation-check 0487: 5 pairs, 1 LOOSE; then 9 FAITHFUL. 0489 has no translated pair.
quote-check 0476: 10 SUPPORTS, 10 PARTIAL; then 22 and 1; mended. Two notes of chikkyo-yohitsu differ by one particle nobody could settle.
quote-check 0477: 11 SUPPORTS, 8 PARTIAL; then 18 and 2; the last four notes SUPPORT.
quote-check 0483: 4 SUPPORTS, 3 PARTIAL; then 6 and 1; mended.
quote-check 0485: 12 SUPPORTS, 6 PARTIAL; then 17 and 2; the last six notes 3 SUPPORT, 2 PARTIAL, 1 grounds; mended.
quote-check 0486: 27 SUPPORTS, 9 PARTIAL; then 30 and 7; mended; the arbiter closed it with no third read.
quote-check 0487: 3 SUPPORTS, 3 PARTIAL; then 6 and 0.
quote-check 0489: 7 SUPPORTS, 9 PARTIAL; then 16 and 0.
source-applicability: 46 entries in round 1, 23 again in round 2, 3 in the last; 1 APPLICABLE, the rest APPLICABLE-WITH-LIMITS, none NOT-APPLICABLE; missing limits, wrong tags and wrong volume numbers mended. The one finding of substance: the Kyoto accounts of 1768 are a noble household's (籌宮), kept among the palace's papers, not the palace's own; 0485, two glossary terms and the entry now say so.
source-reader: round 1 read 122 claims, 3 CONTRADICTED and 3 NOT-FOUND, all mended; round 2 read 36, 36 READ. The units whose bundles carry 0394's or 0402's closed notes were answered on the quote-check's own reading of each page image, as the arbiter ruled.
Mended by hand from what the checks named and this session read on the images: Edo's used-clothes count dated 1723 by its own heading (0477, 0486); Suo's dyeing sums read as paper silver, said as this project's reading (0485); Sakai's wage of 212 mon beside its own prices (0485, 0486).
FOR THE MERGE:
- feature 507's queue C: its S74 has only the "twenty big cash" of Pinhua baojian 51; the story has 40 big cash PAID and 20 more OFFERED (0477). The keys pinhua-baojian-51 and yoshida-shoin-zenshu-10-ndl are defined here. sakai-nesage-1842-ndl has frames 28, 47, 48 and 87 here.
- 0485 gives washing and steaming a length (75 and 40 mon) and the sewing of a plain robe (130, 110, 80 mon) as parts of a sum, for 507's question on the plain kimono.
- suo-fudoki-ndl-2560846 (feature 510's entry, edited in other trees): add to its citation line `; https://dl.ndl.go.jp/pid/2560846/1/98` and to its Used for `, and what dyeing a length of cotton was reckoned at`.
- glossary, standing files changed here: `hem` (a garment's sense set before the paddy's), `yayi` (variants "yamen runner", "yamen runners"), `araihari` and `hiki` (rewritten). No other page tree was changing hem, yayi or araihari on 2026-12-23. glossary.json is assembled: take either side and run `make glossary`.
- ishiyama-hirosaki-cotton (a standing entry): three wordings of its limits changed here by the checks' own EDITs.
- WAITS ON: feature 507's queue C, diagram#38 Q3 (the plain kimono sewn from a length; a laundress's charge); its leads S32, S33, S34 and S68. T06 writes it in by file.
- Two arbiters ruled differently on round 3 of quote-check and translation-check for 0477, 0485 and 0486: `continue` in 514's arbiter.jsonl, `accept` in 512's. Both leave the units closed now; the coordinator settles which stands.
- The arbiter asked a tooling fix (round:quote-check|q:0486@4): `hold` in rust/guard/shared/check_rounds/src/checks/fixloop.rs should trip once for a unit and round and list every flagged footnote, one ruling clearing them all. Not made here: it is code, outside this brief.
FOR A CORRECTION TASK:
- 0394: "to save his dying wife is offered" becomes "to save one of his wives, who is dying, is offered" (Jin Ping Mei cihua, part 07, 「不想簉室一疾不救」); the arbiter's ruling on round:source-reader|q:0394@4 leaves that one edit.
- 0394 dates that novel "printed around 1600"; 0476, 0483 and 0487 have it in the early 1600s or about 1600. One date for all.
- 0417: the steward sends the girl's family 50 taels more, chapter 38, 「封了韓夥計女兒五十兩銀子禮錢」, left out beside the 20.
- 0261, "What did a used kimono, or the sewing of one, cost? No price was found for either", and its opening: 0486 has used robes (Sakai 1842), 0476 has sewing charges and a silk kosode's sewing (1659).
- 0261, "What did a new plain kimono cost? No Japanese price was found": 0486 has 20.5 monme for a new padded cotton robe, sewing included (Edo 1843), and 11.75 for a hospital robe dyed and sewn (Edo 1842), the cloth not said to be in it.
- 0275, "In Japan, no wage was found" (a tailor) and "No tailor's piece rate was found": 0476 has Edo's garment-sewer at 3 monme a day (1842) and charges by the garment; the Shanghai tailors' day pay is in 0483.
- 0315, "No recorded price for a used garment was found" (0486 has them) and, of washing, "No price ... was found" (0485 has them); its line that no source names a trade that mended a household's clothes still holds for Japan, and 0477 has China's mending women.
- 0427, washing "Silent": 0485 has the charges, and still no washerwoman's pay.
- 0428: "Edo lodging of the goddess Benten" should be a traveling lodge.
- 0378 and 0424: "fixed stalls at Yokkaichi" should be tokomise stalls, with the clause 是ハ官許故御成ニモ休業ノミニテ小屋ヲ除カズ; 0378 also leaves out the rent sentence 庇下ニアル者ハ.
- 0377, 0378, 0379 and 0424 date their source 1837-1853 more firmly than its registry entry does.
- 0437: the survey year comment says three reference works; the page shows six.
- 0374: the menuki is also unpriced.
Rows filed, not owed as checks (the arbiter's ruling):
- 0477: "a Chinese novel printed in 1849" and "of the 1600s" have no note for the dates; the Sakai crest's cut (frame 48) is cursive and unquoted.
- 0485: no passage shows a robe unpicked in Japan; the hospital's officials' refusal (NDL 2571959, frame 88) is in words nobody could read surely enough to quote.
- 0486: the month in ryotame-kakitome's frame 153 may be the second or the third; the year 1842 of shichu-torishimari-248-ndl stands only in its entry.
- koreascience-yingchuang-yicao: the author of Yingchuang yicao is disputed (Chinese Wikipedia, 螢窗異草, read by a check through a summary only); a thesis at irtest.lib.nccu.edu.tw/ir/handle/140.119/87064 would be the source to read, and its host did not answer.
STILL OWED: the archive's meaning searches KEY=514c-1, 514c-2, 514c-3 and 514c-4 (the hold is ON; every SILENT on these pages is provisional, and four absence notes say so); `make page-check` for the glossary terms added or changed; no check on this queue's seven questions or their entries (24 units closed on the arbiter's ruling, not on a read). Refused in this tree: a source-reader read of jin-ping-mei-cihua, its bundle carrying 0394's closed notes, so 0417's two notes and 0487's two are unread since their last answer; and the third quote-check of 0486, closed by the arbiter's accept. source-reader on ruiju-kinsei-fuzokushi-jo in 0435 and 0436 is another queue's.

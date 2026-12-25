# 521 queue A: handoff

Load this file when: you are a session of queue A (diagram#62).

## Session P1, search: DONE 2026-12-23

The brief `briefs/p1-search.md` is finished (paused part way, then taken up again the same evening). **Next: `s1-write.md`.**

- Q1 to Q4 are saved in `passes/a-brokers-1-diviners.md` to `-4-brokers.md`; the searches, leads, ranked sources, traps and one correction task are in `passes/a-brokers-5-searches-and-leads.md`. Each question had one round of the pass; P1 read its weightiest passages on the page.
- **Owed**: the four archive searches, KEY=521a-1 to 521a-4 (HOLD: ON when last read). Every SILENT in the passes is PROVISIONAL until they run.
- Pages saved under `/tmp/l7r-pass/` may be gone; every figure has its URL, or its pid and frame, in the pass files.

## Session S1, write: DONE 2026-12-23 (the continuation S1b takes what the key cap left)

**Sections** (all new): SECTION=0550/what-did-a-diviner-or-a-geomancer-charge; SECTION=0551/what-did-a-marriage-go-between-get; SECTION=0552/what-did-a-broker-take-for-placing-a-servant.

**Verdicts** (every SILENT stands after its archive search):

- Q1, `0550`: a street reading, Japan: ATTESTED, Edo 1854, 36 or about 100 mon, hearsay in a police report. A noted diviner: held by 0394. A day for a building: ATTESTED ONLY FOR one shrine household, Kyoto 1835, 3 monme, a gift. A day for a wedding, or a move: SILENT. China, a reading: ATTESTED, 8 to 50 cash, 1876, town not named; Wuzhou about 1901, 12 to 100 cash for the lower grade and up to 30 dollars for a skillful one. China, a chosen day: SILENT on a sum ("according to agreement").
- Q2, `0550`: China, a grave: ATTESTED as a stated rate, printed 1885 (Canton by inference: the dialogue, by a Chinese scholar, names no place), 8 to 10 dollars or more a VISIT for a first-class professor, with 3 to 4 percent of the plot's price; Huizhou, Ming and Qing, 2 to 200 taels, the unit of service not said; Fuzhou held by 0388. China, a house: SILENT (S1b: a novel's 5 taels for an existing house with the graves). Japan, a house or a grave: SILENT (S1b: a duck, 1828).
- Q3, `0551`: Japan, a share: ATTESTED as custom, Myodo county, a tenth; who paid not said. A merchant's and a rich farmer's sums: held by 0391. A bannerman's: ATTESTED ONLY FOR one match, 1852, dried bonito, beside a dowry of 30 ryo. A lord's, and before 1603: SILENT. China, a share of the BRIDE-PRICE: ATTESTED, over 10 percent, cases mostly of 1781-1791, remarriages and sales for the most part, two of them with no matchmaker's money; a first marriage: ATTESTED ONLY FOR Shanghai 1897, 16 dollars; the rich: a novel. A share of the DOWRY in China: SILENT.
- Q4, `0552`: from the servant: ATTESTED, Edo about 1842, 200 then 300 mon a ryo for placing (about 3 then 4.4 percent of the year's wage), 250 for women; the seal fee, women's, 6 monme a ryo (a tenth). From the master: ATTESTED ONLY FOR a petition at Morioka, 1680, allowed 1682, 200 mon, and what 0382 holds. A tenth of a first year's wage: a tale, Fushimi 1692. A day laborer, and before 1603: SILENT. China: ATTESTED ONLY FOR a wet nurse, Suzhou 1896, a dollar from each side.

**The grid, what is empty**: Q1: nothing before 1800 in Japan outside fiction (S1b's 1797), nothing for Osaka, Kyoto or the country; Q2: no account entry anywhere, nothing for Japan; Q3: no sum paid before 1800, no town order; Q4: Osaka's of 1771 waits (below), nothing for brewery hands or weavers with a sum, Kyoto city as 0382.

**Search hits sorted.** Held: Q1 0394; Q2 0388; Q3 0391, 0392, 0417 (no sum of its own); Q4 0126, 0364, 0382, 0383, 0384, 0407. False: Q1 0233, 0307, 0390, 0393, 0417, 0428 (pointers, or diviners with no price); Q2 0008, 0035, 0041, 0048, 0050, 0071, 0072, 0078, 0215, 0224, 0227, 0235, 0236, 0245 (siting, no price); Q3 0352, 0404, 0407, 0415, 0479 (other go-betweens); Q4 0115, 0380 (no fee).

**The canon beside the history** (gm-assistant's ledger, read 2026-12-23, in sen; the unskilled day 12-13):

- `diviner-street` 1-3 and E0443 1-5: the history's reading in Edo, an eighth of a day to a little over one, is about 1.5 to 14 by the day; China's 0.02 to a quarter of a day falls at or under the low end. Agrees at the low end; about 100 mon runs above it by the Mitsui wage alone.
- `diviner-noted` 16-100 and E0444, a chosen day, 20-100: Kyoto's 3.2 days is about 40, inside both.
- `grave-plot-temple` 160-940: no geomancer's fee is logged. The 1885 rate for a visit, 1.3 to 3.3 months of wages, is dearer than most such plots; a first-class man's.
- `wedding-go-between` 160-5,750 and E0445, 5-15 percent: Myodo's tenth stands in the middle. `dowry-bannerman` 7,900-25,000: the one bannerman match shows bonito, no tenth.
- The ledger's 12.5 percent and E0446, 5-15 percent of the first year's wage: placing alone was 3 to 4.4 percent in Edo, UNDER the estimate; placing with surety is 13 to 17 (an eighth or a tenth, and the placing fee) if both were charged, which no source here says of one servant.

No contradiction of the canon for the GM.

**IMPLEMENTATION-CHECK LINES:**

- 0550: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'diviner|fortune.?teller|auspicious day|geomanc|feng.?shui fee' l7r pool (hits: the glossary's geomancy term and pop-up prose on where graves stood; no price)
- 0551: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'go-between|matchmaker|nakodo' l7r pool (hits: the glossary's middle banishment; no price)
- 0552: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'placement fee|employment broker|hitoyado' l7r pool (hits: the glossary's hitoyado and a pop-up's source list; no price)

**Archive searches: all four DONE 2026-12-24** (HOLD: OFF), KEY=521a-1 (436 s), 521a-2 (292 s), 521a-3 (423 s), 521a-4 (449 s), each to its end, exit 0. S1 read them through a filter for the service beside a sum, not line by line. New: 521a-1, a customs report on Wuzhou (written into 0550); 521a-3, a novel's fee for placing a wet nurse (FOR THE MERGE). 521a-2 and 521a-4 added nothing. Every SILENT above is settled.

**Scans a check must see** (archive path; the frame is the last number of the address): `kamosha-kiroku-67-ndl` pid 2540587, frame 4 = ed/ed427a0cca9d, frame 3 (the year) = 80/80fbc320ae62; `shichu-torishimari-kakitome-105-ndl` 2572340/59 = 6b/6b5536d8c2d7; `shichu-torishimari-ruishu-26-ndl` 2572052/77 = 76/7627677b2cf5, /78 = 68/68661c431c13; `seken-munesanyo-ndl` 2534240/60 = a6/a631cde1d2a2; `zenkoku-minji-kanrei-ruishu` 786945/76 = e8/e81b24744bb3; `shichu-torishimari-ruishu-hitoyado-3-ndl` 2588419/70 = ee/ee16f76d688b, /72 = 88/8820024fbcb1. No text layer: `make quote-verbatim` will leave all nine NOT-CHECKED.

**New keys** (ten, the cap): named in the continuation brief. Entries extended with new frames: `zenkoku-minji-kanrei-ruishu`, `shichu-torishimari-ruishu-hitoyado-3-ndl` (no other tree held either).

**Leads not followed**: `passes/a-brokers-5-searches-and-leads.md`, "Leads not followed".

FOR THE MERGE:

- `41900-osaka-shi-shi-3-ndl.html` and `44530-nakada-1925-bungaku-shiho.html`: `pages7` prints a line for each, but only a merge of develop: it has no commit of its own on them, nothing uncommitted, and its copies equal staging's. By shared.md's rule S1 did not edit them; the coordinating session may say they are free. Osaka's entry wants the frames of pid 1218175 (418, 691, 692), Nakada's frame 84. The passages: `passes/a-brokers-4-brokers.md`, "Osaka", 1, and `a-brokers-3-go-betweens.md`, 2, each read again by S1 on the image and standing as written.
- `39590-sakai-nesage-1842-ndl.html` (`pages9` edits it): add https://dl.ndl.go.jp/pid/2588495/1/85, for 「奉公人口入料 男女壱人 弐匁 同壱匁六分」, read by S1 on the image; then a bullet in 0552: a servant's placing fee at Sakai in 1842, 2 monme a head, man or woman, cut to 1.6; who paid is not said.
- `xingshi-yinyuan-zhuan` (`pages4` has a commit on its entry): add https://zh.wikisource.org/wiki/醒世姻緣傳/049 (archived, b1/b1da2b50fe8c), for a bullet in 0552's China part: in a novel of the 1600s a rich widow hires a wet nurse at 3.6 taels a year with three seasons' clothes, pays a quarter, 0.9 tael, in advance, and gives the woman who brought the nurse 300 cash: 「我每年給你三兩六錢銀子，三季衣服」 and 「先支了一季九錢銀子，賞了小魏三百媒錢」. From the MISTRESS, a gift; at a thousand cash to the tael, this project's round rate, about a twelfth of the year. S1 read it in the archive's copy.

WAITS ON: `rulin-waishi` (`pages9`): chapter 44, several hundred taels to a geomancer after a reburial, a satire (pass 2, F). `gray-1878-china-1` (`pages11`): Canton builders' day, a quarter dollar and meals (pass 2, A).

FOR A CORRECTION TASK: `research/questions/0407-was-a-servant-in-china-hired-through-a-broker.html` says no broker's fee was found for China before 1912 and that brokers stood in Shanghai by 1906. Shenbao of 1896/09/08 (now cited in 0552: Suzhou, a dollar from each side) and of 1886/03/25 (Shanghai, 500 cash from each side) give fees, and are earlier.

**Checks run by S1**: `source-reader` on ten new sources' notes, 2026-12-24, every unit recorded: all READ but one (Henry's rate is not placed at Canton in the text), its edits and the others' applied. `make record`, `make glossary`, `make question-sizes`, `make money-candidates CHECK=1` clean.

**Checks owed to the check session**: `source-reader` on 0551's notes to `zenkoku-minji-kanrei-ruishu`, `nishizawa-2017-hatamoto-konin` and `jin-ping-mei-cihua`, and 0552's to `shichu-torishimari-ruishu-hitoyado-3-ndl` and `yoshida-2010-hitoyado`. A `KEY=` bundle of a standing source also names the notes of other questions, whose rounds are past their caps (0383) or closed by the arbiter (0391), so the dispatch is refused: ask by `Q=0551` and `Q=0552`, with `IMAGES="<key>=<file>"`. S1 read each on its page. Nishizawa's site refuses the fetch (406): its text is in the archive's partial copy. And quote-check, record-format, intro-check, translation-check, and source-applicability on the ten new entries and the two extended ones.

**For a `Q=` bundle, take develop first**: it is refused while `research/assets/glossary-variants.txt` is behind develop, and develop moves several times an hour. Merge, commit, and build at once.

## Session S1b, write: DONE 2026-12-24

**Sections changed**: SECTION=0550/what-did-a-diviner-or-a-geomancer-charge; SECTION=0551/what-did-a-marriage-go-between-get; SECTION=0552/what-did-a-broker-take-for-placing-a-servant.

**Verdicts S1b adds or changes** (S1's stand for the rest):

- Q1, `0550`: a reading before 1800, Japan: ATTESTED ONLY FOR a comic book, Edo 1797, 12 mon a palm (an eighth of a Kyoto laborer's day). A funeral's days and rites, China: a story of about 1600, 5 taels and cloth, never a day alone. A day for a wedding or a move, Japan, and a chosen day by itself, China: SILENT still.
- Q2, `0550`: a house, China: ATTESTED ONLY FOR an existing house read together with the family graves, in a novel set at Panyu in 1726, 5 taels (about 70 days of a Lower Yangzi builder). A house, Japan: ATTESTED ONLY FOR a gift in kind to an amateur, one mallard, Edo 1828; in money SILENT. A NEW house in either country, and a grave in Japan: SILENT. A grave, north China: ATTESTED ONLY FOR one late Qing account at second hand, about ten strings of cash and clothes.
- Q3, `0551`: the tenth among townsmen: ATTESTED as one legal historian's judgment with stories (10 ryo of a little over 100, 1825); no payment on record. Who paid: ATTESTED ONLY FOR a tale of Kyoto, 1689, the groom's side. China: Taoyuan 1789, a widow, 3,000 of 48,000 cash, out of the bride-price; Lugang, about January 1899, under Japanese rule, 2 dollars beside 18.
- Q4, `0552`: Osaka to 1771: ATTESTED by a petition, 3 monme a half-year from the servant (3.5 to 4 Kyoto days; share unknown, no wage), a tenth from EACH side for wet nurses and tea maids; one ward's masters paid, no amount fixed. Edo 1845: ATTESTED, a broker's own return on doctors' bearers and attendants, a seal fee of a twelfth to a seventh of the year's wage, from the men. A maid's tenth: a tale, 1694. Shanghai 1886: ATTESTED ONLY FOR one trade, 500 cash from each side, no wage. A day laborer, and before 1603: SILENT.

**The grid, still empty**: Q1 Osaka, Kyoto and the country for a reading; Q2 any account entry, and Japan in money; Q3 any payment of a tenth, a lord's match, before 1603; Q4 before 1603, day laborers, brewery hands, weavers' sums, Osaka's servant wage of 1771.

**The canon beside the history** (S1's list stands; what is new): a palm at 12 mon is about 1.5 sen by the day, inside `diviner-street` 1-3. A house read for 70 days is about 900 sen, well above `diviner-noted` 16-100, but it is a novel's and holds the graves. Osaka's 3 monme, 3.5 to 4 days, is about 45 to 50 sen for a half-year's servant. Edo's 8 to 14 percent (1845) fits the ledger's 12.5 percent and E0446's 5-15. No contradiction for the GM.

**IMPLEMENTATION-CHECK LINES**: S1's three stand unchanged.

**Search hits**: S1's sorting stands; no question written since was sorted by S1b.

**New keys** (ten, the cap): `jingfu-xinshu`, `smith-2019-geomancy`, `maruyama-1997-bakin-kaso`, `bakin-1797-ichidai-hakke-ndl`, `honcho-oin-hiji-ndl`, `wu-yao-2012-hunan-marriage`, `taiwan-shiho-furoku-2-3-ndl`, `shenbao-1886-03-25`, `shichu-torishimari-ruishu-137-ndl`, `saikaku-oridome-5-ndl`. Entries extended: `osaka-shi-shi-3-ndl` (pid 1218175, a 1927 printing), `nakada-1925-bungaku-shiho` (frame 84); no page tree held either on 2026-12-24.

**Scans a check must see** (archive path): `bakin-1797-ichidai-hakke-ndl` 9893112/8 = 1e/1eee51a5132b; `honcho-oin-hiji-ndl` 1019688/68 = d0/d0bf84fe9044; `taiwan-shiho-furoku-2-3-ndl` 990734/83 = d1/d197d678d377; `shichu-torishimari-ruishu-137-ndl` 2572163/35 = 30/30fd7b37a516, /36 = 91/91a234cd284e; `saikaku-oridome-5-ndl` 2554439/12 = 30/30118bfead66; `osaka-shi-shi-3-ndl` 1218175/418 = 59/5916a87e4094, /691 = 8d/8dbc2613db2d, /692 = 99/99fef44b8cd7; `nakada-1925-bungaku-shiho` 1182003/84 = 4a/4ab37b5bdcdd; `maruyama-1997-bakin-kaso` p. 402 (PDF page 4) = e9/e9aedb49f3d1, its text layer splits the quotation. `make quote-verbatim` will leave these NOT-CHECKED.

**What the archive holds of a library scan is the page's HTML and text, not its image**: a check's `IMAGES=` come from `https://dl.ndl.go.jp/api/iiif/<pid>/R<frame, seven digits>/full/full/0/default.jpg`; the hashes above prove the page read.

**Checks run by S1b**, `source-reader`, 2026-12-24, seven dispatches: all ten new sources, and the notes S1 left owed (0551's `zenkoku-minji-kanrei-ruishu`, `nishizawa-2017-hatamoto-konin`, `jin-ping-mei-cihua`; 0552's `shichu-torishimari-ruishu-hitoyado-3-ndl`, `yoshida-2010-hitoyado`), with Osaka's and Nakada's. 21 EDITs applied, then 20 by hand from the findings that carried none. What they changed: a bannerman's bonito came after the go-between had agreed, and one silence proves no rule; chapter 91's matchmakers had 1 tael of leg-money besides the 5, and S1's Chinese there was not the page's; Osaka's 茶立女 is a teahouse woman, not a maid; Osaka's petition was refused; Smith's ounce for ten strings clashes with a note of Smith's own; the 1886 trade is bean curd.
`make record`, `make glossary`, `make question-sizes`, `make money-candidates CHECK=1`: see the commit.

**Checks owed to the check session**: quote-check on 0550, 0551 and 0552; record-format and intro-check where `make record-owed` names them; translation-check; source-applicability on S1's ten entries, S1b's ten and the four extended (`osaka-shi-shi-3-ndl`, `nakada-1925-bungaku-shiho`, and S1's two). Notes written after the readers' round, from what they reported and S1b saw on the saved text: 0550 `jingfu-xinshu-2`, `jin-ping-mei-cihua-2`; 0552 `yoshida-2010-hitoyado-2`.

**Leads not followed**: Nakada p. 155 quotes Saikaku's *Nippon eitaigura* 5-5, where 5 kan of a dowry of 50 go to the go-between, perhaps from the BRIDE's side: it could answer "who paid" the other way. pid 2572163 frame 33: another broker's men, 3 bu "deducted" on 5 ryo and 1 bu 2 shu on 2 ryo 3 bu. Wieger pp. 547-551 on HathiTrust (refused here), for how long a string was. The rest: `passes/a-brokers-5-searches-and-leads.md`.

FOR THE MERGE:

- `39590-sakai-nesage-1842-ndl.html` and `40110-jin-ping-mei-cihua.html` were landed to staging by `pages9` during S1b, so no tree holds them, but develop and this tree still have the older copies: S1c edits them once develop has the landed ones (`git diff --stat HEAD staging -- <file>` prints nothing). `xingshi-yinyuan-zhuan`: `pages4` holds it still. The two bullets for 0552 stand in S1's section, unchanged.
- `40110-jin-ping-mei-cihua.html`: its READ comment wants chapters 48 (part 05) and 65 (part 07), and its `Used for` "a yin-yang master's thanks for a funeral".
- S1's items on `osaka-shi-shi-3-ndl` and `nakada-1925-bungaku-shiho` are DONE.

WAITS ON: as S1's.

FOR A CORRECTION TASK: S1's on 0407 stands; and `research/questions/0392-what-did-a-bride-bring-and-what-did-it-take-of-a-households-means.html` is worth a second look, for the *Eitaigura* clause above.

**The continuation S1c** has what the key cap left (`qingbai-leichao`, de Groot vol. 3, *Moromori-ki*, *Daijoin jisha zojiki*, *Seidan*) and the two held entries.
**Recorded wider than read**: S1b recorded 0550's, 0551's and 0552's source-reader rounds by whole bundle, so every note in each bundle is marked answered. All but one had been read by S1's readers or S1b's; 0550 `customs-decennial-1892-1901` (Wuzhou, about 1901) is on neither session's list, S1 having read its page image itself, so the check session reads it at quote-check.

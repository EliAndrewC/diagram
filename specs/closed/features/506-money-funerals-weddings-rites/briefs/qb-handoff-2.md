# Handoff - feature 506, queue B, part 2: sessions S2c and S2d

Part 1, sessions S2 and S2b: [`qb-handoff.md`](qb-handoff.md).

## Session S2c (2026-12-22): Japan, the first ten sources left

- SECTION=0391/wedding-village, wedding-custom (new), wedding-fee, wedding-gaps, the opening; `#wedding-china` moved out
- SECTION=0417 (NEW question, "What did a wedding cost in China?"): S2b's section whole, split off for the size cap, with one new finding (the foundling asylum's bride); china-bride-price, china-wedding-outlay, china-wedding-gaps
- SECTION=0392/dowry-namamugi (new), dowry-custom (new), dowry-town, dowry-poor, the opening
- SECTION=0394/prayer-nara (new), prayer-child (new), prayer-amulets, prayer-gaps (new), prayer-kasuga, the opening
- 0393 was NOT touched (four questions held: 0391, 0417, 0392, 0394); its Yasuzawa and its lord's daughter go to S2d.

### Verdicts
| asked | verdict | where |
|---|---|---|
| a village wedding feast, Tsugaru 1682 | FOUND, a usual practice, no cost; the guests' gift 2-5 bun, unit not named as silver | 0391 |
| a rich farmer's daughter, Namamugi | FOUND 30 ryo and 3 ryo; no year, no payer named | 0391, 0392 |
| betrothal gift by custom | FOUND as custom, not payment: 2 bu (Ano), 2 ryo 2 bu (Okitama, upper sort) | 0391 |
| betrothal gift, a ceiling | FOUND 2 bu, Kaminoyama 1854-1860 | 0391 |
| the go-between's share | a STORY's tenth (1688 and a picture book); custom 1 bu and a bolt | 0392, 0391 |
| a fee to marry | SILENT, PROVISIONAL (506b-1); nearest, a cask of sake to the headman (Usuki) | 0391 |
| dowry in money among commoners | FOUND as custom: hardly one in a hundred, a disgrace; a ceiling (Anpachi), a ban (Ibaraki) | 0392 |
| a purification rite, Nara | FOUND 1578, 1582, 1584 | 0394 |
| a prayer for one gone mad | FOUND 3 koku, 1574 | 0394 |
| a child's incantation | FOUND 100 mon, 1857-1858 | 0394 |
| a village's prayer against smallpox | FOUND 300 mon and a sho of sake, 1865 | 0394 |
| a talisman brought to the door | FOUND as offerings, 24-200 mon, 1822 | 0394 |
| a talisman's own price; a diviner before 1800; a household's prayer 1584-1775 | SILENT, PROVISIONAL (506b-4) | 0394 |

### Grid, what this session filled
| | 1500s | 1600s | 1700s | 1800s |
|---|---|---|---|---|
| wedding, farmer | - | feast 1682, no cost | - | (Namamugi, no year) |
| household or house's prayer | F 1574-1584, a great temple's cloister | - | F (S2) | F 1857-58, 1865 |
| talisman | - | - | - | F 1822, offerings |
| dowry, commoner | - | (a story, 1688) | - | custom told after 1868 |

Day wage found: Nara 1584, two builders, 6 sho of rice a day, this project's reading (0394). Still open: Kyoto and Nara in coin in the 1500s; Tsugaru; Chichibu; Kaminoyama; Otani (Nagata's of 1842 stands in).

### Canon beside the history
Unchanged from S2; 0417's intro quotes the Temple of Benten's loans (l7r.md 7318, 7344). No contradiction.

### Searches
None run: the archive searches 506b-1 to -4 were still on HOLD. No search hits to sort.

### New registry keys (all ten used)
tsugaru-nomin-seikatsu-kisei, imai-2015-edo-kekkon, yamamoto-1997-otani-kaji, miki-1994-chichibu-mitsumine, zenkoku-minji-kanrei-ruishu, kaminoyama-choshi-1915, tamonin-nikki-1, -2, -3, and yasuzawa-1966-buke-kakei (written up in `040-uncited-works/`, cited by nothing yet).

### Scans a check must see (archive hash; page or frame)
- PDFs, all marked partial (HTTP 406 to the archiver) but whole: tsugaru 38f61f25142a, PDF pp. 8, 9 (10 for the author's gloss); imai 9a09f72038ae, PDF pp. 4, 5, 12, 15 (text layer is sound); yamamoto 91e19bb14ef2, PDF pp. 24, 25, 26, 28, 29 (vertical, its text layer is scrambled); miki 55ef0a7b4056, PDF pp. 9, 10 (Table 3); yasuzawa 3666ff7f8e6c, PDF p. 13 (no text layer).
- NDL 786945 (customs book): frames 4 (8efab504dffc), 55 (e0b20c350fc6), 56 (6f5dcfbed76d), 59 (48837a0910f5), 64 (196b0ea354b5), 65 (3f12024cc48d), 74 (23bb2daff1ae). NDL 944924 frame 68 (b41ef29b322e). Tamon'in: 1212359 frame 232 (30d0d066a6ef); 1207457 frame 162 (110480c4c8d2); 1207471 frames 22 (36f306d5f018), 119 (2f952e7c6443), 178 (4d5749532e2a), 199 (590e4551a9b8). Image of a frame: `https://dl.ndl.go.jp/api/iiif/<pid>/R<7 digits>/full/3000,/0/default.jpg`.

### Checks
- Run: `make record`, `make record CHECK=1`, `make glossary CHECK=1`, `make question-sizes` (0391 about 19,600 bytes, 0394 about 19,900), `make money-candidates CHECK=1`, `make record-prepass` and `make quote-verbatim` on all four; `source-reader` on the nine cited sources, its findings applied and recorded.
- OWED (`make record-owed UNANSWERED=1 Q=`): intro-check and record-format on 0391, 0392, 0394 and 0417; quote-check 37, 27, 41 and 18 notes; translation-check 33, 20, 26 and 11; source-applicability on the ten entries above.
- OWED, source-reader's second look: the nine notes of S2's list that stand in 0391, 0392 and 0394; this session's by-hand corrections, all from the readers' own findings, 0391 `kaminoyama-choshi-1915`, `tsugaru-nomin-seikatsu-kisei`, `zenkoku-minji-kanrei-ruishu-7`, 0392 `zenkoku-minji-kanrei-ruishu-8` (two passages of frame 64 added, read on the image by the reader and by this session), 0394 `tamonin-nikki-3-5`, `yamamoto-1997-otani-kaji`, `-2`; S2b's 0394 `doolittle-1865-social-life-2-7`, `jin-ping-mei-cihua-4`.
- OWED on 0417: 16 source-reader units. Fifteen notes were carried over from 0391 (`wedding-china-arithmetic` alone gained a line), so S2b's readings of them hold: answer them with `REASON=` where the tool allows. The sixteenth, `doolittle-1865-social-life-2-8`, is new: compared here with the archive's `text.txt` (d91ad0b3aa19), read by no agent.
- `make quote-verbatim` leaves NOT-CHECKED or NOT-ON-PAGE the passages of the NDL scans and the four PDFs above; each was read on the page image by this session and again by the source-reader.
- The guard's record of the round (`.git/checks-open.json`) lost the EDITs of four of eight readers that returned together; the 35 blocks were checked word for word against `/diagram/.git/check-replies/` and applied with FREEZE_OK naming that.

### Corrections to the passes
- S5: the years are 1857-1858, not 1858 alone; four children's 400 mon was for the SMALLPOX rite; the 300 mon and sake is of 1865, after a girl's death.
- S10: the "3 sho" of sake is of ordinary feasts (article 8), not weddings; at a wedding it is 2-3 TO.
- S27: the groom's sake cask is IGA (Ahai), not Kawachi; the 2 bu is ISE (Ano), not Iga; Okitama is ten pieces, 2 ryo 2 bu, not "10 ryo, 2 bu"; the ceiling of 10 ryo a 100 koku names Anpachi county, not Ogaki.
- S28b is Amagasaki's (NDL 1173494), not Kaminoyama's.
- S33: the 1578 fee is of the 9th month, not the 8th; the fox of 1574 was got as medicine for the sick man, by this project's reading, not named as the cause. The passes missed the builders' pay of 1584 on the same frame as the 20-hiki fee.

### Leads not followed
- Kaminoyama's order (944924 frame 68) also limits FUNERALS (posthumous names, six-paths money): for queue A.
- Customs book frame 64 (p. 97): in Ano's towns to marry a wife with dowry money was "a great disgrace"; frames 64-65: Saku and Takai, where dowries were given.
- Tamon'in 2, frame 162: an ascetic of Mount Abe went up to pray over the madman, no fee.
- Tsugaru's full text: 『平賀町誌』 vol. 2 (1985), pp. 790-792.
- The Sekiguchi diary's popular article (S2d's brief).

### Implementation
IMPLEMENTATION-CHECK LINES:
- 0417: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'bride-price|betrothal|dowry' l7r pool (no match)

### For others
FOR T05: 0394 `#prayer-amulets` now holds what a household gave for a talisman brought to its door (24 to 200 mon, Chichibu 1822, an offering); 0274's `#amulets` says no price for one amulet was found and should point there. S2d may move the section in 0394's split: follow its line.
FOR A CORRECTION TASK: none new.
FOR THE MERGE: 0391's China section is now 0417, by a `class="moved"` link; any page of another queue linking `0391-...#wedding-china` is re-aimed to 0417 (none did in this tree).


## Session S2d (2026-12-22): Japan, the last sources

- SECTION=0428 (NEW question, "What did a talisman, or driving out a spirit, cost?"), split from 0394 for the size cap: talisman-door (moved whole from 0394 `#prayer-amulets`), talisman-edo, talisman-wolf, talisman-fox, talisman-gaps
- SECTION=0394/prayer-rain (new), prayer-diviner, prayer-amulets (now a `class="moved"` pointer), prayer-gaps, the opening
- SECTION=0393/rites-fifth (new), rites-birth, the opening
- SECTION=0392/dowry-land (new), dowry-namamugi
- 0391 was NOT touched (it would have been a fifth question).

### Verdicts, Japan
| asked | verdict | where |
|---|---|---|
| a talisman at the door, Edo | ATTESTED ONLY FOR one novelist's house, 1831: 100 mon twice, 200 to an Ise agent | 0428 |
| one talisman's price | ATTESTED ONLY as a memory printed in 1913, 12 mon, no year; in an account SILENT, PROVISIONAL (506b-4) | 0428 |
| a wolf talisman | ATTESTED ONLY FOR a traveler's word, 1 ryo 2 bu, 1816, if the gold was for the three | 0428 |
| driving out a fox | ATTESTED ONLY FOR a swindler's total, 3,100 mon from thirteen, about 1802; an honest fee SILENT, PROVISIONAL (506b-4) | 0428 |
| a spoken charm | a play's figure of speech, 12 or 100 mon, 1864 | 0428 |
| a street diviner | ATTESTED ONLY as a play's line, 24 and 100 mon, 1857 | 0394 |
| a village's or a lord's rain prayer | FOUND, not a household's: a village's year 1695-1864, 7 ryo 2 bu for ten villages each time it was asked (1839, 1848, 1852), a lord's 100 hiki (1770) | 0394 |
| a birth, a samurai house | ATTESTED ONLY FOR a bannerman of 810 koku, 2 ryo 1 bu 2 shu, 1794, an estimate, under 1% of income | 0393 |
| a first shrine visit | ATTESTED ONLY FOR a daimyo's children, the offering alone: 1,000 mon (1777, 1780), 1 ryo-weight of silver (1849); any other household SILENT, PROVISIONAL (506b-3) | 0393 |
| a boy's birthday at five, by the old count | ATTESTED ONLY FOR one low-ranking samurai of Kuwana, 1840: 100 mon and rice; swords 2 shu 1 monme | 0393 |
| a dowry of land in money | ATTESTED ONLY FOR one match, Echizen 1864: 10 kan of silver for 10 koku | 0392 |
| betrothal money, Namamugi | a popular article's reading: 1,000 and 500 hiki, from the BRIDE's family | 0392 |

### Grid, what this session filled
| | 1600s | 1700s | 1800-1868 |
|---|---|---|---|
| birth, samurai | - | F 1794, an estimate | - |
| first shrine visit | - | F a lord's children, 1777, 1780 | F the same, 1849 |
| birthday at five | - | - | F 1840; G 1831 |
| village's or lord's prayer | F 1695-1704 | F | F |
| talisman | - | - | F 1831; W 1816; a memory of 1913 |
| fox | - | - | F about 1802, a fraud |
| diviner in the street | - | - | N 1857 |
| dowry in place of land | - | - | F 1864 |

Still empty for Japan: a poor commoner's whole wedding; a domain retainer's; a fee to marry; a poor bride's goods; a commoner's genpuku, naming and first shrine visit; the sixtieth birthday; a great temple's fire rite and Ise's great kagura; a diviner before 1800.
Day wages open: Kuwana, Echizen, Edo of the 1790s, Chichibu, Kyoto of the 1770s (the 1750s stand in).

### Canon beside the history
Unchanged; 0428's intro speaks of the amulets of the Iris Festival (l7r.md 1435). No contradiction.

### Searches
None of the four archive searches was run: `launch.md` still held them. No search hits to sort.

### New registry keys (all ten used)
adachi-tenpo-tsuho, oshioki-reiruishu-eizan, shimizu-1913-kanda-densetsu, bakin-nikki-tenpo-2, hasegawa-2022-mitsumine-okami, matsushita-chita-amagoi, watanabe-2023-kuwana-nikki, yamada-2004-echizen-rien, amagasaki-shi-2, baba-2025-sekiguchi-chie. And yasuzawa-1966-buke-kakei moved to the works cited.

### Checks
Run and clean unless a line says otherwise: `make record CHECK=1`, `make glossary CHECK=1`, `make question-sizes` (0394 is at 19,800 of 20,000 bytes: leave it no longer), `make money-candidates CHECK=1`. `make record-prepass`: one candidate, "The Mouse's Wedding" in 0392, for record-format to rule on. `make quote-verbatim` on the four: no DIFFERS in this session's notes; it cannot confirm (NOT-ON-PAGE or NOT-CHECKED) the NDL scans (oshioki, shimizu, bakin, amagasaki), Yasuzawa, Adachi, Kuwana, Matsushita (two columns) and Miki, so read those on the images or by column; zh.wikisource refused with a 429.
- source-reader, six agents over eleven bundles, 61 claims: no sum overturned; 28 EDIT blocks, all applied, none refused; each bundle recorded.
- What the reading changed: "in a village" (the fox case names thirteen sufferers, not one village), the volume of the precedents, "dearest years" of the rain prayers, the dates in Hasegawa's registry entry, and a birthday "at five, by the old count".
- Hand-fixed after that round from the readers' other findings: the originals of `adachi-tenpo-tsuho#2`, `adachi-tenpo-tsuho-2#1` and `#3`, `shimizu-1913-kanda-densetsu#1`; added quotations in `matsushita-chita-amagoi`, `-3` and `hasegawa-2022-mitsumine-okami`; the registry entries of baba, hasegawa, matsushita, shimizu, watanabe and yamada; the heading of 0393 `#rites-fifth`.
OWED, for the check session:
- 0392: intro-check 1, quote-check 29, record-format 1, source-reader 3, translation-check 22. Source-reader notes: `miyashita-1969-noka-kakei-3`, `miyashita-1969-noka-kakei-5`, `zenkoku-minji-kanrei-ruishu-8`.
- 0393: intro-check 1, quote-check 34, record-format 1, source-reader 4, translation-check 22. Source-reader notes: `doolittle-1865-social-life-1-9`, `kagotani-2009-niijima-shugi-4`, `tokitsugu-kyoki-3`, `tokitsugu-kyoki-4`.
- 0394: intro-check 1, quote-check 45, record-format 1, source-reader 9, translation-check 29. Source-reader notes: `adachi-tenpo-tsuho`, `doolittle-1865-social-life-2-7`, `jin-ping-mei-cihua-4`, `matsushita-chita-amagoi`, `matsushita-chita-amagoi-3`, `tamonin-nikki-3-5`, `yamagata-chita-sato-shugen-3`, `yamamoto-1997-otani-kaji`, `yamamoto-1997-otani-kaji-2`.
- 0428: intro-check 1, quote-check 12, record-format 1, source-reader 5, translation-check 8. Source-reader notes: `adachi-tenpo-tsuho-2`, `hasegawa-2022-mitsumine-okami`, `miki-1994-chichibu-mitsumine`, `miki-1994-chichibu-mitsumine-2`, `shimizu-1913-kanda-densetsu`.
- source-applicability on the ten new registry entries and `yasuzawa-1966-buke-kakei`: all eleven are listed by `make record-owed UNANSWERED=1` with no `Q=` (`Q=SOURCES` prints none).
- S2c's owed list still stands.
- The guard saved only one of the six grouped replies (each covered two or more bundles); the joined blocks came from the agents' transcripts and passed `make apply-edits`.

### Scans a check must see (archive hash; page or frame)
- NDL: 2550330 frame 41 (7f15d3fa67e6, a manuscript); 947925 frame 27 (156d3db5f9b3); 1882679 frames 82 (7a788a178c8c), 10 (df930ace2af3), 120 (656086ee4dfc), 155 (8839e5ef84c6); 1173494 frames 278 (e10712c72a09), 279 (e15b681573b8).
- PDFs: adachi 0d87f228beb7, PDF p. 2 (its text layer garbles the table); yasuzawa 3666ff7f8e6c, PDF pp. 7, 10, 11, 13 (no text layer). Kuwana 9daf95ff2d3a (vertical, pp. 9-10, columns interleaved in the text layer), Echizen 1873768f129f, Hasegawa, Matsushita (two columns): text layers sound.

### Corrections to the passes
- S28b: the offerings are of 1777, 1780 and 1849; a first shrine visit was 1,000 mon in the 1700s, the ryo-weight of silver in 1849. The shrine is the Kifune.
- S12: the article itself says that the Sekiguchi handed the betrothal money to the Kawamura.
- S36: the text gives no year and no fee; the case is quoted as a precedent in a later one. A miscarriage and a death stand in it.
- S2: 7 ryo 2 bu recurs in 1839, 1848 (twice) and 1852 at Tado.
- S6: the same page has a play of 1864 with the usual sum for a charm.
- S3: the "dogs" were borrowed, to be returned, and the traveler went as a landlord's proxy.

### Leads not followed
- FOR 0391, NOT WRITTEN (a fifth question): the article (baba-2025-sekiguchi-chie, now registered) says the bride's family gave the groom's 1,000 and 500 hiki as betrothal money; it stands in 0392 `#dowry-namamugi`. 0391's Namamugi bullet, about 400 bytes under the cap, could point there.
- S38, the Takanabe domain's rain prayers (Ogawa Naoyuki, k-rain.repo.nii.ac.jp/record/2000490, PDF pp. 13-15): 1705, 2 pieces of silver and a bale of rice each to two houses, 1,200 mon for kagura; 1790, 3 monme and 80 mon a dancer. Read here in the text layer, uncited for want of a key; it adds a second lord to 0394 `#prayer-rain`.
- The Sekiguchi diary in print (Yokohama, 1972), and Oguchi Yujiro's book on Chie (2016): the wedding's year and who paid the 30 ryo.
- Bakin's other volumes: small offerings at every season.

### Implementation
IMPLEMENTATION-CHECK LINES:
- 0428: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'amulet|talisman|exorcis|fox spirit' l7r pool (two altar pop-ups and four glossary terms name a talisman or amulet, no price)

### For others
FOR T05: 0274's `#amulets` says no price for one amulet or talisman was found. What a household gave for one is now in 0428, `0428-what-did-a-talisman-or-driving-out-a-spirit-cost.html#talisman-door`, and the one price, 12 mon as remembered in 1913, in its `#talisman-edo`; S2c's line named 0394 `#prayer-amulets`, which now only points on.
FOR A CORRECTION TASK: none new.
FOR THE MERGE: none new.
This was the queue's last session of Japan; no continuation is written.

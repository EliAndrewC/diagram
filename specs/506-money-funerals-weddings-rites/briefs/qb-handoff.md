# Handoff - feature 506, queue B (diagram#35: weddings, dowries, the rites of a life, prayers and diviners)

## Session S2b (write, 2026-12-22): China in all four questions

- SECTION=0391/what-did-a-wedding-cost
- SECTION=0392/what-did-a-bride-bring-and-what-did-it-take-of-a-households-means
- SECTION=0393/what-did-birth-coming-of-age-and-the-other-rites-of-a-life-cost
- SECTION=0394/what-did-a-prayer-an-amulet-an-exorcism-or-a-diviners-reading-cost
- New headings: `#wedding-china` (0391), `#dowry-china` (0392), `#rites-china` (0393), `#prayer-china` (0394).

**STILL OWED:** what is left of Japan, in two sessions (S2c, then the last); the archive searches 506b-1 to 506b-4, on HOLD, so every SILENT below is PROVISIONAL.

### Verdicts, China
| part | verdict | fragment |
|---|---|---|
| Q1 bride-price | ATTESTED ONLY FOR marriages that ended in criminal case files, 1736-1896: a first marriage 15.4 taels on average, median 8.8, 641 cases (79 child brides among them, mean 7.4, not in the prose); all wives and concubines, wives sold and widows among them, 19.0 | 0391 |
| Q1 one household's outlay on a match | ATTESTED ONLY FOR a newspaper's round sums: two thrifty villages of Hubei, no more than 40-50,000 cash (1891); a middling household of Songjiang, once no more than 100,000, 300-400,000 by 1897 | 0391 |
| Q1 betrothal gift | ATTESTED ONLY FOR Ningbo by petitioners' word: 48,000 cash the full gift, 24,000 the half, "formerly"; by 1897 extras on top of it over 100 dollars, and jewelry as much | 0391 |
| Q1 guests' gifts; a little girl's price | ATTESTED ONLY FOR Fuzhou, about 1850-1864: a few hundred cash to 15 or 20 dollars; 2 dollars a year of her age | 0391 |
| Q1 state's help | ATTESTED ONLY FOR the emperor's lesser kin, 20 taels, 1736; a soldier's or clerk's grant existed, its sum SILENT | 0391 |
| Q1 fee to marry; a household's own account | SILENT | 0391 |
| Q2 dowry | ATTESTED ONLY FOR the greatest at Zhaoqing, "several hundred" (taels, by this record's reading), printed early 1700s; poor and middling, goods one by one, the Ming SILENT | 0392 |
| Q2 share of means | SILENT as a share; writers' word on pawning and debt, late 1700s and 1897 | 0392 |
| Q3 rite for a child's health | ATTESTED ONLY FOR Fuzhou, 2 to 12 dollars | 0393 |
| Q3 first month | a novel's 500 cash to the barber; Fuzhou's return gift of 10 to 100 cakes, no sum | 0393 |
| Q3 naming, capping, rite at sixteen, sixtieth birthday | SILENT on sums | 0393 |
| Q4 diviner | ATTESTED ONLY FOR Fuzhou: 4 to about 100 cash by method; a grave site a few hundred cash to several score of dollars | 0394 |
| Q4 priest | ATTESTED ONLY FOR Fuzhou: 70 cash a day, 140 the head (an "if" of the writer's), and food; 6 or 8 cents each and meals for an hour's rite for the dead; a medium 2 1/2 cents | 0394 |
| Q4 exorcism, a charm's price | SILENT | 0394 |
| Q4 before 1850 | a novel's word only (0.03 and 0.3 tael a reading, 15 taels a great rite, 3 taels offered to an exorcist) | 0394 |

Outside the window, with a date and no verdict: the Yuan rate for commoners' betrothal gifts, the Fan clan's grants of 1050.

### Grid, China: F found, N a novel's word, W a writer's or newspaper's word, - empty
| | Ming | 1600s | 1700s | 1800-1900 |
|---|---|---|---|---|
| wedding, poor or plain farmer | - | - | F bride-price, to 1896 | F the same; W 1891 |
| wedding, middling | N 30 taels | - | - | W 1897 |
| wedding, great or official | N 20 taels, a concubine | - | F grant, 1736 | - |
| dowry, great | - | (W, if the notes are older) | W | - |
| dowry, poor or middling | - | - | - | - |
| birth and childhood | - | N 500 cash | - | F 2-12 dollars |
| coming of age | - | W, no sum | W, no sum | W, no sum |
| sixtieth birthday | - | - | - | W, no sum |
| diviner | N | N 0.3 tael | - | F |
| priest | N | - | - | F |

### Canon, searches, keys
- Canon: unchanged since S2, nothing here contradicts it. Search hits: S2's sorting stands, no new search of the record was run.
- Searches: one, Mao Liping on Qing dowries (*Qingshi yanjiu* 2006-1), one try: no text obtained. Archive searches: none (hold).
- New registry keys (ten, the cap): chen-2015-qing-bride-prices, shenbao-1897-07-27, shenbao-1891-04-22, gujin-tushu-jicheng-juan1349-zhwikisource, qing-shilu-gaozong-16, wang-huizu-shuangjietang-yongxun, jin-ping-mei-cihua (parts 04, 07, 10), xingshi-yinyuan-zhuan, shilin-guangji-bieji-3, fan-zhongyan-yizhuang-guiju. Standing keys cited: doolittle-1865-social-life-1 and -2, ye-mengzhu-yueshibian.
- Day wages still open: Ningbo, Songjiang, Zhaoqing and Hubei, in cash.

### Archive (no scans; every passage is a text layer or a transcription)
- Under `.tooling/source-archive/`: chen 60d927fabb08 (PDF, `pdftotext -layout`; Table 1 on printed p. 12, text pp. 6-14); shenbao 1897 7792f30566a0, 1891 47fdf7e06518; gujin e4ccdf39eb60; shilu 18b039f6ef98; wang 4758346aa5d4; jin ping mei 04 aa06da327e7b, 07 69341da9e476, 10 599fc8e5cf05; xingshi 8d01f781f357; shilin 04344489792d; fan 29cd5922d1d6; Doolittle 1 ce3bd5278564, 2 d91ad0b3aa19; Ye Mengzhu 6ddbacd28ebf.
- `make check-bundle KEY=jin-ping-mei-cihua` saves part 04 only: put parts 07 and 10 beside it.

### Checks
- Run: `make record`, `make glossary`, `make question-sizes`, `make money-candidates CHECK=1`, `make record-prepass`, `make quote-verbatim` on all four; `source-reader` on every new note of S2b's thirteen sources, no figure overturned, its findings on wording and scope applied.
- `make quote-verbatim` leaves the new notes NOT-CHECKED, NOT-ON-PAGE or DIFFERS for the most part: Wikisource answered 429, Doolittle's text has line-break hyphens and gaps in the saved page (below). Every new quotation was compared by script with the archived copies; the one difference is 0393 `doolittle-1865-social-life-2-3`, where scan slips are corrected and named in its comment.
- OWED: intro-check 4, record-format 4, quote-check, translation-check on all four, source-applicability on S2's ten and S2b's ten entries, source-reader's second look at S2's 13 notes and at the notes S2b wrote or widened after its round: 0391 `jin-ping-mei-cihua-6`, `qing-shilu-gaozong-16`, `shenbao-1897-07-27-2`; 0393 `doolittle-1865-social-life-1-9`; 0394 `doolittle-1865-social-life-2-7`, `jin-ping-mei-cihua-4` (each from a passage a reader quoted).

### Corrections to the passes
- S16: the "four years' wages" is not tied by the study to any one price; it fits the 19 taels of all cases, not a first marriage's 15.4.
- S17: the hundred-odd dollars of 1897 are asked ON TOP of the betrothal gift. The article also has Songjiang's whole outlay, and S50 (1891) the two villages of Hubei (楚北 is Hubei, not its north): both missed.
- S43: the exorcist took the cloth and refused the silver; the novel also has 50 taels sent after the concubine's arrival, 30 for a principal wife, 8 for a maid.
- S9: missed the priests' day pay, their 6 or 8 cents a rite, the medium's 2 1/2 cents, the rite at sixteen, and the dollar's rates (1,400 cash in 1850, 1,750 in 1854, 1,050 in August 1863).
- S22's year (1794) and S49's (1726) are not on the pages read.

### Leads
- A grown girl from Fuzhou's foundling asylum, "only a few thousand cash" to its managers (Doolittle 2, p. 173): a second cheap way to marry, left out of 0391 for room; it belongs there after the split.
- Zhaoqing's chapter: Yangchun county married first and capped after; Gaoming set store by the dowry (no sums).
- Mao Liping's paper and book on Qing dowries: a text is still wanted.

### For others
FOR #38: the novels' midwives (S43, S44); Doolittle vol. 1 on the midwife and the rites to "Mother".
FOR T05: nothing new.
FOR A CORRECTION TASK: the text extraction that fills a bundle's `pages/` and feeds `make quote-verbatim` drops passages of archive.org's plain-text books, apparently from a stray `<` onward (Doolittle 2, about pp. 202-241 and 250-316; Doolittle 1, pp. 247-248 at least), so true quotations are called NOT-ON-PAGE. The archive's own `text.txt` is whole.
FOR THE MERGE: `doolittle-1865-social-life-1`: add to `Used for:` guests' wedding gifts, a bride's outfit, gifts at a birth, the rites of childhood and at sixteen, a Daoist priest's day pay. `doolittle-1865-social-life-2`: add the price of a girl brought up as a wife, a charity's help to a widow's son, great birthdays, the charges of fortune-tellers, geomancers, priests and mediums, charms for the sick, the dollar's rate in cash; its "What it is" and "Why it applies" speak of the apprentice passage alone. `ye-mengzhu-yueshibian`: add chapter 2, 禮樂 ("Rites and music"), read 2026-12-22, and the lapse of the capping rite.

The next brief: S2c, Japan, ten sources; it names the last.

## Session S2 (write, 2026-12-22): Japan, the ten sources that carry the verdicts

- SECTION=0391/what-did-a-wedding-cost
- SECTION=0392/what-did-a-bride-bring-and-what-did-it-take-of-a-households-means
- SECTION=0393/what-did-birth-coming-of-age-and-the-other-rites-of-a-life-cost
- SECTION=0394/what-did-a-prayer-an-amulet-an-exorcism-or-a-diviners-reading-cost

**STILL OWED:** China in all four questions; the rest of Japan (the continuation's brief lists both); the archive searches 506b-1 (Q1), 506b-2 (Q2), 506b-3 (Q3) and 506b-4 (Q4), each with the terms `passes/b2-life-4-` adds, on HOLD since 1:47 PM Eastern on 2026-12-22. Until each has run, every SILENT below is PROVISIONAL.

### Verdicts, Japan
| part | verdict | fragment |
|---|---|---|
| Q1 whole wedding, rich farmer | ATTESTED ONLY FOR the Kubota near Kofu, 1829: about 10 ryo (food 28,877 mon) | 0391 |
| Q1 whole wedding, great townsman | ATTESTED ONLY FOR two SONS of the Kajimaya East Store, Edo 1863: 334 and 510 ryo, by head | 0391 |
| Q1 parts, middling townsman | ATTESTED ONLY FOR Osaka 1827: go-between 8 ryo from both houses, lanterns 300 monme, coats 48 monme; no total printed, none made | 0391 |
| Q1 poor commoner's whole wedding | SILENT; nearest the youths' dues, 200-800 mon (Mikawa 1763), 2 shu to 2 bu (Owari 1816) | 0391 |
| Q1 samurai | betrothal gift ATTESTED ONLY FOR a 300-bale bannerman's house, 2 ryo 2 bu, 1852; a domain retainer SILENT | 0391 |
| Q1 procession apart | SILENT as a whole; Osaka's lanterns and coats only | 0391 |
| Q1 fee to marry | SILENT; nearest Osaka's gifts to the ward offices, 1827 | 0391 |
| Q2 trousseau, upper farmer | ATTESTED ONLY FOR the Nakatsuka of Kawachi, about 570 monme (1834) and 1,080 (1841-42) of clothes over the usual, this project's arithmetic on the historian's reading | 0392 |
| Q2 share of income | ATTESTED ONLY FOR the same house: 16% and 12% of the year's cash takings, 32% and 29% after taxes and running costs; of household spending 30%, or 47% and 90% of an ordinary year's (all this project's arithmetic) | 0392 |
| Q2 dowry money | ATTESTED ONLY FOR bannermen, 15, 30 and 60 ryo (30 dated, 1852); Osaka 5 ryo by the historian's inference | 0392 |
| Q2 poor bride, goods priced one by one, great merchant's daughter, domain samurai's daughter | SILENT | 0392 |
| Q3 birth and naming | the prayer for a safe birth, 112 mon, 1788; naming and first shrine visit SILENT | 0393 |
| Q3 genpuku | ATTESTED ONLY FOR a court noble's borrowing, 4,000 mon, 1553, and a prince's robes, 70,650 mon, 1568; a commoner's SILENT; the Niijima's of 1857 is gifts received | 0393 |
| Q3 sixtieth birthday | SILENT | 0393 |
| Q4 prayer | ATTESTED ONLY FOR one Owari house, 100-112 mon to 1827, 200 from 1830; Kasuga, 100 mon for seven days, 1563 and 1564 | 0394 |
| Q4 diviner | ATTESTED ONLY FOR two named diviners, by hearsay, Edo 1830-44: 1 and 2 shu; 500 or 1,000 hiki a year | 0394 |
| Q4 amulet, rite against a spirit | NOT WRITTEN: the passes hold figures (S4, S37, S33, S36, S5), so 0394 states no silence; owed to the continuations | 0394 |

### Grid: F found, G gift, custom or due only, - empty
| | Muromachi, Sengoku | 1600s | 1700s | 1800-1868 |
|---|---|---|---|---|
| wedding, poor or plain farmer | - | (S10, to write) | G 1763 | G 1816 |
| wedding, rich farmer | - | - | - | F 1829, 1852 |
| wedding, middling townsman | - | - | - | F 1827, parts |
| wedding, great townsman | - | (S11, a story) | - | F 1863 |
| wedding, samurai | - | - | - | F 1852, bannermen |
| dowry, upper farmer | - | - | - | F 1834-42 |
| dowry, townsman | - | (S11) | - | F 1827 |
| dowry, samurai | - | - | F undated in the paper (S20) | F 1852 |
| birth and childhood | - | - | F prayer 1788 | F 1849 red rice; G 1832-49 |
| coming of age | F court 1553, 1568 | - | - | G 1847, 1857 |
| sixtieth birthday | - | - | - | - |
| household prayer | F 1563-64 | - | F 1775-98 | F 1805-45 |
| diviner | - | - | - | F 1830-44, hearsay |

Day wages open: Kyoto and Nara in the 1500s; Kofu, Owari and Mikawa in any year; Osaka 1827 (Kyoto's stands in).

### Canon beside the history
The issue says "none". Quoted in the intros: the Temple of Benten's loans for weddings and dowries (l7r.md 7318, 7344), the Moto's law (6611), gempukku at 14 (179), Risshun (1299), the Iris Festival (1435), "Soothsaying" (2342-2426), the Temple of Bishamon's 15% (2293-2300). No fee in any; no contradiction found.

### The search's hits, sorted
Held: 0274 (one agent's takings; silent on one amulet), 0258 and 0271 (priests' rites and offerings), 0364 (a servant's gifts). Neighbors with no figure asked: 0233 (an amulet's payment as a donation), 0224 (weddings on a village ground), 0221 and 0229 (halls of the shugen order), 0225, 0235, 0316, 0093, 0362. Every other number on the brief's list is a false hit ("naming" a place or source, "birth" of a crop, "Kito" the historian, "sixtieth" of a ryo), as are 0366 to 0368. Sorted by reading each hit in the page's prose; notes were not read.

### New registry keys (all ten used)
morimoto-2008-osaka-konrei, miyashita-1969-noka-kakei (its running head says 1968; the key keeps the year it was reserved under), yoda-konrei-kondate-kofu, kosakai-2021-kajimaya-keiji, nishizawa-2017-hatamoto-konin, yamagata-chita-sato-shugen, kagotani-2009-niijima-shugi, aichi-1937-wakamono-bunken, tokitsugu-kyoki, shichu-torishimari-5-tenpo.

### Scans a check must see (archive hash; page or frame)
- morimoto (6e72e07b7bc6): PDF pp. 3, 4, 5, 10, 11, 12, 13. kosakai (68642888f99c): PDF pp. 10, 11 (Tables 1-2). miyashita (2b5f45e04057): PDF pp. 3, 5, 6, 7, 10, 11 (Tables 1, 4, 5). yamagata (644f5991a621): PDF pp. 6, 7 (Table 2). nishizawa (4ef1e711e02f): PDF pp. 9, 10. kagotani (e182feebec45): PDF pp. 10-12. yoda (b365ad9c6e3b): text layer.
- NDL: aichi 1143513 frames 22, 38 (7cb1b7aee754); tokitsugu 1919209 frames 55 (0de01e15d1e2), 174, 203, and 1919259 frames 152, 155; shichu 2572240 frames 60, 61 (ddcfa94412a0). The rest: `make archive-find URL=`.
- `make check-bundle` saves no text for four of the PDFs (miyashita, nishizawa, yamagata, yoda): run `pdftotext -layout` on the archived copy into the bundle's `pages/`, as this session did.

### Checks
- Run: `make record`, `make glossary CHECK=1`, `make question-sizes`, `make money-candidates CHECK=1`, `make record-prepass` (0 candidates), `make quote-verbatim` on all four; `source-reader` on all ten sources, its findings applied.
- `make quote-verbatim` leaves NOT-CHECKED every passage of the seven PDFs but Kagotani's, and NOT-ON-PAGE every passage of the four NDL works. Each PDF passage was compared here with the file's text layer, and each scan's with the page image.
- OWED (`make record-owed Q=` on each): intro-check 4, record-format 4, quote-check 66 notes, source-applicability on the ten entries, translation-check on all four.
- OWED, source-reader's second look at 13 notes this session reworded or added passages to after the first round (most of the added passages are ones the readers quoted): 0391 `aichi-1937-wakamono-bunken`, `kosakai-2021-kajimaya-keiji-4`, `-5`, `-7`, `-9`, `nishizawa-2017-hatamoto-konin-2`, `yoda-konrei-kondate-kofu-2`; 0392 `miyashita-1969-noka-kakei-3`, `-5`; 0393 `kagotani-2009-niijima-shugi-4`, `tokitsugu-kyoki-3`, `-4`; 0394 `yamagata-chita-sato-shugen-3`.

### Corrections to the passes
- S25's share of INCOME is not silent: Miyashita's Table 1 gives the year's cash takings.
- S14: the Kajimaya East Store is a sake wholesaler's branch that lent to daimyo, not a timber merchant; the timber store is the kin house Seishiro married into.
- S24: the passes missed the go-between's 8 ryo and the introducer's gifts (printed pp. 44-45).
- S31: the red rice is of 1849, not "the 1830s or 1840s".
- S32b: the marks 惡 and 吉 in the list of 1568 are of bad and good COIN, by this session's reading, not of cloth.
- S35: the diviner's house is Seiundo (青雲堂); the machine's reading is wrong.
- S26: the Owari village is Okkawa (乙川), not Otsukawa.

### Leads
- FOUND, for the next session of Japan: Yasuzawa Mine (1966) is a BANNERMAN's budget, the Amano's, read here by machine only (tesseract `jpn_vert`, `--psm 5`), so not cited. PDF p. 13, for the Kansei year: 「御産御祝儀品々御入用一式」 2 ryo 1 bu 2 shu, a household's own outlay on a birth, in a year whose sundries came to 22 ryo 2 bu 2 shu. Read the page image first. No wedding outlay met.
- Next page of Tokitsugu's 1553 entries (1919209, frame 56), by the source-reader: the palace gave the boy a cap that day, and the borrowed things went back on the 26th. Not read by this session.
- An earlier fee of Seiundo's, "three" of a unit that cannot be read (分 or 匁), frame 60: left out.
- Not followed: Miyashita's second paper (on gifts); Morita Toyoko's book and its review; Mao Liping (China); the National Diet Library's full-text door; the J-STAGE papers that refused the passes.

### Implementation
IMPLEMENTATION-CHECK LINES:
- 0391: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'wedding|betrothal|yuino' l7r pool
- 0392: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'dowry|trousseau' l7r pool
- 0393: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'genpuku|gempukku|shrine visit|birthday' l7r pool
- 0394: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'amulet|talisman|exorcis|diviner|kito' l7r pool (two pop-ups name a talisman on an altar, no price)

### For others
FOR #38: S43 and S44 (novels' midwives), Doolittle's round of gifts at a birth (Fuzhou); the Nakatsuka of Kawachi enter the midwife's thanks inside "health", 145.5 monme in 1834, not separable (Miyashita, Table 5).
FOR T05: 0274 says no price for one amulet or talisman was found; the passes hold some (S4, S37), to be written in 0394 by a continuation, after which 0274 should point there.
FOR A CORRECTION TASK: none.
FOR THE MERGE: none.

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

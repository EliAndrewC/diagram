# Handoff - feature 508, queue b, part 2: the continuation (diagram#41)

Part 1 is `qb-handoff.md`; where the two differ, this part holds.

## Session S2 continuation

Written 2026-12-22 in `/diagram/.worktrees/pages9`. It adds to the same four questions; where it differs from Session S2 above, this section holds. All four pages are under the size cap. No continuation is left.

- SECTION=0395/what-did-a-river-boatman-earn
- SECTION=0395/boatman-japan
- SECTION=0396/river-fare-whole
- SECTION=0397/who-could-run-boats-on-a-river-and-what-did-a-license-cost
- SECTION=0397/river-license-elsewhere
- SECTION=0397/river-license-china
- SECTION=0398/what-did-boats-pay-the-lord-or-the-state
- SECTION=0398/boat-dues-domains
- SECTION=0398/boat-dues-posts
- SECTION=0398/boat-dues-china

### Verdicts moved or added

SILENT stays PROVISIONAL here too: the four archive searches are still owed.

- Q1 (0395) the year, Japan: ATTESTED for the Mogami, 1791: 24 one-man entries at 1 ryo 1 bu and 600 to 1,000 mon, one pair at 2 ryo 2 bu and 1,400 for the two, eight men at 1 ryo 2 bu and 300; four voyages, all paid in advance as a loan. About 95 to 110 days of a Kyoto laborer (arithmetic). The brief's "one man, 2 ryo 2 bu" was two men.
- Q1 (0395) the day, Japan: ATTESTED ONLY FOR skippers hired on shore at Oishida in 1825, 80 mon, beside a laborer's 150. A day on the river: SILENT; about 0.4 monme by this project's reckoning (pay of 1791, voyage of 48 days in 1828).
- Q1 (0395) skipper against hand: ATTESTED: 1 bu of gold more and 2 shu for mooring, the terms of 1825. A man who owned AND rowed his boat: still SILENT.
- Q1 (0395) food: ATTESTED: 9 go of rice a day (1825), 1 sho (1828), bean paste, 20 mon.
- Q1 (0395) the boat's cost: ATTESTED: 44 ryo 2 bu 2 shu 378 mon each, Oishida 1825.
- Q2 (0396) harbor hire: ATTESTED: Osaka's lighters in 1627, in rice and silver by the place.
- Q3 (0397) the price of a share, Japan: ATTESTED ONLY FOR a FERRY, Yabu on the Kizu river, 200 monme in 1815, 1843 and 1848. A cargo guild's share or a license: still SILENT.
- Q3 (0397) China: brokers' part ATTESTED: Fujian about 1805, 60 in a thousand proposed against 100 to 200 and more; Jiangsu 1873, 120 against two or three tenths; the code printed in 1910 punishes the unlicensed broker.
- Q4 (0398) dues and posts: ATTESTED also at Yakage (13 barges, 3.7 monme, 1698); on the Mogami, stamp money of 195 mon at three places (1825, 1828) and 400 mon to the boat office every two rounds (1825); landing money of 50 in a thousand at Koga (1774).
- Q4 (0398) China's yearly levy: ATTESTED ONLY FOR Huai'an, whose ticket was good for a year (0.64 to 1.6 tael at 4 to 6 chi), and for the yearly or half-yearly dues of coastal and fishing boats. A levy on river boat HOUSEHOLDS as such: SILENT.
- CORRECTION to FOR THE MERGE above: volume 47's 0.2 to 4.88 taels on fishing boats is ZHEJIANG's, not Fujian's.

### The grids, what is now filled

- 0395 GRID. Japan: the Mogami 1791, 1825, 1828, 1860 beside 1802 and 1847. Still EMPTY: every other river; before 1700 but for crew numbers.
- 0396 GRID. Japan: Osaka harbor 1627.
- 0397 GRID. Japan: Osaka 1674; the Kizu ferry 1815, 1843, 1848. China: Fujian about 1805, Jiangsu 1873, the code of 1910. Still EMPTY: the Ming.
- 0398 GRID. Japan: Yakage 1698, Koga 1774, the Mogami 1825, 1828. China: Huai'an, Hushu, Jiangsu's and Zhejiang's coasts by the statute book of the 1700s. Still EMPTY: the Ming; after 1850; Kyushu.
- CANON: nothing new in any of the four.

### Searches

- ARCHIVE SEARCHES OWED: KEY=508b-1 (pay), KEY=508b-2 (fares), KEY=508b-3 (organization), KEY=508b-4 (dues). The hold in `launch.md` was ON at this session's start and again at its end on 2026-12-22, so none was run.
- NEW KEYS (seven of ten): mogami-shuun-shiryo-1, daqing-huidian-zeli-047, furuse-kizugawa-shuun, tabata-kasen-unyu, hata-kurashiki-kawabune-2022, kato-shigeshi-boat-brokers-1929, daqing-xianxing-xinglu. Entries changed: osaka-shishi-1, umetsu-mogami-suiun.
- KATO 1929 opened after all, by the Kyoto repository's own file address: nothing is owed to the GM's download list.

### Scans, for the checks

- SCAN mogami-shuun-shiryo-1, 711fa9ce87d4, a PDF of page images with no text: PDF pages 64-69, 71, 77-80, 85, 113, 161 (printed page = PDF page less 15).
- SCAN furuse-kizugawa-shuun ae2783224b03, PDF pages 5-6; tabata-kasen-unyu 19deb9d08e75, page 3; hata-kurashiki-kawabune-2022 56f181d3e55e, page 4; kato-shigeshi-boat-brokers-1929 cf5f804a537a, pages 2-4, 6, 9.
- SCAN osaka-shishi-1, pid 980475: frame 193 eee890351921, frame 219 c31a6221eed8.
- TEXT daqing-huidian-zeli-047 b76177f16726, daqing-xianxing-xinglu b6b77c35c3b0.

### Implementation

`IMPLEMENTATION-CHECK LINES:`

- 0395 to 0398: unchanged, no code implements them - consumed by gm-assistant's money skill; the new words searched: grep -rnIiE 'boat broker|ferry share|lighter hire|harbor lighter|lighterage|stamp money|landing money|boat due' l7r pool (no hit)

### For other sessions

- FOR THE MERGE, the fisheries queue: `daqing-huidian-zeli-047` has fishing-boat dues: Jiangsu 0.15 and 0.225 tael a chi twice a year; Zhejiang 0.2 to 4.88 taels a boat; Fujian 0.3 to 0.5 tael a chi, once or twice a year (Fujian's read in passing, not cited).
- FOR THE MERGE, queue A: `mogami-shuun-shiryo-1` PDF pages 72-78 itemize the two boats of 1825, gear, timber and wages (a shipwright 9 days to the bu of gold, a sawyer 10); `osaka-shishi-1` frame 219, 65 lighters and 45 tea-boats built for 32,392 monme in 1674, a lighter 247.34; `furuse-kizugawa-shuun`, a ferry boat of 1,000 monme in 1839 with a ten-year guarantee.
- FOR THE MERGE, beside 0280: the Kizu river's cargo tariff of 1857 (Furuse, PDF page 8) and the Mogami's rice freight by place (最上川舟運史料, printed p. 26); the Hozu river's rice freight is named above.
- FOR A CORRECTION TASK: 0177 - the Mogami's stamp money at Furukuchi, Kiyokawa and Horinouchi is a third case of boats paying as they pass. The papers do not say who kept it.
- FOR A CORRECTION TASK, found at the merge: four pages divide a price in one silver by Kyoto's 1.19 monme of 1713, a wage in the poor "current silver" (about 1.50 g pure to the monme, 0287 and the money table's `osaka-1712`), so their day counts are wrong. By that table's grams, not yet checked by a reader: 0397, a lighter of 1674 in silver of 3.0 g, about 415 days and not 210; 0398, the Yakage due of 1698 at 2.40 g, about 5 and not 3; 0399, a ryo of 60 monme in 1719 or 1731 at 3.0 g, about 100 and not 50; 0396, the 52 mon of 1724, about 1.3 days at the 1.19 and not two-thirds, its 0.86 of the 1740s (1.725 g) likewise. 0397 also marks the price of 1674 `osaka-1695`, a silver not yet struck; 0400 to 0402 mark it `osaka-1620`. 0402's own comparison was dropped, not converted.
- FOR THE SAME TASK: 0397 dates the lighters' building only in a comment; the passage for 1674 is quoted in 0402's note `osaka-shishi-1`.
- LEADS NOT FOLLOWED: seen as search extracts only and cited nowhere: Q1 S7, a troop-boat tracker's ration of 1655 (古今圖書集成 戎政典 卷263); Q4 S9, the first customs posts of 1429 and their yearly sums under Wanli (榆巢雜識; 食貨典 卷253), which would fill the Ming cell; Q4 S12, Huai'an's rate for grain boats (則例 卷48). Q1 S8 is already in 0395 from volume 121. The Hirakata leaflet opened: a tourist leaflet with boat counts and no source for them, not cited.

### Checks run and owed

- CHECKS RUN: source-reader on every note this session wrote. Four sentences were CONTRADICTED and are corrected; every quotation was READ. The round arbiter allowed the first reads and a last one of the accounts of 1825 and 1828, with no further wave. That last reader found the 400 mon itself, so the note `mogami-shuun-shiryo-1-3` in 0398 was written after it, from the passages it quoted and the page images.
- CHECKS RUN: `make record`, `make record CHECK=1`, `make glossary`, `make question-sizes` (none of the four listed), `make money-candidates CHECK=1` (0 owed; backfill rows extended).
- CHECKS OWED, for the check session: quote-check, translation-check, record-format and intro-check on 0395 to 0398; source-applicability on the seven new entries and the two changed. Nobody has checked the translations of these seven sources.
- NOT-CHECKED: `make quote-verbatim` cannot read the scans above (mogami, the osaka frames; Furuse, Tabata, Hata and Kato only as far as their text layers go). quote-check needs the page images.

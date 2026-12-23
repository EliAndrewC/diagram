# 507-b - searches, leads, pages not read

## Owed archive searches (not run: archive on hold)
```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507b-1 Q="what did carpentry repairs to a house, temple, garden pavilion or small pagoda cost, in carpenter-days and materials" Q_JA="家屋や寺の修復に大工は何人かかったか 柱根継 土台 縁 東屋 塔 修復入用" Q_ZH="修理房屋 寺廟 亭 塔 木匠用工 工料 換柱 地栿" TERMS="修復|入用;根継|柱;土台|大工;本途|工数;修理工事|大工;repair|carpenter;歲修|木匠;墩接|柱"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507b-2 Q="what did a gardener earn and what did a garden or pond cost to make and keep up in a year" Q_JA="植木屋 庭師 手間賃 池浚え 庭の維持費 庭石 植木代" Q_ZH="花匠 園丁 工食 疊石 假山 工價 造園 費銀" TERMS="植木屋|手間;庭|入用;泉水|浚;池浚|人足;庭者|文;gardener|wage;假山|工價;花匠|工食;園|費"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507b-3 Q="what did plastering a wall, re-roofing by area in tile, thatch, bark or shingle, and lacquering or painting woodwork cost" Q_JA="左官 壁塗 一坪 瓦葺 茅葺替 檜皮葺 柿葺 漆塗 丹塗 坪当たり" Q_ZH="泥水匠 粉牆 瓦作 苫蓋 油漆作 工價 每丈" TERMS="左官|坪;壁塗|匁;葺替|入用;檜皮|坪;茅葺|人足;塗師|坪;plasterer|wage;rethatch|cost;油漆|工;苫|草房"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=507b-4 Q="yearly upkeep of a house, how often tatami were re-covered and shoji re-papered, repairs as a share of value or rent" Q_JA="畳表替 障子張替 毎年 修復料 普請入用 上り高 沽券 割合" Q_ZH="房屋 歲修 修理 房租 裱糊 窗紙 比例" TERMS="表替|畳;障子|張替;普請入用|地主;修復|店賃;沽券|普請;upkeep|rent;歲修|房租;裱糊|窗"
```

## Tried
- grep of the question pages (both languages' terms): nothing on repair, plaster, garden, mats renewed beyond the list in the prompt.
- About 20 web searches, Japanese, Chinese, English, on each of the four questions.
- Full-text search of the National Diet Library's lab service (lab.ndl.go.jp/dl), about 75 terms: this found S3-S6, S11-S13, S15, S16. Zero or nothing useful for 植木屋作料, 植木屋賃, 庭方人足, 築山普請, 茅葺壱坪, 表替壱畳, 屋根葺替入用; 池浚, 泉水浚, 庭石代 gave no sums.
- Chinese Wikisource search, ten queries (the site then refused for a time: too many requests). Read: Tao'an mengyi 8, Luyuan conghua 12 and 20, Yangzhou huafang lu 17 (no figures).

## To verify before citing
- OCR passages of S3, S5, S11, S12, S6 (1840s, 1846) and S4 outside koma 20-21: read the image at the koma given. The 1857 wage lines do not add up (file 1).
- S15's year (1823) and S12's (about 1867) are my dating.
- S14's unit (朱 for monme) and S7's "depth 5 ken" are oddities of the printed page.
- S17's own host did not resolve; try it again for the public address.

## Leads not followed
- Tokyo-shi shiko, Kojo-hen, 1751/11, prints the carpenters' schedule in full (Nishi says so): verandas, wells, fences, and the repair section.
- Nishi in Transactions 141 and 149 (downloaded; on the finance office's checking, and on days per tsubo, 1600s Kyoto palace included); his stone-trade standards: stone cutting 130.9 monme per 6.5-shaku face, a stonecutter 3.9 with food, helper 2 (120, p. 64) belong to 0257.
- Chushaku Gushikenki (Horyuji carpenter's book, 1680s): its chapters of estimates should hold roofs, plaster and tatami per tsubo; no open text found.
- S3 volumes 1-2 and S12 whole: a second full building set, 28 ryo of timber and tiles, 1857.
- 2549853 and 2572908 (jail repairs, 1770s-80s): post-foot splices specified; prices not looked for.
- 2588306 (Edo Sanjusangendo repairs, 14 vols): daily counts of craftsmen on a temple hall.
- 2588427 (watch-house contracts): mats and lanterns in yearly watch-post budgets.
- 2592946-47 (Kyoto palace diary): brooms and tools for the retired emperor's garden, 271.2 and 327.5 monme for part of a year (OCR).
- Takagi papers, Nagoya: F-7-(1)-19 and 14 storehouse plastering bills with images, cursive, not read.
- Okayama Korakuen's Gokoen shoji tomecho (ed. Kanbara Kunio): the likeliest yearly garden account; not online.
- Akiyama Shin'ichi on Edo's gardeners as keepers of samurai gardens (in Takeuchi ed., 1997): likeliest for a pre-1868 gardener's pay.
- Gien's diary for the Sanboin garden, 1598-1624 (a gardener directed some 300 laborers): no pay seen in the two short papers opened.
- China: Qi Biaojia's diary for the Yushan garden, 1635-45; Craig Clunas, Fruitful Sites; the Qing price regulations' plaster, paint and paper sections.

## Unreadable or empty
da.adm.thers.ac.jp 54382 (no image, no sum); tobunken 4903, nodai 280, hirosaki 1926, kansai-u 2000818, the Gunma roofers' report (modern labor figures only: thatch one man-day a tsubo of floor), the Rockwork thesis (whiterose 20574: no wages); nabunken 3552, okayama 49429, nijo castle, jila 75-5: no costs.
Files kept: /tmp/l7r-pass/507-b/ (pdf/, img-*.jpg, ndl-*.json).

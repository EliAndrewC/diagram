# 488 - Acceptance Scenarios and Edge Cases

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The stories these scenarios test are in
[`01-user-scenarios.md`](01-user-scenarios.md).

### Acceptance Scenarios (all three stories)

1. Each part and each figure carries one of the four verdicts of `research/money-requests.md` (ATTESTED, ATTESTED ONLY FOR, NOT ATTESTED,
   SILENT). A figure for a neighboring good, animal, grade, trade, place or century is not an answer to the figure asked: that figure is
   SILENT, the nearest named, and a neighbor's figure never lifts the verdict of the one asked. The two fallbacks #29 names are parts it
   asks, each with its own verdict: an ox's price ("oxen as a neighbor where horses are silent", Q1) and a late Sengoku warhorse's ("and
   late Sengoku where Edo is silent", Q2). This spec's reading, for `spec-fidelity` to rule on: neither lifts the verdict of the horse
   or the Edo figure, which stands on its own sources.
2. Each price or wage in sen, mon, silver or koku stands beside the same place and period's day wage, as each issue asks ("each price
   beside the same place and period's day wages", 0250 and 0275), and says where that wage comes from. A figure that is a count, a
   ratio or a percent stands without one: the breeding-district price against the town price (#29 Q1), a horse's working years and an old
   horse's share of a young one's price (#29 Q4), smith-days per blade and the blade's share of a mounted sword's price (#30 Q2), the
   second-hand share of new (#30 Q4), and portions a night (#31 Q2) - EXCEPTION (this spec's, for `spec-fidelity` to rule on: a count or
   ratio has no unit to set beside a wage). EXCEPTION (this spec's, for `spec-fidelity` to rule on): where no wage of that place and
   period is found, the nearest wage stands beside it, named as of another place or decade, and the missing wage is listed under what is
   still open.
3. Japan comes first, then China, in each question, as each issue orders.
4. The canon each question names beside it is quoted beside the history, never altered or applied to a figure:
   - #29: Q1 "none on horse prices; `setting/l7r.md` has the Unicorn as the horse clan"; Q2 "none; the ledger's comparative Regency
     carriage horse at 14.5 koku"; Q3 "the ledger's horse feed and stabling for a day (estimated)"; Q4 "none";
   - #30: Q1 "the 2017 working figure, 1.5 koku for a samurai wakizashi"; Q2 "the ledger's skilled day 17-34 sen"; Q3 "none on armor";
     Q4 "`setting/l7r.md` licenses pawnbrokers and weapon and armor smithies (Ministry of Revenue)";
   - #31: Q1 "the ledger's meal, one bowl of rice (estimated)"; Q2 "`setting/l7r.md`: small artisans and casual traders are generally
     not licensed (Ministry of Revenue)"; Q3 "the ledger's apples from a cart, 2-6 sen for three (estimated)".

   Where the history contradicts the canon, the reply says so and the contradiction goes to the GM through `escalation-check`
   (`research/money-requests.md`).
5. What the record already holds is named by file, not repeated. The neighbors the issues name: 0250 (an unskilled laborer's earnings)
   and 0275 (a skilled craftsman against a laborer), the wages a figure stands beside; 0260 (hiring a horse or a porter), 0280 (carrying
   goods by water against by land) and 0281 (how far goods traveled before carriage priced them out) for #29; 0205 (smiths and farriers,
   *kajiya*), 0306 (a smith's earnings) and 0263 (arrows, the 1727 Qing arms rulings) for #30; 0315 (what a city household bought that a
   farm household made) for #31. Other neighbors by title, this spec's list, unread: in the money section, 0259 (a night at an inn), 0272
   (fruit), 0276 (a kitchen knife), 0279 (charcoal), 0262 (sake by the shop and by the cup), 0337 (straw mats, rope and straw), 0339 (raw
   silk and iron where made against the city that used them); outside it, 0048 (draft oxen and horses and their byres), 0108 (stables),
   0128 (fodder grounds and hay stores), 0188 (relay stations and their stables), 0195 (stable yards and watering troughs), 0082 (carts,
   packhorses and river landings), 0201 (pawnshops), 0170 (a city's garrison and the armory), 0211 (teahouses, eating houses and drinking
   houses), 0180 (fish and produce markets at the landing), 0130 (market days and the market ground), 0183 (shops and trades), 0046
   (fruit trees in the farmyard) and 0325 (the sweet potato's spread). Which of these give a figure asked, and every hit of the searches
   below classified held or a false hit, is the plan's, from the passes' reading (this spec's choice: the searches return 180, 97 and 184
   questions, and reading them is the passes' work). Each search's terms carry the issue's own words for what it asks, save
   words that would match much of the record ("meal", "fish", "breeding") or another sense ("shinto", the religion), which this spec
   left out (its choice,
   for `spec-fidelity` to rule on). The searches, run
   2026-12-14, each `grep -lIiE '<terms>' research/questions/*.html | sed 's#research/questions/##; s/-.*//' | sort -u`:
   - #29, terms `\bhorses?\b|packhorse|pack-horse|warhorse|war horse|馬|\bmules?\b|donkey|\box\b|\boxen\b|牛|fodder|\bhay\b|\bbran\b|\bbeans\b|stabling|groom|shoeing|straw shoe|Nanbu|南部|Miharu|三春|horse fair|tea-horse|茶馬|post station`, returns 180:
     0004 0005 0006 0009 0010 0013 0014 0015 0016 0018 0023 0025 0026 0027 0028 0029 0030 0031 0033 0034 0037 0038 0039 0040 0042 0044
     0045 0047 0048 0052 0055 0058 0061 0063 0064 0066 0071 0073 0074 0077 0078 0079 0081 0082 0083 0084 0085 0086 0088 0093 0094 0095
     0096 0097 0098 0108 0109 0115 0116 0118 0119 0120 0121 0123 0125 0126 0127 0128 0129 0130 0131 0134 0135 0136 0137 0140 0142 0143
     0145 0147 0148 0149 0152 0155 0158 0162 0163 0164 0166 0168 0170 0171 0172 0173 0174 0176 0178 0183 0184 0185 0186 0188 0189 0190
     0191 0193 0195 0196 0197 0200 0201 0204 0205 0215 0220 0224 0225 0227 0248 0249 0251 0252 0253 0254 0255 0257 0258 0259 0260 0261
     0262 0265 0266 0268 0270 0273 0275 0278 0279 0280 0281 0282 0283 0285 0286 0288 0290 0299 0301 0302 0303 0304 0305 0306 0307 0311
     0312 0318 0321 0323 0324 0325 0326 0329 0332 0333 0335 0336 0337 0339 0340 0341 0345 0353 0354 0355 0356 0357 0358 0359;
   - #30, terms `\bswords?\b|katana|wakizashi|\bblades?\b|\bsmiths?\b|shinshinto|新刀|新々刀|Hon.?ami|本阿弥|origami|折紙|tamahagane|玉鋼|\bsteel\b|togishi|研師|polisher|scabbard|\bhilt|guard maker|tsuba|鍔|\bdealers?\b|armou?r|okegawa|桶側|helmet|甲冑|具足|munitions|second-hand|\bpawn|質屋|ronin|浪人|刀|arms ruling`, returns 97:
     0005 0024 0029 0031 0038 0039 0045 0061 0063 0064 0068 0073 0074 0077 0087 0088 0093 0097 0098 0099 0104 0113 0115 0118 0123 0131
     0137 0138 0139 0142 0143 0148 0155 0163 0164 0165 0166 0170 0173 0183 0188 0190 0191 0192 0193 0197 0198 0200 0201 0203 0205 0207
     0208 0209 0210 0213 0214 0232 0233 0249 0250 0251 0252 0260 0263 0264 0266 0267 0270 0273 0275 0276 0279 0281 0282 0293 0304 0305
     0306 0307 0308 0312 0315 0316 0318 0320 0323 0335 0336 0337 0339 0340 0344 0352 0355 0357 0359;
   - #31, terms `\bsoba\b|蕎麦|udon|饂飩|night stand|rice balls?|握り飯|skewer|\beels?\b|鰻|tempura|天麩羅|dumpling|sweet potato|焼芋|eating house|street food|\bstalls?\b|peddler|vendor|grocer|\bcarts?\b|振売|棒手振|charcoal|sushi|basket|\bfruits?\b|apple|persimmon|\bpears?\b|mandarin|蜜柑|peach|plums?\b|melon|loquat|枇杷|grapes?\b|葡萄|yaoya|八百屋`, returns 184:
     0006 0010 0011 0014 0015 0017 0018 0020 0022 0023 0026 0027 0028 0031 0032 0033 0035 0036 0038 0039 0043 0044 0046 0048 0049 0051
     0053 0055 0057 0059 0060 0061 0071 0072 0075 0077 0078 0079 0080 0081 0082 0084 0085 0088 0089 0090 0091 0094 0101 0103 0105 0106
     0107 0108 0109 0113 0116 0117 0118 0119 0122 0123 0126 0127 0129 0130 0131 0132 0135 0136 0142 0144 0147 0152 0154 0155 0156 0157
     0158 0166 0170 0171 0174 0176 0178 0180 0183 0184 0185 0188 0190 0192 0193 0195 0197 0198 0199 0200 0204 0205 0208 0211 0218 0223
     0225 0232 0233 0237 0241 0247 0249 0250 0254 0256 0257 0258 0259 0260 0261 0262 0263 0265 0272 0273 0274 0275 0276 0277 0278 0279
     0280 0281 0282 0283 0286 0287 0288 0289 0290 0292 0293 0294 0295 0297 0298 0299 0300 0301 0302 0303 0304 0305 0306 0307 0308 0309
     0311 0312 0313 0315 0318 0319 0320 0321 0323 0324 0325 0326 0327 0328 0329 0333 0335 0336 0337 0339 0340 0344 0345 0353 0355 0356
     0358 0359.
6. The comparative rows #29 names - the medieval Lucca and Marseille horses (0.33-2 koku) and the Regency carriage horse (14.5 koku) -
   are comparative sources (`research/CLAUDE.md`, "Comparative money sources"): quoted as the ledger's rows where the canon is quoted,
   and never the answer to a Japanese or Chinese figure.

### Edge Cases

The issues state none of these; each is this spec's choice, for `spec-fidelity` to rule on.

- A price whose grade, kind or point of sale the source does not state (a horse not called farm, pack or war; a sword not called plain
  or fine; a meal whose seller is not named) is recorded as that and is not put under one of the issue's grades or kinds by this
  project.
- A source's animal, blade, armor, food or seller under another name (a Japanese or Chinese term the issue does not use) is recorded
  under the source's name; matching it to the issue's term is this project's, labeled.
- A sword's price is recorded mounted or as a bare blade as the source says; where it does not say, that is recorded, and it is not
  put under "mounted and ready to wear" (#30 Q1) by this project.
- A price per piece, dozen, basket or other measure (#31 Q3) is given in the source's measure first; a per-piece or per-dozen figure
  worked from it is this project's arithmetic, labeled. A fruit price without its month or season is recorded as such.
- A figure in mon, silver or koku is given first in its source's units; its conversion to sen or to laborer-days is this project's
  arithmetic, labeled, with the wage and the rate it rests on and their dates.
- A figure from outside the period asked (Japan before 1603, save #29 Q2's late Sengoku, or after 1868; China before 1368 or after
  1912) is given with its date and
  carries no verdict for the period.
- A text read only through machine reading of a scan or manuscript is cited only where the passage was read on the page image.

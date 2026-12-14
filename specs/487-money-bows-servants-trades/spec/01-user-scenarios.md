# 487 - User Scenarios & Testing

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar.

Each story is one issue and is tested alone: its reply on its issue is read, verified and closed without the other two.

### User Story 1 - diagram#26: each part of the bows question and each figure it needs has a verdict and a fragment (Priority: P1)

gm-assistant reads, on #26, for each part and figure, the fragment file, the verdict and what is still open, Japan first, then China:

- **Japan, Edo period**: what a bow (*yumi*, laminated bamboo and wood) cost at two grades -
  1. an ordinary bow such as a domain bought for its foot soldiers;
  2. a fine bow from a named bowyer (*yumishi*) that a samurai would own.
- **How many working days a bowyer put into one bow, and how long the bamboo was seasoned.**
- **What a bowstring (*tsuru*, hemp, resined) cost, ordinary and fine, and how many a working archer went through in a season.**
- **China**: the Qing official prices for bows and bowstrings (the issue: "the 1727 arms rulings that priced arrows may list them").
- **The figures, as the issue words them**: sen (or mon / taels / laborer-days) per bow and per string at each grade; bowyer-days per bow;
  strings per archer per year.

**Independent test**: the reply on #26 alone carries every part and figure above with a fragment file, a verdict and what is open.

### User Story 2 - diagram#27: each rank of household servant asked has a verdict and a fragment (Priority: P1)

gm-assistant reads, on #27, for each part and figure of the four questions, the fragment file, the verdict and what is still open, Japan
first, then China:

- **Q1, menservants of a samurai household, rank by rank**: what each rank was paid a year, with what board, lodging and clothing - the
  sandal-bearer and errand men (*komono*, *zoritori*), the *chugen*, the groom who kept and led the horse (*umatori*, *betto*), and the
  *wakato* who attended the master outside, carried the sword-bearer's part and received or announced callers; how the pay differed
  between a small bannerman's house and a great lord's; how many such men a household of a given stipend kept. China: the yamen and
  great-household servants of the Qing. Figures: sen (or ryo / monme / koku / laborer-days) a year for each rank, with board stated; men
  kept per household of a given stipend.
- **Q2, women in service, from the kitchen to the lady's rooms**: what women servants were paid a year in samurai and merchant households,
  by rank - the kitchen and scrubbing maid (*gejo*), the upper maid who served at table and waited on guests, the women of a great house's
  inner quarters (*oku jochu*) who attended the lady, kept her correspondence and received women callers; what they got besides coin
  (clothing, gifts at the seasons, a dowry or placement at the end of service). Figures: sen a year by rank, with board and the value of
  clothing and gifts where given.
- **Q3, the men who spoke for the household**: what the officer who managed a samurai house and represented it to callers and other
  households was paid - the *yonin* or house steward of a bannerman or small lord, the chief clerk who received guests; in a merchant
  house, the head clerk (*banto*) who dealt with customers and other houses for the master. Pay, allowances, and the pay as a share of the household's
  income. Figures: sen (or koku) a year, with allowances; share of the master's income.
- **Q4, tips, perquisites and the rise with years**: what servants received beyond wages (tips from callers and guests, the master's gifts
  at New Year and Obon, cast-off clothing); how much pay rose over years in the same house; whether service was by the year or half-year;
  what a good place meant against day labor. Figures: perquisites as a share of the cash wage (percent); the wage after ten years against
  the first year (ratio, plain number).

**Independent test**: the reply on #27 alone carries every part and figure of Q1-Q4 with a fragment file, a verdict and what is open.

### User Story 3 - diagram#28: each trade and grade asked has a verdict and a fragment (Priority: P1)

gm-assistant reads, on #28, for each part and figure of the four questions, the fragment file, the verdict and what is still open, Japan
first, then China:

- **Q1, carpenters by grade**: in Edo-period towns, what an apprentice (*deshi*) living in his master's house, a journeyman (*shokunin*)
  paid by the day, and a master builder (*toryo*) who ran a crew and took contracts earned; how much of a master's income came from his
  crew's work; how many years separated the grades. Qing China the same, the three grades (the issue: "the guild wage lists of carpenters
  and masons"). Figures: sen (or monme / mon /
  laborer-days) a day for the journeyman and master; the apprentice's keep and any pay a year; the master's income a year.
- **Q2, grooms and cartwrights**: what a groom or stableman earned who kept horses for hire, for a post station or for a merchant (not a
  samurai household's live-in groom, asked in #27 Q1); what a cartwright who built and mended ox-carts and hand-carts (*kurumadaiku*)
  earned a day. Figures: sen a day or a year for each, with board stated.
- **Q3, tutors and teachers**: what a *terakoya* teacher earned (fees per pupil, gifts at the seasons, pupils per school, income a year);
  what a tutor engaged by a samurai or merchant household to teach reading, calligraphy or the Classics was paid, and whether by the month
  or the year. China: the household tutor and the village school's master. Figures: sen a year for each; fees per pupil a year; pupils per
  school (count).
- **Q4, embroiderers and fletchers**: what an embroiderer (*nuihaku*, *nuishi*) earned a day or by the piece, in Kyoto's workshops and
  elsewhere, and what a fletcher (*yahagi*, *yashi*) earned a day - the maker's day, not the arrow prices 0263 found. Figures: sen a day
  for each (or by the piece, with the days a piece took).

**Independent test**: the reply on #28 alone carries every part and figure of Q1-Q4 with a fragment file, a verdict and what is open.

### Acceptance Scenarios (all three stories)

1. Each part and each figure carries one of the four verdicts of `research/money-requests.md` (ATTESTED, ATTESTED ONLY FOR, NOT ATTESTED,
   SILENT). A figure for a neighboring good, rank, trade, place or century is not an answer to the figure asked: that figure is SILENT, the
   nearest named, and a neighbor's figure never lifts the verdict of the one asked.
2. Each price or wage in sen, mon, silver or koku stands beside the same place and period's day wage, as each issue asks ("day wages" in
   #26 and #27, "unskilled day" in #28; diagram 0250, 0275), and says where that wage comes from. A figure that is a count, a ratio or a
   percent (strings a year, men kept, pupils, the ten-year ratio, perquisites' share) stands without one - EXCEPTION (this spec's, for
   `spec-fidelity` to rule on: a count or ratio has no unit to set beside a wage). EXCEPTION (this spec's, for
   `spec-fidelity` to rule on): where no wage of that place and period is found, the nearest wage stands beside it, named as of another
   place or decade, and the missing wage is listed under what is still open.
3. Japan comes first, then China, in each question, as each issue orders.
4. The canon each issue names beside it is quoted beside the history, never altered or applied to a figure: for #26, none on bows, the
   unskilled day 12.5 sen, the skilled day 17-34 sen, the samurai wakizashi's 1.5 koku; for #27, `setting/l7r.md`'s ranks and stipends
   (stipend = rank squared, in koku), the ledger's menial servant 0.7-1 koku and young steward ~3 koku, lady's maid 3-5 koku with board,
   lodging and clothing ("extrapolated, not researched"), merchant clerk 2.6-4.7 koku and shop manager up to ~45 koku, and the skill's
   rule that a household servant is paid less in coin because board and lodging come with the post; for #28, the skilled day 17-34 sen,
   Osaka carpenters ~1.8x their helpers, the horse, cart and driver at 35-55 sen a day (driver 13-20), none on teachers. Where the history
   contradicts the canon, the reply says so and the contradiction goes to the GM through `escalation-check` (`research/money-requests.md`).
5. What the record already holds is named by file, not repeated. Neighbors by title: in the money section, 0250 (an unskilled laborer's
   earnings) and 0275 (a skilled craftsman against a laborer), the wages a figure stands beside; 0263 (arrows); 0306 (a smith's earnings);
   0307 (a clerk, a guard or a skilled servant); 0311 (days a year a worker worked); 0260 (hiring a horse or a porter) and 0278 (carrying
   stone by cart and by porter); 0252 (a Regency English household's servants, tagged `subject=comparative,money`). Outside it: 0115
   (servants in a samurai household, how they were hired), 0091 (samurai residences), 0097 (staff rowhouses and barracks), 0113 (the office
   hall and its clerks), 0118 (samurai house lots and houses by rank), 0108 (stables), 0164 (drill grounds and archery ranges), 0170 (a
   city's garrison), 0183 (shops and trades), 0126 (laborers' housing and the master laborer's house) and 0206 (writing schools,
   *terakoya*). Which of these give a figure asked, and every hit of the searches below classified held or a false hit, is the plan's, from
   the passes' reading (this spec's choice: the searches return 36, 136 and 174 questions, and reading them is the passes' work). Each
   search's terms carry the issue's own words for what it asks. The searches, run 2026-12-14, each
   `grep -lIiE '<terms>' research/questions/*.html | sed 's#research/questions/##; s/-.*//' | sort -u`:
   - #26, terms `bowstring|bowyer|yumishi|弓師|弓弦|\byumi\b|\bbows?\b|archer|archery|弓|\btsuru\b|弦`, returns 36:
     0014 0019 0022 0029 0047 0057 0058 0059 0060 0104 0109 0123 0145 0147 0148 0156 0161 0164 0165 0166 0170 0173 0182 0205 0220 0222
     0224 0225 0261 0263 0282 0284 0320 0327 0340 0357;
   - #27, terms `servant|steward|maid|clerk|hokonin|奉公人|chugen|chūgen|中間|komono|小者|zoritori|草履取|wakato|若党|betto|別当|umatori|groom|sandal|errand|gejo|下女|jochu|女中|banto|番頭|yonin|用人|yamen|長隨|長随|家人`, returns 136:
     0001 0004 0005 0021 0030 0037 0040 0041 0045 0049 0064 0082 0085 0088 0090 0091 0092 0093 0095 0096 0097 0099 0101 0103 0104 0105
     0107 0108 0109 0111 0113 0114 0115 0116 0117 0118 0120 0121 0122 0123 0126 0128 0130 0133 0137 0138 0139 0140 0142 0143 0144 0145
     0152 0153 0154 0155 0159 0161 0163 0165 0166 0167 0168 0169 0170 0171 0173 0174 0179 0181 0182 0183 0185 0186 0188 0190 0191 0193
     0194 0196 0201 0203 0204 0205 0212 0215 0218 0221 0224 0227 0228 0230 0232 0233 0239 0243 0249 0250 0252 0253 0254 0259 0260 0261
     0262 0265 0271 0272 0273 0275 0282 0283 0286 0290 0295 0296 0303 0307 0308 0310 0311 0312 0313 0315 0316 0317 0319 0331 0334 0335
     0337 0338 0340 0342 0345 0358;
   - #28, terms `carpenter|大工|toryo|棟梁|journeym|shokunin|職人|apprentice|deshi|弟子|mason|木匠|guild|kurumadaiku|車大工|cartwright|wheelwright|groom|stableman|馬方|packhorse|post station|\bcart|driver|terakoya|寺子屋|tutor|teacher|school|塾|embroider|刺繍|nuishi|縫箔|fletcher|yahagi|矢師|矢作`, returns 174:
     0011 0015 0017 0027 0029 0031 0033 0034 0036 0041 0044 0047 0048 0050 0053 0054 0055 0064 0068 0070 0071 0081 0082 0084 0086 0088
     0089 0090 0091 0092 0096 0100 0101 0108 0113 0115 0116 0119 0120 0121 0122 0123 0124 0125 0126 0127 0128 0130 0131 0134 0135 0136
     0137 0138 0141 0142 0143 0145 0147 0148 0152 0153 0155 0156 0158 0159 0161 0162 0163 0165 0166 0167 0169 0170 0174 0176 0178 0183
     0184 0185 0186 0188 0189 0190 0192 0194 0195 0197 0202 0204 0205 0206 0208 0209 0210 0218 0220 0221 0222 0225 0226 0227 0228 0229
     0230 0232 0233 0234 0236 0238 0242 0243 0246 0247 0248 0250 0252 0253 0255 0256 0257 0258 0259 0260 0261 0262 0263 0264 0265 0266
     0267 0268 0269 0270 0271 0272 0273 0274 0275 0276 0277 0278 0279 0280 0281 0282 0283 0289 0292 0293 0295 0296 0298 0301 0305 0306
     0307 0311 0315 0318 0319 0320 0321 0324 0330 0334 0335 0337 0341 0343 0352 0355 0356 0357.
6. #27 names 0115 "the neighbor to read first": 0115 is read before any other neighbor is read or sorted, and before any #27 pass not yet
   started is briefed. The #27 pass already running is named as briefed without it. What 0115 holds for Q1 and Q4, and the sources behind
   those figures, are followed up by a later pass or listed as open. 0115 is named in the reply on #27 before any #27 question is written.
   0252 is a comparative source (`research/CLAUDE.md`, "Comparative money sources"): it is quoted as Regency England's ladder and never
   answers a Japanese or Chinese figure.

### Edge Cases

The issues state none of these; each is this spec's choice, for `spec-fidelity` to rule on.

- A price or wage whose grade, rank or point of sale the source does not state is recorded as that and is not put under one of the issue's
  grades or ranks by this project.
- A source's rank or trade under another name (a Japanese or Chinese term the issue does not use) is recorded under the source's name;
  matching it to the issue's rank is this project's, labeled.
- A wage paid with board, lodging or clothing is recorded with what the source says came with it; a value put on the board or the clothing
  is this project's arithmetic, labeled.
- A figure in mon, silver or koku is given first in its source's units; its conversion to sen or to laborer-days is this project's
  arithmetic, labeled, with the wage and the date it rests on.
- A figure for a samurai household's live-in groom found while working #28 Q2 goes to #27 Q1, and a hired groom's found while working
  #27 Q1 goes to #28 Q2 (the issue's own division, #28 Q2: "asked separately").
- A figure from outside the period asked (Japan after 1868, China after 1912) is given with its date and carries no verdict for the period.
- A text read only through machine reading of a scan or manuscript is cited only where the passage was read on the page image.

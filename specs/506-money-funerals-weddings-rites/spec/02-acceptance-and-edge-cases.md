# 506 - Acceptance Scenarios and Edge Cases

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The stories these scenarios test are in
[`01-user-scenarios.md`](01-user-scenarios.md).

### Acceptance Scenarios (both stories)

1. Each part and each figure carries one of the four verdicts of `research/money-requests.md` (ATTESTED, ATTESTED ONLY FOR, NOT ATTESTED,
   SILENT). A figure for a neighboring rite, class, sect, place or century is not an answer to the figure asked: that figure is SILENT,
   the nearest named, and a neighbor's figure never lifts the verdict of the one asked.
2. Each price, fee or gift stands beside the same place and period's day wage (0250 and 0275 where they hold it; 0288 for China), and says
   where that wage comes from. A count, a ratio or a percent stands without one (this spec's reading: a share has no unit to set beside a
   wage): the share each part of a funeral took (#34 Q1), the parishioners' share of a temple's income (#34 Q4), a dowry's share of a year's
   income or of wealth (#35 Q2). EXCEPTION (this spec's, as 504's): where no wage of that place and period is found, the nearest wage stands
   beside it, named as of another place or decade, and the missing wage is listed under what is still open.
3. Japan comes first, then China, in each question, as each issue orders.
4. The canon stands beside the history, quoted, never altered or applied to a figure. The issues name one line: #34 Q2 "the ledger's stone
   lanterns (0268: a pair 4 ryo 3 bu)"; every other question says "none". Where the setting holds a line on the thing that the issue does not
   name, that line is quoted as the canon's too, the issue's "none" as the issue's. The list below is a SAMPLE, known on 2026-12-22; the
   full search of `/host-l7r-repo/setting/` for each question's terms, its command and every hit classified as on the thing or a false hit,
   is the plan's. All in `/host-l7r-repo/setting/`:
   - `RokuganHistory.md` 1170-1171: "the adoption of cremation as the funeral custom of Rokugan" (#34 Q1, Q2), set beside 0238, which
     records cremation as the custom of only some regions of Japan;
   - `l7r.md`: the Ministry of Rites and the country monks record births, marriages and deaths (#34 Q4, #35 Q1); the two higan festivals,
     when families visit and clean the graves (#34 Q3); Obon, with its offerings and mortuary tablets (1495-1497; #34 Q3); cremators, and
     morticians, whose work is often done by monks (248-249; #34 Q1); the Temple of Bishamon's income table, donations and "income from
     performing religious services and ceremonies" among its lines (#34 Q4, #35 Q4); gempukku at 14, and the ages of adulthood, 60 and 80
     celebrated on Risshun (#35 Q3); the Temple of Benten's loans for weddings and dowries (#35 Q1, Q2); amulets worn at the Iris Festival
     (1435; #35 Q4); the "Soothsaying" section, fortunetelling and astrology in it (from 2342; #35 Q4);
   - `budgets.md`: a magistrate's and a governor's expected donations to temples and shrines (#34 Q4); a daimyo's religious patronage,
     ~3,000 koku (838; #34 Q4), and a daimyo's household line that includes gempukku ceremonies (844; #35 Q3).

   Where the history contradicts the canon, the reply says so and the contradiction goes to the GM through `escalation-check`
   (`research/money-requests.md`).
5. A figure the record already holds is answered by reference, named by file and not repeated (FR-009). What is marked SILENCE answers
   nothing: this feature searches and answers that part itself, the earlier silence named as a lead. The overlaps:
   - #34: 0271 (rites for the dead and a shrine's dedication; SILENCE: no fee for perpetual memorial; the mounds for the famine dead of
     1784-1785, a Fuzhou widow's coffin money), 0258 (a shrine's rites and furnishings; SILENCE: no fee for keeping a portion of the
     remains), 0268 and 0269 (stonework, lanterns and masons), 0257 (stonework and earthwork), 0229 and 0232 (village temples; how a temple
     earned its keep), 0235 to 0238 (burial and cremation grounds; SILENCE: no price in them), 0250, 0275 and 0288 (day wages).
   - #35: 0274 (an Ise agent's takings of 1813, a nearest figure; SILENCE: no price of a single amulet), 0258 and 0271 (SILENCE: no fee
     found for a priest's rites), 0261 (cloth and clothing), 0262 (sake), 0362 (women servants; SILENCE: no dowry found on leaving), 0364
     (what a servant got beyond the wage), 0250, 0275, 0288.

   Which of these give a figure asked, and every hit of the searches below classified held or a false hit, is the plan's (this spec's
   choice, as 504's). The searches, run 2026-12-22, each
   `grep -lIiE '<terms>' research/questions/*.html | sed 's#research/questions/##; s/-.*//' | sort -u`:
   - #34, terms `funeral|burial|buried|coffin|cremat|gravestone|graveyard|tombstone|\bgraves?\b|kaimyo|戒名|posthumous name|memorial (service|rite)|\bdanka\b|檀家|檀那|terauke|寺請|parishioner|葬|墓|布施|香典|kōden|koden|法事|年忌`,
     returns 85:
     0004 0005 0008 0013 0014 0023 0027 0028 0041 0042 0047 0053 0054 0057 0058 0059 0061 0064 0068 0069 0087 0090 0092 0096
     0099 0101 0104 0124 0137 0138 0139 0141 0147 0151 0156 0160 0165 0168 0175 0183 0191 0193 0195 0196 0200 0204 0209 0215
     0216 0217 0220 0221 0222 0223 0224 0225 0226 0227 0228 0229 0232 0233 0234 0235 0236 0237 0238 0241 0243 0245 0255 0257
     0258 0265 0269 0270 0271 0274 0276 0284 0296 0309 0320 0335 0353;
   - #35, terms `wedding|marriage|\bmarried off|betrothal|yuino|結納|dowry|dowries|trousseau|bride|婚|嫁|genpuku|元服|coming-of-age|coming of age|naming|birth\b|childbirth|miyamairi|宮参|sixtieth|還暦|kito|祈祷|祈禱|ofuda|omamori|amulet|talisman|御札|exorcis|divin(er|ation)|fortune-teller|yamabushi|山伏|修験|\bshugen`,
     returns 96:
     0001 0003 0004 0010 0012 0014 0029 0041 0046 0047 0053 0054 0056 0057 0060 0064 0082 0091 0093 0098 0108 0113 0115 0139
     0140 0143 0146 0147 0151 0156 0160 0165 0166 0167 0168 0169 0179 0181 0182 0193 0197 0221 0222 0224 0225 0227 0229 0232
     0233 0235 0236 0242 0243 0245 0249 0258 0262 0266 0269 0270 0271 0272 0273 0274 0279 0286 0287 0295 0296 0301 0307 0309
     0311 0312 0315 0316 0317 0318 0319 0320 0321 0323 0324 0328 0329 0335 0337 0340 0342 0352 0357 0358 0361 0362 0364 0365.

   "temple", "shrine", "gift", "feast" and "priest" are left out of the terms (this spec's choice: they match much of the record).
6. **Range and time** (FR-010). Each question shows its figures by period - Muromachi or Sengoku where one survives, the seventeenth
   century, the eighteenth, 1800 to the Restoration; for China, Ming and Qing by the source's own date - and by class of household, cheapest
   to dearest, and says which of these hold nothing.

### Edge Cases

The issues state none of these; each is this spec's choice.

- A set fee, a gift customary by rank, a ceiling set by a sumptuary order, a sum paid in an account book, a historian's average and a
  story's or a traveler's figure are each given as what they are, never blended. A ceiling on what a household might spend is not what it spent.
- What the household paid out and what it was given (incense money, wedding gifts) are two figures; where a source sets one against the
  other, that is given too.
- A total says what it holds; a part's share is given only of a total that names its parts. A share worked from an account is this
  project's arithmetic, labeled.
- A gift in rice, sake, cloth or labor is given in the source's measure; its price in coin, where the source gives none, is this project's
  arithmetic, labeled. So is every conversion to sen or to laborer-days, with the wage and the rate it rests on and their dates.
- A class is the source's own (a farmer's holding, a stipend, a shop's standing, a village post); matching it to the issue's classes is this
  project's reading, labeled.
- A rite under another name or another day than the issue's stands under the source's name. Whether a rite the issue names was held at all in
  a period, or by a class, is said where the source says it: a rite not yet held has no price, and that is not a silence.
- The bride-price in China and the betrothal gifts in Japan pass from one family to the other, and may come back in the trousseau: which
  family paid is always said, and one family's outlay never stands for the other's.
- A sect's or a temple's own list stands for that sect or temple.
- A figure from Muromachi or Sengoku Japan is within what the issues ask and carries its own verdict for that period; it never answers for
  Edo. A figure of Japan after 1868, or of China before 1368 or after 1912, is given with its date and no verdict.
- A text read only through machine reading of a scan or manuscript is cited only where the passage was read on the page image.

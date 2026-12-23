# 512 - Acceptance Scenarios and Edge Cases

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The stories these scenarios test are in
[`01-user-scenarios.md`](01-user-scenarios.md).

### Acceptance Scenarios (both stories)

1. Each part and each figure carries one of the four verdicts of `research/money-requests.md` (ATTESTED, ATTESTED ONLY FOR, NOT ATTESTED,
   SILENT). A figure for a neighboring material, good, finish, place or century is not an answer to the figure asked: that figure is
   SILENT, the nearest named, and a neighbor's figure never lifts the verdict of the one asked.
2. Each money figure (FR-008's list) stands beside the same place and period's day wage (0250 and 0275 where they hold it), and says where
   that wage comes from. A count, a ratio, a percent, a weight, an amount, a length of time or a distance stands without one (this spec's
   reading: it is no money figure): a kiln's output (#46 Q2), lime per ken of wall (#46 Q3), forest against city (#46 Q4), and the
   distances, days, ratios and thresholds of #47. EXCEPTION (this spec's, as 510's): where no wage of that place and period is found, the
   nearest wage stands beside it, named as of another place or decade, and the missing wage is listed under what is still open.
3. Japan comes first, then China, in each question, as each issue orders; #46 Q2 takes bricks for China first and tiles for Japan first. No
   question of the eight holds a figure from another society or cites its source: that stands in a question tagged
   `subject=comparative,money`, which the issue's question names by file (FR-011).
4. The canon each question names beside it is quoted beside the history, never altered or applied to a figure:
   - #46: Q1 "the ledger's shrine stonework (a pair of stone lanterns ~4 ryo 3 bu, 0268) and stone carriage (0278)"; Q2 "the ledger's
     shrine tile roofs (by roof area)"; Q3 "diagram#37 Q3 (plasterers' work), which asks the labor"; Q4 "the ledger's shrine timber lines
     (hinoki and zelkova, bought and sawn)";
   - #47: Q1 "none"; Q2 "the Han rule (0281); the ledger's stone carriage (0278)"; Q3 "the ledger's producer-to-market spreads
     (0339-0345)"; Q4 "none; it would set when `carry` answers "not traded here" instead of a price".

   Where the setting holds a line on the thing that the issue does not name, that line is quoted as the canon's too (this spec's choice, as
   510's). Those known, from `make canon` on 2026-12-23 with the terms `stone|bricks|brick|quarry|lime|plaster|timber|lumber|tiles`,
   `fresh fish|incense|firewood|charcoal|overland|perishable|transport cost|freight`,
   `physically transport|prohibitively|not available locally|through a caravan` and
   `quarries|transport|by sea|sea trade|shipped|high in price|extend the reach` (the list is not closed; the write session searches again
   for its own questions, and since `make canon` prints only a term's first 15 hits, a term with more, as `stone`, `charcoal`,
   `incense` and `transport` have, is searched again with narrower terms, so that every hit is seen):
   - #46 Q1, `setting/budgets.md` (l. 990): a waystation's road repair materials for about 10 miles of road, about 200 koku a year, "Stone,
     lumber, specialized tools, materials for bridge and culvert maintenance";
   - #46 Q1 and #47 Q2, `setting/l7r.md` (l. 922): an official "tasked with specifically purchasing and transporting stone from Asako
     quarries to the city of Toshi Ranbo to improve its fortifications", who profits if he can "find a way to transport the stone more
     cheaply";
   - #46 Q2, `setting/l7r.md` (l. 5787): a company encampment's buildings, "usually made of stone or clay/mud bricks"; and (l. 5811)
     Outsider Keep, "a large compound of brick buildings";
   - #46 Q4 and #47 Q2, `setting/l7r.md` (l. 7296): the Fox forest's lumber, "easily ten thousand koku of income per year just from what can
     be transported by cart, with significantly more being shipped downriver";
   - #47 Q1, `setting/l7r.md` (l. 5655): the Borrowed Scenery garden's lake, seeded with river and lake fish, is "the prince's personal
     fishery so that he can occasionally eat fresh fish";
   - #47 Q2, `setting/budgets.md` (l. 1062): "Premodern water carriage ran roughly 5-30 times cheaper than land carriage"; and (l. 620)
     "coastal clans like the Crane, who move goods by sea and cart only the last few miles, have little need of" canals;
   - #47 Q2, `setting/l7r.md` (l. 5254): the rice the Dorai supplied to Toshi Ranbo, "which they shipped yearly down the Drowned Merchant
     River";
   - #47 Q2 and Q4, `setting/budgets.md` (l. 1236): "Rokugan is ~1,000 by ~1,500 miles, and physically transporting grain over those
     distances would be prohibitively expensive";
   - #47 Q3, `setting/l7r.md` (l. 7061): "Fox Clan white charcoal commands a premium throughout the Empire";
   - #47 Q3, `setting/l7r.md` (l. 7358): the trades of Benten's temple are "small in volume and high in price: incense, lacquerware, fine
     silk";
   - #47 Q2, Q3 and Q4, `setting/RokuganHistory.md` (l. 411-419): a product "not available locally or from local merchants" must come by
     caravan or by trade over the seas; the "factors make any good gained through a caravan very expensive", and "sea trade is in general
     even more expensive, since sea travel is even riskier than caravan travel, and since their cargoes are subject to port duties". This
     conflicts with `setting/budgets.md` l. 1062 above and with 0280 (water at about a tenth of pack carriage): the reply on #47 says so,
     and the conflict goes to the GM through `escalation-check`, as below;
   - #47 Q4, `setting/RokuganHistory.md` (l. 404-409): "Local goods tend to be very affordable", and merchants who trade for goods from
     other merchants "can extend the reach of a domain to within the bounds of its Family, perhaps even its Clan", such goods being
     "slightly more expensive to buy";
   - #47 Q3 and Q4, `setting/l7r.md` (l. 7300, 7302): charcoal is "significantly easier to transport"; incense has "less overall demand but
     significantly easier transport costs" and is "highly sought after throughout the Empire".

   Where the history contradicts the canon, the reply says so and the contradiction goes to the GM through `escalation-check`
   (`research/money-requests.md`).
5. What the record already holds is answered by reference, named by file and not repeated (FR-009). The overlaps:
   - #46: 0278 (carrying stone, and the Qing rates for brick, lime and timber), 0280 (Jiangsu's boats of stone, brick and lime), 0257 and
     0269 (a torii and stonework finished, Osaka's stone wages of 1620, Oya's quarrymen), 0388 (a gravestone), 0255, 0256 and 0268 (a
     shrine's timber and roof), 0250 and 0275 (day wages), 0338 (what a rowhouse was built of), 0210 (Edo's timber yards); and, not landed on
     2026-12-23, feature 507's 0443 and 0451 (plastering and reroofing, the labor and what went into it) and 0441 and 0444 (carpentry
     repairs, a house's upkeep).
   - #47: 0281 (the Han rule; how far firewood, grain and other goods went), 0280, 0278 and 0355 (freight), 0282 and 0283 (tea and other
     famous goods far from home), 0292 (price gaps between cities), 0339 to 0345 (producer against market), 0352 (the wholesaler), 0279
     (charcoal), 0273 (salt), 0318 and 0319 (cotton); and, not landed, feature 508's 0413 (processed fish and how far it went), 0414 and
     0420 (what fish cost), and feature 510's 0449 (the fish wholesalers).

   0278 found no Edo-period rate for carrying stone, only Qing ones: the reply on #46 says so where it answers the GM's "then move", and
   points to #47 Q2 for whatever that finds. The pair of lanterns at 4 ryo 3 bu, which #46 cites to 0268, is written in 0269, and the reply names 0269.

   The numbers not landed were read off the page trees on 2026-12-23 and are reserved there. The parts answered by reference to them, and
   the replies those parts stand in, wait until each file has landed. If one does not land, or is silent on the part, this feature searches
   and answers that part itself.

   What the two issues share is written once: a stone's price at the quarry, by kind and size, is #46 Q1's, and what a stone cost delivered,
   and how far stone went, #47 Q2's; how far bricks and tiles were carried is #46 Q2's, and where the trade in them stopped, overland
   against water, #47 Q2's; what floating and carriage added to timber is #46 Q4's; a rate of freight is 0278's and 0280's (this spec's
   choice). Each names the other by file.

   Which of these give a figure asked, and every hit of the searches below classified held or a false hit, is the plan's (this spec's
   choice, as 510's). The searches, run 2026-12-23, each
   `grep -lIiE '<terms>' research/questions/*.html | sed 's#research/questions/##; s/-.*//' | sort -u`:
   - #46 Q1, terms `quarr(y|ies|ym[ae]n)|石切|石屋|石丁場|石工|石匠|flagstone|paving (stone|slab)s?|敷石|切石|大谷石|伊豆石|石垣|石料`, returns 49:
     0021 0027 0028 0052 0066 0072 0087 0090 0103 0104 0109 0120 0123 0125 0133 0136 0139 0142 0143 0145 0147 0150 0165 0176 0178 0183
     0190 0196 0219 0224 0233 0234 0255 0256 0257 0258 0268 0269 0275 0276 0278 0280 0331 0335 0360 0387 0388 0395 0402;
   - #46 Q2, terms `fired brick|bricks (cost|a thousand|per thousand)|磚|甎|煉瓦|瓦師|瓦屋|瓦窯|roof[- ]tiles?|tile kiln`, returns 21:
     0042 0087 0092 0135 0138 0148 0171 0174 0183 0185 0192 0203 0205 0233 0238 0256 0260 0276 0278 0280 0354;
   - #46 Q3, terms `slaked lime|quicklime|\blime\b|石灰|漆喰|shikkui|壁土|左官`, returns 28:
     0028 0037 0040 0042 0052 0092 0103 0107 0125 0126 0171 0183 0193 0197 0203 0244 0254 0257 0260 0262 0278 0279 0280 0335 0387 0388
     0399 0416;
   - #46 Q4, terms `timber (yard|merchant|dealer|cost|price)s?|(cost|price)s? of timber|木場|\bKiba\b|材木|杉木|木曽|木曾|\braftsm[ae]n`,
     returns 28:
     0017 0019 0066 0086 0135 0142 0176 0178 0183 0197 0210 0255 0256 0268 0278 0335 0356 0358 0365 0387 0390 0391 0397 0398 0399 0400
     0401 0402;
   - #47 Q1, terms `fresh (sea )?fish|salt(ed)? fish|dried fish|鮮魚|塩魚|塩鯖|鯖街道|乾魚|冰鮮|生魚`, returns 12:
     0039 0183 0249 0273 0288 0302 0352 0391 0399 0401 0402 0428;
   - #47 Q2, terms `great stones?|castle stones?|石船|firewood (went|came|sold|trade)|樵`, returns 15:
     0018 0023 0257 0275 0279 0281 0315 0355 0357 0387 0389 0390 0396 0397 0398;
   - #47 Q3, terms `incense wood|medicin(e|al)|薬種|沈香|人参|ginseng|indigo|藍玉`, returns 25:
     0009 0015 0046 0138 0167 0183 0209 0213 0233 0252 0254 0283 0293 0325 0327 0328 0329 0340 0342 0343 0344 0345 0353 0364 0394;
   - #47 Q4, terms `Th(ü|u)nen|value.to.weight|bulky goods|priced (them )?out|百里不販樵|千里不販`, returns 3:
     0280 0281 0292.

   "stone", "brick", "wood", "fish", "carriage" and "distance" alone are left out of the terms (this spec's choice: they match much of the
   record).
6. **Range over time and place** (FR-010). Each question shows its figures by period and by place, and by the kinds, finishes and sizes it
   names, and says which of these hold nothing.

### Edge Cases

The issues state none of these but the weight and the unsprung carts; each other is this spec's choice.

- "weight stated" (#46 Q1 and Q3): a price by the block, slab, bale or load says its size and weight as the source gives them; where the
  source gives a size alone, a weight worked from it is this project's arithmetic, labeled, with the density it takes.
- "Carts in the setting are unsprung" (both issues), "so a sprung coach's speed or a railway's reach is comparative only": no speed or
  distance of a sprung coach, a steamship or a railway answers any part.
- A price at the quarry, kiln or forest, a price at a city yard, a price delivered to a site and a rate an office allowed are four
  things, each named; none is subtracted from another of a different source or date, or of a different good, size or grade. Where one source
  gives the same good at both ends of its route, the difference may be given, labeled as this project's arithmetic and as everything added
  on the way (dealers' margins and dues included), not as freight alone. A price that includes carriage or laying says so.
- An official schedule's rate is what the state would allow, not what a buyer paid.
- Wall stone sold rough, a dressed block, a paving slab and a finished work (a lantern, a gravestone) are apart; a finished work's price
  answers none of the others.
- A timber's price is given with its length and section as the source has them, and says whether it is standing, felled, squared or sawn.
- A stone a lord was ordered to send as service had no price: what it cost him in men and ships is a cost, and a stone he bought is a
  purchase; each is named.
- One great stone of record is not a trade: it shows that a thing could be done, and never where a trade stopped.
- "Not traded" is said only where a source says so; that no source names a good at a place is SILENT, not proof of a limit.
- A limit in law (a ban on export from a domain, a barrier, a closed trade) is no limit of carriage, and is said apart.
- A distance is given in the source's unit and converted with the ri, li or stage of its place and date, labeled as this project's
  arithmetic; days on the road and distance are separate figures, and neither is worked from the other unless the source does.
- A ratio of prices is made from the same source, or from two of the same good, grade, unit and year or decade, and names both ends; a
  preserved form inland against the fresh form at the coast is set in a ratio only by the same weight or count.
- A proverb, a traveler's word, a merchant's handbook and a historian's reckoning are four things, each named; a proverb is no measurement.
- A price or freight is kept in the source's unit; every conversion to sen or laborer-days is this project's arithmetic, labeled, with the
  wage and the rate it rests on and their dates.
- A figure from Japan before 1603, or from China before 1368, carries its own verdict for that period and never answers for Edo, or for the
  Ming and Qing. A figure of Japan after 1868, or of China after 1912, is given with its date and no verdict.
- A text read only through machine reading of a scan or manuscript is cited only where the passage was read on the page image.

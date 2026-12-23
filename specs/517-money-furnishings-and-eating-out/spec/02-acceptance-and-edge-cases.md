# 517 - Acceptance Scenarios and Edge Cases

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The stories these scenarios test are in
[`01-user-scenarios.md`](01-user-scenarios.md).

### Acceptance Scenarios (both stories)

1. Each part and each figure carries one of the four verdicts of `research/money-requests.md` (ATTESTED, ATTESTED ONLY FOR, NOT ATTESTED,
   SILENT). A figure for a neighboring thing, grade, size, place or century is not an answer to the figure asked: that figure is SILENT,
   the nearest named, and a neighbor's figure never lifts the verdict of the one asked.
2. Each sum of money (FR-008) stands beside the same place and period's day wage (0250 and 0275 where they hold it), and says where that
   wage comes from. An interval in years, a count of pairs or days, or a share stands without one. ONE EXCEPTION (this spec's): where no wage
   of that place and period is found, the nearest stands beside it, named as of another place or decade, and the missing wage is listed
   under what is still open.
3. Japan comes first, then China, in each question. No question of the eight holds a figure from another society or cites its source: that
   stands in a question tagged `subject=comparative,money`, which the issue's question names by file (FR-011).
4. The canon each question names beside it is quoted in the REPLY beside the history, never altered or applied to a figure (this spec's
   choice: no fragment quotes it as a price of the past):
   - #54: Q1 "the ledger's rents"; Q2 "the ledger's cotton cloth"; Q3 "the skilled day"; Q4 "the travel rows (inns, post-station fares)";
   - #55: Q1 "street food (#31) and the unskilled day"; Q2 "the ledger's sake"; Q3 "the koku"; Q4 "entertainers' incomes (#19)".

   Where the setting holds a line on the thing that the issue does not name, that line is quoted as the canon's too (this spec's choice, as
   515's). Those known are from two searches of 2026-12-23, by a script, any case, over `setting/l7r.md`, `setting/budgets.md`,
   `setting/RokuganHistory.md` and `gm-assistant/setting/government.md` in `/host-l7r-repo`:
   - #54, terms `tatami|\bfutons?\b|bedding|\bshoji\b|sliding screen|\bchests?\b|tansu|umbrella|\bsandals?\b|\bgeta\b|\bclogs?\b|waraji|\bzori\b`:
     10, 3, 0 and 0 lines;
   - #55, terms `noodle|\bsoba\b|\budon\b|eating.house|restaurants?\b|tea ?-?houses?\b|\bgeisha|banquet|\bfeasts?\b|entertainers?\b|musicians?\b|\binns?\b`:
     57, 4, 2 and 0.

   A line of either not listed here speaks of another thing (a body's chest, a vow, a scene's place, a troupe of actors). The list is not
   closed: a write session searches again for its own questions. The lines:
   - #54 Q3, `setting/l7r.md` (l. 1439): "Most people carry umbrellas and straw capes for the next month", of the rainy season; (l. 1591)
     shoes and umbrellas among the goods made in the slack season; (l. 7393) "Some of the most important Fox libraries are a single lacquered
     chest";
   - #54 Q4, `setting/l7r.md` (l. 1591), as above, and (l. 2318) collections "in order to buy new sandals or undergarments or robes";
     `setting/budgets.md` (l. 1019): "a straw sandal is a consumable that wears through inside a day's travel", of a horse's; (l. 1021) the
     *waraji* they weave for themselves;
   - #55 Q1, `setting/l7r.md` (l. 276): "Noodlers" among the crafts;
   - #55 Q2 and Q3, `setting/l7r.md` (l. 5584, 5586, 5602, 5617): a large teahouse and restaurants at which the characters work or eat, one
     "for samurai"; (l. 7065) tea houses embarrassed by the guests they served; (l. 7141) a teahouse "which was really a drinking establishment"; `setting/budgets.md` (l. 149)
     "teahouses, theaters, restaurants, drinking houses" as a domain capital's;
   - #55 Q4, `setting/l7r.md` (l. 220, 222, 353, 359, 361): entertainers as a caste group, and that a domain capital has some "devoted to a
     particular establishment"; (l. 5260, 5454, 5611) geisha houses; `setting/RokuganHistory.md` (l. 800) "the illegal prostitution of
     geisha".

   Where the history contradicts the canon, the reply says so and the contradiction goes to the GM through `escalation-check`
   (`research/money-requests.md`).
5. What the record already holds is answered by reference, named by file and not repeated (FR-009). The overlaps:
   - **#54 Q1 and Q2**: 0444 (Edo, 1837: a mat re-covered by three grades of facing, an old cover turned over, a new mat base, a screen and a
     sliding door re-papered; a mat-stitcher's day; a shrine hall's re-coverings and re-paperings by year; two shops' yearly mats; and Edo's
     jail compound, January 1824: about 50 of its 145 edged mats and about 60 of its 114 rough ones re-covered each year's end, so a new
     cover every two or three years on average, and its covers' prices, about 5 monme an edged mat and 2.6 a rough one), 0441
     (four mats, new sliding doors and paneled shoji in a repair), 0337 (thin matting by the ten sheets; straw mats, which are not tatami),
     0259 and 0396 (bedding lent or hired at an inn and on a boat), 0308 (a troupe's hired bedding), 0264 (paper), 0261 (cloth and
     clothing), 0265 (rents). Not landed on 2026-12-23, in the page trees: 0485 (washing a hospital's bedding) and 0503 with 0505 (a pawned
     quilt in China). What these hold is named by file; #54 Q1 and Q2 write what they do not: a whole new mat, other grades, places and
     periods, the interval between re-coverings in a home, a shop or an inn and at other places and periods (0444 itself says "A jail is
     not a home"), a futon set bought or made, China's bedding.
   - **#54 Q3**: 0391 and 0392 (chests in a bride's goods), 0384 (what a palanquin cost, with its fittings), 0409 (China's sedan chairs).
     Not landed: 0494 (a chest's lock and a traveling box's metal fittings, feature 515) and 0497 (an umbrella's re-papering, feature 507).
     An umbrella mended is 0497's; a chest's lock is 0494's.
   - **#54 Q4**: 0337 says "No price was found" for straw sandals, and 0312 with 0335 that farm households made them; not landed: 0497 (new
     teeth for a pair of clogs). 0276, which the search below returns, is a false hit: its price list is of knives, and its one match is a
     note on a mender of *geta* teeth with no fee given. #54 Q4 writes the prices and the wear.
   - **#55 Q1**: 0377 (a night seller's noodles, a shop's soba cut by order in 1842, tea over rice and a fuller set meal at an eating house),
     0262 (an Edo soba shop's whole price board, Osaka's and Kyoto's, and the rise after 1865), 0378 (what a stall keeper earned), 0405
     (cookshop shares). #55 Q1 names these with their figures and writes what they do not hold: earlier years, other places, what came with a
     meal, and China's noodle shops and cookshops.
   - **#55 Q2**: 0262 (sake by the go at a tavern and a soba shop), 0259 (an inn's meals), 0377 as above.
   - **#55 Q4**: 0308 (what entertainers and troupes earned), 0266 (what a show cost to see), 0391, 0416 and 0417 (the food and feast of a
     wedding or funeral). A feast given at home for a rite is theirs.
   - Both: 0250 and 0275 (day wages), 0287 and 0277 (copper and silver), 0288 (China's day wage).

   What the issues' own questions share is written once (this spec's choice): a restaurant's dear meal is #55 Q2's or Q3's by the source's own
   ranking of the house. Where the source does not rank it, the meal is Q3's only if its price PER PERSON, as the source states it or as
   the bill divided by the number of guests the source gives, passes a skilled worker's week's pay (GUESS), and Q2's if not. A house placed
   in Q3 this way is this project's sorting, labeled as such, and does not by itself make the fine-restaurant figure ATTESTED. A bill with
   no guest count and no ranking stays under Q2, named as unsorted. Sake with a meal goes with the meal; a party's food and its entertainers
   are #55 Q4's where one bill holds both. A futon's cotton is #54 Q2's with the set.

   Numbers not landed are read off the page trees by the write session that needs them. If one does not land, or is silent on the
   part, this feature searches and answers that part itself.

   Which of these give a figure asked, and every hit of the searches below classified held or a false hit, is the plan's (this spec's
   choice, as 515's). The searches, run 2026-12-23 over this tree and every page tree, each
   `grep -lIiE '<terms>' research/questions/*.html | sed 's#research/questions/##; s/-.*//' | sort -u`:
   - #54 Q1, terms `tatami|omote-?gae|畳|疊`, returns 49:
     0081 0091 0093 0096 0097 0099 0101 0102 0104 0105 0106 0107 0108 0113 0126 0140 0143 0159 0165 0166 0183 0185 0204 0205 0213
     0217 0221 0238 0239 0259 0265 0276 0301 0320 0323 0334 0337 0338 0360 0367 0389 0396 0406 0412 0415 0421 0444 0470 0486;
   - #54 Q2, bedding, terms `futons?\b|bedding|quilts?\b|蒲団|布団|棉被|被褥|mattress`, returns 17:
     0010 0066 0185 0259 0261 0308 0319 0320 0392 0396 0470 0471 0476 0485 0503 0505 0511;
   - #54 Q2, paper, terms `shoji|sliding screen|障子`, returns 35:
     0051 0061 0082 0090 0095 0102 0117 0120 0121 0130 0164 0172 0185 0222 0227 0228 0229 0232 0234 0236 0239 0268 0273 0311 0334
     0359 0375 0386 0389 0390 0431 0441 0444 0479 0480;
   - #54 Q3, chests, terms `tansu|clothes chests?|portable chest|hasamibako|箪笥|簞笥|長持|挟箱|挾箱|衣箱`, returns 9:
     0066 0079 0361 0383 0384 0386 0391 0392 0494;
   - #54 Q3, umbrellas, terms `umbrellas?|からかさ|唐傘|番傘|雨傘|傘`, returns 13:
     0183 0205 0261 0311 0361 0379 0393 0409 0443 0444 0479 0480 0497;
   - #54 Q4, terms `waraji|\bzori\b|sandals?\b|\bgeta\b|clogs?\b|草鞋|草履|下駄|木屐|草鞵`, returns 29:
     0030 0040 0075 0081 0085 0095 0136 0183 0193 0201 0205 0276 0312 0313 0335 0337 0361 0364 0371 0372 0378 0379 0382 0384 0386
     0393 0426 0479 0497;
   - #55 Q1, terms `noodles?\b|\bsoba\b|\budon\b|meshiya|蕎麦|蕎麥|饂飩|うどん|飯屋|茶漬|eating houses?|cookshops?`, returns 33:
     0006 0017 0032 0088 0120 0158 0183 0184 0211 0233 0249 0259 0262 0265 0275 0276 0277 0295 0298 0299 0305 0307 0318 0359 0362
     0377 0378 0391 0405 0424 0470 0471 0472;
   - #55 Q2, terms `restaurants?|ryori-?ya|料理屋|料理茶屋|teahouses?|tea ?houses?|茶屋|酒楼|酒樓`, returns 24:
     0085 0088 0098 0099 0120 0126 0142 0158 0176 0183 0190 0211 0212 0233 0240 0262 0265 0327 0377 0403 0404 0405 0441 0460;
   - #55 Q3, terms `yaozen|八百善|平清|会席|會席`, returns 0;
   - #55 Q4, terms `geisha|芸者|藝者|entertainers?|玉代|揚代|courtesans?`, returns 13:
     0130 0156 0185 0212 0237 0305 0306 0307 0308 0309 0319 0437 0497.
   "mat", "paper", "box", "shoes", "meal", "party" and "music" alone are left out of the terms (this spec's choice: they match much of the
   record).
6. **Range over time and place** (FR-010). Each question shows its figures by period and by place, and by the grades, sizes and kinds it
   names, and says which of these hold nothing.

### Edge Cases

The issues state none of these; each is this spec's choice.

- A mat new, a facing alone, a facing put on, an old facing turned over, a mat base (*toko*) and thin matting sold by the sheet are six
  things. A mat's size (Kyoto's, Edo's) and its edging are given where the source has them.
- A re-covering paid by a shrine, a lord or a shop is that house's custom and no townsman's; who paid, landlord or tenant, is said where a
  source says it.
- A futon is a mattress (*shikibuton*), a quilt, a sleeping robe (*yogi*) or a set: each named as the source has it, with its stuff and the
  weight of its cotton; straw or paper bedding is named as that. Bedding hired, pawned, washed or given to a bride is no shop's price of a new
  set. A courtesan's display bedding is no household's.
- A shoji re-papered by a tradesman, the paper alone and a new shoji frame are three prices; a *fusuma* is named apart.
- A chest of drawers (*tansu*), a long chest (*nagamochi*), a clothes box (*tsuzura*, wicker) and a traveling box (*hasamibako*) are apart,
  each with its wood and finish; so are a chest and its lock.
- An oiled umbrella for rain, a parasol, a lacquered ceremonial umbrella and a straw hat or cape are apart; so are one bought, re-papered and
  lent.
- *Waraji*, *zori*, leather-soled *setta*, *ashinaka* and a horse's straw shoes are apart, and so are plain, thonged and lacquered *geta*.
  Prices by the pair, the ten pairs or the bundle say which.
- Days of wear say who walked, on what road and how far, or that the source does not say; a horse's straw shoe is no traveler's sandal.
- A price on a shop's board, a bill paid, a price an order forced down, a price in a story or a comic verse, a guidebook's price and an
  anecdote told later are apart, each named. A famous anecdote of one dear meal is no ordinary price of the house.
- A meal, a dish, a box lunch, a delivered tray and a whole banquet by the table are apart; a price per table is divided by its guests only
  where a source gives the seats, and the division is this project's arithmetic.
- An entertainer's fee by the incense stick, the hour, the half day and the evening are kept in the source's unit, with how long a stick
  burned where a source says; a share kept by the house or the agency, a tip and the room's charge are apart from it.
- A geisha, a licensed courtesan, a musician and a waitress are apart. A courtesan's price is named only to say it is not an entertainer's
  fee, or where one bill holds both.
- A price is kept in the source's unit; every conversion to sen or laborer-days is this project's arithmetic, labeled, with the wage and the
  rate it rests on and their dates.
- A figure from Japan before 1603, or from China before 1368, carries its own verdict for that period and never answers for Edo, or for the
  Ming and Qing. A figure of Japan after 1868, or of China after 1912, is given with its date and no verdict.
- A text read only through machine reading of a scan or manuscript is cited only where the passage was read on the page image.

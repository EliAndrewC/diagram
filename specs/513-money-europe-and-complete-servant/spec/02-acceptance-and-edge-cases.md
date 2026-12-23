# 513 - Acceptance Scenarios and Edge Cases

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The stories these scenarios test are in
[`01-user-scenarios.md`](01-user-scenarios.md).

### Acceptance Scenarios (both stories)

1. Each part and each figure carries one of the four verdicts of `research/money-requests.md` (ATTESTED, ATTESTED ONLY FOR, NOT ATTESTED,
   SILENT), given for the European place and date the question names and marked comparative. A figure for a neighboring city, decade, coin,
   trade or post is not an answer to the figure asked: that figure is SILENT, the nearest named, and a neighbor's figure never lifts the
   verdict of the one asked. #48 Q2 itself allows "the nearest series (Florence ...)" where Lucca and Marseille hold none: the verdict then
   reads ATTESTED ONLY FOR Florence.
2. Each wage says whether food, lodging or clothing came with it, by what day or year it was paid, and how many days a year were counted
   where a year is given; each basket says which of Allen's it is (the bare-bones or the respectable one, under the name its source uses)
   and lists its goods and amounts; each coin says its weight, its fineness and the year of the standard.
3. A sum of #49 stands as the book gives it. Beside the pay, fares and prices of #49 stands the laborer's day wage of #48 Q1, named by
   file, once that question stands in the same tree or has landed; until then the reply on #49 says that it waits (this spec's choice:
   the issue says "The pound converts through the London 1820s era once diagram#48 gives one"). No question gives a European sum in sen,
   zeni or koku (FR-007).
4. The canon each question names beside it is named in the REPLY, never altered and never set in a ratio in a fragment (this spec's choice:
   `research/CLAUDE.md` keeps a comparative source off a koku's value, a Rokugani price and the maps):
   - #48: Q1 "the reference era Kyoto 1745-54 (`data/eras/kyoto-1745.json`) and its 12.5-sen laborer's day"; Q2 "the ledger's medieval
     rows (a horse or mule 330-2,000 sen; a common sword 7-53 sen)"; Q3 "none"; Q4 "the skill's two dollar readings (goods dollars by the
     basket, wage dollars by the laborer's day) and the Tokyo 1882 era, the latest it holds";
   - #49: Q1 "the ledger's post-station porter (~1 sen a ri, 0260); diagram#33 (palanquins, couriers, ferries) and #41 (river fares)"; Q2
     "the ledger's live-in servant rows (0361-0364: the perquisites Japan gave) and the open diagram#32 (live-in and live-out pay)"; Q3 "the
     ledger's `feeding a horse for a day` (estimated) and the food rows"; Q4 "the ledger's rents (3-6% of value, 0265) and the carpenter
     apprentice rows (0365)".

   The setting holds no line on European money (searched 2026-12-23, `make canon` with the terms `pounds
   sterling|shilling|florin|gaijin coin|foreign coin|livery|perquisite|apprentice|severance`; its one hit on coin is the "medina", Medin al
   Salaat's gold coin, which is no European money).
5. What the record already holds is answered by reference, named by file and not repeated (FR-009). The overlaps:
   - #48: 0297 (how far English prices and day wages moved, 1209-1914; no level of a wage), 0298 (how historians carry a basket into
     another time's money: welfare ratios, the Fisher index, MeasuringWorth), 0249 and 0286 (Bassino and Ma's basket at Kyoto and era by
     era), 0250 (the unskilled day wage in Japan and China), 0288 (China's baskets), 0299 to 0302 (the basket today; what was observed and what reconstructed), 0290 to 0294 (how steady prices
     were), 0287 and 0289 (the coins of Japan and China);
   - #49: 0252 (the book's wages by post, one country house's list, board wages, some perquisites and liveries), 0253 (the income division,
     servants by income), 0254 (its few prices, the bread act, the grain examples, posting by the mile), 0267 and 0310 (London's players);
     and for the canon beside, 0260, 0361 to 0365, 0371 (what a horse cost to keep), 0380 to 0382.

   What the issue asks and those pages already hold in part (the lady's footman's wage, the man cook's premium, the 10 shillings a head, the
   dairy maid's rates, the bread rule, the grain examples) is named by file and extended with what they lack, never written twice.

   What the two issues share is written once: the laborer's day, the coins and the rents of London in the 1820s are #48 Q1's; every figure
   out of The Complete Servant is #49's.

   Which of these give a figure asked, and every hit of the searches below classified held or a false hit, is the plan's (this spec's
   choice, as 510's). The searches, run 2026-12-23, each
   `grep -lIiE '<terms>' research/questions/*.html | sed 's#research/questions/##; s/-.*//' | sort -u`, its terms on one line:
   - #48, terms `florin|\bsovereigns?\b|shilling|sterling|livre|guilder|welfare ratio|bare-bones|MeasuringWorth|price index`, returns 25:
     0137 0138 0143 0234 0250 0252 0253 0254 0267 0283 0289 0290 0291 0292 0294 0297 0298 0311 0360 0361 0368 0369 0373 0374 0379;
   - #49 Q1, Q2 and Q4, terms `Complete Servant|board wages|perquisite|\bvails\b|\blivery\b|hackney|sedan chair|watermen|ticket
     porter|indenture|heriot`, returns 11: 0115 0120 0252 0253 0254 0310 0335 0363 0364 0368 0391;
   - #49 Q3, terms `gallons? of milk|pounds? of butter|(hay|oats|barley) (a|per) (day|horse)|(curing|salting)
     (meat|bacon|ham|beef|pork)|weekly wash|still-room|weight lost`, returns 3: 0252 0253 0254.

   "wage", "basket", "coin", "rent", "servant" and "horse" alone are left out of the terms (this spec's choice: they match much of the
   record).
6. **Range** (FR-010). Each question of #48 shows its figures by place and by dated year and says which cells hold nothing.

### Edge Cases

The issues state none of these but the sprung carriages and the altered quotes; each other is this spec's choice.

- "carts and carriages are unsprung, so hackney and mail-coach figures are comparative at most" (#49, of the setting): the hackney table is
  recorded with the word that its coaches were sprung.
- The book prints satire and quoted advice among its chapters: a passage that mocks what servants do is given as satire, never as custom
  attested, and a passage the book quotes from another says whose it is where the book does.
- A figure the book uses to work a table or an example of reckoning is no price of 1825, and is said to be an example (0254 does so).
- What the book advises, what it says is usual, what a law or tariff lays down and what one household did are four things, each named.
- The old wine, ale and Winchester measures and the imperial ones the book tells of differ: a gallon or bushel is given as the book has it,
  and a conversion is this project's arithmetic, labeled.
- "The wage bill as a share of income (percent)" (#49 Q4) is given where one household's wages and income stand together; a share worked
  from two places in the book is this project's arithmetic, both ends shown.
- A money of account is not a coin: a lira, a livre or a pound is given by the coin that stood for it in the year named, and a florin's rate
  in soldi by its year. Gold and silver money moved against each other: no rate is carried to another year.
- Grams of silver a unit of account, as a historian's file has them, are the file's; a figure worked from a coin's weight and fineness is
  this project's arithmetic. Where a pound may be read in gold or in silver after the recoinage, both readings are given, each named.
- An average over years is given with its span and never set as the figure of one year; the date asked (1500, 1650, 1750, 1820) and the
  years averaged are both shown.
- A basket built for one city with another's prices, or for one date with another's weights, says so. A family's basket and one adult's are
  apart.
- A wage in summer and in winter, in London and in the country, of a mason and of his laborer are apart.
- A rent of a room, of a cottage and of a gentleman's house are apart.
- A historian's statement that two baskets may be compared, the adjustment they make and this project's own arithmetic are three things.
- A figure after 1914 answers #48 Q4 alone.
- A text read only through machine reading of a scan is cited only where the passage was read on the page image; a spreadsheet is cited by
  its sheet, row and column.

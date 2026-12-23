<!-- page-load: kind=assertions -->
# Brief - feature 513, London in the 1820s and the method (diagram#48, Q1 and Q4). Session S1: write

You are a FRESH session for the record edits of one issue. Work in this tree (`/diagram/.worktrees/pages6`). The research record's `CLAUDE.md` applies to you above all, along with `research/money-requests.md`.

**FIRST, read `specs/513-money-europe-and-complete-servant/briefs/shared.md` whole**: the machine, the other queues, the rules of a figure and the procedure (its section 3) bind you and are not repeated here. Then `request.md` beside it, section "diagram#48, verbatim". With those and this brief you need not read the spec or plan. Your queue's letter is `a`; your handoff is `specs/513-money-europe-and-complete-servant/briefs/qa-handoff.md`. The issue's Q2 and Q3 are queue B's: leave them.

**What is asked.** Each part and each figure gets its verdict. Q1 keeps London and the southern countryside APART throughout, and names every cell that holds nothing; Q4 gives the method first, then each region.

- **Q1**: "for London about 1820-1830, and for the southern English countryside where the Complete Servant's country houses stood: the cost of Allen's subsistence (and respectability) basket in pounds, shillings and pence; an unskilled building laborer's and a craftsman's day wage; the coins by gold and silver content after the 1816-21 recoinage (the sovereign, the shilling); a room's or a cottage's rent." Figures: "basket cost a year (shillings); laborer's and craftsman's day (pence); grams of silver and gold a shilling and a pound; rent a year."
- **Q4**: "are Allen's European baskets and Bassino & Ma's Asian ones close enough to compare directly (bread or oats against rice by calories; cloth, fuel, lighting and rent), and what adjustment do economic historians make? From what date is an ordinary price index into modern money sound - the industrial era, the 1870s gold standard, the 20th century - and how is the switch made without a jump?" Figures: "the stated adjustment between the baskets (ratio or method); the date from which a consumer price index is used, with its source."

**What it is for** (the GM): "doing an apples for apples comparison instead of just using ... a blind inflation adjuster calculation". gm-assistant builds an era for London out of your basket, laborer's day, coins and rent, and picks its method from Q4. So say plainly which basket is the like of which; and convert nothing yourself.

**Canon beside the history**, for the HANDOFF alone, never in a fragment: Q1 "the reference era Kyoto 1745-54 (`data/eras/kyoto-1745.json`) and its 12.5-sen laborer's day"; Q4 "the skill's two dollar readings (goods dollars by the basket, wage dollars by the laborer's day) and the Tokyo 1882 era, the latest it holds". The setting has no line on European money (searched 2026-12-23).

**Your pass** (leads, not citations: test each reading), in `specs/513-money-europe-and-complete-servant/passes/`: `a-london-1-basket-wages-coins-rent.md` (Q1), `a-london-2-method-and-index.md` (Q4), `a-london-3-searches-and-leads.md` (addresses, cautions, leads).

**What other questions hold** is named by file, never repeated: 0297 (how far English prices and day wages moved; it gives no level of a wage), 0298 (welfare ratios, the Fisher index with its 1.17, 1.12 and their mean, MeasuringWorth's several answers), 0291 (today's official indexes, Japan's from 1971 among them), 0249 and 0286 (the Kyoto basket, era by era), 0288 (China's), 0250 (day wages there). Q4 extends 0298 and starts where it stops: the PAIRING of the baskets, the ratios by calories, the date, the splice. 0298 and 0249 are standing pages: a fault in them is for the handoff.

**Both archive searches are owed: KEY=513a-1 (Q1), 513a-2 (Q4)**, on hold; `launch.md` holds them. Your SILENTs and NOT ATTESTEDs are PROVISIONAL while they are, and the handoff says so.

**Cautions over the whole pass.**
1. **Its spreadsheet row numbers are one short**: they count from 0. In `london.xls`, sheet "Prices", 1825 is row 575 as a reader sees it (DM575 = 2.671, checked 2026-12-23). Count from 1, and read the year in column A each time.
2. A spreadsheet is read with Python's `xlrd` (an `.xlsx` with `openpyxl`), a PDF's text with `pdftotext`; 0297's notes show how a cell is cited. For each mean, your note names the sheet, the column, the first and last row and the arithmetic.
3. Copies of the files may still stand under `/tmp/l7r-pass/513-a/raw/`: archive from the ADDRESS first, then read the archived copy.
4. Every figure marked "sum" is the pass's arithmetic: do it again, and label it this project's.

**What to test, source by source:**

Q1, the basket
- **Which basket.** The London file's index is Allen 2001's basket (Table 3), 1 being its cost at Strasbourg in 1745-54, 414.899 g of silver. That it is the "respectability" basket is the later papers' name for nearly the same list (2009 Table 5, "Respectable": beans 40 kg for 52 liters): say so, and give the goods and amounts of the table you cite.
- **Which column.** DM ("NEW CPI", silver) gives 1,041 g and 180 shillings a man a year as the mean of 1820-29 (recomputed: agrees); DO, "Extended with Feinstein", and DQ in pence come out 3 to 4 percent lower. Use DM throughout, say so, and give DQ's sum once as the second figure. The all-cities laborers' file, which queue B uses, carries a third for London, lower still (996 g).
- Prices behind it: many are institutions' purchases, some filled by interpolation. A year (1822: 165s.; 1825: 195s.) stands beside the mean, and is called the file's figure for that year.
- **The family**: three baskets, and 5 percent for rent, are Allen's conventions, each cited; the pounds are arithmetic.
- **The bare-bones basket in the 1820s: SILENT.** The printed cost is 213 g for London about 1750 (`allen-2009-china-wages`, Table 5, which stands; its goods, Table 4, whose grain that paper misprints as rice: take the 155 kg of oats from Table 5). The pass's two reconstructions (69s. and 92s.) may be given as this project's arithmetic with what parts them, the price of oats against retail oatmeal; neither is a verdict. Allen 2013's 10 pounds is a FAMILY's at Ealing in the 1790s.
- **A basket for the southern countryside: the pass did not say it, and it is SILENT.** Allen's laborers' file (queue B's: do not cite it) has an Oxford wage column and an Oxford price index empty for the 1820s (read 2026-12-23). London's is the nearest: name it as London's.

Q1, the wages
- London's 60d. and 36d. stand unchanged in the file from 1819 to 1852: one institution's rate (Greenwich Hospital's, through Schwarz, as Allen 2017 says), not the town's yearly records. Beside them the price books (Bowley 1900 pp. 82-83: 1821 and 1831), which print what a builder may expect to pay. For JOURNEYMEN that may be the CHARGE to a customer (Allen 2017 on Elsam, 1827, a carpenter: 6s. 6d. charged, 5s. 6d. paid); the gap, he says, "did not apply to labourers", so a laborer's printed rate is not marked down as a charge.
- Southern England, building: 48d. and 32d., the same file, sheet "Wages", which also has a column "Agricultural Labourer", Southern England, 19d. in 1820 and 1825 (row 570, row 575): the pass missed it. Food or beer with the wage: say what each source says; where silent, say silent.
- Farm pay by county, 1824 (Bowley's folding table): averages of village returns by "a purely mechanical method", a WEEK's pay; a day's is arithmetic on six days. Read on the IMAGE: the scan's machine text turns "s." into "5" and misprints a parish sum. The Sussex year of 1827 (40 pounds 2s.) is one family's reckoning, wife and parish included.
- Clark's means (`clark-2006-gpih-england-prices-wages`, which stands): ALL England; neither London nor the south. His farm paper's Table 5 has the South East by winter day.
- Baskets in days of work (60, 36, 189) and 250 days a year are Allen's convention and this project's arithmetic.

Q1, the coins
- The shilling's weight and fineness in the Act of 1816 (66 to the troy pound, 11 oz 2 dwt fine): work 5.655 g and 5.23 g fine yourself.
- The sovereign: the pass has it only from Jevons, writing in the 1870s of the unchanged standard. **Try once** for the Mint indenture or the proclamation of 1817 (London Gazette); else say whose word it is.
- **Both readings of a pound, each named**: 20 shillings of coin hold about 104.6 g of fine silver; a pound bought 113 to 118 g on the market in 1820-30 (the standing Clark file, `clark-2006-gpih-england-prices-wages`, "main data sheet", "Grams of silver per £", CH the mint's and CI the market's, rows 622 to 632; no new key needed); the gold sovereign held 7.32 g of fine gold. After 1816 the silver coin was a token, and Allen's grams are the market's. This is what gm-assistant's conversion turns on: a short table.
- "the 1816-21 recoinage": say what came when (the silver coin of 1816-17, the sovereign of 1817), and of the return to paying notes in gold only what a page you read says.

Q1, the rents
- Bedfordshire, 1824: evidence before the Select Committee, from a local historian's corrected text (Eversholt's site): name the witness and the parish for each. Woburn's cheap ones are the DUKE's: 40 to 50 shillings, "some of them three pounds", against 4 pounds 10s. to 5 pounds from others. Bedfordshire is north of London: say so, for "southern".
- Clark's "Housing (s/year)" (71s., 1820-29) is all England's; the file says only that label, so call it an average house's rent only if Clark's paper does; cottages at 42 percent of a house is of charity lettings, 1800-39. Multiply neither into the other.
- A London room in the 1820s: SILENT. Nearest, from a speech of 1851 (Hansard, 8 April): a room in Snow's-rents, Westminster, 2s. 4 1/2d. a week in 1844; dock laborers' rooms, undated, 2s. to 4s., average 3s., and 1s. 6d. to 3s.; the 1760s house at Kensington. That London's rents hardly moved between is an inference: leave it out, or label it.
- **One try each**: the Rural Queries of 1834 (the yearly rent of cottages, parish by parish, for Surrey, Sussex, Kent, Hertfordshire); the 1824 Committee as printed; the Westminster survey of 1840.

Q4, the pairing
- **The point of the question**: Bassino and Ma matched their Asian baskets to the European basket they print as "Europe Allen (2005)" (208 kg of bread, no beer, soap, candles or fuel). They call it the one used in Allen (2001, 2005), but its goods are NOT those of Allen 2001's Table 3: show both lists. Read p. 233, Table 1 and Table 3 on the archived copy (`bassino-ma-2005`). Their printed pair, 1750-59: "England" 498 g, Kyoto basket A 326 g.
- **London in the 1820s on that basket**: 916 g, 158s. 6d. a man a year, is the pass's arithmetic, tested on 1750-59 (497.8 g against their printed 498). Work it again, both dates, with the quantities and columns shown; it is the London figure to set beside Kyoto A, and the page should say so before the 180 shillings is met. It is this project's arithmetic and no historian's.
- Bare bones with Japan B: "roughly equivalent" is in Allen and others, note to Figure 6 of the version PRINTED in 2011; the working paper that stands (`allen-2009-china-wages`) lacks it, so the printed one takes a key. For the rest cite the paper that stands. List where the two differ (fuel, cloth, oil).
- 236 g for Japan B rests on a note that misprints its basket's letter: 0249 or its notes say how; follow them.
- **The one stated ratio**: 1 kg of rice for 1.3 kg of bread, cooking fuel counted, 1.43 by calories (note to Table 5, p. 240). It turns WAGES into kilograms of bread: ATTESTED ONLY FOR that. The baskets are matched by calories and protein, and no ratio for adjusting one basket's cost to the other was found. Calories a kilo of rice differ by the paper (3510; 3570 in Allen 2004): each as its page has it.
- Allen 2004 on London and Canton in 1704: the price level 3.00 or 4.91 times by whose shares are used. One date, one pair of cities, a warning and no adjustment.
- Rent and fuel: 5 percent of the cost everywhere; 5 million BTU in northern Europe, 2 in Spain and Italy; no adjustment for Kyoto found: SILENT.

Q4, the date and the switch
- **No single date is stated by a source**: the official paper on the index from 1750 (ONS, 2004) grades its links by span. Its margins (15 to 25 percent for 1870-89, 5 to 15 for 1890-1913, 5 or less for 1914-38) are on the spending LEVELS; it says the price index's are likely much lower: never write them as the index's error.
- That 1914 is "the best supported" date is the pass's judgment: put what stands behind it (the official US series counted from 1913 or 1914; the UK's from 1947) and let the reader see that the choice is this project's.
- The three dates the issue names each get a verdict: "industrial era", "the 1870s gold standard" (no source read gives the gold standard as a reason; 1870 is where one series starts), "20th century".
- The Bank of England's calculator page: which index before 1750, to 1948, after. The Bank's spreadsheet that stands (`boe-2017-millennium-macroeconomic-uk`) is a DIFFERENT splice (0297): never give one's sources as the other's.
- **The splice**: both series at one shared date, one multiplied to meet the other (the BLS, as Officer quotes it; Officer's own words apart). "Use a decade's mean at the join" is the pass's advice: this project's, if given. Show the swing that makes it matter from the paper's own index (1822 and 1825 differ by about a third).
- Then "each region": the baskets of Japan and China by what stands in the record (0249, 0286, 0288, 0298), by file, and Japan's official index of today by 0291. **From what date a consumer price index is used for Japan, and for China, is asked, and neither the record nor the pass says**: search for each, in Japanese and in Chinese as well as English, one try at the least. Leads, from no page read: Japan's Statistics Bureau on the start of its index just after 1945, the Bank of Japan's page on carrying old sums into today's money and its prewar wholesale index, the consumer price estimates of the Long-Term Economic Statistics (Ohkawa and others) from the 1870s; for China the Statistics Bureau's index from the 1950s, and the cost-of-living indexes of Shanghai and Tianjin from the 1920s. Each gives its first year, who says it is sound and from when. This is what tells gm-assistant whether its Tokyo 1882 era can be carried by an index. A SILENT rests on that search and is provisional on 513a-2.

**The search's hits**, sorted in your handoff (shared.md, section 3, step 6), for Q1 and Q4. 25 questions on 2026-12-23: 0137 0138 0143 0234 0250 0252 0253 0254 0267 0283 0289 0290 0291 0292 0294 0297 0298 0311 0360 0361 0368 0369 0373 0374 0379. Terms: `grep -niE 'florin|\bsovereigns?\b|shilling|sterling|livre|guilder|welfare ratio|bare-bones|MeasuringWorth|price index' <file>`. New questions written since are sorted too.

## Your items

1. **What a year's goods, a day's labor, a pound and a roof came to in London and southern England in the 1820s** (Q1), a NEW question, its title asking what a reader would ask. Order: the basket, the wages, the coins, the rents; London, then the countryside, in each. Over the cap, it splits into basket and wages, and coins and rents.
2. **When may a European basket be set beside an Asian one, and from when does an ordinary price index do** (Q4), a NEW question. Over the cap, it splits there: the baskets, the index.

**New registry keys**, best first. **`allen-2001-great-divergence` is the FIRST you reserve, archive and commit** (nuffield.ox.ac.uk/media/2150/allen-greatdiv.pdf): queue B's every basket waits on it. Then `allen-london-prices-wages` (media/2139/london.xls), `bowley-1900-wages-uk`, `coinage-act-1816`, `jevons-money-coin-weights`, `eversholt-1824-labourers-wages`, `odonoghue-2004-cpi-since-1750`, `officer-cpi-data-study`, `boe-inflation-calculator`, `allen-2004-lockyer`: ten. **For the continuation**: Clark 2002 on housing, Clark on farm wages, Allen 2017, Hansard 1851, Allen and others as printed in 2011, Allen 2013, the Japanese and Chinese index pages, the Bank's Bulletin of 1994, the London Gazette of 1817, and what your tries find. The addresses are in the pass's third file. No finding is dropped for the cap. Standing: `bassino-ma-2005`, `allen-2009-china-wages`, `clark-2006-gpih-england-prices-wages`, `boe-2017-millennium-macroeconomic-uk`, `measuringworth-explaining-measures`. The two scholars' papers on Asia stand for the whole record and are not tagged `comparative`; every new European source is.

**The handoff ends with a table for gm-assistant's era**, each figure with its fragment and verdict: the 2001 basket, the basket that pairs with Kyoto A, the bare-bones one, the laborer's and the craftsman's day (London; the south), the shilling, the pound three ways, a cottage's rent, a room's; and from what date an index is used for Britain, the United States, Japan and China.

Implementation-check terms: Q1 `shilling|sterling|welfare ratio`, Q4 `price index|inflation|splice`.

Then follow shared.md's section 3 from step 1 to its end.

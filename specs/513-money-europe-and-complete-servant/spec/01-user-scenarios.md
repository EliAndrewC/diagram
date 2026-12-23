# 513 - User Scenarios & Testing

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The acceptance scenarios both stories share, the
neighbors, the searches and the edge cases are in [`02-acceptance-and-edge-cases.md`](02-acceptance-and-edge-cases.md).

Each story is one issue and is tested alone: its reply on its issue is read, verified and closed without the other. The region order is
the issue's for each question: England (#48 Q1); Italy, then France (Q2); Europe (Q3); "comparative method first, then each region" (Q4);
England 1825 (#49, all four).

### User Story 1 - diagram#48: each part of the four questions on European money and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, London (and southern England) in the 1820s**: for London about 1820-1830, and for the southern English countryside where the
  Complete Servant's country houses stood: the cost of Allen's subsistence (and respectability) basket in pounds, shillings and pence; an
  unskilled building laborer's and a craftsman's day wage; the coins by gold and silver content after the 1816-21 recoinage (the
  sovereign, the shilling); a room's or a cottage's rent. Figures: basket cost a year (shillings); laborer's and craftsman's day (pence);
  grams of silver and gold a shilling and a pound; rent a year.
- **Q2, medieval Tuscany and Provence**: for Lucca and Marseille in the 1300s (Smail's *Legal Plunder*), or the nearest series (Florence,
  which Allen and Goldthwaite cover): the florin and the silver money of account (*lira*, *soldo*, *denaro*; Provence's *livre*, *sou*,
  *gros*) by metal content; a laborer's day; a basket's cost. Figures: silver or gold grams per coin; laborer's day in local money; basket
  a year.
- **Q3, the other European cities a comparative source may come from**: which cities and periods Allen's (and successors': de Zwart, van
  Zanden, Malanima) basket and wage series cover - Amsterdam, Antwerp, Paris, Strasbourg, Madrid, Valencia, Vienna, Krakow, Florence,
  Naples - with each one's basket cost, laborer's day and coin content at a few dates (1500, 1650, 1750, 1820), so a future comparative row
  can name its era. Figures: per city and date, basket a year, laborer's day, grams of silver per unit of account.
- **Q4, where the method holds, and where a modern index takes over**: whether Allen's European baskets and Bassino & Ma's Asian ones are
  close enough to compare directly (bread or oats against rice by calories; cloth, fuel, lighting and rent), and what adjustment economic
  historians make; from what date an ordinary price index into modern money is sound - the industrial era, the 1870s gold standard, the
  20th century - and how the switch is made without a jump. Figures: the stated adjustment between the baskets (ratio or method); the date
  from which a consumer price index is used, with its source.

**Independent test**: the reply on #48 alone carries every part and figure of Q1-Q4 with a fragment file, a verdict, the cities, dates and
kinds found and empty, and what is open.

### User Story 2 - diagram#49: each figure and term of the four questions on The Complete Servant is quoted from the book, or SILENT where the book gives none (Priority: P1)

- **Q1, fares and tariffs (the appendix)**: the London tariffs the appendix prints: sedan chairs by distance and by time; porterage for
  loads up to 56 lb by distance, ticket porters and fines; watermen's fares by stage, oars against sculler, the whole boat against a seat
  to Chelsea and Windsor, ferrying and waiting time; letter postage by distance and weight, the two-penny post; hackney coach fares
  (sprung). Figures: pence per mile, per stage, per hour, per letter, with representative rows (cheapest to dearest).
- **Q2, pay beyond the wage, and the law of service**: what a servant got besides cash and on what terms: the cost of feeding servants in
  a great house; board wages and cottages, fuel and vegetables for gamekeepers and gardeners; livery by post and its forfeit on leaving;
  perquisites by post - the butler's, the cook's dripping and poundage, the dairy maid's piece rates, the lady's maid's tea and washing,
  cast clothes, christening gifts; vails and tradesmen's kickbacks; raises to keep a servant; tenure and characters; a servant's savings;
  the lady's footman's wage, the man cook's premium; the law on notice, wages owed and fines; and who does the household's work for pay in
  kind (charwomen). Figures: each in shillings (a week or a year) or as a share of the wage (percent), quoted.
- **Q3, household quantities**: the physical rates the book gives: a horse's daily ration of hay and oats, and grooms per horse; a cow's
  milk by season, butter per gallon, land and hay per cow; weight lost in boiling and roasting; salt and time to cure meat and how long it
  keeps; soap, fuel and the weekly wash; the bread rule and the grain prices of its worked examples; seasonal dear and cheap months for
  meat, poultry and vegetables; buying meat by the lot; and, lower priority, the still-room's bills of materials - sugar and fruit per
  batch of wine or preserve, rose water per pound of roses, months before a wine is drinkable. Figures: each as the book gives it (lb,
  gallons, acres, days, months), quoted.
- **Q4, an estate's accounts and the trades**: the land steward's sample journal - half-year and yearly farm rents, a heriot commuted, the
  saddler's and smith's half-year bills; idle cash lent to tenants at 5% and "sufficient to pay the wages of all the servants"; the
  one-gardener household and its paddock; stable staffing and helpers hired by the week; the apprenticeship indenture - term, premium,
  keep, restrictions. Figures: pounds and shillings as given; the wage bill as a share of income (percent).

The book's line numbers for each are in `request.md`, "diagram#49, verbatim".

**Independent test**: the reply on #49 alone carries every part, figure and term of Q1-Q4 with a fragment file and a verdict (SILENT where
a figure was asked and the book gives none), or names it as already held (its file), misread by the lead (what the book says) or not
reached and still open (FR-011).

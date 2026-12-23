# The GM's request, as written

Feature 513: money research, two of the requests the gm-assistant money session filed: European money through baskets and wages (diagram#48)
and a second pass over The Complete Servant (diagram#49), taken together because the pound's conversion comes from the first.

## 2026-12-22, about 10:20 AM Eastern: the standing approval

"For what it's worth, um, the Money Session is in the process of filing a number of other GitHub issues. So, can you keep an eye out for new GitHub issues being filed that are about more research for you to do? And then just kind of do those issues as they come up and as you have research slots for them? Because I have a whole bunch of research that I want to do this week, and so I would like that to be chugging along in the background as we do other stuff.  Thanks."

The grouping and the order are the session's choices.

## diagram#48, verbatim: Money research: European money through baskets and wages - London in the 1820s, medieval Tuscany and Provence, and the other cities our comparative sources come from

Filed 2026-12-22.

**[gm-assistant]** **Estimates logged before filing**: E0379-E0381

Asked by the GM (2026-12-22), in his words (dictated): *"when it comes to prices in something like 'The Complete
Servant,' which is gonna be in, like, shillings ... do we have similar things in place to make sure that we're doing
our price conversions with the same level of rigor? ... doing an apples for apples comparison instead of just using
... a blind inflation adjuster calculation ... I would have the same question about francs or lira or whatever
currency was in use, pound sterling, uh from other pre-modern sources ... if we're looking at, like, a 20th-century
source, then we can probably just mostly do a modern ... inflation-adjusted number."*

The money skill converts Japanese and Chinese money through per-era files (`data/eras/*.json`: Kyoto 1745, Edo 1830,
Beijing 1736, Canton 1835 and others): each era's coins by silver or copper content (0287, 0289), the cost of the
standard basket there and then (Bassino & Ma, 0249, 0286, 0288), and its unskilled day wage (0250). European money
has no era: every English comparative row (the Complete Servant's wages, 0252-0254) uses one flat rate, 145 sen a
pound, from an old spreadsheet; a wage anchor would give ~180. Medieval Lucca and Marseille rows (Smail, *Legal
Plunder*) use "1 florin ~ 8 zeni" with no derivation. Bassino & Ma built their Asian basket on Robert Allen's
welfare-ratio method, which Allen and others applied to London, Amsterdam, Paris, Florence and more; the same data
should let a European era stand beside the Asian ones.

### 1. London (and southern England) in the 1820s

- **Question**: for London about 1820-1830, and for the southern English countryside where the Complete Servant's
  country houses stood: the cost of Allen's subsistence (and respectability) basket in pounds, shillings and pence; an
  unskilled building laborer's and a craftsman's day wage; the coins by gold and silver content after the 1816-21
  recoinage (the sovereign, the shilling); a room's or a cottage's rent.
- **Figure needed**: basket cost a year (shillings); laborer's and craftsman's day (pence); grams of silver and gold a
  shilling and a pound; rent a year.
- **Canon beside it**: the reference era Kyoto 1745-54 (`data/eras/kyoto-1745.json`) and its 12.5-sen laborer's day.
- **Region order**: England.

### 2. Medieval Tuscany and Provence

- **Question**: for Lucca and Marseille in the 1300s (Smail's *Legal Plunder*), or the nearest series (Florence, which
  Allen and Goldthwaite cover): the florin and the silver money of account (*lira*, *soldo*, *denaro*; Provence's
  *livre*, *sou*, *gros*) by metal content; a laborer's day; a basket's cost.
- **Figure needed**: silver or gold grams per coin; laborer's day in local money; basket a year.
- **Canon beside it**: the ledger's medieval rows (a horse or mule 330-2,000 sen; a common sword 7-53 sen).
- **Region order**: Italy, then France.

### 3. The other European cities a comparative source may come from

- **Question**: which cities and periods do Allen's (and successors': de Zwart, van Zanden, Malanima) basket and wage
  series cover - Amsterdam, Antwerp, Paris, Strasbourg, Madrid, Valencia, Vienna, Krakow, Florence, Naples - and give
  each one's basket cost, laborer's day and coin content at a few dates (1500, 1650, 1750, 1820), so a future
  comparative row can name its era.
- **Figure needed**: per city and date, basket a year, laborer's day, grams of silver per unit of account.
- **Canon beside it**: none.
- **Region order**: Europe.

### 4. Where the method holds, and where a modern index takes over

- **Question**: are Allen's European baskets and Bassino & Ma's Asian ones close enough to compare directly (bread or
  oats against rice by calories; cloth, fuel, lighting and rent), and what adjustment do economic historians make? From
  what date is an ordinary price index into modern money sound - the industrial era, the 1870s gold standard, the 20th
  century - and how is the switch made without a jump?
- **Figure needed**: the stated adjustment between the baskets (ratio or method); the date from which a consumer price
  index is used, with its source.
- **Canon beside it**: the skill's two dollar readings (goods dollars by the basket, wage dollars by the laborer's day)
  and the Tokyo 1882 era, the latest it holds.
- **Region order**: comparative method first, then each region.

## diagram#49, verbatim: Money research: The Complete Servant (1825), a second pass - fares and tariffs, pay in kind, household quantities, estate accounts

Filed 2026-12-22.

**[gm-assistant]** **Estimates logged before filing**: none: an extraction check of figures already read out of a book in hand, not a question with an unknown answer

Asked by the GM (2026-12-22), in his words (dictated): *"Do we feel like we have mined it as thoroughly as we can for
data? ... it is, as you say, pre-industrial. So, that makes it extremely useful and reasonably applicable to our
setting ... could you look through 'The Complete Servant' ... and then figure out what stuff in it we want to extract
that isn't already in our notes? 'Cause, like, it's just such a good source."* diagram#2 archived the book and checked
the first extraction (0252-0254: wages by post, the income division, servants by income, provisions mostly SILENT).
gm-assistant read the whole book again on 2026-12-22 and found about 500 things the first pass left out; the full list,
with book line numbers (Project Gutenberg #69487 plain text), is in gm-assistant's
`.claude/skills/money/complete-servant-leads.md`. The quotes there were altered by a spelling hook (dashes, British
spellings), so quote the book itself. Please check each figure below against the archived book, quote it, and record
it as COMPARATIVE (England 1825). The pound converts through the London 1820s era once diagram#48 gives one. The
setting's carts and carriages are unsprung, so hackney and mail-coach figures are comparative at most; sedan chairs,
porters, watermen and the post sit beside diagram#33 and #41.

### 1. Fares and tariffs (the appendix)

- **Question**: the London tariffs the appendix prints: sedan chairs by distance and by time (book 19955-19965);
  porterage for loads up to 56 lb by distance, ticket porters and fines (19968-19981); watermen's fares by stage, oars
  against sculler, the whole boat against a seat to Chelsea and Windsor, ferrying and waiting time (20015-20137);
  letter postage by distance and weight, the two-penny post (20140-20380); hackney coach fares (19270-19600, sprung).
- **Figure needed**: pence per mile, per stage, per hour, per letter, with representative rows (cheapest to dearest).
- **Canon beside it**: the ledger's post-station porter (~1 sen a ri, 0260); diagram#33 (palanquins, couriers,
  ferries) and #41 (river fares).
- **Region order**: England 1825 (comparative).

### 2. Pay beyond the wage, and the law of service

- **Question**: what a servant got besides cash and on what terms: the cost of feeding servants in a great house (~10s
  a head a week, 409-410); board wages and cottages, fuel and vegetables for gamekeepers and gardeners (398-405,
  17829-17846); livery by post and its forfeit on leaving (16100-16371, 17255); perquisites by post - the butler's
  (14744), the cook's dripping and poundage (9827-9869), the dairy maid's piece rates (12626), the lady's maid's tea and
  washing (10224), cast clothes, christening gifts; vails and tradesmen's kickbacks (1392-1550); raises to keep a
  servant (1291-1424); tenure and characters (1011-1026, 1313); a servant's savings (876-926); the lady's footman's
  wage (17092, not in the ledger), the man cook's premium (15872-15893); the law on notice, wages owed and fines
  (18971-19255). And who does the household's work for pay in kind (charwomen, 9903-9958).
- **Figure needed**: each in shillings (a week or a year) or as a share of the wage (percent), quoted.
- **Canon beside it**: the ledger's live-in servant rows (0361-0364: the perquisites Japan gave) and the open
  diagram#32 (live-in and live-out pay).
- **Region order**: England 1825 (comparative).

### 3. Household quantities

- **Question**: the physical rates the book gives: a horse's daily ration of hay and oats (footnotes at 22900-22904)
  and grooms per horse (17149-17497); a cow's milk by season, butter per gallon, land and hay per cow (12591-12620);
  weight lost in boiling and roasting (8600-8967); salt and time to cure meat and how long it keeps (8631-9437); soap,
  fuel and the weekly wash (12389-12500, 9647-9659); the bread rule and the grain prices of its worked examples
  (21487-21547); seasonal dear and cheap months for meat, poultry and vegetables (2450-2823); buying meat by the lot
  (2365); and, lower priority, the still-room's bills of materials - sugar and fruit per batch of wine or preserve,
  rose water per pound of roses, months before a wine is drinkable (2900-8521).
- **Figure needed**: each as the book gives it (lb, gallons, acres, days, months), quoted.
- **Canon beside it**: the ledger's `feeding a horse for a day` (estimated) and the food rows.
- **Region order**: England 1825 (comparative).

### 4. An estate's accounts and the trades

- **Question**: the land steward's sample journal - half-year and yearly farm rents, a heriot commuted, the saddler's
  and smith's half-year bills (14489-14518); idle cash lent to tenants at 5% and "sufficient to pay the wages of all the
  servants" (14456-14463); the one-gardener household and its paddock (17530-17535); stable staffing and helpers hired
  by the week (16030, 17452-17497); the apprenticeship indenture - term, premium, keep, restrictions (17885-18355).
- **Figure needed**: pounds and shillings as given; the wage bill as a share of income (percent).
- **Canon beside it**: the ledger's rents (3-6% of value, 0265) and the carpenter apprentice rows (0365).
- **Region order**: England 1825 (comparative).

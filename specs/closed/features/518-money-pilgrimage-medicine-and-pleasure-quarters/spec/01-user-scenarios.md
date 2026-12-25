# 518 - User Scenarios & Testing

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The acceptance scenarios the stories share, the canon, the
neighbors, the searches and the edge cases are in [`02-acceptance-and-edge-cases.md`](02-acceptance-and-edge-cases.md).

Each story is one issue and is tested alone: its reply on its issue is read, verified and closed without the others. The region order is
each question's own: "Japan first, then China (pilgrimages to Mount Tai and Putuo)" in #56 Q1; "Japan first, then China" in #56 Q2, #57 Q1
to Q4 and #58 Q1 to Q4; "Japan first" in #56 Q3 and Q4.

The issues ask their prices in "sen". The history gives them in its own money beside the laborer's day (FR-008): gm-assistant converts at
the laborer-day, as the issues say ("so it converts at the laborer-day").

### User Story 1 - diagram#56: each part of the four questions on pilgrimage and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, a day on the road**: a commoner pilgrim's ordinary day on the road: lodging, meals, sandals, ferries, tolls and tips, from surviving
  account books. Figure: the price per day, itemized where the sources allow.
- **Q2, a whole pilgrimage**: what a month-long trip (Edo to Ise and back, the usual detours included) cost one person, and how people paid
  for it. Figures: the price per trip; days taken.
- **Q3, at the shrine**: what the pilgrimage guides (*oshi*) charged for lodging, prayers and the amulets taken home, by grade. Figure: the
  price per pilgrim by grade.
- **Q4, pilgrimage clubs**: how much members of a pilgrimage club (*ko*) paid in a year, and how the club chose who went. Figures: the price
  per member per year; members per traveler.

**Independent test**: the reply on #56 alone carries every part and figure of Q1-Q4, by region as the issue orders them, with a fragment
file and a verdict for each thing the issue names (a day's lodging, meals, sandals, ferries, tolls and tips; a trip's whole cost, its days
and how it was paid for; a guide's lodging, prayers and amulets by grade; a club's yearly dues, its choosing and its members per traveler;
China's pilgrimages to Mount Tai and Putuo), and the periods, places and grades found and empty.

### User Story 2 - diagram#57: each part of the four questions on medicines and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, patent and household medicines**: the peddled *kusuri*, Toyama's placed-medicine boxes, temple remedies: what a packet cost, and what
  households spent on medicine in a year. Figures: the price per packet; the sum per household per year.
- **Q2, ginseng and imported drugs**: what Korean ginseng cost by weight against silver, and the common Chinese drugs. Figure: the price per
  momme by drug.
- **Q3, moxa, acupuncture and massage**: as treatments, what a session cost. Figure: the price per session.
- **Q4, a course of a physician's medicine**: what a week's course cost an ordinary townsman, separate from the visit. Figure: the price per
  course.

**Independent test**: the reply on #57 alone carries every part and figure of Q1-Q4, by region as the issue orders them, with a fragment
file and a verdict for each thing the issue names (a peddled medicine, Toyama's boxes, a temple's remedy, a household's year; Korean ginseng
and the common Chinese drugs by weight; a session of moxa, of acupuncture and of massage; a week's course without the visit), and the
periods, places, grades and kinds found and empty.

### User Story 3 - diagram#58: each part of the four questions on gambling and the pleasure quarters and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, gambling**: the stakes at a commoner's dice game (*cho-han*) and in a samurai's or merchant's game, and the cut the house (the
  *bakuto* who ran it) took. Figures: the stake by game and class; the house's cut as a share.
- **Q2, courtesans' fees by rank**: in the licensed quarters (Yoshiwara, Shimabara; China's courtesan houses), what an evening cost, with the
  house's and the teahouse's charges, from the lowest rank to the highest. Figure: the price per evening by rank, itemized.
- **Q3, buying out a contract** (*miuke*): what it cost to free a courtesan, by rank. Figure: the price per contract by rank.
- **Q4, indenture**: what a brothel or a broker paid a poor family for a daughter's term (often ten years), and how debt kept the term from
  ending. Figures: the price per contract; years of term.

**Independent test**: the reply on #58 alone carries every part and figure of Q1-Q4, by region as the issue orders them, with a fragment
file and a verdict for each thing the issue names (a commoner's stake, a samurai's or merchant's, the house's cut; an evening by rank with
the house's and the teahouse's charges; a buy-out by rank; an indenture's sum, its years, and the debt that kept it from ending; China's
gambling houses, courtesan houses, buy-outs and sales), and the periods, places, ranks and kinds found and empty.

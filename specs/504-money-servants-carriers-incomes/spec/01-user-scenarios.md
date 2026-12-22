# 504 - User Scenarios & Testing

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The acceptance scenarios all three stories share, the
neighbors, the searches and the edge cases are in [`02-acceptance-and-edge-cases.md`](02-acceptance-and-edge-cases.md).

Each story is one issue and is tested alone: its reply on its issue is read, verified and closed without the other two. Every question
is answered for Japan first, then Ming/Qing China as comparison, as each issue orders.

### User Story 1 - diagram#32: each part of the three servant questions and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, how many lived in**: in Edo-period towns and villages, what share of those in service (*hokonin*: menservants, maids, shop clerks
  and apprentices) lived in the master's house, and what share lived in their own households and came in (*kayoi*, the married clerk
  living out, the washerwoman or seamstress who came by the day); what share of a castle town's or a city ward's inhabitants were in
  service at all. Figures: live-in servants as a share of all servants (percent); servants as a share of inhabitants (percent), by kind
  of place (great city, castle town, village) where given.
- **Q2, the live-out servant's pay**: what a servant who lived out was paid, against one who lived in, for the same work: a married clerk
  or head clerk living out (*kayoi banto*) against his live-in juniors; a woman who came in by the day to wash, sew or cook; a manservant
  engaged without board; where a house paid cash in place of meals (board wages, rice or a food allowance in coin), the rate. Figures:
  sen (or ryo / monme / laborer-days) a year or a day, live-out beside live-in for the same post; the board-wage rate a day.
- **Q3, servants hired by the day or the season through a broker**: how much household service was bought short-term through placement
  brokers (*hitoyado*, *kuchiireya*): menservants hired for a lord's procession or a season (*watari chugen*), day-hired servants; what
  share of a samurai house's menservants came that way rather than by the year; what a day of such a man cost the house, with and without
  his food. Figures: sen a day (with board stated); the share of a house's menservants hired short-term (percent).

**Independent test**: the reply on #32 alone carries every part and figure of Q1-Q3 with a fragment file, a verdict and what is open.

### User Story 2 - diagram#33: each part of the four carrier questions and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, porters hired privately**: what a traveler or a household paid a porter hired privately, by the day or the job, outside the
  post-station fares - in town (carrying goods across a city) and on the road; what a porter (*ninsoku*, *kumosuke*) took home in a year,
  and how many days a year he found work. Figures: sen (or mon / laborer-days) a day and per ri; a porter's yearly income.
- **Q2, palanquins**: what a palanquin cost to hire - a commoner's open *kago* with two bearers, a station *kago* on the highways, a
  samurai's enclosed *norimono* with four or more bearers - per ri or per day, and what the bearers got of it; what a family's own
  palanquin cost to buy, and to keep its bearers. China: sedan chairs and their bearers under the Qing. Figures: sen per ri and per day by
  kind; the bearers' share (percent); a palanquin's purchase price.
- **Q3, letters and couriers**: what it cost to send a letter or a small parcel by the courier services (*hikyaku*: the shogunate's, the
  domains', and the town couriers' regular and express runs), by distance and speed; "Edo to Osaka ordinary and express is the anchor; a
  letter within a city or to the next town besides." China: the private letter offices, *minxinju*. Figures: sen per letter by distance
  and speed (days in transit stated).
- **Q4, ferries and river crossings**: what a ferry or a river crossing cost (the Oi river carried by hand or on a platform, ferries on
  the great rivers, a boat hired for a day on a river or a bay), and what ferrymen and boatmen earned. Figures: sen per person per
  crossing (and per horse or load); a boat and boatman for a day; a boatman's yearly income.

**Independent test**: the reply on #33 alone carries every part and figure of Q1-Q4 with a fragment file, a verdict, the periods and
classes found and empty, and what is open.

### User Story 3 - diagram#39: each part of the four livelihood questions and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, peddlers and small shopkeepers**: what a peddler (*furiuri*, *bote-furi*) took in a day and kept after his stock, and what a small
  shopkeeper's household income was in a year (a tobacco shop, a sundries shop, a noodle stand). Figures: sen a day net; sen a year per
  household. The peddler's and the stall keeper's day is diagram#31 Q2's as well (FR-009), which 488's third queue is to write: once that
  question exists, what it holds is answered by reference and this question adds what it does not; if it does not land, or leaves the
  peddler's day silent, this question searches and answers that part itself.
- **Q2, fishermen and sailors**: what a fishing household earned in a year (net owners against hired hands on a share), and a sailor on a
  coastal cargo ship. Figures: sen a year; the share system (percent to the boat owner).
- **Q3, miners, woodcutters and charcoal burners**: what a miner in the gold, silver and copper mines (Sado, Ikuno, Besshi) earned, and a
  woodcutter or charcoal burner in the hills, a day and a year. Figures: sen a day and a year.
- **Q4, women's work for pay**: what a woman earned at piecework - spinning and weaving cotton or silk at home, reeling silk, sewing - a
  day and a year, and what share of a household's income it made. Figures: sen a day; share of household income (percent).

**Independent test**: the reply on #39 alone carries every part and figure of Q1-Q4 with a fragment file, a verdict, the periods and
classes found and empty, and what is open.

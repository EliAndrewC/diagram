# 517 - User Scenarios & Testing

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The acceptance scenarios both stories share, the canon, the
neighbors, the searches and the edge cases are in [`02-acceptance-and-edge-cases.md`](02-acceptance-and-edge-cases.md).

Each story is one issue and is tested alone: its reply on its issue is read, verified and closed without the other. The region order is
each question's own: "Japan first" in #54 Q1; "Japan first, then China for bedding" in #54 Q2; "Japan first, then China" in #54 Q3 and Q4 and
#55 Q2 to Q4; "Japan first, then China (noodle shops and cookshops)" in #55 Q1.

The issues ask their prices in "sen". The history gives them in its own money beside the laborer's day (FR-008): gm-assistant converts at
the laborer-day, as the issues say ("so it converts at the laborer-day").

### User Story 1 - diagram#54: each part of the four questions on furnishings and footwear and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, tatami**: what a new mat cost by grade, and re-covering an old one with a new facing (*omote-gae*), and how often it was done.
  Figures: the price per mat new and re-covered; years between re-coverings.
- **Q2, bedding and shoji paper**: what a cotton-stuffed futon set cost, and re-papering a shoji screen. Figures: the price per set; the
  price per shoji panel.
- **Q3, chests and umbrellas**: wooden furniture and umbrellas: what a clothes chest (*tansu*), a portable chest and an oiled paper umbrella
  cost, plain and good. Figure: the price per item by grade.
- **Q4, footwear**: what straw sandals (*waraji*, *zori*) cost, and wooden clogs (*geta*), plain and lacquered; how many days sandals lasted
  on the road. Figures: the price per pair; days of wear.

**Independent test**: the reply on #54 alone carries every part and figure of Q1-Q4, by region as the issue orders them, with a fragment
file and a verdict for each thing the issue names (new mat by grade, re-covering, its interval; futon set, shoji panel; clothes chest,
portable chest, oiled umbrella, each plain and good; *waraji*, *zori*, *geta* plain and lacquered, days of wear), and the periods, places,
grades, sizes and kinds found and empty.

### User Story 2 - diagram#55: each part of the four questions on eating out and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, noodle shops and eating houses**: a noodle shop (soba, udon) and a cheap eating house (*meshiya*): what a bowl or a set meal cost,
  and what came with it. Figure: the price per bowl or meal.
- **Q2, ordinary restaurants**: an ordinary restaurant (*ryori-ya*) and a teahouse with food: what a meal per person cost, with and without
  sake. Figure: the price per person.
- **Q3, fine restaurants**: a fine restaurant (the Yaozen class): what a meal per person cost, and what made it expensive. Figure: the price
  per person.
- **Q4, a banquet with entertainers**: what a party cost per guest with geisha or musicians hired by the hour, and how the entertainers were
  paid. Figures: the price per guest; the entertainer's fee per hour or session.

**Independent test**: the reply on #55 alone carries every part and figure of Q1-Q4, by region as the issue orders them, with a fragment
file and a verdict for each thing the issue names (soba, udon, a set meal and what came with it; a restaurant meal and a teahouse meal, each
with and without sake; a fine restaurant's meal and what made it dear; a party per guest, the entertainer's fee by the hour or session, how
they were paid; China's noodle shops and cookshops, restaurants, fine restaurants and banquets), and the periods, places, grades and kinds
found and empty.

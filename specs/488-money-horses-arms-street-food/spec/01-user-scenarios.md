# 488 - User Scenarios & Testing

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The acceptance scenarios all three stories share, the
searches and the edge cases are in [`02-acceptance-and-edge-cases.md`](02-acceptance-and-edge-cases.md).

Each story is one issue and is tested alone: its reply on its issue is read, verified and closed without the other two. Every question
is answered for Edo-period Japan first, then Ming/Qing China as comparison, as each issue orders.

### User Story 1 - diagram#29: each part of the four horse questions and each figure they need has a verdict and a fragment (Priority: P1)

gm-assistant reads, on #29, for each part and figure, the fragment file, the verdict and what is still open:

- **Q1, farm horses and packhorses**: in Edo-period Japan, what a farm horse cost, and a packhorse fit for road or post-station work,
  bought at a village or a horse fair (the fairs of Nanbu, Miharu and the other horse-breeding districts especially); what the breeding
  districts got for a young horse against what it sold for in the towns; oxen as a neighbor where horses are silent. China: a farm horse,
  mule or donkey under the Qing. Figures: sen (or ryo / monme / laborer-days) per animal, by kind; the breeding-district price against
  the town price (a ratio, a plain number).
- **Q2, warhorses**: what a samurai's riding or war horse cost, and a fine one from a famous district, under the Tokugawa (and late
  Sengoku where Edo is silent); what a domain paid for horses for its mounted retainers. China: the Qing army's horse prices and the
  tea-horse trade's prices on the frontier. Figures: sen per animal, ordinary and fine.
- **Q3, a horse's keep**: what it cost to keep a horse a year - fodder (hay, straw, beans, bran), stabling, shoeing with straw shoes, a
  groom's share; how a post station or a samurai household budgeted it. Figures: sen a year for a horse's keep, and its main parts.
- **Q4, a horse's working life**: how many years a working horse worked, and what an old horse sold for at the end. Figures: years (a
  count); an old horse's price as a share of a young one's (percent).

**Independent test**: the reply on #29 alone carries every part and figure of Q1-Q4 with a fragment file, a verdict and what is open.

### User Story 2 - diagram#30: each part of the four sword and armor questions and each figure they need has a verdict and a fragment (Priority: P1)

gm-assistant reads, on #30, for each part and figure, the fragment file, the verdict and what is still open:

- **Q1, swords, plain and fine**: in Edo-period Japan, what a plain katana and a plain wakizashi cost, mounted and ready to wear, from an
  ordinary smith or a sword dealer; a fine blade from a named smith (a *shinto* or *shinshinto* master); an old famous blade; how the
  sword appraisers' valuations (the Hon'ami *origami*) compared with prices actually paid. China: the Qing official prices for swords
  (the arms rulings) and a market sword. Figures: sen (or ryo / laborer-days) per sword, by grade and length.
- **Q2, the work in a sword**: how many smith-days (with helpers) went into a katana blade, and what the steel (*tamahagane*) cost per
  blade; what the polisher (*togishi*), the scabbard maker, the hilt wrapper and the guard maker charged; which share of a mounted
  sword's price was the blade. Figures: smith-days per blade (days); sen for the steel and for each finishing trade; the blade's share
  (percent).
- **Q3, armor, munitions to fine**: what a foot soldier's munitions armor (*okegawa-do*, the domain-issued sets) cost, and a samurai's
  full laced and lacquered armor with helmet, ordinary and fine; what a domain spent to arm its retainers. China: the Qing official
  prices for armor (cotton-and-iron coats, helmets). Figures: sen per set, by grade.
- **Q4, second-hand and pawned arms**: what a used sword or armor fetched from a dealer or a pawnbroker, against its new price; how often
  ronin and poor samurai pawned or sold their swords, and at what share. Figures: the second-hand price as a share of new (percent).

**Independent test**: the reply on #30 alone carries every part and figure of Q1-Q4 with a fragment file, a verdict and what is open.

### User Story 3 - diagram#31: each part of the three street food and fruit questions and each figure they need has a verdict and a fragment (Priority: P1)

gm-assistant reads, on #31, for each part and figure, the fragment file, the verdict and what is still open:

- **Q1, prepared food from stalls and peddlers**: in Edo and Osaka, what street and stall food cost, each food its own figure - a bowl of
  soba or udon from a night stand, rice balls, grilled fish or eel on a skewer, tempura, dumplings, sweet potatoes; and what a cheap
  eating house charged for a meal. China: the street food of Beijing and the Yangzi cities under the Qing. Figures: sen (or mon /
  laborer-days) per portion, each food.
- **Q2, the stall keeper's trade**: what a food stall keeper or peddler took in a day and kept after ingredients, charcoal and the stall's
  rent or license; how many portions a soba stand sold a night. Figures: sen a day taken and kept; portions a day (a count).
- **Q3, fruit, from carts, peddlers and greengrocers** (the GM's addition, dictated: *"please include fruit vendors on the street food
  though those might be for grocers instead of actual fruit carts or whatever street food"*): who sold fruit in Edo-period towns -
  peddlers with baskets or carts, greengrocers (*yaoya*), market stalls; what common fruit cost, each fruit its own figure - persimmons,
  pears, mandarin oranges, peaches, plums, melons, loquats, grapes; whether fruit was sold by the piece, the dozen or the basket, and how
  the price moved with the season. China the same. Figures: sen per piece or per dozen, by fruit and season; who sold it.

**Independent test**: the reply on #31 alone carries every part and figure of Q1-Q3 with a fragment file, a verdict and what is open.

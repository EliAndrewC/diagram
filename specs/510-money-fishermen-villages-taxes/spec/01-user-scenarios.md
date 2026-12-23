# 510 - User Scenarios & Testing

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The acceptance scenarios all three stories share, the
neighbors, the searches and the edge cases are in [`02-acceptance-and-edge-cases.md`](02-acceptance-and-edge-cases.md).

Each story is one issue and is tested alone: its reply on its issue is read, verified and closed without the other two. Every question is
answered for Japan first, then China, as each issue orders, except #44 Q1, which names Japan alone, and #44 Q2, which names China alone.

### User Story 1 - diagram#42: each part of the four questions on a fisherman's living and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, income against a farmer's**: what a fishing household made in a year - a boat-owning household, a hand fishing on a share of the
  catch, a net-owner's hired crew - and how that compared with a farming household in the same province; how much was eaten and how much
  sold; how a catch was divided (boat, net, crew shares). Figures: sen (or koku / laborer-days) a year by kind of household; fishing
  against farming (ratio, plain number); the shares of a catch (percent). What a fishing household earned is diagram#39 Q2's as well, and
  a net-owner's share against the crew's diagram#45 Q1's (FR-009): what their questions hold is answered by reference and this question
  adds what they do not.
- **Q2, the fishing year**: how seasonal fishing was - which months for which fish, how many days a year at sea, and what fishermen did the
  rest of the year (farming small plots, salt-making, seaweed, carrying, going away to work). Figures: days or months at sea a year; share
  of fishing households that also farmed (percent).
- **Q3, good years, bad years and the sea**: how much a fishing household's income swung from year to year (a sardine run that failed for
  years at a time), how often boats and men were lost, what a village did for a widow or a lost boat, and how deep in debt to the net-owners
  and wholesalers fishermen ran. Figures: the spread between good and bad years (ratio); boats or men lost a year per hundred.
- **Q4, women and the shore**: what women in fishing villages earned or produced - diving for abalone and seaweed (*ama*), selling fish
  inland, drying, salting and processing - and what share of a household's income it made. Figures: sen a day or a season; share of
  household income (percent).

**Independent test**: the reply on #42 alone carries every part and figure of Q1-Q4 with a fragment file, a verdict, the periods, places
and kinds found and empty, and what is open.

### User Story 2 - diagram#43: each part of the four questions on fishing villages and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, how big, and how many**: how large a coastal fishing village was - households, inhabitants, boats - against a farming village; how
  many such villages stood along a stretch of coast; what share of a coastal province's households fished; pure fishing villages against
  farming villages that also fished (*hanno hangyo*). Figures: households and boats per village (count); fishing households' share of a
  province (percent).
- **Q2, the right to fish**: who could fish where - Japan's village sea-tenure (the inshore grounds held by the village in front, the open
  sea shared, *iso wa jitsuki, oki wa iriai*), licenses for the great nets, fishing as a registered status; China's registered fishing
  households (*yuhu*) and boat registration; whether a man needed leave or a license to fish, and what it cost. Figures: the forms of right
  and license; a license's price (sen) where one was sold.
- **Q3, overfishing**: whether overfishing was a known problem before modern times - at sea, in bays, in lakes and rivers - and how it was
  handled: closed seasons, bans on fine nets or on certain methods, limits on boats or nets, Buddhist bans on taking life; any measured
  decline in a catch. Figures: instances with dates and places; any catch series showing a decline (numbers as found). "Japan first, then
  China; European cases (the herring, the Baltic) as labeled comparative", the latter in a comparative question of its own (FR-011). "A
  lake or a river is a different case from the sea; keep them apart."
- **Q4, quarrels over the grounds**: how villages fought over fishing grounds - lawsuits, boundary rulings, violence - what a settlement
  cost, and how newcomers were kept out. Figures: cases with their rulings; costs where given (sen).

**Independent test**: the reply on #43 alone carries every part and figure of Q1-Q4 with a fragment file, a verdict, the periods, places
and kinds found and empty, what is open, and where the European cases stand.

### User Story 3 - diagram#44: each part of the four questions on how fishermen were taxed and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, Japan**: how a fishing village was taxed under the Tokugawa - a sea tax (*kaisan nengu*, *ura-yaku*, *unjo* on fish), dues in fish
  or coin, a tax on each net or boat, labor service at sea for the lord - what it came to as a share of the catch's value, and how it
  differed by domain and over the period. Figures: the forms of tax; the burden as a share of a catch's value (percent); sen per net or
  boat.
- **Q2, China**: how fishermen were taxed under the Ming and Qing - the fishing tax (*yuke*) collected by the fishing-tax offices
  (*hebosuo*), taxes on boats and nets, the salt monopoly's hold on salting fish - and what it came to as a share of a catch. Figures: the
  forms of tax; the burden as a share (percent).
- **Q3, the wholesaler's cut and the indirect tax**: what the fish wholesalers (*uodonya*, *isaba*) and the fish markets took between the
  boat and the buyer - commission, advances and the debt that bound a village to one wholesaler - what the wholesalers in turn paid the
  lord (license dues, *myoga-kin*), and how much of a fish's city price reached the fisherman. Figures: wholesaler's commission (percent);
  fisherman's share of the city price (percent); the wholesaler's dues a year (sen).
- **Q4, evasion and payment in kind**: how much of a catch was eaten, bartered or sold outside the taxed market, and whether the
  authorities knew and allowed for it. Figure: any estimate of the untaxed share (percent). "Japan first, then China, then Europe as
  comparative": European fish tithes stand in a comparative question of their own (FR-011).

**Independent test**: the reply on #44 alone carries every part and figure of Q1-Q4 with a fragment file, a verdict, the periods, places
and kinds found and empty, what is open, and where the European tithes stand.

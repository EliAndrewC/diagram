# 512 - User Scenarios & Testing

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The acceptance scenarios both stories share, the
neighbors, the searches and the edge cases are in [`02-acceptance-and-edge-cases.md`](02-acceptance-and-edge-cases.md).

Each story is one issue and is tested alone: its reply on its issue is read, verified and closed without the other. Every question is
answered for Japan first, then China, as each issue orders, except #46 Q2, "China first for bricks, Japan first for tiles", and #47 Q4,
"Japan first, then China, then comparative".

### User Story 1 - diagram#46: each part of the four questions on building materials and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, stone**: what stone cost at the quarry, by kind and finish - rough stone for walls and castle ramparts (*ishigaki*), dressed
  blocks, paving slabs cut to size for roads and courtyards, granite against softer stones (Izu andesite, Oya tuff) - and what quarrymen
  and stonemasons (*ishiku*) earned; for China, the quarries that paved the imperial roads and city streets. Figures: sen per block, slab
  or load by kind and size (weight stated); a quarryman's and a mason's day.
- **Q2, bricks and roof tiles**: what fired bricks and roof tiles cost at the kiln and in a city, by the hundred or thousand, and how far
  they were carried; where bricks were used at all in Japan (rarely before 1868) against China (walls, houses, paving); sun-dried brick
  and rammed earth as the cheap alternatives. Figures: sen per thousand bricks and tiles, at the kiln and delivered; a kiln's output.
- **Q3, lime, plaster and clay**: what lime (burned from stone or shells), plaster and wall clay cost by the bale or load, and how much
  went into a length of wall. Figures: sen per bale or load (weight stated); amount per ken of wall.
- **Q4, timber**: what building timber cost at a city timber yard (Edo's Kiba, 0210) and near the forest - beams, posts and planks by
  species (cedar, cypress, pine, zelkova) and size - and how much floating and carriage added. Figures: sen per beam, post or plank by
  species and size; the price near the forest against the city (ratio).

**Independent test**: the reply on #46 alone carries every part and figure of Q1-Q4 with a fragment file, a verdict, the periods, places
and kinds found and empty, and what is open.

### User Story 2 - diagram#47: each part of the four questions on how far goods were traded and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, goods that spoil**: how far fresh sea fish was carried inland and still sold fresh (by runners, by boat, packed in ice or snow where
  any), and what was eaten inland instead - salted, dried or pickled sea fish, river and pond fish; how the price of salted or dried
  fish inland compared with fresh fish at the coast; the same for other goods that spoiled: fresh vegetables and fruit, tofu, fresh
  seaweed. Figures: distance or days a fresh good went (km or ri, days); the inland price of the preserved form against the coastal price
  fresh (ratio).
- **Q2, goods too heavy for their value: stone, firewood, grain**: where ordinary builders stopped using stone because it had to be carried
  too far, and what they used instead (timber, earth, clay, bamboo); how far firewood, charcoal, grain, bricks and tiles went overland
  against by water; where stone DID travel far, by water (the stones shipped from Izu for Edo Castle, the Grand Canal's stone cargoes),
  what one stone cost delivered, and who paid. Figures: overland and water distances beyond which each was not traded (km or ri); the
  delivered cost of a great stone by water (sen, against its quarry price).
- **Q3, goods light for their value: incense, medicine, tea, dyes**: which goods traded the length of the country because they were light,
  costly and kept well - incense and its woods, medicines, tea, dyes, paper, fine textiles - and how much their price rose from where they
  were made to the far end; whether there were places a robust trade still did not reach (the mountains, the far north). Figure: price at
  the far end against the maker's (ratio), by good and distance.
- **Q4, a rule of reach**: whether historians or contemporaries stated a rule for when a good stopped being carried - freight against value
  (the price a load could bear), shelf life in days, the share of the price carriage could take before a local substitute won. Figure: any
  stated threshold (carriage as a share of price, percent; days of keeping), with its source. "Von Thunen's rings and the economic
  historians' "value-to-weight" reckonings as labeled comparative" stand in a comparative question of their own (FR-011).

**Independent test**: the reply on #47 alone carries every part and figure of Q1-Q4 with a fragment file, a verdict, the periods, places
and kinds found and empty, what is open, and where the comparative rules stand.

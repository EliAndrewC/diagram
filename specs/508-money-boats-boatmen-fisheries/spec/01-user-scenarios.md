# 508 - User Scenarios & Testing

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The acceptance scenarios all three stories share, the
neighbors, the searches and the edge cases are in [`02-acceptance-and-edge-cases.md`](02-acceptance-and-edge-cases.md).

Each story is one issue and is tested alone: its reply on its issue is read, verified and closed without the other two. Every question is
answered for Japan first, then China, as each issue orders, except #45 Q2, which names Japan alone.

### User Story 1 - diagram#40: each part of the four boat and gear questions and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, small boats and fishing boats**: what a small boat cost new and second-hand - a one- or two-man rowboat or skiff, an inshore
  fishing boat, a larger fishing boat with a sail and a crew of five to ten - and how long it lasted, with what yearly repair. China:
  sampans and fishing junks. Figures: sen (or ryo / taels / laborer-days) per boat by kind and size; working life (years); upkeep a year.
- **Q2, river boats**: what a river cargo barge (*takasebune*), a river passenger boat (the Yodo river's thirty-koku boats between Fushimi
  and Osaka), and a ferry boat cost to build or buy. China: canal and river boats on the Grand Canal and the Yangzi. Figures: sen per boat
  by kind; how many passengers or how much cargo each carried.
- **Q3, sails, nets, oars and rigging**: what the gear cost - a sail (straw matting, and the cotton canvas that, the issue says, "replaced
  it from the 1780s"), oars and sculls, anchors, rope, and fishing nets from a hand net to a village's great seine; what share of a boat's
  or a fishery's capital was its nets. Figures: sen per sail, net or item, by size; nets' share of capital (percent).
- **Q4, shipwrights and boatyards**: what a shipwright (*funadaiku*) earned a day against a house carpenter, how many shipwright-days went
  into a small boat, and how boatyards were run (a master and his crew, paid by the boat or the day). Figures: sen a day; shipwright-days
  per boat by kind.

**Independent test**: the reply on #40 alone carries every part and figure of Q1-Q4 with a fragment file, a verdict, the periods, places
and kinds found and empty, and what is open.

### User Story 2 - diagram#41: each part of the four boatman and river questions and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, boatmen's pay**: what a boatman who rowed, poled or towed passengers and goods on a river earned - a day, a trip and a year - as a
  hired hand and as the owner-master of his own boat. China: boat trackers who towed upstream on the Yangzi and the Grand Canal, and boat
  families. Figures: sen a day and a year; owner-master against hand. What a ferryman or boatman earned is diagram#33 Q4's as well
  (FR-009): once feature 504's question on it exists, what it holds is answered by reference and this question adds what it does not.
- **Q2, fares**: what a passenger paid for passage on a river, by distance, downstream against upstream, regular boat against a boat hired
  whole (the Yodo river's Fushimi-Osaka boats, the Tone river, the Kamo and Takase canals in Kyoto); whether fares were fixed by the
  authorities, and how they moved over the period. Figures: sen per passenger per ri, downstream and upstream; a whole boat hired for a
  day. The boat hired for a day is diagram#33 Q4's as well, and is answered as Q1's overlap is.
- **Q3, how the river trade was organized**: who could run boats on a river - licensed boats in fixed numbers, guilds of boatmen, a lord's
  or a temple's privilege - and what a license or a boat's share cost; how an owner split a boat's takings with its crew. Figures: number
  of licensed boats on a river; price of a license or share (sen); owner's share of takings (percent).
- **Q4, dues on boats**: what boats paid the lord or the state - boat taxes (*funayaku*, *unjo* on boats), river tolls, fees at the river
  watch posts (0177). Figures: sen a year per boat; tolls per passage.

**Independent test**: the reply on #41 alone carries every part and figure of Q1-Q4 with a fragment file, a verdict, the periods, places
and kinds found and empty, and what is open.

### User Story 3 - diagram#45: each part of the four fishery questions and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, the great nets**: what a large net fishery cost to set up and run, and what it returned - the sardine seines of Kujukuri, the
  herring fisheries of Ezo, the bonito fisheries of Tosa and Satsuma: capital, crew, the net-owner's share against the crew's, a good year
  and a bad one. Figures: capital (sen); crew (count); the owner's share (percent); takings a season. The share between owner and hands is
  diagram#39 Q2's as well (FR-009): once feature 504's question on it exists, what it holds is answered by reference and this question adds
  what it does not.
- **Q2, whaling**: what the organized whaling groups of Kyushu and Kii (Taiji, Ikitsuki) cost to run, how many whales they took in a year,
  and what one whale was worth in oil, meat and bone. Figures: sen per whale; whales a season; men in a group. "Region order: Japan;
  European and American whaling as labeled comparative", the latter in a comparative question of its own (FR-011).
- **Q3, processing and the fertilizer trade**: what share of a catch was dried, salted, made into fish meal or fertilizer (*hoshika*) or
  into dried bonito (*katsuobushi*), what processing cost and added, and how far processed fish traveled. Figures: share processed
  (percent); price fresh against processed (ratio); sen per unit of the products.
- **Q4, what fish cost**: what common fish cost at the landing and in a city market - sardines, mackerel, sea bream, bonito, dried and
  salted fish, shellfish, seaweed - and how fish compared with rice and vegetables in a household's spending. Figures: sen per fish, per
  dozen or per weight; share of a household's food spending (percent).

**Independent test**: the reply on #45 alone carries every part and figure of Q1-Q4 with a fragment file, a verdict, the periods, places
and kinds found and empty, what is open, and where the European and American whaling stands.

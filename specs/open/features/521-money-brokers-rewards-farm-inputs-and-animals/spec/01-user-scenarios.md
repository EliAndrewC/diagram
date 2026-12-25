# 521 - User Scenarios, Testing and Edge Cases

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The acceptance scenarios the stories share, the canon, the
neighbors and the searches are in [`02-acceptance-and-neighbors.md`](02-acceptance-and-neighbors.md).

Each story is one issue and is tested alone: its reply on its issue is read, verified and closed without the others. The region order is each
question's own, quoted below.

The issues ask their prices in "sen". The history gives them in its own money beside the laborer's day (FR-008): gm-assistant converts at
the laborer-day, as the issues say ("so it converts at the laborer-day").

### User Story 1 - diagram#62: each part of the four questions on diviners, go-betweens and brokers and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1**: "Fortune-tellers and diviners: what did a street fortune-teller's reading cost, and a yin-yang diviner (*onmyoji*) choosing an auspicious day for a wedding, a move or a building?" Figure: "sen per reading or consultation." Region order: "Japan first, then China (fortune-tellers and geomancers)."
- **Q2**: "Geomancy: what did a geomancer charge to site a house or a grave?" Figure: "sen per consultation." Region order: "China first, then Japan."
- **Q3**: "Marriage go-betweens (*nakodo*): what were they given, by class, as a sum or a share of the dowry?" Figure: "sen per match, or a share of the dowry." Region order: "Japan first, then China."
- **Q4**: "Employment brokers (*kuchiire-ya*, *hitoyado*): what did a broker take for placing a servant or a laborer, from which side, and as what share of the wage?" Figure: "sen per placement or a share of the first year's wage." Region order: "Japan first, then China."

**Independent test**: the reply on #62 alone carries every part and figure of Q1-Q4, by region as the issue orders them, with a fragment file and a verdict for each thing the issue names (a fortune-teller's reading, a diviner's day for a wedding, a move and a building; a geomancer's house and grave; a go-between's gift by class, as a sum and as a share; a broker's take by side and as a share of the wage), and the periods, places, grades and kinds found and empty.

### User Story 2 - diagram#63: each part of the four questions on rewards, bounties and the watch and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1**: "Official rewards: what did the authorities pay for information leading to an arrest, and for capturing a wanted criminal, by the crime (theft, arson, murder, escape)?" Figure: "sen per reward by crime." Region order: "Japan first, then China."
- **Q2**: "Ransoms: what were kidnap ransoms in recorded cases, by victim's class?" Figure: "sen per ransom." Region order: "China first (where kidnap for ransom is well recorded), then Japan."
- **Q3**: "The watch: what did a town's night watchman (*bannin*, the clapper-man) earn, and what did a ward pay a year for its watch box (*jishinban*) and fire watch, per household?" Figure: "sen per month for the watchman; sen per household per year." Region order: "Japan first, then China (the night watch)."
- **Q4**: "Thief-takers and informers (*okappiki*): how were the magistrates' informal helpers paid, and by whom?" Figure: "sen per month or per case." Region order: "Japan first."

**Independent test**: the reply on #63 alone carries every part and figure of Q1-Q4, by region as the issue orders them, with a fragment file and a verdict for each thing the issue names (a reward for information and for capture, for theft, arson, murder and escape; a ransom by the victim's class; the watchman's month, the watch box's and the fire watch's year, a household's share; an informal helper's pay and who gave it), and the periods, places, grades and kinds found and empty.

### User Story 3 - diagram#64: each part of the four questions on farm inputs and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1**: "Purchased fertilizer: what did dried sardines (*hoshika*) and oil cake cost, and how much went onto a tan of rice or cotton a year?" Figure: "sen per bale; sen per tan per year by crop." Region order: "Japan first, then China (bean cake)."
- **Q2**: "Night soil: what did farmers pay towns for it, per household or per boatload, and who collected the money?" Figure: "sen per household per year; sen per load." Region order: "Japan first, then China."
- **Q3**: "Seed: what did seed rice and cotton seed for a tan cost?" Figure: "sen per tan." Region order: "Japan first."
- **Q4**: "Draft animals: what did hiring an ox or a horse with its driver for a day of plowing cost?" Figure: "sen per day." Region order: "Japan first, then China (water buffalo)."

**Independent test**: the reply on #64 alone carries every part and figure of Q1-Q4, by region as the issue orders them, with a fragment file and a verdict for each thing the issue names (dried sardines and oil cake by the measure and on a tan of rice and of cotton, and China's bean cake; night soil per household and per boatload, and who took the money; seed rice and cotton seed for a tan; an ox's and a horse's day of plowing with the driver, and China's water buffalo), and the periods, places, grades and kinds found and empty.

### User Story 4 - diagram#65: each part of the four questions on animals besides horses and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1**: "Oxen and water buffalo: what did a plow or cart ox cost, and its keep for a year?" Figure: "sen per animal; sen per year of keep." Region order: "Japan first, then China."
- **Q2**: "Chickens and eggs: what did a laying hen and eggs cost, and who ate eggs?" Figure: "sen per hen; sen per egg." Region order: "Japan first, then China."
- **Q3**: "Dogs: what did a guard dog, a hunting dog and a lady's lapdog (*chin*) cost?" Figure: "sen per dog by kind." Region order: "Japan first, then China."
- **Q4**: "Falconry: what did a trained hawk cost, its keeper's wage and its feed, and who was allowed to hunt with one?" Figure: "sen per hawk; sen per year of keep." Region order: "Japan first, then China."

**Independent test**: the reply on #65 alone carries every part and figure of Q1-Q4, by region as the issue orders them, with a fragment file and a verdict for each thing the issue names (a plow ox, a cart ox and a water buffalo, and a year's keep; a laying hen, an egg, and who ate eggs; a guard dog, a hunting dog and a lapdog; a trained hawk, its keeper's wage, its feed, and who might hunt with one), and the periods, places, grades and kinds found and empty.

### Edge Cases

The issues state none of these; each is this spec's choice.

- A street reading, a reading at the diviner's house, a day chosen, a house's plan judged, a grave sited and a prayer sold with any of them are
  apart. What a licensed diviner paid his superiors is no client's fee.
- A gift to a go-between in money, in cloth and in food are named each; a gift from both houses is not one house's. A tenth told in a story is a
  story's until a paper shows it.
- A broker's seal fee (for standing surety), his placing fee, the board he held back and what he kept of a lord's contract are four.
- A reward on a notice board, one a magistrate's paper promises and one paid are three; so are a share of a fine and a sum from the treasury. A
  rebel's or a foreigner's head priced in a war is named a war's.
- A captive of war bought back, a person kidnapped for ransom, one stolen for sale and one pledged for a debt are four; the last is 0482's.
- A gate keeper, a watch house's clerk, a fire watcher on a tower, a village guard and a hired night patrol are five, and what a keeper earned
  from his shop is no wage.
- A bale of dried sardines has no one size, and a price without its measure says so. Fertilizer bought, and grass, ash and dung of the farm's
  own, are apart. A year of petitions is a dear year.
- Night soil and urine are two goods. A price per head, per household, per privy, per boat and per load are five, and a landlord's take for a
  tenement is not a tenant's.
- Seed kept from the last harvest was not bought: its worth at the year's price is this project's arithmetic. Seed sown to a seedbed and the
  field it planted are two areas.
- An ox bought, rented by the season, borrowed for a day's plowing and paid for in days of work are four. A cow, a bull ox and a buffalo are
  apart, and so are a calf and a beast past work (0372's).
- An egg raw, boiled, by the piece and by the hundred; a hen laying, a cock, a dressed fowl; a duck's: each its own.
- A dog bred for sale, one trained, one taken by levy for hawk feed and one kept at public cost are four.
- A hawk caught wild, taken from a nest, trained, given and sold are five; a falconer's stipend may pay for more than the hawk.
- A price is kept in the source's unit; every conversion to sen or laborer-days is this project's arithmetic, labeled, with the wage and the
  rate it rests on and their dates.
- A figure from Japan before 1603, or from China before 1368, carries its own verdict for that period and never answers for Edo, or for the
  Ming and Qing. A figure of Japan after 1868, or of China after 1912, is given with its date and no verdict.
- A text read only through machine reading of a scan or manuscript is cited only where the passage was read on the page image.

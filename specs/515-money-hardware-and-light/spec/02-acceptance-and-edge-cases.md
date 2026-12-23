# 515 - Acceptance Scenarios and Edge Cases

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The stories these scenarios test are in
[`01-user-scenarios.md`](01-user-scenarios.md).

### Acceptance Scenarios (both stories)

1. Each part and each figure carries one of the four verdicts of `research/money-requests.md` (ATTESTED, ATTESTED ONLY FOR, NOT ATTESTED,
   SILENT). A figure for a neighboring thing, size, grade, place or century is not an answer to the figure asked: that figure is SILENT,
   the nearest named, and a neighbor's figure never lifts the verdict of the one asked.
2. Each sum of money (FR-008) stands beside the same place and period's day wage (0250 and 0275 where they hold it), and says where that
   wage comes from. An hour count, a count of nails, a weight or a share stands without one. ONE EXCEPTION (this spec's): where no wage
   of that place and period is found, the nearest stands beside it, named as of another place or decade, and the missing wage is listed
   under what is still open. The sum of a whole building's or fleet's nails stands beside its day wage like any other, and also beside the
   cost of the whole work where a source gives that.
3. Japan comes first, then China, in each question. No question of the eight holds a figure from another society or cites its source: that
   stands in a question tagged `subject=comparative,money`, which the issue's question names by file (FR-011).
4. The canon each question names beside it is quoted in the REPLY beside the history, never altered or applied to a figure (this spec's
   choice: no fragment quotes it as a price of the past):
   - #52: Q1 "the ledger's iron (iron tag) and the smith's inputs"; Q2 "the skilled day"; Q3 "the unskilled day"; Q4
     "knife-kitchen-ordinary";
   - #53: Q1 "the standard basket's fuel line"; Q2 "lamp oil above"; Q3 "the shrine builder's stone lanterns (0268)" (the pair priced is in
     0269, which 0268 names: both files are given); Q4 "the ledger's charcoal".

   Where the setting holds a line on the thing that the issue does not name, that line is quoted as the canon's too (this spec's choice, as
   514's). Those known are from two searches of 2026-12-23, by a script, any case, over `setting/l7r.md`, `setting/budgets.md`,
   `setting/RokuganHistory.md` and `gm-assistant/setting/government.md` in `/host-l7r-repo`:
   - #52, terms `\bnails?\b|\bspikes?\b|\bhinge|\block(s|smith)?\b|padlock|\bneedle|scissor|\bawls?\b|fish-?hook|\bkettle|\bpots?\b|cauldron|tinker|ironmonger`:
     13, 0, 0 and 0 lines;
   - #53, terms `\blamps?\b|\bcandle|lantern|brazier|hibachi|\bflint|\btinder|\boils?\b|firewood`: 31, 2, 0 and 0.

   A line of either not listed here speaks of another thing (a figure of speech, a name, a haunted candle-holder, a rite, a scene's light).
   The list is not closed: a write session searches again for its own questions. The lines:
   - #52 Q1, `setting/l7r.md` (l. 7346): in Fox lands iron and smithing belong to the Temples of Bishamon and Ebisu, "covering tools, nails,
     blades for the woodsmen and fittings for the carpenters";
   - #53 Q1 and Q2, `setting/l7r.md` (l. 7335, with 7374): "Candles, wax and lamp oil: the Temples of Benten and Hotei", and (l. 7358, 7359)
     candles among the trades of each; (l. 272) "Oil pressers" among the crafts; `setting/budgets.md` (l. 991) lamp oil and firewood among a
     staffed post's "Daily consumables", and (l. 1169) firewood among a camp's supplies;
   - #53 Q2, `setting/l7r.md` (l. 4359, 4364): a temple's officers who "couldn't afford the cost of the candles and lanterns necessary to do
     this work" before dawn or after dark, and one who works "by candlelight now that the Temple of Bishamon can once again afford candles";
   - #53 Q3, `setting/l7r.md` (l. 5675, 5677, 5679, 5693): a garden's stone lanterns by kind; (l. 7349) stone lanterns among the masons' work
     in Fox lands;
   - #53 Q4, `setting/l7r.md` (l. 3236): a brazier in a samurai's room; (l. 7359) charcoal among the Temple of Hotei's trades.

   Where the history contradicts the canon, the reply says so and the contradiction goes to the GM through `escalation-check`
   (`research/money-requests.md`).
5. What the record already holds is answered by reference, named by file and not repeated (FR-009). The overlaps:
   - **#52 Q4 against diagram#38 Q3** (feature 507, its queue C, not landed on 2026-12-23): #38 asks what "a mender of pots or umbrellas"
     charged, for a mender's price by the job. What its question holds is named by file, with the figure, and #52 Q4 writes the rest of the
     range by place and period, the traveling tinker's rounds and stock, China's, and whatever that question leaves silent. Where it has not
     landed when this feature's queue writes, what its passes hold (`specs/507-money-dues-upkeep-services/passes/`,
     `c-services-3-masseurs-sewing-menders.md` and `c2-services-2-barbers-baths-small-trades-2.md`) is not written here: the part waits under
     the handoff's `WAITS ON:`.
   - The rest of #52: 0205 (smiths, and the tinkers who cut into their trade), 0276 (a kitchen knife, and what a shop's price list by the
     ten prices beside it), 0270 (a shrine's metal fittings), 0256 and 0400 to 0402 (nails in a roof's and a boat's bill), 0399 and 0401 (nails
     by weight in the Ming yards), 0306 (what a smith earned), 0339 and 0198 (iron).
   - #53: 0249, 0286, 0290, 0292 to 0294 and 0301 (lamp oil in the Kyoto, Osaka and Edo account books, its swings, and candles from one city
     to the next), 0288 and 0302 (sesame oil in the Ming and Qing handbooks; lamp oil only rebuilt), 0304 (what the opened ports did to
     oil), 0200 (oil pressers), 0413 (fish oil by the cask), 0269 with 0268 (a pair of stone lanterns), 0391 (lanterns hired for a
     wedding), 0387 (six white lanterns in a funeral's account, and candles given), 0389, 0393 and 0394 (candles given at rites), 0416
     (sesame oil bought for a funeral, and lanterns within an undertaker's hire), 0279 (charcoal), 0250 and 0275 (day wages).
     What oil cost by the year in those books is theirs, by file; #53 Q1 turns the figure they hold into the sho and writes what they do not
     hold: the kinds, the retail price by the measure, other places and periods, and the hours.
   - #53 Q3 against feature 507's passes: they hold no hire of a lantern, so none waits on 507. They hold a lantern's re-papering, 1.2 monme,
     in a story's list of about 1699, the date unchecked (`c2-services-2-barbers-baths-small-trades-2.md`, S71), and an untried lead to
     watch-post budgets that name lanterns (`b-upkeep-5-searches-and-leads.md`).
   - A brazier's or a kotatsu's charcoal by the day or winter is asked by neither issue and is written only where a source gives it beside
     the brazier's price.

   What the two issues share is written once (this spec's choice): an iron kettle is #52 Q4's; a fire-steel is #53 Q4's, its flint with it;
   an iron hanging lantern or lamp dish is #53 Q3's; a brazier of any stuff is #53 Q4's. Within #52: the nails of a hinge or lock fitting are
   Q2's where priced with it. Within #53: the oil or candle a lantern burns is Q1's or Q2's. Each names the other by file.

   The numbers not landed are read off the page trees by the write session that needs them. If one does not land, or is silent on the
   part, this feature searches and answers that part itself.

   Which of these give a figure asked, and every hit of the searches below classified held or a false hit, is the plan's (this spec's
   choice, as 514's). The searches, run 2026-12-23, each
   `grep -lIiE '<terms>' research/questions/*.html | sed 's#research/questions/##; s/-.*//' | sort -u`:
   - #52 Q1, terms `wakugi|和釘|鉄釘|鐵釘|iron nails?|\bnails\b|釘`, returns 14:
     0091 0204 0205 0256 0276 0279 0357 0360 0397 0399 0400 0401 0402 0437;
   - #52 Q2, terms `padlock|locksmith|錠前|海老錠|蝶番|\bhinges?\b|鎖匠|銅鎖|鐵鎖`, returns 3:
     0196 0270 0384;
   - #52 Q3, terms `needles?\b|scissors|tweezers|\bawls?\b|fish-?hooks?|縫針|鋏|剪刀|毛抜|釣針|釣鉤`, returns 9:
     0005 0014 0061 0276 0359 0368 0392 0428 0437;
   - #52 Q4, terms `iron (cooking )?(pot|kettle|pan)s?|tinker|ikake|鋳掛|鑄掛|鉄瓶|鐵鍋|鉄鍋|補鍋|cauldron|鍋釜`, returns 8:
     0028 0099 0205 0206 0276 0307 0385 0411;
   - #53 Q1, terms `lamp oil|rapeseed oil|rape oil|fish oil|sesame oil|種油|菜種油|水油|灯油|燈油|魚油|行灯|行燈`, returns 26:
     0064 0183 0193 0200 0204 0233 0249 0279 0286 0288 0290 0292 0293 0294 0297 0301 0302 0303 0304 0323 0362 0395 0409 0411 0413
     0416;
   - #53 Q2, terms `candles?\b|蝋燭|蠟燭|ろうそく|haze wax|櫨`, returns 15:
     0183 0233 0252 0254 0279 0286 0288 0290 0292 0294 0387 0389 0393 0394 0454;
   - #53 Q3, terms `lanterns?\b|提灯|提燈|灯籠|燈籠|chochin`, returns 21:
     0076 0103 0104 0132 0171 0184 0215 0222 0225 0233 0257 0268 0269 0270 0278 0302 0360 0387 0388 0391 0416;
   - #53 Q4, terms `hibachi|braziers?\b|火鉢|火打|flint|tinder|火鎌|火鐮|火絨|附木|付け木|kotatsu`, returns 2:
     0171 0323.
   "iron", "oil", "pot", "lock", "lamp" and "light" alone are left out of the terms (this spec's choice: they match much of the record).
6. **Range over time and place** (FR-010). Each question shows its figures by period and by place, and by the sizes, kinds and grades it
   names, and says which of these hold nothing.

### Edge Cases

The issues state none of these; each is this spec's choice.

- A price per hundred or thousand nails, per kan of weight and per keg or bundle are three units: each is given as its source has it, with
  the nail's length or the weight of a thousand where stated; a price per hundred worked from a weight is this project's arithmetic, both
  ends shown. A nail's trade name by size (a "five-sun nail") is no proof of its length unless a source says so.
- An iron nail, a copper nail, a clamp, a bamboo nail and a wooden peg are five things, each named.
- That a building or trade used few iron nails is said only of what a source describes or counts: a temple's count is no farmhouse's.
- A retail price, a wholesaler's price, a maker's price at the forge, an official's or public works' rate, a price an order forced down, and
  the value written in a register of stolen or pawned goods are apart, each named.
- A price list by the ten, the dozen or the pack says which; one that does not say is written so.
- A lock with its key, a lock alone, a key cut, and a lock's fitting are apart; so are a chest's price and its lock's.
- A pot new, a pot secondhand, a pot hired and a pot turned in for a new one are apart; its size is given by capacity, mouth or weight as
  the source has it; cast and wrought, iron and copper are named.
- A tinker's charge for a hole, for a pot and for a day are apart, and says whether metal, charcoal or food were in it.
- Oil by the sho, the go, the cask, the koku and the jin are each kept, with what a cask held; pressed oil, refined oil and mixed oil are
  named as the source names them; oil for eating and for the lamp are said to be the same only where a source says so.
- Hours of light: the wick's kind, their number and the lamp are stated, or that the source does not say; how bright the light was is a
  separate thing from how long it lasted.
- A candle is described by weight (monme), length, or trade size as its source has it; tallow, beeswax, insect wax and vegetable wax are
  apart; candle ends and drippings sold again are their own trade.
- A lantern bought, repapered, hired and painted with a crest are four prices; its paper, frame and stand are one or apart as the source has
  them. A stone lantern's price says whether carriage and setting are in it, and a shrine's great lantern is no small garden one.
- A brazier is named by its stuff (earthenware, wood, bronze, iron, porcelain) and grade; a gift or a collector's piece is no shop's price.
- A flint, a fire-steel, a set of both, tinder and sulfur-tipped sticks are five things. Matches, and kerosene and its lamps, stand
  outside: they are named with their date and no verdict.
- A price is kept in the source's unit; every conversion to sen or laborer-days is this project's arithmetic, labeled, with the wage and the
  rate it rests on and their dates.
- A figure from Japan before 1603, or from China before 1368, carries its own verdict for that period and never answers for Edo, or for the
  Ming and Qing. A figure of Japan after 1868, or of China after 1912, is given with its date and no verdict (FR-012 lets a measured hour
  count stand).
- A text read only through machine reading of a scan or manuscript is cited only where the passage was read on the page image.

# 518 - Acceptance Scenarios and Edge Cases

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The stories these scenarios test are in
[`01-user-scenarios.md`](01-user-scenarios.md).

### Acceptance Scenarios (all three stories)

1. Each part and each figure carries one of the four verdicts of `research/money-requests.md` (ATTESTED, ATTESTED ONLY FOR, NOT ATTESTED,
   SILENT). A figure for a neighboring thing, grade, rank, place or century is not an answer to the figure asked: that figure is SILENT,
   the nearest named, and a neighbor's figure never lifts the verdict of the one asked.
2. Each sum of money (FR-008) stands beside the same place and period's day wage (0250 and 0275 where they hold it), and says where that
   wage comes from. A count of days, years or members, a weight or a share stands without one. ONE EXCEPTION (this spec's): where no wage
   of that place and period is found, the nearest stands beside it, named as of another place or decade, and the missing wage is listed
   under what is still open.
3. Japan comes first, then China, in each question. No question of the twelve holds a figure from another society or cites its source: that
   stands in a question tagged `subject=comparative,money`, which the issue's question names by file (FR-011).
4. The canon each question names beside it is quoted in the REPLY beside the history, never altered or applied to a figure (this spec's
   choice: no fragment quotes it as a price of the past):
   - #56: Q1 "the ledger's inn and lodging rows"; Q2 "the laborer's year"; Q3 "the ledger's offerings"; Q4 "the laborer's year";
   - #57: Q1 "the laborer's year"; Q2 "the three metals (#16)"; Q3 "#38's masseurs"; Q4 "#38's physician fees";
   - #58: Q1 "the unskilled day"; Q2 "the fine restaurant's banquet (this batch's eating-out issue)", which is #55's, feature 517; Q3 "the
     koku"; Q4 "the laborer's year".

   Where the setting holds a line on the thing that the issue does not name, that line is quoted as the canon's too (this spec's choice, as
   517's). Those known are from three searches of 2026-12-23, by a script, any case, over `setting/l7r.md`, `setting/budgets.md`,
   `setting/RokuganHistory.md` and `gm-assistant/setting/government.md` in `/host-l7r-repo`:
   - #56, terms `pilgrim|\bamulets?\b|\bferry|\btolls?\b|confraternit`: 86, 9, 0 and 1 lines;
   - #57, terms `medicines?\b|medicinal|ginseng|\bmoxa|acupunct|massag|physicians?\b|\bherbs?\b|herbalis|apothecar|\bdoctors?\b|\bhealers?\b`:
     28, 2, 1 and 0;
   - #58, terms `gambl|\bdice\b|\bbets?\b|courtesans?|pleasure quarter|brothel|prostitut|indentur|\bgeisha`: 20, 5, 2 and 0.

   The list is not closed: a write session searches again for its own questions. The lines that bear, others speaking of another thing (a
   warrior's vow, a flower list, a scene's place):
   - #56 Q1, `setting/budgets.md` (l. 888, 950, 1029): no tolls anywhere on the Imperial roads; (l. 946) ferry stations. History's tolls and
     barrier fees stand against this: a difference to say in the reply;
   - #56 Q2 and Q3, `setting/l7r.md` (l. 2312): a temple's funds for "pilgrimages to these and other destinations"; (l. 4329) temple offices
     for pilgrims; (l. 1435) amulets at the Iris Festival; (l. 7351, 7355, 7361, 7387, 7433) the "bathhouses and
     pilgrim lodgings" of the Temples of Ebisu and Jurojin; (l. 4527) relics that pilgrims may visit "without needing to make special donations";
   - #57, `setting/l7r.md` (l. 3303): "Rokugan's medicine is primitive"; (l. 5570) a local apothecary owed money; (l. 7332, 7355, 7360,
     7371) medicinal herbs as the trade of two temples; (l. 7339) poppy juice "in every physician's kit"; (l. 225) masseurs in the caste list;
   - #58 Q1, `setting/l7r.md` (l. 5592) a gambling game in an alleyway on market day; (l. 5837) a gambling house; (l. 7109) rigged dice games
     and forced labor for them; (l. 2726) a samurai merchant known as a "degenerate gambler" for her frequent losses; (l. 5619) gamblers
     winning a lot of money from farmers in a flophouse;
   - #58 Q2 to Q4, `setting/l7r.md` (l. 226): "prostitution is illegal in Rokugan by Imperial decree but such laws are 'honored more in breach
     than observance'", and (l. 6595) the same; (l. 5088) magistrates' kickbacks; (l. 5454) a geisha house with gambling and prostitution; (l. 5260, 5611)
     geisha houses that samurai visit;
     `setting/RokuganHistory.md` (l. 800) "the illegal prostitution of geisha"; `setting/budgets.md` (l. 261, 262, 306, 307) indentured servants
     in samurai and merchant households, whose indenture is a household's and no brothel's.

   **The issue and the canon differ on one thing already**: #58 says that "the setting's towns have gambling dens and licensed quarters", and
   the setting's own lines make the trade illegal, so its quarters are not licensed (0212 says the same of our maps). The reply on #58 says
   so. Where the history contradicts the canon, the reply says so and the contradiction goes to the GM through `escalation-check`
   (`research/money-requests.md`).
5. What the record already holds is answered by reference, named by file and not repeated (FR-009). The overlaps:
   - **#56 Q1 and Q2**: 0259 (a night at an inn, among it a pilgrim's 200 mon and a lunch of 70 to 80 on the road to Ise, and 130 mon at Tsu,
     1790), 0386 (ferries and river crossings), 0403 (passes, barriers and bridges; two villagers on a pilgrimage in 1859), 0260 and 0383
     (horses and porters). Not landed on 2026-12-23, in the page trees: 0523 (straw sandals on the road to Ise, 1803 to 1864, from pilgrims'
     diaries, feature 517), 0497 (a massage on the road, 1858, beside the inns of those nights, feature 507). #56 writes what they do not: a
     whole day's spending, a whole trip's, and how it was paid for.
   - **#56 Q3**: 0274 (one Ise agent's round of 2,162 households in 1813, 48 ryo 2 bu in offerings, and "No price for one amulet or
     talisman was found"), 0428 (what a household gave for a talisman brought to its door), 0394 (prayers and diviners), 0258 (a shrine's
     rites). An agent's call at the door is theirs; what a pilgrim paid at the agent's own house is #56's.
   - **#56 Q4**: 0498, not landed (borrowing, with loan clubs), and 0480 (a loan club's debt). 0233 names pilgrimage clubs and gives no due.
     0394 holds a village's 1 *bu* of gold in 1792 to send an ascetic on pilgrimage to Mount Akiba in its stead; 0511, not landed, holds the
     societies of North China's villages in the 1890s that saved for a pilgrimage and lent out their funds meanwhile, with no due given. #56
     Q4 names both.
     A club that lends money is 0498's; one that sends a pilgrim is #56's.
   - **#57 Q1**: not landed: 0495 (ready-made medicine at Sakai, 1842) and 0516 (a household of Huizhou that bought medicine 47 times in
     1802). #57 names them and writes Toyama, the peddlers, the temples and Japan's household year.
   - **#57 Q2**: 0473 (ginseng in Ming and Qing China, by the jin, from Liaodong to Jiaxing), 0342 (no price at both ends for medicinal roots at
     Nagasaki), 0345 (one drug at Shanghai, 1686); 0287, 0295 and 0277 (the metals). #57 writes Korean ginseng in Japan and the common drugs.
   - **#57 Q3**: not landed: 0497 (a massage at 48 mon in Edo, 32 in Sakai; a moxa sitting at about 24 mon; massage in China), 0495 (a needle
     doctor's call at Nagaoka, 0.25 monme in the 1700s and 16 mon from about 1840; seven days of needles at Morioka, 50 mon, 1711), 0521 (a barber's massage in China). #57 writes other places, earlier years, acupuncture beyond
     those two, and China's moxa.
   - **#57 Q4**: not landed: 0495 (a packet of herbs at 0.2 to 0.3 monme in Edo; the packet prices set by Morioka in 1711, Nagaoka in
     1714 and about 1840, and Nihonmatsu in 1802; what a townsman and an engraver gave in thanks; seven days' medicine of a Dutch-style
     doctor, 30 monme) and 0516
     (China's packets and pills). #57 writes the ordinary doctor's course.
   - **#58 Q1**: 0406 (fines for gambling, and a stake of 50 mon as the line between light betting and gambling), 0190 (a board against
     gamblers), 0511, not landed (a lender to gamblers in a novel). The penalties are theirs; the stakes and the cut are #58's.
   - **#58 Q2**: 0212 (the licensed quarters as places, no price), 0384 (the fare to the Yoshiwara), 0415 (a barber's round there). Feature
     517's question on a banquet with entertainers, not written yet: a geisha's fee, her tip and the party's food are that question's.
   - **#58 Q4**: 0482 (daughters and sons in service against a debt: two-year terms in Kyushu, a pawn of fifteen years, a girl pawned for ten),
     0382 (servants' brokers), 0478 to 0481 and 0500 (debts), 0505, not landed (debt in China), 0511, not landed (in a
     novel, a lender who means to take a gambler's daughter for his debt). A term served in a lender's house is 0482's;
     one served in a brothel is #58's.
   - All: 0250 and 0275 (day wages), 0287 and 0277 (copper and silver), 0288 (China's day wage).

   What the issues' own questions share is written once (this spec's choice): a day's rate on the road is #56 Q1's and a trip's total Q2's,
   from the same diary; a gift at the shrine that a trip's total holds stands under Q3 when the source names it. What a club gave its traveler
   is Q4's, and Q2 names it. A packet that a doctor gave is #57 Q4's, one that a shop or a peddler sold Q1's. A debt left at a buy-out is #58
   Q3's; how it grew is Q4's.

   Numbers not landed are read off the page trees by the write session that needs them. If one does not land, or is silent on the
   part, this feature searches and answers that part itself.

   Which of these give a figure asked, and every hit of the searches below classified held or a false hit, is the plan's (this spec's
   choice, as 517's). The searches, run 2026-12-23 by a script over each question's visible text (its tags and comments taken out), over this
   tree and every page tree together, any case:
   - #56 Q1, terms `pilgrim|道中記|巡礼|参詣|travel(er|ler)s?.{0,12}diar`, returns 15:
     0029 0035 0044 0160 0185 0233 0234 0383 0386 0394 0403 0428 0511 0522 0523;
   - #56 Q2, terms `\bise\b|伊勢|zenko-?ji|善光寺|konpira|kompira|金毘羅|saigoku|parting gift|餞別`, returns 28:
     0015 0088 0176 0210 0223 0233 0249 0259 0261 0271 0274 0295 0308 0318 0353 0382 0383 0385 0386 0388 0391 0403 0428 0440 0467 0476 0522 0523;
   - #56 Q3, terms `\boshi\b|御師|amulets?\b|talismans?\b|御祓|kagura`, returns 9:
     0207 0222 0225 0233 0274 0393 0394 0417 0428;
   - #56 Q4, terms `\bise-?ko\b|伊勢講|confraternit|代参|香會|香会|mutual[- ]loan|mujin|tanomoshi|loan clubs?|無尽|頼母子`, returns 5:
     0233 0478 0480 0498 0502;
   - #57 Q1, terms `patent medicines?|ready-made medicine|medicine (sellers?|peddlers?|chests?)|kusuri|売薬|賣藥|合薬|膏藥|spend on medicine`, returns 2:
     0495 0516;
   - #57 Q2, terms `ginseng|人参|人參|licorice|甘草|大黄|薬種|藥材|medicinal roots?`, returns 8:
     0283 0329 0340 0342 0344 0345 0473 0516;
   - #57 Q3, terms `moxa|moxibustion|acupunctur|needle doctor|massag|masseurs?|按摩|鍼灸`, returns 3:
     0495 0497 0521;
   - #57 Q4, terms `physicians?|doctors?\b|薬礼|藥禮|薬代|packets? of (herbs|medicine)`, returns 14:
     0045 0205 0206 0233 0324 0342 0366 0384 0409 0432 0479 0495 0515 0516;
   - #58 Q1, terms `gambl\w*|\bdice\b|bakuto|博打|博奕|賭|lotter(y|ies)|富籤`, returns 10:
     0190 0225 0302 0304 0392 0406 0439 0462 0478 0511;
   - #58 Q2, terms `courtesans?|yoshiwara|shimabara|shinmachi|吉原|島原|遊女|娼|brothels?|prostitut\w*|揚代|pleasure quarters?|licensed quarters?`, returns 22:
     0033 0138 0142 0156 0157 0193 0212 0234 0237 0255 0269 0311 0384 0385 0386 0415 0467 0491 0497 0502 0511 0515;
   - #58 Q3, terms `miuke|身請|贖身|buy(ing)? out|bought out|bought back`, returns 5:
     0366 0401 0470 0478 0482 (0470, "buying outside tiles", a false hit);
   - #58 Q4, terms `indentur\w*|身売|年季|賣身|典身|pawned for|daughter in service|(sold|pawned|pledged) (his|a|her|their) (daughter|child|wife)`, returns 5:
     0462 0478 0482 0505 0511;
   "travel", "guide", "box", "drug", "stake", "house" and "contract" alone are left out of the terms (this spec's choice: they match much of
   the record).
6. **Range over time and place** (FR-010). Each question shows its figures by period and by place, and by the grades, ranks and kinds it
   names, and says which of these hold nothing.

### Edge Cases

The issues state none of these; each is this spec's choice.

- A pilgrim's own account book, a village's or club's account of its proxy, a guidebook's advice, a traveler's tale and a historian's average
  over several diaries are apart, each named.
- A bed-and-meals inn, a wood-money inn (rice brought, firewood paid) and a lodging given as alms are three nights.
- A whole trip's sum may hold souvenirs, gifts, a loan to a companion or a theater: each named where the source has it. A detour (Kyoto,
  Osaka, Konpira, Zenko-ji) is said. A runaway pilgrim who lived on alms is no ordinary budget.
- An *oshi*'s lodging, a prayer or dance offered (*kagura*), the amulet and the parting gift are apart, and so are a price asked, a gift at
  will and a club's lump for all its members. A samurai's or a lord's gift is no commoner's.
- A club's yearly due, its entry money, a share in club land and what a member gave the traveler on leaving are apart. A choice by lot, by
  turn and by rank are three.
- A medicine bought from a peddler, left in the house and paid for by use, bought at a shop, given by a temple and compounded by a doctor are
  five. A debt written in a peddler's ledger is no sum paid.
- Ginseng wild, grown in Japan, from Korea, from Manchuria and from America are apart, and so are root, tail and beard. A price at Tsushima's
  own shop, at Nagasaki, at a wholesaler's and by the packet are apart. A momme of weight and a monme of silver are one word in Japanese and are
  never confused.
- Moxa cut by a shop, by a temple and at home are apart; so are one sitting and a course of days, and a masseur's work and a needle doctor's.
- A stake at one throw, a night's loss, the bank and the sum in a judgment are four. The house's cut of a pot, a seat fee and a lender's
  interest at the table are apart. A lottery run with leave is no gambling den.
- A courtesan's fee, the teahouse's, the attendants', food and drink, bedding given, and tips are apart; a fee for a day, for half a day, and
  for a night likewise. A guide to the quarter gives the asking price; an account book what was paid; a play, a novel or a comic verse is
  named as that. A geisha or a musician is feature 517's.
- A buy-out told of a famous woman is a tale until a document shows it. A sum to her family, to the house and to her attendants are apart.
- A contract of service for wages paid ahead, a pawn, an adoption for money and a sale are four forms, each named as the source has it; so are
  an advance and the sum the family kept after the broker's share. Ages stand where the source gives them, as the contract's fact.
- A price is kept in the source's unit; every conversion to sen or laborer-days is this project's arithmetic, labeled, with the wage and the
  rate it rests on and their dates.
- A figure from Japan before 1603, or from China before 1368, carries its own verdict for that period and never answers for Edo, or for the
  Ming and Qing. A figure of Japan after 1868, or of China after 1912, is given with its date and no verdict.
- A text read only through machine reading of a scan or manuscript is cited only where the passage was read on the page image.

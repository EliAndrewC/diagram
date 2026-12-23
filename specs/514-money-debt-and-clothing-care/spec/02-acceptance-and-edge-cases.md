# 514 - Acceptance Scenarios and Edge Cases

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The stories these scenarios test are in
[`01-user-scenarios.md`](01-user-scenarios.md).

### Acceptance Scenarios (both stories)

1. Each part and each figure carries one of the four verdicts of `research/money-requests.md` (ATTESTED, ATTESTED ONLY FOR, NOT ATTESTED,
   SILENT). A figure for a neighboring lender, borrower, garment, job, place or century is not an answer to the figure asked: that figure
   is SILENT, the nearest named, and a neighbor's figure never lifts the verdict of the one asked.
2. Each sum of money (FR-008) stands beside the same place and period's day wage (0250 and 0275 where they hold it), and says where that
   wage comes from. A rate of interest, a share, a count of years or days, or a debt in years of revenue stands without one (this spec's
   reading: it converts already). EXCEPTIONS (this spec's): where no wage of that place and period is found, the nearest stands beside it,
   named as of another place or decade, and the missing wage is listed under what is still open; and a domain's, a merchant house's, the
   shogunate's or a whole cancellation's sum stands beside the income, holdings or loans it is a part of where a source gives them, and
   not beside a day's wage.
3. Japan comes first, then China, in each question. No question of the eight holds a figure from another society or cites its source: that
   stands in a question tagged `subject=comparative,money`, which the issue's question names by file (FR-011).
4. The canon each question names beside it is quoted in the REPLY beside the history, never altered or applied to a figure (this spec's
   choice: no fragment quotes it as a price of the past):
   - #50: Q1 "the GM's 15-20% in cities, ~25% in the countryside; Goldsmith's 12-20% and 12-15%" (Goldsmith is a historian and no canon:
     FR-012); Q2 "`setting/l7r.md` Debt Cases (forced labor for debt; the copper-silver repayment trick) and the hooks of collecting for an
     apothecary on half shares and posting a samurai debtor's walls"; Q3 "none"; Q4 "`setting/budgets.md` (the Emperor borrowing from the
     Lords of the Coin; domain budgets)";
   - #51: Q1 "kimono-cotton and kimono-silk (finished, cloth included)"; Q2 "the skilled day (wage-skilled-day)"; Q3 "the household-work
     page's washing figures (household.json)"; Q4 "kimono-cotton".

   Where the setting holds a line on the thing that the issue does not name, that line is quoted as the canon's too (this spec's choice, as
   512's). Those known are from two searches of 2026-12-23, each `grep -nIiE '<terms>'` over `setting/l7r.md`, `setting/budgets.md`,
   `setting/RokuganHistory.md` and `gm-assistant/setting/government.md` in `/host-l7r-repo`:
   - #50, terms `moneylend|\bloans?\b|\bdebts?\b|debtor|bankrupt|\bborrow|\blends?\b|rate of interest|low interest|pawnbrok|collections agent`:
     47, 5, 1 and 1 lines;
   - #51, terms `tailor|seamstress|\bsew|\bmended|\bpatched|\btorn\b|laundr|launder|\bdye|used cloth|second-?hand|\bkimono`: 15, 3, 0 and 1.

   A line of either not listed here or named by the issue repeats one that is (`government.md`'s one line is `l7r.md` l. 892), or speaks of
   another thing (a blood debt, a debt to a spirit, a thing lent or worn, stolen silk). The list is not closed: a write session searches
   again for its own questions. The lines:
   - #50 Q1, `setting/l7r.md` (l. 2308), among what the Temple of Bishamon does with a year's income: "Savings, investments, loans, land and
     property management", ~1,500 koku, ~15%;
   - #50 Q1 and Q4, `setting/RokuganHistory.md` (l. 343-346): in a famine or other disaster a House daimyo asks his Family daimyo "for help in
     the form of rice or money, and the loan will be made at low interest";
   - #50 Q1, `setting/l7r.md` (l. 5382): moneylenders "caught charging an illegally high rate of interest", whose loans were cut down; (l.
     7318, 7344, 7360, 7361) in Fox lands moneylending is licensed to the Temples of Ebisu and Fukurokujin, the Temple of Benten's loans for
     weddings and dowries "a narrow exception"; (l. 892) pawnbrokers "require a license to operate as collateral lenders";
   - #50 Q2, `setting/l7r.md` (l. 5386-5390): whether a debt repaid beyond its principal may be declared repaid, an extension given against
     being "conscripted into forced labor to pay back the loan", a debt waived; (l. 5532) "acting as a collections agent for a moneylender",
     among "illegal activities"; (l. 5570) the apothecary's debtors; (l. 5606) "put up
     posters on the outside walls of his home explaining that he's a debtor and refuses to pay"; (l. 7093) the choice not "to bring suit
     before an Imperial magistrate to compel Rentaro's family to settle the debt";
   - #50 Q3 (the issue's "none" is quoted, and these beside it), `setting/l7r.md` (l. 242): "Bankruptees (the particulars vary by the laws
     of different localities, but e.g. merchants can be reduced to mere laborers through bankruptcy)"; (l. 6609), in the Moto's law, the
     Yassa: "No merchant or customer may declare bankruptcy more than twice without suffering imprisonment or death.";
   - #50 Q2 and Q3, `setting/l7r.md` (l. 1476): the summer's Setsubun, "a day of reckoning when debts are settled and obligations are
     discharged"; (l. 7200) landlords unable to meet their tax lost "some portion of their holdings as payment";
   - #50 Q4, `setting/l7r.md` (l. 3897): peasants who "fell deeply into debt" after a blight; (l. 2148) a vow, after a
     blight, that no family starve "because they are burdened with debts they cannot pay"; (l. 4629-4631) a lineage "deeply in debt as
     they had to borrow money to cover war costs", which sold a commission to repay; (l. 5318) those who hold and lend money for peasants,
     "about two per district", and (l. 5324) the rumor of a moneylender leaving town; (l. 5633) "a sizable loan" from local merchants to
     supposed samurai of another House; `setting/budgets.md` (l. 1479) "commodity-money economies could not easily borrow at scale"; (l. 1501,
     with 1497 and 1504) the Emperor's debt "from the great merchant-banking concerns";
   - #51 Q1, `setting/l7r.md` (l. 264): "sewers, tailors" among the crafts; (l. 5825) and `setting/budgets.md` (l. 1128, 1146): tailors among
     an army's support staff;
   - #51 Q2, `setting/l7r.md` (l. 2320): "increasingly worn robes which were being constantly patched and mended rather than replaced";
     (l. 5611) the torn kimono of a geisha, for which "someone must pay";
   - #51 Q3, `setting/l7r.md` (l. 5430): merchants' servants "are expected to do laundry" for bushi billeted on them; (l. 5749, 5815)
     launderers among a company's servants; (l. 892) dye houses among the "commonly-licensed trades", and `setting/budgets.md` (l. 661) a
     dye-house owner among the wealthy tradesmen; (l. 7342) dyeing in
     Fox lands belongs to the Temples of Benten and Daikoku.

   Where the history contradicts the canon, the reply says so and the contradiction goes to the GM through `escalation-check`
   (`research/money-requests.md`).
5. What the record already holds is answered by reference, named by file and not repeated (FR-009). The overlaps:
   - **#50 against diagram#38 Q4** (feature 507, its queue C, not landed on 2026-12-23). #50 asks that the two be "read together and answer
     each once", and 507 (its FR-013) answers #38 Q4 whole: what a pawnbroker charged a month on a small pledge, and what moneylenders,
     temples and rotating credit groups charged a year, by borrower (a commoner, a samurai on their stipend, a village), and the caps
     against what was charged. Here #50 Q1 names that question by file for each of those rates, with the figure it holds. The rates by
     period are 507's too, as far as its question holds them (#38 asks how each figure "moved OVER TIME"; 507's FR-011 and its scenario 7
     give #38 Q4 by lender, borrower and period, Ming and Qing included): of those rates #50 Q1 writes only the periods, lenders and places
     that question leaves empty. It writes besides what #38 Q4 does not ask: what the Osaka houses charged the domains; the country
     pawnbroker (#50 asks "in town and country", and #38 Q4 names none); the rule that interest may not exceed the principal; a domain's
     cap; and the check of Goldsmith. Where 507's question has not landed when this feature's queue writes, the rates its passes hold
     (`specs/507-money-dues-upkeep-services/passes/`, `c-services-4-borrowing.md` and `c2-services-3-borrowing-2.md`) are not written here:
     the part waits under the handoff's `WAITS ON:`. Before the reply on #50, a page session of this feature writes in the reference, and
     answers what that question left silent.
   - The rest of #50: 0201 (pawnshops, how common), 0142 (the rice brokers' granary and guild), 0251 (land sold and pledged against its
     yield), 0287, 0295 and 0296 (silver against copper), 0361 to 0364 and 0380 to 0382 (servants' pay and terms), 0376 (arms pawned or
     sold).
   - **A samurai house's income**, the measure of #50 Q4's debts: no question of the record has it as its subject (the titles read, and the text
     searched for `stipend|hatamoto|gokenin` and for income beside "samurai" or "retainer", 2026-12-23). 0363 gives one house's tax rice and
     0373 one author's figure for a low-ranking samurai, both in passing; the rest is searched here with the debts.
   - **#50 Q4 against feature 510** (not landed on 2026-12-23): how deep fishermen ran in debt to net-owners and wholesalers is diagram#42
     Q3's, and the advances and debt that bound a village to one wholesaler diagram#44 Q3's. Both are named by file.
   - #51: **#38 Q3** (feature 507's queue C, not landed) asks what "a laundress, a seamstress who sewed a kimono from a length" charged:
     what its question holds is named by file, and #51 Q1 writes the other garments, the days of work and who did it, and the rest of the
     range; 0261 (cloth, and the garment prices found; it found none for a kimono sewn or used), 0313 (how long cloth took to make, and
     sewing where it says so), 0315 (what a city household bought), 0318 and 0319 (cotton), 0209 (dyers), 0065 (washing places), 0362 and
     0427 (women's pay and piecework), 0312 (a farm household's unpaid work), 0250 and 0275 (day wages).

   What the two issues share is written once (this spec's choice): a pledge's interest is #38 Q4's; what a pawned garment was lent on or sold
   for when forfeited is #51 Q4's; a pawnshop as a way to collect is #50 Q2's. Within #50: how long the brokers' and the domains' loans
   stood unpaid, and what a cancellation wiped out, is Q3's; how deep each class stood in debt, and its lenders and instruments, Q4's; the
   rate of each loan, Q1's. Within #51: a garment taken apart, washed and resewn is Q3's whole; the resewing alone, Q1's. Each names the
   other by file.

   The numbers not landed are read off the page trees by the write session that needs them. If one does not land, or is silent on the
   part, this feature searches and answers that part itself.

   Which of these give a figure asked, and every hit of the searches below classified held or a false hit, is the plan's (this spec's
   choice, as 512's). The searches, run 2026-12-23, each
   `grep -lIiE '<terms>' research/questions/*.html | sed 's#research/questions/##; s/-.*//' | sort -u`:
   - #50 Q1, terms `interest rate|per ?cent a (month|year)|moneylend|money-lend|利息|利子|利足|利銀|fudasashi|札差|大名貸|名目金|祠堂金|頼母子|無尽`, returns 31:
     0098 0114 0138 0142 0176 0207 0232 0251 0261 0264 0271 0286 0291 0295 0297 0304 0307 0315 0336 0352 0353 0354 0362 0376 0381 0390
     0391 0392 0398 0424 0428;
   - #50 Q2, terms `pawn|質屋|質物|質地|mortgag|guarantor|相対済|相對濟|aitai|身代限|debt (service|bondage|slave)|年季奉公|典當|典賣|抵押`, returns 32:
     0126 0138 0183 0190 0200 0201 0207 0232 0233 0251 0261 0295 0307 0311 0315 0361 0363 0364 0367 0370 0375 0376 0380 0381 0382 0383
     0392 0395 0400 0407 0411 0427;
   - #50 Q3, terms `bankrupt|bunsan|棄捐|kien ?rei|tokusei|徳政|德政|(cancel|moratorium).{0,40}debt|debt.{0,40}(cancel|moratorium)`, returns 3:
     0022 0065 0341;
   - #50 Q4, terms `indebted|in debt|借金|借銀|藩債|借財|\bdebts?\b|bills? of exchange|為替|promissory|米切手|會票|両替商|兩替商|money ?changer`, returns 25:
     0090 0251 0265 0277 0287 0295 0296 0307 0339 0352 0353 0355 0363 0370 0371 0372 0385 0389 0392 0395 0411 0424 0425 0426 0445;
   - #51 Q1 and Q2, terms `tailor|seamstress|needlewom|sewing|仕立|裁縫|針妙|お針|縫窮|menders?\b`, returns 33:
     0026 0027 0038 0061 0076 0080 0083 0183 0205 0209 0253 0261 0268 0271 0275 0276 0312 0313 0315 0318 0319 0355 0362 0375 0380 0381
     0385 0391 0392 0401 0411 0418 0427;
   - #51 Q3, terms `arai-?hari|洗い?張|洗濯|launder|laundr|washerwom|re-?dye|染め?直|染返|紺屋|悉皆|漿洗|染坊`, returns 20:
     0031 0041 0065 0116 0137 0138 0176 0183 0196 0205 0209 0252 0253 0311 0312 0315 0316 0380 0381 0427;
   - #51 Q4, terms `second-?hand (cloth|kimono|garment)|old clothes|used cloth|furugi|古着|古手|估衣|故衣|富沢町|富澤町`, returns 11:
     0233 0261 0265 0313 0315 0318 0323 0355 0362 0391 0392.
   "loan", "debt" in #50 Q2, "dye", "wash", "cloth" and "patch" alone are left out of the terms (this spec's choice: they match much of the
   record).
6. **Range over time and place** (FR-010). Each question shows its figures by period and by place, and by the lenders, borrowers, garments,
   jobs, conditions and grades it names, and says which of these hold nothing.

### Edge Cases

The issues state none of these; each is this spec's choice.

- A rate by the month, by the year, by the loan and by the season are apart: each is given as its source has it, and turned into a year's
  percent as this project's arithmetic, simple and labeled, an intercalary month said where the source counts one.
- A legal cap, a rate written in a note, a rate a lender declared, a rate a historian averages and a rate in a story are five things, each
  named. What was held back at the start, a gift, a fee or a renewal charge is given beside the rate, never folded into it unseen.
- A loan in one metal repaid in another, or in rice, says so, and what the change cost is a separate figure.
- Interest forbidden beyond the principal, a cap on the rate, and a court's refusal to hear a suit are three rules, each with its date and
  place.
- A pledge sold, land pledged with its use, land pledged and lost, a person placed in service against a sum, and a person sold are apart. A
  debt worked off is given with the sum, the years and the worker's age and sex as the source has them; wages paid in advance to a servant
  are no debt unless the source says so.
- An order proclaimed is no proof that it was kept: an edict, a case that applied it and a complaint that it was evaded are apart.
- Which debts a cancellation wiped out, which it put on new terms and which it left are three figures; a historian's total and an office's
  own count are apart.
- A domain's debt is given with the year, the revenue it is measured against (gross yield, tax rice or cash income) and whose reckoning it
  is; a debt in "years of revenue" worked here is this project's arithmetic, both ends shown.
- One famous debtor (a domain, a magnate house, a memoirist) is one case and no share of a class; a share is given only where a source
  counts.
- The law of a code, the magistrates' handbooks and the case files disagree on Chinese debt: each is named.
- A charge for sewing says whether cloth, lining, thread, wadding and food are in it; one that does not say is written so.
- A charge to sew, the price of a finished garment and a sewing woman's day or month pay are apart; days of work in a garment come only from
  a source that counts them, and one worked from pay and charge is this project's arithmetic.
- What a shop charged and what a housewife did unpaid are apart: that mending was done at home and not bought is an answer, where a source
  says so.
- Washing whole, washing taken apart and stretched, re-dyeing plain and re-dyeing in a pattern are four jobs.
- A used garment's price is set against a new one's only for the same garment, cloth and decade, both ends named; a stolen, a pawned, a
  forfeited, an auctioned and a dealer's garment are apart; a price without its condition says so.
- A great city's old-clothes market shows a trade and not a share of anyone's clothing.
- A price is kept in the source's unit; every conversion to sen or laborer-days is this project's arithmetic, labeled, with the wage and the
  rate it rests on and their dates.
- A figure from Japan before 1603, or from China before 1368, carries its own verdict for that period and never answers for Edo, or for the
  Ming and Qing. A figure of Japan after 1868, or of China after 1912, is given with its date and no verdict.
- A text read only through machine reading of a scan or manuscript is cited only where the passage was read on the page image.

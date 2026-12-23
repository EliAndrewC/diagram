# 514 - User Scenarios & Testing

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The acceptance scenarios both stories share, the canon, the
neighbors, the searches and the edge cases are in [`02-acceptance-and-edge-cases.md`](02-acceptance-and-edge-cases.md).

Each story is one issue and is tested alone: its reply on its issue is read, verified and closed without the other. The region order is
the issue's: Japan first, then China, in seven of the eight; "Japan first" alone in #51 Q3.

### User Story 1 - diagram#50: each part of the four questions on debt and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, interest by lender, borrower and period**: what interest was charged, and how it changed over time - moneylenders and pawnbrokers
  in town and country; rice brokers (*fudasashi*) lending to samurai on their stipends; Osaka merchant houses (*daimyogashi*) lending to
  domains; temples and shrines lending their funds; rotating credit clubs (*tanomoshi-ko*, *mujin*). The legal caps (the shogunate's, a
  domain's; the Qing code's 3% a month and its rule that interest may not exceed the principal), and how far real rates sat above them.
  Goldsmith's 12-20% checked against its sources (FR-012). Figures: interest a year (percent) by lender, borrower, place and period; the
  legal caps and their dates.
- **Q2, collecting a debt**: how a creditor got paid - pledges and pawns, land pledged as security, a guarantor, a debtor's goods seized, a
  debtor's family member placed in service to work it off; what the courts did (the shogunate's orders at times refusing to hear money
  suits, *aitai sumashi rei* of 1719 and after; the Qing magistrates' handling of debt); and what creditors did on their own - shaming,
  posting notices, hired collectors. Figures: the methods with their dates and places; terms of debt service (years of work against a
  sum).
- **Q3, default, bankruptcy and cancellation**: what happened when a debtor could not pay - a merchant's failure and the division of the
  assets among creditors (*bunsan*), a farmer's land lost to the creditor, a samurai's debts carried by their house - and how often loans
  failed; what the shogunate's and domains' cancellations and moratoria did (the *kien rei* of 1789 and 1843; medieval *tokusei* edicts),
  and how lenders answered them. Figures: share of a debt a creditor recovered (percent); default rates where measured; the cancellations
  with their dates, scope and sums.
- **Q4, who was in debt, and how deep**: how indebted samurai households, domains, villages and the shogunate were - a domain's debt in
  years of its revenue, the share of samurai in debt, how villages borrowed against their tax and who lent to them; what instruments
  carried the debt (bills of exchange, rice-delivery orders, promissory notes); and what the Osaka banking houses lent (Goldsmith: ten large
  houses over some 150 smaller ones by 1675). Figures: debt in years of revenue (count); share of households in debt (percent); a domain's
  lenders and their terms.

**Independent test**: the reply on #50 alone carries every part, figure and term of Q1-Q4, Japan then China, with a fragment file and a
verdict, the periods, lenders and borrowers found and empty, each of Goldsmith's four figures borne out, contradicted or not checkable,
and which of his own sources were identified, read or not found.

### User Story 2 - diagram#51: each part of the four questions on the care of clothes and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, sewing from the customer's cloth**: what a tailor or seamstress charged to sew a garment from cloth the customer brought - a plain
  cotton kimono, a hakama, an unlined summer robe - and who did the work (shop tailors, women sewing at home for piece pay). Figures: the
  charge per garment by kind; days of work in one.
- **Q2, mending**: what mending cost: a tear patched, a hem let down or taken up, a lining replaced, a collar turned. Figure: the charge per
  job.
- **Q3, washing and re-dyeing**: what it cost to have a kimono taken apart, washed, stretched and resewn (*arai-hari*), and to have a faded
  garment re-dyed, plain or in a pattern. Figures: the charge per garment per job; how often a household did it.
- **Q4, the secondhand clothes trade**: (*furugi-ya*, the Tomizawa-cho market; China's pawnshops and old-clothes dealers) what a used
  garment sold for against new, by condition, and how much of ordinary people's clothing was bought used. Figures: an old garment's price as
  a share of new, by condition; the share of clothing bought used.

The issue asks its charges in "sen". The history gives them in its own money beside the laborer's day (FR-008): gm-assistant converts at the
laborer-day, as the issue says ("so it converts at the laborer-day").

**Independent test**: the reply on #51 alone carries every part and figure of Q1-Q4, by region as the issue orders them, with a fragment
file and a verdict, a verdict for each garment and each job the issue names, and the periods, jobs, conditions and
grades found and empty.

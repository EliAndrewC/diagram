# 507 - User Scenarios & Testing

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The acceptance scenarios all three stories share, the
neighbors, the searches and the edge cases are in [`02-acceptance-and-edge-cases.md`](02-acceptance-and-edge-cases.md).

Each story is one issue and is tested alone: its reply on its issue is read, verified and closed without the other two. Every question
is answered for Japan first, then Ming/Qing China as comparison, as each issue orders.

### User Story 1 - diagram#36: each part of the four questions on what a subject paid the authorities and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, travel passes and barriers**: what a commoner paid to travel - for a travel pass (*tegata*, *orai tegata*) from the headman, the
  temple or the domain, and at the barriers (*sekisho*): any fee, gift or customary payment; tolls on bridges and roads "besides the
  ferries". Figures: sen per pass and per barrier or toll.
- **Q2, going to law**: what a lawsuit or petition cost - the scribe who drew up the papers, the suit inns (*kujiyado*) where litigants
  waited in the capital, fees and gifts to officials, the days lost - for a village suing a village, and for a townsman over a debt. China:
  the yamen's customary fees (*lougui*) and the litigation masters. Figures: sen per suit, with the parts; days spent.
- **Q3, licenses, guild shares and trade dues**: what it cost to be allowed to trade - a guild share (*kabu*) in a licensed trade bought or
  inherited, the yearly thank-money (*myoga-kin*) and trade dues (*unjo*) a shop or guild paid the lord, a permit to open an inn, a brewery
  or a bathhouse. China: the brokers' licenses (*yatie*). Figures: sen per share by trade and city; dues a year (sen, and as a share of
  takings, percent).
- **Q4, fines, commuted service and other levies**: what fines came to for common offenses (the copper fines of the Edo code); what was
  paid in coin in place of labor service (*kuniyaku*, *sukego* for the post stations); what other levies fell on a town house (ward
  expenses, fire watch). Figures: sen per fine by offense; sen per commuted man-day; a town house's yearly ward levies.

**Independent test**: the reply on #36 alone carries every part and figure of Q1-Q4 with a fragment file, a verdict, the periods and
classes found and empty, and what is open.

### User Story 2 - diagram#37: each part of the four questions on repairs and upkeep and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, carpentry repairs**: what repair work on a house's or a temple's wooden buildings cost - replacing rotten posts and sills,
  re-flooring a veranda, repairing a garden pavilion or a small pagoda - in carpenter-days and materials. The issue: "Temple repair accounts
  and domain building records are the likely sources." Figures: carpenter-days and sen per job, by kind of job.
- **Q2, gardens and ponds**: what a garden cost to make and to keep - a gardener's day (*niwashi*), digging or relining an ornamental pond,
  setting stones, planting - and what a lord's or a merchant's garden cost a year in upkeep. China: the gardens of Suzhou and Yangzhou.
  Figures: sen a day for a gardener; sen per job; sen a year in upkeep.
- **Q3, walls, plaster, roofs and paint**: what a plasterer (*sakan*) charged to redo an earthen or white-plastered wall, per length or per
  day; what re-roofing cost per area in tile, thatch, bark or shingle; what painting or lacquering woodwork (vermilion on a temple gate)
  cost. Figures: sen per ken (1.8 m) of wall or per tsubo of roof; a plasterer's and a roofer's day.
- **Q4, the yearly upkeep of a house**: what a house cost to keep up in an ordinary year - re-covering tatami, re-papering shoji, roof
  repair, plaster - and as a share of its value; how often mats and paper were renewed. Figures: sen per tatami re-covered and per shoji
  re-papered; yearly upkeep as a share of value (percent).

**Independent test**: the reply on #37 alone carries every part and figure of Q1-Q4 with a fragment file, a verdict, the periods and
classes found and empty, and what is open; and a verdict each for the gazebo or pagoda repaired (Q1), the ornamental pond redone (Q2) and
the courtyard walls redone (Q3).

### User Story 3 - diagram#38: each part of the four questions on a town's services and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, physicians and medicine**: what a physician's visit cost a commoner and a samurai house - the gift or fee, the medicine by the dose
  or the packet - and what a famous physician or a domain physician asked; midwives besides. Figures: sen per visit and per course of
  medicine, by class; a midwife's fee.
- **Q2, barbers, hairdressers and bathhouses**: what a man paid to have his hair dressed and his pate shaved (*kamiyui*), a woman a
  hairdresser, and anyone a public bath, and how those prices moved through the period. Figures: sen per visit or entry.
- **Q3, masseurs, letter-writers and other small trades**: what a blind masseur (*anma*), a letter-writer for the unlettered, a laundress, a
  seamstress who sewed a kimono from a length, and a mender of pots or umbrellas charged. Figures: sen per treatment, letter or job.
- **Q4, borrowing**: what interest a pawnbroker charged a month on a small pledge, and what moneylenders, temples and rotating credit
  groups (*tanomoshi-ko*, *mujin*) charged a year, by borrower (a commoner, a samurai on his stipend, a village); the legal caps against
  what was charged. Figures: interest a month and a year (percent), by lender and borrower.

**Independent test**: the reply on #38 alone carries every part and figure of Q1-Q4 with a fragment file, a verdict, the periods and
classes found and empty, and what is open.

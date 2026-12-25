# 506 - User Scenarios & Testing

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The acceptance scenarios both stories share, the
neighbors, the searches and the edge cases are in [`02-acceptance-and-edge-cases.md`](02-acceptance-and-edge-cases.md).

Each story is one issue and is tested alone: its reply on its issue is read, verified and closed without the other. Every question is
answered for Japan first, then Ming/Qing China as comparison, as each issue orders.

### User Story 1 - diagram#34: each part of the four questions on a death and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, the funeral**: what a funeral cost a household, item by item and in total - the priests' fees, the coffin, the cremation or
  burial, the procession, the meal and gifts for the mourners - for a poor commoner, a prosperous townsman or village headman, a modest
  samurai and a great house. Figures: sen (or ryo / laborer-days) per funeral by class; the share each part took (percent).
- **Q2, the grave**: what a grave cost - a plot in a temple graveyard, a wooden marker, a cut gravestone, a family monument - and what the
  stone and the mason's work came to. Figures: sen per marker or stone by kind; a plot's price.
- **Q3, posthumous names and memorial services**: what a temple asked for a posthumous Buddhist name (*kaimyo*), by grade of name, and for
  the memorial services after a death (the 7th and 49th days, the anniversaries, the services at Obon and the equinoxes). Figures: sen per
  name by grade; sen per service.
- **Q4, a household's yearly dues to its temple**: under the temple registration system (*danka*), what a parishioner household gave its
  temple in a year - set dues, the gifts at the festivals and the anniversaries, the levies for rebuilding - and what share of a temple's
  income came from its parishioners. Figures: sen a year per household by class; share of a temple's income (percent).

**Independent test**: the reply on #34 alone carries every part and figure of Q1-Q4 with a fragment file, a verdict, the periods and
classes found and empty, and what is open.

### User Story 2 - diagram#35: each part of the four questions on a life and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, a wedding**: what a wedding cost each family - the go-between's gift, the betrothal gifts (*yuino*), the ceremony and feast, the
  bride's procession - for a poor commoner, a prosperous townsman or headman, and a samurai of modest rank; whether there was any fee to a
  shrine or temple, or to an official, to marry. China: "bride-price and dowry under the Ming and Qing". Figures: sen per wedding by class,
  with the parts; any fee to marry.
- **Q2, the trousseau and dowry**: what a bride brought - the trousseau of chests, bedding and clothes, and money - by class, and what share
  of a family's income or wealth marrying a daughter took. Figures: sen by class; share of a year's income (percent).
- **Q3, the other rites of a life**: what a household spent on a child's birth and naming, the first shrine visit, the coming-of-age
  (*genpuku*), and a sixtieth birthday - the priest's part and the gifts and feast. Figures: sen per rite by class.
- **Q4, prayers, amulets, exorcism and divination**: what shrines and temples charged for a prayer said for a family (*kito*), an amulet or
  talisman (*ofuda*, *omamori*), a rite against illness or a spirit, and what a street or temple diviner, fortune-teller or mountain ascetic
  (*yamabushi*) asked. Figures: sen per prayer, amulet, rite or reading, cheapest to dearest.

**Independent test**: the reply on #35 alone carries every part and figure of Q1-Q4 with a fragment file, a verdict, the periods and
classes found and empty, and what is open.

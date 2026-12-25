# 515 - User Scenarios & Testing

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The acceptance scenarios both stories share, the canon, the
neighbors, the searches and the edge cases are in [`02-acceptance-and-edge-cases.md`](02-acceptance-and-edge-cases.md).

Each story is one issue and is tested alone: its reply on its issue is read, verified and closed without the other. The region order is
each question's own: "Japan first, then China" in #52 Q1, Q2 and Q4 and #53 Q1 and Q2; "Japan first" alone in #52 Q3 and #53 Q3 and Q4.

### User Story 1 - diagram#52: each part of the four questions on small metal goods and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, nails**: what iron nails cost by size and count - small nails for boards, large spikes for beams, the square-shanked wrought nail
  (*wakugi*) - and how much they were used, against wooden pegs and joinery. Figure: the price per hundred (or per kan of weight) by size.
- **Q2, hinges, locks and keys**: hinges, latches, locks and keys: what a padlock, a chest lock or a storehouse lock cost, plain and good.
  Figure: the price per item by grade.
- **Q3, needles, scissors and small iron**: needles, scissors and other small household iron (tweezers, awls, fishhooks): what each cost.
  Figure: the price per item (per packet of needles).
- **Q4, pots, kettles and the tinker**: iron cooking pots and kettles new, and the traveling tinker (*ikake-ya*) who mended cracked pots:
  what each cost. Figures: the price per pot or kettle by size; the charge per mending.

**Independent test**: the reply on #52 alone carries every part and figure of Q1-Q4, by region as the issue orders them, with a fragment
file and a verdict for each thing the issue names (small nails, spikes, *wakugi*; hinge, latch, padlock, chest lock, storehouse lock, key;
needles, scissors, tweezers, awls, fishhooks; pot, kettle, mending), and the periods, places, sizes and grades found and empty.

### User Story 2 - diagram#53: each part of the four questions on light and heat and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, lamp oil**: what lamp oil cost - rapeseed oil (*tane-abura*), cheaper fish oil, sesame oil - by the sho, and how many hours of light
  a measure gave in an ordinary dish lamp (*andon*). Figures: the price per sho by kind; hours of light per sho.
- **Q2, candles**: what vegetable-wax (*haze*) candles cost by size, who used them, and how they compared with oil for an hour's light.
  Figures: the price per candle by size; burning hours.
- **Q3, lanterns**: what a paper hand lantern (*chochin*), a standing *andon* and a small stone garden lantern cost. Figure: the price per
  item.
- **Q4, braziers and fire-making**: heating: what a brazier (*hibachi*) cost, plain and fine, and flint, steel and tinder for making fire.
  The issue's title also names "kindling": what was sold to start a fire (sulfur-tipped sticks, tinder, pine splints) is answered here (this
  spec's reading). Figure: the price per item.

The issues ask their prices in "sen". The history gives them in its own money beside the laborer's day (FR-008): gm-assistant converts at
the laborer-day, as the issues say ("so it converts at the laborer-day").

**Independent test**: the reply on #53 alone carries every part and figure of Q1-Q4, by region as the issue orders them, with a fragment
file and a verdict for each thing the issue names (rapeseed, fish and sesame oil; hours a sho; candles by size, their hours, their users,
an hour's light against oil's; hand lantern, *andon*, stone garden lantern; brazier plain and fine, flint, steel, tinder, kindling), and
the periods, places, sizes and grades found and empty.

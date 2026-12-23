# 520 - User Scenarios & Testing

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The acceptance scenarios the stories share, the canon, the
neighbors, the searches and the edge cases are in [`02-acceptance-and-edge-cases.md`](02-acceptance-and-edge-cases.md).

Each story is one issue and is tested alone: its reply on its issue is read, verified and closed without the others. The region order is
each question's own, quoted below.

The issues ask their prices in "sen". The history gives them in its own money beside the laborer's day (FR-008): gm-assistant converts at
the laborer-day, as the issues say ("so it converts at the laborer-day").

### User Story 1 - diagram#59: each part of the four questions on martial training and sword care and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, entering a school and tuition**: "Sword schools: what did entering a school cost (the entrance gift, *sokushu*), and monthly tuition, in a city dojo and a domain school?" Figure: "sen at entry; sen per month." Region order: "Japan first, then China (martial-arts teachers)."
- **Q2, licenses**: "Licenses: what did each grade cost (the certificate, the gifts to the master, the banquet), up to full transmission (*menkyo kaiden*)?" Figure: "sen per grade." Region order: "Japan first."
- **Q3, sword care**: "Sword care: what did polishing (*togi*) cost by blade quality, and a new mounting (scabbard, hilt wrapping, guard fitted)?" Figure: "sen per job by grade." Region order: "Japan first."
- **Q4, armor upkeep**: "Armor upkeep: what did relacing, re-lacquering and repairing a suit cost, and how often was it needed?" Figure: "sen per job; years between." Region order: "Japan first."

**Independent test**: the reply on #59 alone carries every part and figure of Q1-Q4, by region as the issue orders them, with a fragment
file and a verdict for each thing the issue names (a city hall's entrance gift and month, a domain school's; a license at each grade up to full transmission, with its certificate, gifts and banquet; a polish by blade quality, a scabbard, a hilt wrapping and a guard; relacing, re-lacquering and repair, and the years between; China's martial-arts teachers), and the periods, places, grades and kinds found and empty.

### User Story 2 - diagram#60: each part of the four questions on arts and learning and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, lessons**: "Lessons: what did a month of lessons cost in tea ceremony, flower arranging, poetry (waka, haikai), a musical instrument (koto, shamisen) and calligraphy, and the gifts expected at the seasons?" Figure: "sen per month by art; the seasonal gifts." Region order: "Japan first, then China (tutors)."
- **Q2, the head schools' licenses**: "The head-school system (*iemoto*): what did each grade of license cost, and how much reached the head of the school?" Figure: "sen per grade by art." Region order: "Japan first."
- **Q3, commissions**: "Commissions: what did a painting or a calligraphy from a known artist cost, from a local painter to a famous one?" Figure: "sen per work by the artist's standing." Region order: "Japan first, then China."
- **Q4, mounting**: "Mounting: what did mounting a hanging scroll or a folding screen cost?" Figure: "sen per mounting by size and grade." Region order: "Japan first, then China."

**Independent test**: the reply on #60 alone carries every part and figure of Q1-Q4, by region as the issue orders them, with a fragment
file and a verdict for each thing the issue names (a month of tea, flowers, waka, haikai, koto, shamisen and calligraphy, and the seasonal gifts; a license by grade and art, and the head's share; a work by a local painter, by a famous one, and a calligraphy; a hanging scroll's and a folding screen's mounting; China's tutors, artists and mounters), and the periods, places, grades and kinds found and empty.

### User Story 3 - diagram#61: each part of the four questions on writing and printing and each figure they need has a verdict and a fragment (Priority: P1)

- **Q1, writing tools**: "Writing tools: what did an ordinary and a fine ink stick, a brush and an inkstone cost?" Figure: "sen per item by grade." Region order: "Japan first, then China."
- **Q2, seals**: "Seals: what did carving a personal seal (*hanko*) cost in wood, stone and ivory, and a registered seal for business?" Figure: "sen per seal by material." Region order: "Japan first, then China."
- **Q3, a woodblock edition**: "A woodblock edition: what did carving the blocks cost per leaf, and printing and binding per copy, for a book of thirty leaves?" Figure: "sen per carved leaf; sen per printed copy." Region order: "Japan first, then China."
- **Q4, copying**: "Copying: what did a professional copyist charge by the thousand characters, or per volume, in a city and at a temple, and how fast did one write?" Figure: "sen per thousand characters; characters a day." Region order: "China first (copying by the character), then Japan."

**Independent test**: the reply on #61 alone carries every part and figure of Q1-Q4, by region as the issue orders them, with a fragment
file and a verdict for each thing the issue names (an ordinary and a fine ink stick, a brush and an inkstone; a personal seal in wood, stone and ivory, and a registered seal; a carved leaf, a printed copy, its binding, and a book of thirty leaves; a thousand characters, a volume, a day's characters, in a city and at a temple; Japan and China for each), and the periods, places, grades and kinds found and empty.

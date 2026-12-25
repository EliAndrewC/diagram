# 520 - Acceptance Scenarios and Edge Cases

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The stories these scenarios test are in
[`01-user-scenarios.md`](01-user-scenarios.md).

### Acceptance Scenarios (all three stories)

1. Each part and each figure carries one of the four verdicts of `research/money-requests.md` (ATTESTED, ATTESTED ONLY FOR, NOT ATTESTED,
   SILENT). A figure for a neighboring thing, grade, art, place or century is not an answer to the figure asked: that figure is SILENT,
   the nearest named, and a neighbor's figure never lifts the verdict of the one asked.
2. Each sum of money (FR-008) stands beside the same place and period's day wage (0250 and 0275 where they hold it), and says where that
   wage comes from. A count of years, characters or leaves, or a share, stands without one. ONE EXCEPTION (this spec's): where no wage
   of that place and period is found, the nearest stands beside it, named as of another place or decade, and the missing wage is listed
   under what is still open.
3. The regions stand in each question's own order (FR-010). No question of the twelve holds a figure from another society or cites its
   source: that stands in a question tagged `subject=comparative,money`, which the issue's question names by file (FR-011).
4. The canon each question names beside it is quoted in the REPLY beside the history, never altered or applied to a figure (this spec's
   choice: no fragment quotes it as a price of the past):
   - #59: Q1 "the skilled day; a samurai's stipend"; Q2 "the koku"; Q3 "#30's swords"; Q4 "#30's armor".
   - #60: Q1 "terakoya-fee-year"; Q2 "the koku"; Q3 "the koku"; Q4 "the skilled day".
   - #61: Q1 "the ledger's paper rows"; Q2 "the skilled day"; Q3 "#19's book prices"; Q4 "wage-clerk-day".

   Where the setting holds a line on the thing that the issue does not name, that line is quoted as the canon's too (this spec's choice, as
   518's). Those known are from three searches of 2026-12-23, by a script, any case, over `setting/l7r.md`, `setting/budgets.md`,
   `setting/RokuganHistory.md` and `gm-assistant/setting/government.md` in `/host-l7r-repo`:
   - #59, terms `\bdojos?\b|sword ?school|swordsmanship|togishi|sword polish|swordsmiths?\b|\barmou?r(er)?s?\b|scabbards?\b|the lacing|martial training|sword maintenance|weapon maintenance|weapon and armor smithies|arms and armor|equipment (allowance|maintenance)`: 43, 14, 2 and 3 lines;
   - #60, terms `calligraph|\bpoetry\b|\bpoets?\b|tea ceremon|tea master|flower arrang|ikebana|\bkoto\b|shamisen|musicians?\b|\bpainters?\b|\bpaintings?\b|hanging scroll|silk hangings|folding screen|\btutors?\b`: 35, 3, 0 and 0;
   - #61, terms `\bink\b|inkstone|\bbrush(es)?\b|personal seal|the seal of|forged papers|woodblock|\bprinters?\b|copyists?\b|\bscribes?\b|copying|bookseller|pamphlets?\b|\bbooks?\b`: 117, 13, 0 and 4.

   The list is not closed: a write session searches again for its own questions, and the searches' other hits are left to it to sort. The
   lines known to bear:
   - #59, `setting/l7r.md`: dojos where samurai train and test themselves (l. 1816, 4561, 4619, 4703, 4759, 4970); a farmer's son trained once
     a month (l. 326); sword polishers in the caste list (l. 266); licensed weapon and armor smithies (l. 892); a temple's craftsmen who make
     "the fittings, the lacing and the lacquered plates" (l. 7345); a legion company's "upkeep and replacements of weapons and armor" (l. 5751);
     `setting/budgets.md`: "sword maintenance" in the household lines of a magistrate (l. 687), a governor (l. 761) and a lord (l. 844);
     a samurai's equipment allowance, ~2 koku (l. 652, 718, 795); "Smiths, weapon and armor maintenance" (l. 1143); "Equipment maintenance"
     (l. 1166). `l7r.md` l. 7545, on schools that pass their texts to one chosen heir, is that file's own note on Japan's history (it bears
     on #60 Q2 too): it is never quoted as the canon's;
   - #60, `setting/l7r.md`: musicians (l. 222) and painters (l. 268) in the caste list; a garden for tea ceremonies (l. 5701); painted silk
     hangings (l. 7629); `setting/budgets.md`: "a piece of calligraphy by a renowned artist" as a gift to a magistrate (l. 665), children's
     tutors (l. 844), "patronage of artists and poets" (l. 845);
   - #61, `setting/l7r.md`: scribes in the caste list (l. 270); a temple's yearly money for books, ink and paper (l. 2313); a temple's
     monks who copy the Tao (l. 4325, 4351 to 4362); a sergeant's pamphlets (l. 5374); "widely-reproduced classics and cheap pillow books"
     (l. 5705); a book found in many copies (l. 6657); pine-soot ink made under license (l. 7334); a senior copyist (l. 7518); a book "copied only by a
     scriptorium licensed to do it" (l. 7403), and one copied there in two halves (l. 7488); many copies of one book ordered from a book
     merchant (l. 5224); a paper
     bearing a household's seal (l. 7673); forged papers (l. 886); `setting/budgets.md`: a magistrate's clerks, scribes by caste (l. 654), a manifest
     clerk or scribe at 9 koku (l. 970), an army's scribes and clerks (l. 1149),
     an office's paper and ink (l. 1285).

   Where the history contradicts the canon, the reply says so and the contradiction goes to the GM through `escalation-check`
   (`research/money-requests.md`).
5. What the record already holds is answered by reference, named by file and not repeated (FR-009). The overlaps:
   - **#59 Q1**: 0165 (the halls themselves; "Whether a pupil in the Edo period paid one [a monthly fee] ... no page we read says"), 0166 (domain schools as places), 0367 (a writing school's entrance gifts, festival money and dues; Osaka's Kaitokudo, 5 to 10 monme a year). No question holds a sword school's fee.
   - **#59 Q2**: none. No question holds a license's price.
   - **#59 Q3**: 0374 holds much of it: Mimasaka's ceilings of 1665 (a new blade's polish 14.5 monme, an old one's 10; collars, scabbards, lacquer, hilt wraps), Uwajima's fee by length (1662), and three real jobs (Nagoya 1763, 12 monme; Tsugaru 1814, 2,280 mon; Edo 1840, 3 *bu* 2 *shu*); no guard maker's charge. 0373 (new swords), 0376 (used ones). This question names 0374 for all of these and writes what it does not hold: the polish by the blade's quality, other places and years, a guard, a whole mounting, the upkeep a sword needed.
   - **#59 Q4**: 0375 (new suits: an armorer's quote of 150 ryo, 1794; an owner's claim of 50, 1853; China's official prices), 0376 (used and pawned), 0193 (tanners and lacing). No question holds a repair.
   - **#60 Q1**: 0367 (a writing school's fees in Shinano, Edo and Osaka, and China's tutors: 2 to 20 dollars a pupil a year at Canton in 1833, 100 or more for a private tutor's; no Japanese household tutor's pay), 0206 (writing schools as places), 0308 (entertainers; no price of an instrument). Calligraphy at a writing school is 0367's; a calligraphy master's own pupils are this question's.
   - **#60 Q2**: none. No question names a head school. A sword school's license is queue A's question (diagram#59 Q2).
   - **#60 Q3**: 0271 (Zheng Banqiao's price list, 1759: 6 taels a large piece, 2 a small, 1 a hanging scroll, half a tael a fan; no fee in Japan), 0305 (a book's illustrator lumped with its copyist, 1846), 0258 and 0268 (painting a shrine). This question names 0271 for that list.
   - **#60 Q4**: 0518, not landed on 2026-12-23 (`pages3`, feature 517: re-papering a shoji screen and a sliding door). Doors and walls are its; a scroll and a folding screen are this question's. No question holds a mounter's charge.
   - **#61 Q1**: 0264 (paper by the sheet and ink by the *jin* in Beijing, 1736: 0.04 to 3.6 taels; no ink stick, no Japanese price), 0515, not landed on 2026-12-23 (`pages2`, feature 515: mending a brush case, 24 mon). No question prices a brush, a stick or a stone.
   - **#61 Q2**: 0406 (a man fined for setting a seal to forged loan papers), 0364, 0382 and 0384 (a broker's "seal fee", a commission and no price of a seal), 0511, not landed ("seal money", a loan). No question prices a seal.
   - **#61 Q3**: 0305 (what books sold for, by the leaf and set, and Bakin's own fee; nothing on the blocks). It rests on two standing sources whose cost figures it did not take: `sato-1994-bakin-junpitsuryo` and `chow-2010-mingqing-book-prices`.
   - **#61 Q4**: 0305 (the imperial copyists' 1,000 characters a day, unpaid; Mao Yi's hand copies at no more than 0.4 tael for a copy in one volume; one fair copy of 1846, its copyist's share not told apart; no Japanese rate), 0307 (a plaint fair-copied at 100 cash a sheet; no scribe by the day in Japan), 0430 (a lawful scribe's fee for a complaint, no copying rate: 10 cash allowed in Hunan in 1741, 20 and 30 in Fujian in 1794), 0497, not landed on 2026-12-23 (`pages10`, feature 507: a letter written at Singapore, 3 to 6 cents). This question names them.
   - All: 0250 and 0275 (day wages), 0287 and 0277 (copper and silver), 0288 (China's day wage).

   What the issues' own questions share is written once (this spec's choice): a sword school's license is #59 Q2's and an art's #60 Q2's; a
   calligraphy written to order is #60 Q3's and a text copied for pay #61 Q4's; a book's illustrator is #61 Q3's, whose picture is part of
   the edition; the fair copy a block cutter worked from is #61 Q3's, and Q4 names it.

   Numbers not landed are read off the page trees by the write session that needs them. If one does not land, or is silent on the
   part, this feature searches and answers that part itself.

   Which of these give a figure asked, and every hit of the searches classified held or a false hit, is the plan's (this spec's
   choice, as 518's). The searches, run 2026-12-23 by a script over each question's visible text (its tags and comments taken out), over this
   tree and every page tree together, any case:
   - #59 Q1, terms `\bdojo\b|道場|sword(smanship)? (school|teacher|master|lesson)s?|fencing|martial|束脩|sokushu|入門料|武芸|剣術`, returns 9: 0138 0164 0165 0166 0170 0203 0373 0375 0376;
   - #59 Q2, terms `menkyo|免許|目録|皆伝|kaiden|印可|transmission|licen[cs]es? (in|of|from) (a|the) (school|master|art)`, returns 0;
   - #59 Q3, terms `sword polish\w*|polish(ed|ing)? (a |the |of )?(sword|blade)s?|togishi|研師|研ぎ|scabbards?|\bhilts?\b|tsuba|鞘|拵|sword guards?|sword mount\w*`, returns 9: 0038 0088 0190 0264 0276 0373 0374 0393 0394 (0038, 0088, 0190 and 0264 for "mitsuba" and "kosatsuba", false hits);
   - #59 Q4, terms `\barmou?r\w*|甲冑|具足|鎧|\bhelmets?\b|縅`, returns 17: 0061 0087 0115 0118 0123 0163 0164 0170 0193 0360 0374 0375 0376 0386 0408 0479 0502 (0061 and 0087 for an armored bank, false hits);
   - #60 Q1, terms `tea ceremony|茶の湯|flower arrang\w*|ikebana|生花|haikai|俳諧|\bwaka\b|\bkoto\b|shamisen|三味線|calligraph\w*|手習|稽古|music (teacher|lesson)s?|\btutors?\b|terakoya|寺子屋|束修`, returns 10: 0107 0129 0166 0177 0206 0210 0271 0308 0367 0392 (0177 and 0210 for Koto ward, false hits);
   - #60 Q2, terms `iemoto|家元|head schools?|許状|点料|tensha|点者|相伝`, returns 0;
   - #60 Q3, terms `painters?\b|paintings?\b|絵師|畫師|画料|潤筆|润笔|calligraph\w*|揮毫`, returns 26: 0156 0165 0166 0174 0193 0217 0233 0255 0258 0263 0264 0265 0266 0268 0271 0275 0327 0368 0419 0442 0443 0451 0456 0469 0471 0510 (most for house painters);
   - #60 Q4, terms `hanging scrolls?|表具|表装|裱|mount(ed|ing)? (a |the |of )?(hanging )?(scroll|painting|screen)s?|folding screens?|屏風|scroll[- ]mounter`, returns 1: 0271 (for a scroll's writing, a false hit);
   - #61 Q1, terms `\bink(s|stones?| sticks?)?\b|硯|墨|\bbrush(es)?\b|毛筆|筆屋`, returns 15: 0073 0074 0077 0078 0090 0091 0190 0264 0276 0305 0367 0394 0497 0498 0515 (0073, 0074, 0077 and 0078 for brushwood, false hits);
   - #61 Q2, terms `\bseals?\b|hanko|印判|判子|印章|刻印|印形`, returns 29: 0023 0077 0138 0146 0165 0166 0176 0190 0206 0221 0230 0304 0364 0382 0384 0406 0409 0410 0418 0419 0422 0425 0430 0432 0433 0435 0477 0511 0516 (Hankou the city, *hanko* the domain school and a sealed bund among them, false hits);
   - #61 Q3, terms `wood-?blocks?|block[- ]cutt\w*|板木|版木|刻工|刻書|雕板|彫師|printing blocks?|publishers?\b|printed (book|copy|copies)`, returns 3: 0208 0305 0317;
   - #61 Q4, terms `copyists?\b|cop(y|ied|ying) (a |the |out )?(book|manuscript|sutra|by hand)s?|sutras? cop\w*|写本|筆耕|寫書|抄書|傭書|写経|thousand characters|\bscribes?\b`, returns 11: 0099 0113 0305 0307 0334 0362 0366 0378 0404 0430 0497;
   "school", "lesson", "copy", "print", "screen" and "license" alone are left out of the terms (this spec's choice: they match much of the
   record).
6. **Range over time and place** (FR-010). Each question shows its figures by period and by place, and by the grades, arts, materials and
   kinds it names, and says which of these hold nothing.

### Edge Cases

The issues state none of these; each is this spec's choice.

- A fee a school set, a gift left to the pupil's means, a sum a pupil's account book enters and a story of a dear master are four, each named.
- A domain school that took no fee is an answer, with who paid its teachers; a lord's gift to a teacher is no pupil's fee.
- A school of the spear, the bow, gunnery or jujutsu answers for itself and is named; it does not make the sword school's figure ATTESTED.
- A license's fee told by a school of today about its own past is a claim of that school. A rank in the blind musicians' guild was bought
  for its income, and is no pupil's license.
- A polish at the smith's, a polish of an old blade, an appraisal and its certificate are apart. A decorated mounting by a famous maker is no
  ordinary one, and a guard sold as a work of art no guard fitted to a new mounting.
- A new suit, a suit renewed by order after a term of years, and a repair are three; so are a lord's store and a samurai's own suit.
- A fee by the lesson, by the month and by the season are apart; a teacher who came to the house and one the pupil went to likewise; a
  professional's training for a trade is no amateur's lesson.
- A posted price list, a sum paid, a gift in thanks, a stipend to a painter in service and what a dealer later asked are five. A picture by the
  painter's pupils under their name is said where the source says it.
- A new mounting, a remounting of an old scroll and a repair are apart; the silk, the roller ends and the box are named where the source has
  them.
- An ink stick by the piece and by weight, a brush alone and in a bundle, an inkstone's stone and its box are apart. A collector's price for an
  old ink or stone is no shop's price.
- A seal's stone, its carving and its registration are three; an official's seal cast by the state is none of them.
- A block carved on both faces, a leaf of two pages and a page are three counts. Carving, writing-out, illustration, wood, paper, printing and
  binding are apart. A house that kept its blocks and printed again paid no carving for the later copies.
- A copyist paid by the count, a clerk paid by the year, a pious copy given as merit and a scholar's own copy are four; only the first is a rate.
  A quota set for the unpaid is a speed.
- A price is kept in the source's unit; every conversion to sen or laborer-days is this project's arithmetic, labeled, with the wage and the
  rate it rests on and their dates.
- A figure from Japan before 1603, or from China before 1368, carries its own verdict for that period and never answers for Edo, or for the
  Ming and Qing. A figure of Japan after 1868, or of China after 1912, is given with its date and no verdict.
- A text read only through machine reading of a scan or manuscript is cited only where the passage was read on the page image.

# 504 - Acceptance Scenarios and Edge Cases

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The stories these scenarios test are in
[`01-user-scenarios.md`](01-user-scenarios.md).

### Acceptance Scenarios (all three stories)

1. Each part and each figure carries one of the four verdicts of `research/money-requests.md` (ATTESTED, ATTESTED ONLY FOR, NOT ATTESTED,
   SILENT). A figure for a neighboring trade, post, grade, place or century is not an answer to the figure asked: that figure is SILENT,
   the nearest named, and a neighbor's figure never lifts the verdict of the one asked.
2. Each price or wage stands beside the same place and period's day wage (0250 and 0275 where they hold it), and says where that wage
   comes from. A count, a ratio or a percent stands without one (this spec's reading: a share has no unit to set beside a wage): the shares
   of servants (#32 Q1, Q3), a porter's days of work (#33 Q1), the bearers' share (#33 Q2), days in transit (#33 Q3), the boat owner's
   share (#39 Q2), women's share of household income (#39 Q4). EXCEPTION (this spec's, as 488's): where no wage of that place and period is
   found, the nearest wage stands beside it, named as of another place or decade, and the missing wage is listed under what is still open.
3. Japan comes first, then China, in each question, as each issue orders.
4. The canon each question names beside it is quoted beside the history, never altered or applied to a figure:
   - #32: Q1 "`setting/l7r.md` castes and town populations; the skill's rule that a household servant is paid less in coin because board
     and lodging come with the post (`questions.md`, Wages)"; Q2 "the ledger's live-in rows: manservant 1.6-2.9 koku, maid 1.6-2.5 koku,
     merchant clerk 2.6-4.7 koku, all with board on top"; Q3 "the ledger's placement cut (an eighth of the wage, 0361) and the laborer's
     day (12.5 sen)";
   - #33: Q1 "the ledger's `post-station porter, official fare, 1665` and the unskilled day 12.5 sen"; Q2 "none; `setting/l7r.md` ranks
     (who rides in what is a matter of rank)"; Q3 "none"; Q4 "the ledger's river freight (0280)";
   - #39: Q1 "the ledger's unskilled day and year (12.5 sen; 3.12 koku)"; Q2 "the ledger's coastal ship and crew rows (0354-0358)"; Q3 "the
     ledger's charcoal rows (0279)"; Q4 "the household-work findings (0311-0317: the fiber chain's hours)".

   Where the setting holds a line on the thing that the issue does not name, that line is quoted as the canon's too. Where the history
   contradicts the canon, the reply says so and the contradiction goes to the GM through `escalation-check` (`research/money-requests.md`).
5. What the record already holds is answered by reference, named by file and not repeated (FR-009). The overlaps:
   - #32: 0115 (servants in a samurai household and how they were hired), 0307 (a clerk, a guard, a skilled servant), 0361 (each rank of
     manservant, and the placement cut), 0362 (women servants), 0363 (the steward or head clerk), 0364 (what came beyond the wage; board's
     worth), 0366 (a groom for hire), 0250 and 0275 (day wages), 0311 (days worked a year).
   - #33: 0260 (hiring a horse or a porter), 0278 (stone by cart and by porter), 0280 (by water against by land), 0281 (how far goods
     traveled), 0354 to 0358 (coastal voyages, ships and crews), 0366 (a groom for hire), 0250, 0275, 0311.
   - #39: 0315 (what a city household bought: the vegetable peddler's day), 0306 (a smith's earnings), 0307, 0308 (an entertainer's), 0365 to
     0368 (carpenters, grooms and cartwrights, teachers, embroiderers and fletchers), 0279 (charcoal), 0354 to 0358 (crews), 0311 to 0317
     (household work and the making of cloth), 0250, 0275; and the question on the food stall keeper's and peddler's trade that 488's third
     queue is to write for diagram#31 Q2. It does not exist yet (2026-12-22): #39 Q1's part answered by reference to it, and the reply
     on #39, wait until that question exists and its file can be named. If it does not land, or leaves the peddler's day silent, #39 Q1
     searches and answers that part itself.

   Which of these give a figure asked, and every hit of the searches below classified held or a false hit, is the plan's (this spec's
   choice, as 488's). The searches, run 2026-12-22, each
   `grep -lIiE '<terms>' research/questions/*.html | sed 's#research/questions/##; s/-.*//' | sort -u`:
   - #32, terms `hokonin|奉公人|manservant|menservants|maidservant|\bmaids?\b|live-in|lived in, |live-out|kayoi|通い|通番頭|washerwoman|seamstress|hitoyado|人宿|kuchiire|口入|chugen|中間|komono|\bservice migration|ninbetsu|人別|shumon aratame|宗門|board wages|bondservant|奴婢|雇工人`,
     returns 61:
     0001 0004 0017 0028 0030 0091 0093 0095 0097 0105 0107 0114 0115 0116 0118 0120 0126 0139 0140 0144 0154 0155 0160 0161 0165
     0170 0171 0181 0185 0188 0202 0203 0212 0221 0235 0238 0252 0253 0254 0259 0262 0273 0285 0290 0295 0307 0311 0312 0315 0316
     0334 0337 0340 0361 0362 0363 0364 0365 0366 0367 0368;
   - #33, terms `\bporters?\b|kumosuke|雲助|ninsoku|人足|palanquin|\bkago\b|駕籠|norimono|乗物|sedan|轎|courier|hikyaku|飛脚|民信局|minxinju|\bletters?\b|\bferry|\bferries|ferrym[ae]n|渡し|river crossing|Oi River|大井川|boatm[ae]n|船頭|腳夫`,
     returns 108:
     0016 0031 0036 0040 0047 0056 0059 0063 0081 0084 0086 0087 0088 0089 0090 0095 0104 0115 0120 0121 0126 0130 0133 0138 0142
     0155 0163 0165 0166 0174 0175 0176 0179 0181 0183 0185 0188 0190 0193 0203 0205 0210 0224 0225 0232 0242 0244 0252 0254 0255
     0256 0257 0258 0259 0260 0262 0264 0265 0266 0268 0269 0270 0271 0273 0274 0275 0278 0279 0280 0281 0282 0283 0288 0289 0292
     0295 0302 0305 0306 0307 0309 0310 0311 0316 0318 0326 0333 0334 0335 0336 0337 0339 0340 0341 0343 0344 0345 0352 0353 0355
     0357 0358 0359 0361 0362 0364 0366 0368;
   - #39, terms `peddler|furiuri|振売|棒手振|bote-furi|shopkeeper|noodle stand|sundries|fisherm[ae]n|fishing household|net owner|網元|sailor|\bcrews?\b|水主|\bminers?\b|\bmines?\b|Sado|Ikuno|Besshi|woodcutter|charcoal burner|炭焼|杣|piecework|spinning|weav(ing|er)|reeling|糸取|sewing|賃機|賃織`,
     returns 88:
     0018 0023 0027 0028 0029 0040 0048 0051 0054 0063 0072 0073 0075 0079 0085 0086 0096 0097 0099 0100 0104 0122 0126 0135 0138
     0171 0173 0176 0183 0196 0197 0201 0205 0209 0212 0222 0225 0226 0232 0233 0255 0256 0261 0262 0265 0266 0268 0270 0271 0273
     0276 0278 0279 0281 0288 0295 0306 0308 0311 0312 0313 0314 0315 0316 0317 0318 0319 0320 0323 0324 0328 0331 0334 0335 0336
     0337 0339 0352 0353 0354 0355 0356 0357 0358 0360 0362 0365 0368.

   "servant", "clerk", "apprentice" and "boat" are left out of the terms (this spec's choice: they match much of the record).
6. **Range and time** (FR-011). Each question of #33 and #39 shows its figures by period - Muromachi or Sengoku where one survives, the
   seventeenth century, the eighteenth, 1800 to the Restoration; for China, Ming and Qing by the source's own date - and by class of customer, employer or worker, cheapest
   to dearest, and says which of these hold nothing.

### Edge Cases

The issues state none of these; each is this spec's choice.

- A servant whose footing (live-in or live-out, fed or not) the source does not state is recorded as that and is put under neither by this
  project. Lodging without board, or board without lodging, is its own footing.
- A servant (*genin*, *hokonin*) a register counts in the master's household is recorded as counted there. That servant is called live-in
  only where the source, or the historian reading the register, says the register shows residence; otherwise the match to "live-in" is
  this project's reading, labeled, with what kind of register it is. A register that cannot show those who lived out says nothing of
  their share, and the question says so.
- A bondservant (*nubi*, a hereditary *fudai* servant) is recorded as that, apart from hired servants.
- A fare fixed by authority, a guild's tariff, a price paid in an account, a historian's average and a story's or a traveler's figure are
  each given as what they are, never blended.
- A customer's fare is not the carrier's take: a palanquin's, a boat's or a courier's price and what its bearers or boatmen got of it are
  two figures, and one never stands for the other.
- A gross taking is not an income: what a peddler, a shop or a boat took, and what the household kept after stock, rent and hands, are two
  figures.
- A distance is given in the source's ri or li and a letter's price by the source's weight, bundle or days; a figure per ri or per letter
  worked from it is this project's arithmetic, labeled. So is every conversion to sen or to laborer-days, with the wage and the rate it
  rests on and their dates.
- A figure from Muromachi or Sengoku Japan is within what #33 and #39 ask and carries its own verdict for that period; it never answers for
  Edo. A figure of Japan after 1868, or of China before 1368 or after 1912, is given with its date and no verdict. In #32, which names the Edo
  period alone for Japan, a figure of Japan before 1603 is given with its date and no verdict; its Chinese window is the same, 1368 to 1912.
- A text read only through machine reading of a scan or manuscript is cited only where the passage was read on the page image.

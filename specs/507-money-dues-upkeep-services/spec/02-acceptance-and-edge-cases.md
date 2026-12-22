# 507 - Acceptance Scenarios and Edge Cases

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The stories these scenarios test are in
[`01-user-scenarios.md`](01-user-scenarios.md).

### Acceptance Scenarios (all three stories)

1. Each part and each figure carries one of the four verdicts of `research/money-requests.md` (ATTESTED, ATTESTED ONLY FOR, NOT ATTESTED,
   SILENT). A figure for a neighboring fee, trade, kind of work, class, place or century is not an answer to the figure asked: that figure
   is SILENT, the nearest named, and a neighbor's figure never lifts the verdict of the one asked.
2. Each price, fee, fine or due stands beside the same place and period's day wage (0250 and 0275 where they hold it; 0288 for China), and
   says where that wage comes from. A count, a ratio or a percent stands without one (this spec's reading: a share has no unit to set beside
   a wage): days spent on a suit (#36 Q2), dues as a share of takings (#36 Q3), carpenter-days (#37 Q1), upkeep as a share of value and how
   often mats and paper were renewed (#37 Q4), a rate of interest (#38 Q4). EXCEPTION (this spec's, as 504's): where no wage of that place
   and period is found, the nearest wage stands beside it, named as of another place or decade, and the missing wage is listed under what
   is still open.
3. Japan comes first, then China, in each question, as each issue orders.
4. The canon stands beside the history, quoted, never altered or applied to a figure. The issues' own lines:
   - #36: Q1 "`setting/l7r.md` tariffs ("point-of-sale, not point-of-transit")"; Q2 "the setting's magistrates (the `/law` skill)"; Q3
     "the setting's merchant guilds (`setting/` merchants notes)"; Q4 "none";
   - #37: Q1 "the ledger's skilled day (17-34 sen) and the shrine sanctuary (12.7-18.2 koku, 0255)"; Q2 "the ledger's Regency English
     gardeners (comparative, 0252)"; Q3 "the ledger's roof rows (shrine builder, scaled by roof area)"; Q4 "rent at 3-6% of a property's
     value a year (0265)";
   - #38: Q1 "none"; Q2 "none"; Q3 "the ledger's day scribe (20-40 sen, estimated)"; Q4 "`setting/l7r.md`: moneylending by the Temples of
     Ebisu and Fukurokujin".

   Where the setting holds a line on the thing that the issue does not name, that line is quoted as the canon's too, the issue's "none" as
   the issue's. The list below is a SAMPLE, known on 2026-12-22; the full search of `/host-l7r-repo/setting/` for each question's terms, its
   command and every hit classified as on the thing or a false hit, is the plan's. In `/host-l7r-repo/setting/`, `l7r.md` unless said:
   - #36 Q1: "the no-tolls-on-Imperial-roads rule" (881); travel papers, which "it is customary to ask to see" (5226-5230); Imperial travel
     papers, and officials who shake down travelers without them (6977); travel records kept by the country monk (683). Q2: gifts to a
     Minister of Justice from litigants (954-956); small disputes settled by the headman (779). Q3: business license fees, sake brewing
     first, pawnbrokers licensed, "Small artisans and casual traders are generally not licensed" (892); `budgets.md`: large brewers' annual
     licenses that "approach 100 koku" (734), a domain's licenses and special assessments (784), guild offerings among a daimyo's minor gifts
     (819). Q4: corvee, "typically 10 to 20 days in normal times" a household a year (926; `RokuganHistory.md` 333); fines "within statutory
     limits" (954-956).
   - #37 Q1 and Q4: the Temple of Bishamon's "Maintenance, cleaning, repair, and renovations", ~1,000 koku, ~10% of its year (2309), and its
     custodians, who bring in outside contractors (4323). Q2: the 11 Imperial Gardens of Chai Sedo, their ponds, and their gardeners and
     stonemasons (3098-3102, 5643-5705). Q2 and Q4: `budgets.md`, garden and grounds upkeep among many things in one sum: a governor's
     household operations, ~1,500 koku (759), a daimyo's, ~7,200 (842), an Imperial magistrate's manor maintenance, ~700 (1284).
   - #38 Q1: "Rokugan's medicine is primitive" (3303); poppy juice "in every physician's kit" (7339). Q2: Fox lands' bathhouses, run by the
     Temples of Ebisu and Jurojin (7351); a group rate at a bathhouse (5436). Q3: masseurs among the hinin (225), scribes among the heimen
     (270). Q4: the Temple of Benten's narrow exception for weddings and dowries (7318, 7344); the Debt Cases' "illegally high rate of
     interest", and copper lent for silver repaid (5378-5382); pawnbrokers licensed (892). Beside the setting, the money skill's own rule
     (its `SKILL.md`, "GM 2013"): interest of "15-20% a year in cities, ~25% in the countryside including fees".

   Where the history contradicts the canon, the reply says so and the contradiction goes to the GM through `escalation-check`
   (`research/money-requests.md`).
5. A figure the record already holds is answered by reference, named by file and not repeated (FR-009). What is marked SILENCE answers
   nothing: this feature searches and answers that part itself, the earlier silence named as a lead. The overlaps:
   - #36: 0259 (a night at an Edo lawsuit inn), 0307 (who drew up a litigant's papers; SILENCE: what an inn or a suit-broker charged for
     it), 0276 (Sakai's tobacco-knife guild, its shares and yearly license money; the price of a Takefu forge share), 0278 (the fee for
     Osaka's carts), 0282 (tea merchants' license), 0293 (the salt license), 0260 (post-station fares), 0365 (a craftsman's license), 0352
     (what a broker kept), 0245 and 0311 (a village's own fines), 0296 (labor service merged into the silver levy).
   - #37: 0255 to 0258 and 0268 to 0271 (a shrine's buildings, roof, stone and furnishings, some repairs among them; SILENCE: the price of a
     cypress-bark roof, 0256, and of vermilion or lacquer, 0268), 0257 (earthwork), 0265 (rent against value; a part of the rent set aside
     for rebuilding), 0275 and 0365 (craftsmen's days; a temple's bath repaired in 1837), 0276 (a temple bathhouse's accounts), 0337 (mats
     and matting), 0264 (SILENCE: no price of Mino paper), 0312 (a farm household's own repair days), 0252 (Regency gardeners, comparative).
   - #38: 0315 (the bathhouse fee and the order of 1841; washing sent out; the greengrocer's stock money lent at interest by the day), 0362
     (money given a maid for hairdresser and bath), 0265 (a Beijing barber's wage), 0251 (interest on village and land loans), 0353 (interest
     on money put in a ship), 0307 (1% a month in a merchant house's fund), 0363 and 0364 (a pawnbroker's clerks), 0261 (SILENCE: no price
     for sewing a kimono), 0342 (medicines at Nagasaki), 0367 (teachers of writing).
   - all three: 0250, 0275 and 0288 (day wages).
   - features 504 and 506, whose questions do not exist yet (2026-12-22; FR-009 says what an answer by reference waits for): 504's #33 Q4
     has the ferries and river crossings, which #36 Q1 excludes itself. 504's #32 Q2 and #39 Q4 have what a woman who came in by the day to
     wash or sew, or sewed at piecework, EARNED; what the customer PAID for a garment washed or a kimono sewn is #38 Q3's, and each names the
     other. 506's #35 Q3 has a birth and names the midwife's fee as answered here (#38 Q1). 506's #34 has a household's dues to its temple; the
     fee for a travel pass a temple wrote is #36 Q1's.

   Which of these give a figure asked, and every hit of the searches below classified held or a false hit, is the plan's (this spec's
   choice, as 504's). The searches, run 2026-12-22, each
   `grep -lIiE '<terms>' research/questions/*.html | sed 's#research/questions/##; s/-.*//' | sort -u`:
   - #36, terms `tegata|手形|sekisho|関所|\btolls?\b|lawsuit|litigant|litigation|kujiyado|公事宿|lougui|陋規|guild shares?|kabu\b|株仲間|myoga|冥加|\bunjo\b|運上|yatie|牙帖|licen[cs]e|\bfined\b|\bfines? (of|for|an)\b|過料|kuniyaku|国役|sukego|助郷|町入用|ward (expenses|levy|levies)|fire watch|corv[eé]e|labor service`,
     returns 96:
     0005 0020 0036 0038 0057 0061 0064 0068 0074 0078 0081 0082 0086 0096 0097 0098 0099 0100 0104 0106 0110 0113 0120 0122 0125
     0128 0130 0133 0138 0140 0142 0143 0147 0155 0157 0158 0160 0163 0165 0168 0176 0177 0181 0183 0185 0187 0188 0190 0193 0194
     0196 0198 0202 0203 0204 0205 0207 0210 0212 0214 0219 0221 0233 0245 0251 0258 0259 0260 0265 0270 0272 0273 0275 0276 0278
     0279 0282 0283 0287 0293 0296 0307 0309 0310 0311 0315 0331 0339 0341 0343 0352 0354 0358 0363 0365 0367;
   - #37, terms `niwashi|gardener|植木屋|庭師|ornamental pond|garden pond|rockery|假山|plasterer|sakan\b|左官|roofer|屋根屋|re-?roof|re-?thatch|畳替|表替|tatami-?maker|re-?cover(ed|ing)? (the )?(tatami|mats)|shoji|障子|re-?paper|lacquer|vermilion|修復|修理|\brepair(s|ed|ing)?\b|upkeep`,
     returns 121:
     0001 0014 0015 0017 0019 0021 0027 0035 0046 0049 0050 0051 0053 0054 0061 0062 0065 0068 0072 0073 0077 0081 0082 0084 0088
     0090 0091 0093 0095 0101 0102 0103 0104 0105 0107 0111 0116 0117 0120 0121 0123 0125 0126 0130 0133 0136 0139 0147 0156 0158
     0160 0164 0165 0166 0172 0179 0183 0185 0188 0190 0191 0192 0194 0203 0205 0215 0219 0220 0221 0222 0223 0224 0225 0226 0227
     0228 0229 0231 0232 0233 0234 0236 0238 0239 0246 0252 0253 0255 0256 0257 0258 0260 0262 0265 0266 0268 0269 0270 0271 0272
     0273 0275 0276 0279 0284 0290 0306 0310 0311 0312 0325 0335 0338 0354 0357 0358 0359 0360 0365 0366 0367;
   - #38, terms `physician|\bdoctors?\b|medicine|midwi(fe|ves)|\bbarbers?\b|hairdress|kamiyui|髪結|bathhouse|public bath|銭湯|湯屋|masseu(r|se)|\banma\b|按摩|letter-writer|laundress|seamstress|umbrella|\btinker|鋳掛|\bpawn|moneylend|money-lend|interest (rate|of|at)|rate of interest|tanomoshi|頼母子|無尽|\bmujin\b|usury|典當|當鋪|質屋`,
     returns 50:
     0009 0015 0044 0045 0105 0123 0138 0156 0167 0183 0192 0195 0200 0201 0202 0205 0206 0207 0212 0213 0227 0232 0233 0251 0252
     0253 0261 0264 0265 0276 0289 0293 0307 0311 0315 0324 0329 0340 0342 0343 0344 0352 0353 0354 0358 0361 0362 0363 0364 0366.

   "gift", "wall", "roof", "garden", "share" and "loan" alone are left out of the terms (this spec's choice: they match much of the
   record).
6. **What other open requests ask stays with them** (this spec's choice). A passage met on one goes in the handoff as a lead, neither
   searched for nor written here:
   - diagram#50 (debt): the rice brokers (*fudasashi*) as a trade, lending to domains, how a debt was collected, default, the cancellations,
     how deep in debt each class stood, and the check of Goldsmith's figures. What a samurai on his stipend was charged is #38 Q4's own
     words, so that rate is answered here whoever lent, a rice broker included.
   - diagram#46 (building materials): what stone, tile, lime or timber cost by itself. The materials of a repair, as its account gives them,
     are #37's.
7. **Range and time** (FR-011). Each question shows its figures by period - Muromachi or Sengoku where one survives, the seventeenth
   century, the eighteenth, 1800 to the Restoration; for China, Ming and Qing by the source's own date - and by class of customer, cheapest
   to dearest (for #38 Q4 by lender and borrower), and says which of these hold nothing.

### Edge Cases

The issues state none of these; each is this spec's choice.

- A ceiling or fee fixed by law, a guild's tariff, a sum paid in an account, a historian's average and a story's or a traveler's figure are
  each given as what they are, never blended. A fee fixed by law is not what was paid.
- A payment to an official is given as what its source calls it (a gift, a fee, a bribe), never relabeled.
- A customer's price is not the worker's take: what a physician, a barber or a plasterer was paid by the customer and what the hand who did
  the work got of it are two figures.
- A new building's price never answers for a repair. A temple's repair answers #37 Q1 for a temple, which that question names; a shrine's or
  a castle's job is ATTESTED ONLY FOR it, and none of the three stands for a city house's.
- A rate per ken, tsubo, mat or square meter names that measure's length where the source gives it.
- A rate of interest is given by the source's own term (a month, a year, a loan). A yearly figure worked from it is this project's
  arithmetic, labeled, simple unless the source compounds; an intercalary month is said where the source charges it. An advance deduction or
  a fee on a loan is stated apart from the rate. A legal cap is never written as the rate charged.
- Every conversion to sen or to laborer-days is this project's arithmetic, labeled, with the wage and the rate it rests on and their dates.
- A figure from Muromachi or Sengoku Japan is within what the issues ask and carries its own verdict for that period; it never answers for
  Edo. A figure of Japan after 1868, or of China before 1368 or after 1912, is given with its date and no verdict.
- A text read only through machine reading of a scan or manuscript is cited only where the passage was read on the page image.

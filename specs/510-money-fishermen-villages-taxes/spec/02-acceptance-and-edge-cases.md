# 510 - Acceptance Scenarios and Edge Cases

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The stories these scenarios test are in
[`01-user-scenarios.md`](01-user-scenarios.md).

### Acceptance Scenarios (all three stories)

1. Each part and each figure carries one of the four verdicts of `research/money-requests.md` (ATTESTED, ATTESTED ONLY FOR, NOT ATTESTED,
   SILENT). A figure for a neighboring trade, household, village, water, due, place or century is not an answer to the figure asked: that
   figure is SILENT, the nearest named, and a neighbor's figure never lifts the verdict of the one asked.
2. Each money figure (FR-008's list) stands beside the same place and period's day wage (0250 and 0275 where they hold it), and says where
   that wage comes from. A count, a ratio, a percent, a length of time or a distance stands without one (this spec's reading: it is no money
   figure, and the issues ask it of "each money figure"): fishing against farming and the shares of a catch (#42 Q1), days at sea and
   households that also farmed (#42 Q2), the spread of years and the boats or men lost (#42 Q3), women's share of an income (#42 Q4), the
   households, boats and shares of #43 Q1, a catch series (#43 Q3), a burden, a commission or a fisherman's share as a percent (#44 Q1 to
   Q3) and the untaxed share (#44 Q4). EXCEPTION (this spec's, as 508's): where no wage of that place and period is found, the nearest wage
   stands beside it, named as of another place or decade, and the missing wage is listed under what is still open.
3. Japan comes first, then China, in each question, as each issue orders; #44 Q1 is Japan alone and #44 Q2 China alone. No question of the
   twelve holds a figure from another society or cites its source: that stands in a question tagged `subject=comparative,money`, which the
   issue's question names by file (FR-011).
4. The canon each question names beside it is quoted beside the history, never altered or applied to a figure:
   - #42: Q1 "the ledger's `farm family, take-home after rent and tax`"; Q2 "the ledger's days worked a year (0311)"; Q3 "none"; Q4 "the
     household-work findings (0311-0317)";
   - #43: Q1 "`setting/demographics.md` and the five sizes of settlement (0001)"; Q2 "none"; Q3 "none"; Q4 "the setting's magistrates (the
     `/law` skill)";
   - #44: Q1 "the ledger's `land tax on a family plot`"; Q2 "none"; Q3 "the ledger's wholesaler margin (0352)"; Q4 "none".

   Where the setting holds a line on the thing that the issue does not name, that line is quoted as the canon's too (this spec's
   choice, as 508's). Those known, from `make canon TERMS="fishing|fishermen|coastal|salt monopoly|small assessments|komononari|tariff|smuggl"`
   on 2026-12-22 (the list is not closed; the write session searches again for its own questions):
   - #44 Q1, `setting/budgets.md` (l. 643): "coastal counties with substantial fishing or salt-making operations" are among those that
     "collect additional "small assessments" (in the Tokugawa *komononari* sense) beyond what is shown here, sometimes amounting to several
     hundred koku per year, occasionally more for an exceptional county";
   - #44 Q2, `setting/budgets.md` (l. 886): the Imperial salt monopoly, "regional rather than universal";
   - #44 Q3 and Q4, `setting/l7r.md` (l. 892): business license fees, laid on "the larger merchant houses in any given town", while "Small
     artisans and casual traders are generally not licensed".

   Where the history contradicts the canon, the reply says so and the
   contradiction goes to the GM through `escalation-check` (`research/money-requests.md`).
5. What the record already holds is answered by reference, named by file and not repeated (FR-009). The overlaps:
   - #42: 0311 to 0317 (a farm family's work, year and income), 0250 and 0275 (day wages), 0353 to 0358 (coasters' hands and returns); and,
     not landed on 2026-12-22, feature 504's question for diagram#39 Q2 (0425, what fishermen and sailors earned) and feature 508's for #45
     (0411, a great net's crew, shares, good and bad years; 0412, whaling; 0413, processed fish; 0414 and 0420, what fish cost). The issue:
     "diagram#39 Q2 asks a fishing household's income in one line; this asks the whole living. Read together."
   - #43: 0001 (the five sizes of settlement), 0180 (fish and produce markets at the landing), 0018 and 0024 (fish ponds); and, not landed,
     0398 (what boats paid), 0405 and 0422 (licenses and guild shares), 0404 and 0430 (what going to law cost), 0425.
   - #44: 0352 (the wholesaler's margin), 0339 to 0345 (producer to market), 0180, 0311 to 0317 (the farmer's taxes), 0177 (river watch
     posts); and, not landed, 0398 (boat taxes: 508's spec, acceptance scenario 5, left "a due on a catch, a fishing ground or fishing boats alone" to #44), 0405,
     0415, 0421 and 0422 (license dues), 0411 to 0414 and 0420, 0425.

   The numbers not landed were read off the page trees on 2026-12-22 and are reserved there. The parts answered by reference to them, and
   the replies those parts stand in, wait until each file has landed. If one does not land, or is silent on the part, this feature searches
   and answers that part itself.

   What two of this feature's issues share is written once: how a catch was divided is #42 Q1's; debt to a wholesaler, how deep it ran, is
   #42 Q3's, and the terms of advances and the commission #44 Q3's; the leave to fish and its price is #43 Q2's, and a yearly due on a net,
   boat or ground #44 Q1's and Q2's; how much of a catch a household ate and sold is #42 Q1's, and what escaped the taxed market #44 Q4's; the
   share of fishing households that also farmed is #42 Q2's, and the kinds of village #43 Q1's (this spec's choice). Each names the other by file.

   Which of these give a figure asked, and every hit of the searches below classified held or a false hit, is the plan's (this spec's
   choice, as 508's). The searches, run 2026-12-22, each
   `grep -lIiE '<terms>' research/questions/*.html | sed 's#research/questions/##; s/-.*//' | sort -u`:
   - #42, terms `fisher(m[ae]n|folk|wom[ae]n)|fishing (household|season|year|family|families)|漁師|漁民|漁夫|猟師町|網子|水主|\bama\b|海女|海士|diving wom[ae]n|abalone|鮑|share of the catch|代分け|漁戶|渔户|漁戸|widow`,
     returns 16:
     0004 0086 0173 0176 0225 0226 0252 0253 0271 0323 0328 0334 0352 0353 0357 0358;
   - #43, terms `fishing (village|ground|right|hamlet|port)s?|漁村|浦方|浦百姓|漁場|漁業権|入会|入會|\biriai\b|半農半漁|hanno hangyo|\byuhu\b|overfish|fine nets?|closed season|殺生禁|禁漁|放生|sea tenure|保甲|boat registration`,
     returns 19:
     0039 0047 0057 0061 0068 0072 0073 0074 0077 0078 0081 0085 0117 0128 0165 0227 0235 0238 0308;
   - #44, terms `fish(ing|ery)? tax|tax(es)? on (fish|boats|nets)|kaisan nengu|浦役|小物成|運上|\bunjo\b|漁課|魚課|\byuke\b|hebosuo|河泊所|河泊|uodonya|魚問屋|魚市|\bisaba\b|五十集|fish (market|wholesaler|dealer)s?|myoga|冥加|仕入金|fish tithe|鹽課`,
     returns 22:
     0038 0061 0074 0096 0097 0098 0106 0113 0120 0176 0180 0203 0205 0258 0276 0279 0331 0341 0343 0352 0363 0378.

   "fish", "boat", "net", "village", "share", "tax" and "license" alone are left out of the terms (this spec's choice: they match much of
   the record).
6. **Range over time and place** (FR-010). Each question shows its figures by period and by place, and by the kinds and sizes it names (of
   household, season, village, right, water, due or dealer), and says which of these hold nothing.

### Edge Cases

The issues state none of these but the lake and the sea; each other is this spec's choice.

- "A lake or a river is a different case from the sea; keep them apart" (#43 Q3) is held to in all twelve questions (this spec's
  choice): one never answers for the other.
- Takings are not income: what a boat or net brought in, what was left after costs and dues, and what one household or one hand got are
  separate figures. A share or a burden says of what it is a share: of the gross, or of what was left.
- A comparison of fishing with farming is made from the same source, or from two of the same province and period, and says which; two
  figures of different places or dates are not set in a ratio.
- What a household ate of its catch is no money; where a source values it, the value is the source's.
- A due on a village is not a due on a household, a boat or a net: a division among them is this project's arithmetic, labeled.
- A village's petition, a complaint or a plea for relief pleads its own cause: its losses and poverty are given as its claim. So is a
  rival's account in a lawsuit.
- A law, a ruling, a custom written down and a practice seen are four things, each named; a ban is not proof that it was kept, and a ban on
  a net made to protect other villages' livelihood is not called a rule against overfishing unless its text says the fish were failing.
- A due laid down, a due assessed and a due paid are separate; so are a due in kind and the coin it was turned into.
- A leave bought once, a yearly due and a share in a guild are separate prices.
- A village's count of households, of inhabitants, of fishing households and of boats are separate; a register's date and what it counts
  are given. A village in the source's sense may be a harbor town.
- A bad year at one shore is not a bad year at all; a catch series is one place's.
- A price or due is kept in the source's unit; every conversion to sen, koku or laborer-days is this project's arithmetic, labeled, with the
  wage and the rate it rests on and their dates.
- A figure from Japan before 1603, or from China before 1368, is within what the GM asks ("Imperial China and Imperial Japan", "across
  time") and carries its own verdict for that period; it never answers for Edo, or for the Ming and Qing. A figure of Japan after 1868, or of
  China after 1912, is given with its date and no verdict.
- A text read only through machine reading of a scan or manuscript is cited only where the passage was read on the page image.

# 508 - Acceptance Scenarios and Edge Cases

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. The stories these scenarios test are in
[`01-user-scenarios.md`](01-user-scenarios.md).

### Acceptance Scenarios (all three stories)

1. Each part and each figure carries one of the four verdicts of `research/money-requests.md` (ATTESTED, ATTESTED ONLY FOR, NOT ATTESTED,
   SILENT). A figure for a neighboring boat, net, fish, trade, place or century is not an answer to the figure asked: that figure is
   SILENT, the nearest named, and a neighbor's figure never lifts the verdict of the one asked.
2. Each money figure (a price, wage, fare, due, toll, license or share price, upkeep, capital, takings or other sum of money) stands beside
   the same place and period's day wage (0250 and 0275 where they hold it), and says where that wage comes from. A count,
   a ratio, a percent, a length of time or a distance stands without one (this spec's reading: it is no money figure, and the issues ask it
   of "each money figure"): a boat's working life (#40 Q1), its passengers or cargo (#40 Q2), nets' share of capital
   (#40 Q3), shipwright-days (#40 Q4), the number of licensed boats and the owner's share (#41 Q3), the crew and the owner's share (#45 Q1),
   whales a season and men in a group (#45 Q2), the share processed, the ratio of fresh to processed and how far it traveled (#45 Q3),
   fish's share of food spending (#45 Q4). EXCEPTION (this spec's, as 504's): where no wage of that place and period is found, the nearest
   wage stands beside it, named as of another place or decade, and the missing wage is listed under what is still open.
3. Japan comes first, then China, in each question, as each issue orders; #45 Q2 is Japan alone. No question of the twelve holds a figure
   from another society or cites its source: that stands in a question tagged `subject=comparative,money`, which the issue's question names
   by file (FR-011).
4. The canon each question names beside it is quoted beside the history, never altered or applied to a figure:
   - #40: Q1 "the ledger's `building a 1,000-koku coastal ship, hull and gear` and its working life"; Q2 "the ledger's river freight
     (0280); ferries and fords (0086)"; Q3 "none"; Q4 "the ledger's skilled day (17-34 sen) and the carpenter rows (0365)";
   - #41: Q1 "the ledger's sailor's pay (Hagi, c.1855-56) and the unskilled day"; Q2 "the ledger's post-station fares (a porter ~1 sen a
     ri, 0260)"; Q3 "none"; Q4 "`setting/l7r.md` tariffs ("point-of-sale, not point-of-transit")", which stands there as "Tariffs are
     point-of-sale, not point-of-transit" (l. 881);
   - #45: Q1 "the ledger's coastal ship voyage returns (0353)"; Q2 "none"; Q3 "the ledger's producer-to-market spread (0339-0345)"; Q4
     "the ledger's food rows and the standard basket".

   Where the setting holds a line on the thing that the issue does not name, that line is quoted as the canon's too. Where the history
   contradicts the canon, the reply says so and the contradiction goes to the GM through `escalation-check` (`research/money-requests.md`).
5. What the record already holds is answered by reference, named by file and not repeated (FR-009). The overlaps:
   - #40: 0357 and 0358 (coasting ships in Japan and China: size, crew, price, life), 0280 (carriage by water against by land), 0086
     (ferries and fords as places), 0225 (the boatmen's shrine at the landing), 0365 (carpenters), 0250 and 0275 (day wages), 0311 (days
     worked a year).
   - #41: 0280, 0281 (how far goods traveled), 0353 to 0356 (coastal voyages, their returns, freight and length), 0357 and 0358 (sailors'
     pay), 0086, 0177 (river watch posts), 0225, 0250, 0275, 0311; and feature 504's question for diagram#33 Q4 (ferries, a boat hired for
     a day, what boatmen earned; 504 T03). The issue: "Read together; answer each where it fits."
   - #45: 0353 (a voyage's returns), 0339 to 0345 (producer-to-market spread), 0352 (the wholesaler's margin), 0180 (fish and produce
     markets at the landing), 0018 and 0024 (fish ponds), 0315 (what a city household bought), 0250, 0275, 0311; for Q4, 0249 (fish in
     a Kyoto laborer's yearly basket, 1745-1754), 0301 (which fish prices in the Japanese baskets were reconstructed), 0288 (meat or fish
     in Beijing about 1750, salted fish at Canton in 1835) and 0302 (white fish in 1821); and feature 504's question for diagram#39 Q2
     (fishermen's shares, sailors' pay; 504 T05). 0249's fish price is a reconstruction, as 0301 records, and is not cited as an observed
     price.

   Feature 504's two questions do not exist yet (2026-12-22): the parts answered by reference to them, and the replies those parts stand
   in, wait until each file exists and can be named. If one does not land, or is silent on the part, this feature searches and answers that
   part itself.

   What touches the next feature's issues is answered here only as far as #40, #41 and #45 ask it, and the reply names the sibling: #45 Q1's
   crew shares (#42, a fisherman's living) and #41 Q4's dues on river boats (#44, how fishermen were taxed). A boat tax laid on river
   boats and fishing boats alike is given here as its source states it; a due on a catch, a fishing ground or fishing boats alone is left to
   #44.

   Which of these give a figure asked, and every hit of the searches below classified held or a false hit, is the plan's (this spec's
   choice, as 504's). The searches, run 2026-12-22, each
   `grep -lIiE '<terms>' research/questions/*.html | sed 's#research/questions/##; s/-.*//' | sort -u`:
   - #40, terms `rowboat|\bskiffs?\b|sampan|舢板|fishing boats?|漁船|渔船|fishing junk|takasebune|高瀬舟|高瀬船|river barge|三十石船|thirty-koku boat|ferry boat|渡船|\bsails?\b|sailcloth|帆布|木綿帆|莚帆|\boars?\b|\bsculls?\b|\banchors?\b|\brigging\b|fishing nets?|漁網|\bseines?\b|地曳網|shipwright|funadaiku|船大工|boatyard|船匠|造船`,
     returns 45:
     0001 0002 0029 0045 0053 0068 0084 0086 0089 0090 0114 0116 0137 0140 0143 0145 0146 0165 0176 0182 0183 0188 0193 0205 0210
     0214 0221 0225 0226 0241 0242 0255 0273 0277 0279 0280 0314 0323 0345 0352 0353 0354 0357 0358 0366;
   - #41, terms `boatm[ae]n|船頭|水主|ferrym[ae]n|bargem[ae]n|trackers?\b|縴夫|纤夫|towpath|towed|river passage|river boats?|川船|川舟|Yodo|淀川|Tone river|利根川|Takase|高瀬川|kasho|過書|river toll|funayaku|船役|船運上|運上|watch post|船鈔|鈔關|customs barrier`,
     returns 62:
     0020 0035 0053 0056 0057 0060 0061 0066 0068 0074 0084 0086 0089 0096 0097 0098 0102 0106 0113 0120 0127 0133 0137 0139 0143
     0146 0147 0151 0155 0175 0176 0177 0178 0181 0188 0191 0196 0203 0205 0211 0225 0237 0262 0270 0273 0279 0280 0281 0288 0305
     0315 0331 0334 0343 0344 0353 0355 0357 0359 0362 0363 0366;
   - #45, terms `sardine|鰯|hoshika|干鰯|herring|鰊|鯡|bonito|鰹|katsuobushi|sea bream|鯛|mackerel|鯖|\bwhal(e|es|ing|er|ers)\b|鯨|dried fish|salted fish|干物|塩魚|fish market|魚市|uodonya|魚問屋|fish meal|fish fertilizer|shellfish|seaweed|昆布|abalone|\bfisher(y|ies)\b|漁業|net fishery|鹹魚`,
     returns 25:
     0005 0010 0018 0021 0025 0060 0101 0146 0176 0180 0249 0261 0262 0273 0286 0288 0299 0301 0302 0304 0352 0353 0359 0360 0362.

   "boat", "ship", "fish", "net" and "rope" alone are left out of the terms (this spec's choice: they match much of the record).
6. **Range over time and place** (FR-010). Each question shows its figures by period and by place, and by the kinds and sizes it names (of
   boat, gear, boatman, passage, fishery or fish), cheapest to dearest, and says which of these hold nothing.

### Edge Cases

The issues state none of these; each is this spec's choice.

- A hull is not a hull with its gear: a boat's price says whether sail, oars, anchor and nets came with it, as its source says; where the
  source does not say, that is recorded.
- A new boat's price and a second-hand one's are two figures, and one never stands for the other. A pawn, inventory or salvage value is
  given as that.
- A boat's size is given as its source gives it, in koku (or *shi*) of burthen or by its length or beam; a size turned from one to the other
  is this project's arithmetic, labeled. So is a match between a boat, net or fish the source names and the kind the issue names.
- A fare is not the boatman's take: what a passenger paid, what the boat's owner or guild kept and what the hand got are separate figures.
- A net's or a whaling group's capital is not a year's takings, and gross takings are not what the owner or the crew kept after costs.
- A price or fare in an official list, a tariff or a ceiling is not one paid. It, a price paid in an account, an estimate, a historian's
  average and a petitioner's or a traveler's figure are each given as what they are, never blended.
- A hired hand's wage says whether food, lodging or clothing came with it, as its source says; where the source does not say, that is
  recorded.
- A price per whale, per barrel, per bale, per fish or per weight is kept in the source's unit; a distance in its ri or li. A figure per ri
  or per fish worked from it, and every conversion to sen or to laborer-days, is this project's arithmetic, labeled, with the wage and the
  rate it rests on and their dates.
- A lake or river fishery is kept apart from the sea's, and one never answers for the other.
- A figure from Japan before 1603, or from China before 1368, is within what the GM asks ("Imperial China and Imperial Japan", "across
  time") and carries its own verdict for that period; it never answers for Edo, or for the Ming and Qing. A figure of Japan after 1868, or of
  China after 1912, is given with its date and no verdict.
- A text read only through machine reading of a scan or manuscript is cited only where the passage was read on the page image.

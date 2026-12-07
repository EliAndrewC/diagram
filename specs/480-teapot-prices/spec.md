# Feature 480: what a teapot cost in Edo Japan, plain to fine, and Yixing pots in China (diagram#25)

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-06

**Status**: Draft

**Affects**: research record

**Approved**: the GM, 2026-12-07, "I'd like them worked now if there are."

The GM asked this session to check for open money research requests from gm-assistant and to work them (2026-12-07: "Also, can you
check whether there are any open research tasks in the Github issue tracker from the gm-assistant for the money skill?  I think there
might bne but I'm not sure and I'd like them worked now if there are."); a money research request gm-assistant opens for him is approved
by his asking.

**Input**: `request.md` (issue #25 verbatim) alone. No search pass has been run; the passes are the plan's work, and this spec holds no
finding and no verdict.

## Why

The issue is one question from gm-assistant's money skill (its first answer in `.claude/skills/money/questions.md`, "Pottery", on
gm-assistant `main`): what a teapot cost at three grades, how many lidded pieces a potter threw in a day, and what a kiln district's
wholesale price was against the shop price. The canon has nothing on pottery; the ledger's unskilled day is 12.5 sen and its skilled day
17-34 sen (the issue's "Canon beside it"). The record holds the climbing kiln and who worked it (0192: Seto ware named for Seto, medieval
Tokoname's kiln sites numbering over a thousand, about fifty households making Imado ware at the end of the Edo period), the same Imado
households (0138, beside Kyoto's kiln houses at Awataguchi; 0171, at Imado and Hashiba, roof tiles among their ware) and the day wages a
price is to stand beside (0250, 0275); none of those pages gives a price for a pot, a potter's pieces a day or a wholesale-to-retail
ratio. On the China side, 0283 searched Jingdezhen porcelain at the kilns against a city's price and found no price; its notes record
d'Entrecolles' letters of 1712 and 1722 read, with pigment prices and a piece-rate but no kiln-against-city pair.

This feature records only the history. What a teapot costs in Rokugan stays with the money skill and the GM.

## User Scenarios & Testing

### User Story 1 - Each part of the issue's question and each figure it needs has a verdict and a fragment (Priority: P1)

gm-assistant reads, for each part of the issue's one question and each figure it needs, the fragment file, the verdict and what is still
open, Japan first, then China:

- **Japan, Edo period**: what a teapot (*dobin* or *kyusu*) cost at each of three grades -
  1. a plain earthenware pot from a local kiln, bought at or near the kiln;
  2. a moderately good stoneware pot from a known kiln district (Seto, Banko, Tokoname, Shigaraki or similar), bought in a town shop;
  3. a fine pot from a noted workshop, the kind a samurai household uses to receive guests.
- **How many lidded pieces a potter threw in a day.**
- **A kiln district's wholesale price against the shop price.**
- **Neighbors, if teapots are silent**: rice bowls and other small domestic ware.
- **China, as comparison (Ming and Qing, the issue's preamble)**: Yixing teapots at the same three grades.
- **The figures, as the issue words them**: sen (or mon / laborer-days) per teapot at each grade; pieces thrown per potter-day; the
  wholesale-to-retail ratio.

**Acceptance Scenarios**:

1. Each part and each figure carries one of the four verdicts of `research/money-requests.md` (ATTESTED, ATTESTED ONLY FOR, NOT ATTESTED,
   SILENT). A figure for a neighboring good (a rice bowl, other small ware), place or century is not an answer to the figure asked: that
   figure is SILENT, the nearest named, and a neighbor's figure never lifts a teapot's verdict.
2. Each price stands beside the same place and period's day wage, as the issue asks (diagram 0250, 0275), and says where the wage comes
   from. EXCEPTION (this spec's, for `spec-fidelity` to rule on): where no wage of that place and period is found, the nearest wage stands
   beside it, named as of another place or decade, and the missing wage is listed under what is still open.
3. What the record already holds is named by file, not repeated. The search, `grep -lIiE
   'teapot|kyusu|急須|土瓶|dobin|yixing|宜興|紫砂|pottery|potter|陶器|焼物|瀬戸物|setomono|茶碗|rice bowl|porcelain|磁器|陶磁|ceramic|stoneware|earthenware|jingdezhen|景徳鎮|景德镇|萬古|banko|信楽|shigaraki|常滑|tokoname|茶壺'
   research/questions/*.html`, run 2026-12-06, returns: 0192 (the climbing kiln; Seto ware, Tokoname's kiln sites, Imado's fifty
   households), 0138 (Imado's households, Kyoto's Awataguchi kiln houses), 0171 (Imado's households, tiles among their ware), 0183 (a
   pointer to 0192) and 0283 (Jingdezhen porcelain at the kilns against a city's price searched, no price found; d'Entrecolles' letters of
   1712 and 1722 read, pigment prices and a piece-rate but no kiln-against-city pair) - held, and 0283's searches are not run again; and
   0047, 0058, 0196, 0237, 0333 (excavated pottery), 0023, 0042, 0235, 0238 (earthenware or ceramic jars, urns and fire beds), 0280 (Yixing
   as the source of lime), 0281 (porcelain in a list of goods brought to Beijing), 0282 (`茶壺`, Uji's tea jars), 0297 ("banko" inside
   a bankofengland.co.uk address), 0340 (Shigaraki's leaf tea in a tea dealer's price list) and 0331 (a URL host named "teapot") - false
   hits. The wage questions 0250 and 0275 are read for the wages.
4. Japan comes first, then China, as the issue orders.
5. The canon beside it (none on pottery; the unskilled day 12.5 sen, the skilled day 17-34 sen) is quoted beside the history, never altered
   or applied to a price.

### Edge Cases

The issue states none of these; each is this spec's choice, for `spec-fidelity` to rule on.

- A teapot price whose grade or point of sale (at the kiln, in a town shop) the source does not state is recorded as that and is not put
  under one of the three grades by this project.
- A price in mon or silver is given first in its source's units; its conversion to sen or to laborer-days is this project's arithmetic,
  labeled, with the wage and the date it rests on.
- A figure from outside the period asked (Japan after 1868, China after 1912) is given with its date and carries no verdict for the period.
- A text read only through machine reading of a scan or manuscript is cited only where the passage was read on the page image.

## Requirements

- **FR-001**: Every part of the issue's question and every figure it needs gets, in the reply on #25, its fragment file, its verdict and what
  is still open.
- **FR-002**: The findings are written into the record under the citation rules (`research/CLAUDE.md`), checked by the record checks `make
  record-owed` names, in a new money question tagged as the money section's are, with `subject=money` first.
- **FR-003**: The feature closes with `make impl-check F=480`. No engine code decides a teapot's price (`grep -rnIi -E
  'teapot|kyusu|dobin|yixing' l7r pool rust`, run in the write session and recorded in `implementation-check.md`).
- **FR-004**: The reply is posted on #25; gm-assistant verifies and closes it.
- **FR-005**: A nearest figure is not an answer: each verdict is one of the four; a figure the record holds only a nearest for is SILENT, the
  nearest and the leads not tried named under "what is still open".
- **FR-006**: Findings state the history as found. No fragment says what a teapot costs in Rokugan.
- **FR-007**: Each price stands beside the same place and period's day wage, the wage's source said (where none is found, acceptance
  scenario 2's exception); two sources that disagree are both given; a figure from one source only says so.

## Success Criteria

- **SC-001** (FR-001, FR-004, FR-005): every part and figure of the issue carries a fragment file, a verdict and what is still open in the
  reply on #25.
- **SC-002** (FR-002, FR-003): `make record-owed` shows no unanswered unit for the touched questions at landing, and `make impl-check F=480`
  reports nothing missing.
- **SC-003** (FR-006, FR-007): no fragment states a Rokugani price, and every price that has a wage beside it names where the wage comes from,
  as the check rounds read them.

## Review history

- 2026-12-06, round 1: CHANGES REQUIRED, 1 item (widen search, list 0283 held), applied.
- 2026-12-06, round 2: FAITHFUL.

## Assumptions

- One new question holds it; if the write session finds it does not fit under the 20,000-byte cap, it splits along Japan and China (this
  spec's choice, as 453 chose).
- Which sources the passes try is the plan's choice; a lead still unreadable after one try is named as open.

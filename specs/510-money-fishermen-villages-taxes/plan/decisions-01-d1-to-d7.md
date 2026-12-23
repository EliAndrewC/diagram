<!-- Part 1 of specs/510-money-fishermen-villages-taxes/plan.md: its decisions D1 to D7, whole and in order; plan.md lists every part -->

## D1 - The search passes, and the archive searches they are owed

Two passes an issue, copied whole into `passes/`: `a-living-` and `a2-living-` (#42), `b-villages-` and `b2-villages-` (#43), `c-taxes-` and
`c2-taxes-` (#44).

- **Owed, all twelve**: 510a-1 to -4, 510b-1 to -4, 510c-1 to -4. No pass ran one: a plain grep of the record stood in, which finds words
  and not meanings.
- **The hold** (the coordinating session, 2026-12-22): the searches are the queues' own job, and they are on HOLD since 1:47 PM Eastern of
  that day, when the container's memory filled. None runs until that session writes OFF in `briefs/launch.md`; each then runs alone, under
  the shared lock. One killed for memory stays owed.
- **So every SILENT and NOT ATTESTED that rests on one is PROVISIONAL** until it has run: the write session or a continuation settles it by
  the result, or marks it in the handoff, and the reply names a search still owed under "what is still open". Neither the plan nor a
  queue's start waits.
- **Where the state stands**: `briefs/launch.md` holds the hold's state and each search's command; each queue records its own results in its
  own handoff, so that no file is written by two of them.

## D2 - #42, a fisherman's living (US1; FR-001 to FR-011)

Four new money questions, `subject=money` first, Japan then China.

- **New in the passes** (leads): the Hagi domain's village survey of about 1842, with a man's, a boat's and a village's silver from fish
  beside other work and a farming village's; a rule of hands' pay in good and bad years, Awa 1726; seasons at seven shores; a net group's
  debt, 1849; cloth woven by the women of fishing villages; divers' dues at Shima; and from the
  second pass houses by trade and the ports' gross on Hagi's north coast, China's catch shares at Swatow in 1883, the lord's price of an
  abalone, two Shima villages' years in the 1680s, a merchant's loans in Hokkaido.
- **Tested first**: gross silver for fish beside a boat's after costs; the domain's paper silver beside true silver; the ratio of fishing to
  farming, which rests on one farming village and on grain valued as rice, and is this project's arithmetic; a rule's classes of years
  written as takings met; a due on divers, or the price of a shell, written as earnings; five places' share of farming
  fishers written as a province's; boats that "came to an end" written as lost at sea; every passage read by machine only.
- **The passes' SILENTs stand unless S1 finds the source**, all provisional (D1): days at sea; the share of fishing households that also
  farmed outside Hagi; boats or men lost per hundred; what was done in Japan for a widow or a lost boat; a diver's earnings; a household's year in China;
  everything before 1600.
- **Canon**: the issue's lines; the setting has none on a fisherman's income.
- **Named by file**: scenario 5's list, with 0425 and 0411 to 0413, which are not landed (D6).

## D3 - #43, fishing villages (US2; FR-001 to FR-011)

Four new money questions, the same shape, a lake or a river under its own heading in each; and a fifth, comparative, on overfishing in Europe,
tagged `subject=comparative,money`, for the continuation (FR-011). Where nothing can be read, none is written and the reply says so.

- **New in the passes** (leads): houses, people and boats of Bizen's shore villages beside a farming one; the shogunate court's rules on
  shore and open sea, 1741; a stranger's tenth, 1640s; a river let to dealers, 1712-15; China's branded and licensed boats; a guarded spawning
  river from the 1770s; an order of about 1780 that names the fish laid waste; Penghu's boats, licenses and dues, and Poyang's papers of 1381 to
  1900; a village's bill for a suit, 1827-29; Edo bay's agreements of 1810 and 1816; dated rulings at sea, 1654 to the 1820s.
- **Tested first**: medians counted over machine-read entries; an undated gazetteer; "to breed the fish", a reason of the 1870s set on older
  rules; a catch series that joins old men's word to later surveys; a dealer's lease written as a fisherman's license; one
  village's suit on inland water written as what a fishing suit cost; yearly dues written as a license's price; every passage read by
  machine only.
- **What would shape a map** (how a fishing village stands to its shore, a strand kept for boats, drying grounds) is written in Q1 as
  history, and draws nothing (FR-007).
- **The passes' SILENTs stand unless S2 finds the source**, all provisional (D1): a province's share of fishing households; a measured
  decline before 1868 in Japan or at all in China; houses in a Chinese fishing village; the price of a ground sold; a Chinese suit's bill;
  nearly everything before 1600.
- **Canon**: the issue's lines and the demographics file's own.
- **Named by file**: scenario 5's list, with 0398, 0404 and 0405, which are not landed (D6).

## D4 - #44, how fishermen were taxed (US3; FR-001 to FR-011)

Four new money questions, Q1 on Japan alone and Q2 on China alone; and a fifth, comparative, on European fish tithes, tagged
`subject=comparative,money`, for the continuation (FR-011), under D3's condition.

- **New in the passes** (leads): shares of the catch laid down from a hundredth to a fifth, by domain; two Choshu shores where dues stand
  beside a catch, about 1841; a Kii village's whole bill, 1781; Wakasa's dues of 1332 and 1513; China's fish-tax quotas, Lingao's charge on a
  closed sea, Taiwan's rates by gear and its brokers' terms; wholesalers' commissions and the third held back at Esaki; orders against
  selling round the market.
- **By reference**: Izu's third of what was left after costs, 1750 (0425); boat taxes, China's fishing boats among them (0398); Uwajima's one
  in five on dried sardines (0413); Osaka's fish wholesalers' commission (0352) and their guilds' dues (0405).
- **Tested first**: a rate laid down written as a burden borne; a due on a village written as a household's; a share of the gross beside a
  share of what was left; a burden worked from two sources; a commission before rebates beside one after; repayment of an advance written as commission;
  Taiwan's surveys of 1896-98 written as Qing custom; a ban on selling outside the
  market written as a measure of it; every passage read by machine only.
- **The passes' SILENTs stand unless S3 finds the source**, all provisional (D1): the brief lists them.
- **Canon**: the issue's lines, and the setting's own that acceptance scenario 4 quotes, for Q1 to Q4.
- **Named by file**: scenario 5's list (D6).

## D5 - The searches' hits

The spec's three searches returned 16, 19 and 22 questions (observed 2026-12-22, method: acceptance scenario 5's greps). Each write
session sorts its own list, with the questions written since, as held (it gives a figure the issue asks) or a false hit, in its handoff.
A held one is named by file in the question it bears on.

## D6 - The queues

- **One an issue, each a write session, its continuations, then a check session**: A (#42: `s1-write.md`, `c1-check.md`), B (#43:
  `s2-`, `c2-`), C (#44: `s3-`, `c3-`). What all six share is `briefs/shared.md`; what is filled in at launch is `briefs/launch.md`.
- **Any free page tree, in any order**, beside each other and other features': numbers and keys from `make reserve`, no page or entry
  another queue holds edited, one archive search on the machine at a time (`shared.md`, section 1).
- **None waits for a question of features 504, 507 or 508**, written in other trees and not landed: a queue that runs first leaves those
  parts out under `WAITS ON:`, and the REPLY waits (T02, T04, T06), which names the file or has the part written here (FR-009).
- **No page is written by two of them**: each writes only its own new questions, its handoff and its checks file. What a source says
  against a standing page goes in the handoff under `FOR A CORRECTION TASK:`, and the coordinating session files the task.
- **Who writes what two issues share** is acceptance scenario 5's; the other names it by file.
- **Two queues, one source**: the Hagi survey (all three), one key a volume, named alike in the briefs; and the works queue A's brief and
  feature 508 share. The second to reserve a key is refused and leaves the figure for the merge.
- **The key cap sends work on, by design**: each brief ranks its sources and says what its continuations take. The checks run after the
  last continuation.

## D7 - The implementation check, the replies and the canon

- Each write session puts its lines for `implementation-check.md` in its handoff; T07 joins them into the one file, since three trees
  would each create it, and runs `make impl-check F=510` (FR-005).
- One reply an issue after its own queue lands (FR-002), from the handoff and the landed questions: each part and figure with its
  fragment file, verdict and what is still open, a search still owed among it, and the periods, places and kinds found and empty. It
  names the sibling issues where a figure touches them.
- A contradiction of the canon goes in the reply and to the GM through `escalation-check`; nothing edits the canon.

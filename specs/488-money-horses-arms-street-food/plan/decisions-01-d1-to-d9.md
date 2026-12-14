<!-- Part 1 of specs/488-money-horses-arms-street-food/plan.md, its head's decisions D1 to D9, whole and in order (477 T384); plan.md lists every part -->

## D1 - The archive searches cut short (all three passes)

Each pass's `make research-search` stopped when memguard killed the archive's meaning-search server (`l7r-embed`) at the container
memory cap, and none was run again:

- **a**: KEY=488-horses, 3 batches of 20 of 432; KEY=488-horse-keep, 1 batch of 20 of 286; the later batches unread (observed 2026-12-14, method: pass a's "What was searched" notes read).
- **b**: KEY=488-arms, 3 batches (the third added nothing); 488-arms-work, 2 batches, the second still adding a bearing source, 194
  sources unprinted; 488-arms-words, 1 batch, 157 unprinted (observed 2026-12-14, method: pass b's "Archive passes" notes read). The pass's stop rule was not met.
- **c**: 488c-streetfood, 44 sources unprinted; 488c-fruit, 74; 488c-trade, 62 (observed 2026-12-14, method: pass c's last lead read).

A follow-up batch for each pass is owed before its write session: T01 (a), T04 (b), T08 (c). Each, in order:

1. **How the server is launched, and at what size.** memguard's word on the kill: do not relaunch it at the same size. The task first
   finds how `make research-search` starts `l7r-embed` and what sets its size; where nothing smaller can be set, it is not run as it
   was: the task records that and is set down, and the session asks the GM.
2. **Alone.** No other embed run (another session's or agent's `make research-search` or `make semantic-find`, a page session's) at
   the same time; the three (observed 2026-12-14, method: the passes in `passes/` counted) run one at a time, each after the queue before it has landed (D9; the plan's choice: the dispatch asks only that each run before the write sessions, alone).
3. **The search.** A read-only research-search agent continues each KEY (under `KEY=` the next call prints the next batch, never one
   shown) until a batch adds no bearing source or none is left, reading what bears as the passes read.
4. **Where it goes.** A new file, `passes/a-horses-4-archive-followup.md` (likewise `b-arms-4-`, `c-street-food-4-`), never into the
   verbatim parts; the queue's write brief names it (S1's does now).

## D2 - #29, horses (US1; FR-001 to FR-009)

Four new money questions, `subject=money` first, Japan then China, each part and figure its own verdict.

- **The canon prices a horse.** The issue says "none on horse prices"; the setting has them: `/host-l7r-repo/setting/l7r.md` lines
  6327-6355 (the pass read its archived copy, b8/b8fdbcdbdae2): grain for a horse 4-5 koku a year (l. 6327), stabling 1-4 koku a year
  (l. 6331), a market value "around 2 koku, though this varies wildly" (l. 6333), "~8 koku per year on owning a horse" (l. 6337), Moto
  horses "only a few bu" (l. 6351, 6355). The plan's reading, for `spec-fidelity` to rule on, since acceptance scenario 4 quotes the
  issue's line: each question quotes both, the issue's words as the issue's and the setting's lines as the canon's, and the reply on #29
  says the canon does price a horse. History stands beside the canon; nothing edits it; a contradiction goes to the GM through
  `escalation-check`.
- **New in pass a** (leads): Morioka's colts bought up at the district auctions in 1861 (0.8-2.4 ryo a head, goyo-ba to 12); the 1649
  buyers' 8 ryo (its reading open); Edo's auction of Nanbu horses, 35 to over 100 ryo (undated, after 1691); the shogun's 25-26 ryo of
  1711-1736 (a review of Kanehira); Hagi's riding horses of 1843 at about 10 ryo and its stud horse's feed bill of 1813; Aizu's horse
  money and feed stipends of 1649-1787; Kinai oxen (Abele); Dai 2024's north China horses (17-18 taels), Jiangnan army purchases (27-50
  taels), the 1655 mule, the fodder silver and the liability years; Kalgan's ponies of 1863; Koko-nor's of 1888-1889; 清史稿 卷141's
  commutation prices; Timkovski's Peking horse feed of 1821; the shogun's stable's ages of 1864.
- **The pass's Q1 verdict is tested**: the shogun's 25-26 ryo and Edo's auction horses are top-grade horses, not a farm horse or a
  packhorse; whether either answers Q1 or only Q2's fine horse is S1's to rule (scenario 1: a neighboring grade is not the answer).
- **The two fallbacks** (scenario 1): the ox (Q1) and the late Sengoku warhorse (Q2) each get their own verdict and lift nothing.
- **The pass's SILENTs stand unless S1 finds the source**: the breeding district against the town (a ratio); Miharu; an ordinary farm
  horse or packhorse bought in a Kanto or Kinai village; a Qing donkey or ox; a late Sengoku warhorse; a Qing tea-horse rate in silver;
  straw shoes, shoeing and stabling; years in work; an old horse's price.
- **Named by file**: 0260 (hiring a horse), 0259 (an inn's firewood fee for a horse, no feed), 0282 (the Ming tea-horse rates), 0250,
  0275 and 0257 (the wages). 0280 and 0281, the issue's neighbors, the pass did not open: S1 opens them.

## D3 - Pass a's ledger corrections

- komonjokan.net (`report_view.cgi?code_no=17`) was recorded `nothing-found` in error; it bears (Edo's auction, 35 to over 100 ryo).
- `51kawamoto.pdf` was recorded `unreadable` before it was read; it reads (`pdftotext -raw`) and bears (Hagi 1843; the 1813 feed bill).
- mirakudokuraku.seesaa.net and msystm.co.jp were recorded `unreadable` (403); both were read through copies (web.archive.org;
  msystem.hatenablog.com), which carry the cited text.

`make source-outcome` writes a row and no make target rewrites one (487's D5), so S1 records the first two again, `OUTCOME=cited:<key>`
where cited, and cites the third pair's copies under their own URLs; the 403 rows stand as written (observed 2026-12-14, method: pass a's ledger corrections read).

## D4 - #30, swords and armor (US2; FR-001 to FR-008)

Four new money questions, Japan then China.

- **The Tsuyama register of 1665** (`kibi-gunsho-2-sakushuki`, held, cited in 0276): its archived copy holds only NDL's cookie banner;
  the pass read NDL's OCR (lab.ndl.go.jp's full-text JSON, by curl) outside `make source-pages` and checked it against images
  R0000075-77; R0000080 (p. 125, the wages) it did not view. S2 reads every cell it cites on the page images, through `make
  source-pages` and `IMAGES=`. The mai at 43 monme and the 20% clause's sense are the pass's, not the page's (observed 2026-12-14, method: pass b's notes on reading S1 read).
- **Mounted or bare** (the spec's edge case): Tsuyama's are bare blades; Nagoya's 1763 purchases are mounted; the 1840 invoice is a blade
  with polish and plain saya, no koshirae. Each as the source says.
- **New in pass b** (leads): Tsuyama's smiths and finishing trades; Uwajima's polishing of 1662; Uchiki's katana and wakizashi of 1763;
  Tsunatoshi's invoice of 1840; Kiyomaro's 3 ryo; Sesko's undated named-smith prices and the origami's kinsu; *Mimibukuro*'s 100 ryo
  and Muta's 50 ryo, through Wikipedia; zeli 130's provincial and banner arms; the 1736 Beijing list; Tan Lun's sabers; Jintan's
  commutation; *Wubian*'s steel; Kotobank's pawn shares; zeli 122's bans on pawning and selling arms.
- **The pass's SILENTs stand unless S2 finds the source**: origami against a price paid; smith-days a blade; tamahagane a blade; the guard
  maker; Edo munitions armor; what a domain spent; the second-hand share in either country; how often ronin pawned or sold; a Qing
  market sword. Gold to silver: 0287's Osaka rates; none for 1794 or 1853 was read.
- **Named by file**: 0205, 0306 (steel by the jin), 0263 (the arms rulings), 0276 (the register's sword at 60 monme, its polishers,
  Uwajima), 0201 (pawnshops), 0287.

## D5 - 0276's 1665 wage (pass b's flag)

0276 says no wage of 1665 was found and that "the register of 1665 itself sets no day wage for any craftsman" (its `wage-1665-absence`
note). Pass b read p. 125 of the same register in NDL's OCR only: day labor, top 1 monme (0.6 with meals), middle 0.8 (0.5); carpenters
1, 0.8 and 0.6. The plan's choice, for `spec-fidelity` to rule on, since FR-003 names new questions only: a task of its own, S2b in
queue 2 after S2, under `make research-claim Q=0276`. S2b reads p. 125 on its page image first. Where the rates stand there, 0276's
answer, its Evidence comment's silence list, `wage-1665-absence` and its wage arithmetic note give them, cited to the register; where
the image does not bear the OCR, 0276 is left and the handoff says why. 0276's answer is 21,425 bytes already (observed 2026-12-14,
`wc -c`): `make question-sizes` before and after, and text is replaced, not added. C2b checks 0276's owed units; the reply on #30 names
the change.

## D6 - #31, street food and fruit sellers (US3; FR-001 to FR-008)

Three new money questions, Japan then China; the two Edo wages both stated (Technical Context).

- **Q1**: the 1842 survey (`oishi-1966-tenpo13-bukka-kakiage`) gives shop prices, its rows assembled by the pass across facing pages
  (a reading to test); Morisada vol. 6 was read in an amateur transcription, a lead: S3 reads each passage on the NDL images. The soba
  price by date (16 mon to Keio's 20-24, per Morisada's addendum held in 0262) is given as dates, not a conflict.
- **Q2**: the vegetable peddler (Bunsei to 1848, held in 0315) is a peddler of produce, not a food stall: named by file, not repeated;
  the 柳菴雑筆 and 文政年間漫録 titles for one account reported, not called a conflict.
- **Q3**: the new question (Technical Context); Timkovski's Peking prices of 1821 by the ten, beside the same list's workman; who sold
  in Edo (Morisada's yaoya and senzai-uri; Kami-Nerima's farm households, `nerima-kushi-meisaicho`); *Ukiyoburo*'s watermelon as fiction.
- **The pass's SILENTs stand unless S3 finds the source**: rice balls; grilled fish on a skewer; dango; a sweet potato portion; tempura
  by the skewer; a soba stand's portions a night; a food stall's takings and costs; Beijing and Yangzi street food by the portion; Edo
  and Osaka fruit by the piece; the season's movement; Peking's sellers.
- **Named by file**: 0315, 0272, 0262, 0259, 0279 (charcoal), 0211.

## D7 - The searches' hits

The spec's acceptance scenario 5 leaves to the plan which neighbors give a figure asked and every hit of its searches (180, 97 and 184
questions; observed 2026-12-14, method: the spec's three lists counted) classified held or a false hit. The plan's choice, as 487's D6: each write session sorts its own issue's hits first, each
held (a figure the issue asks) or a false hit (the term matched, no figure asked), into its handoff, from the hit's matching lines.
The reply names the held ones by file.

## D8 - The implementation check and the replies (FR-001, FR-002, FR-005)

Each write session adds its questions' lines to `implementation-check.md`: `- NNNN: no code implements it - consumed by gm-assistant's
money skill; searched: grep -rnIiE '<the question's terms>' l7r pool`, the grep run. The paths are FR-005's (487 adds `rust`; this plan
keeps FR-005's two); `-IiE` is the plan's, for the terms' alternation and case. Each reply goes on its issue once its queue has landed:
part by part and figure by figure, Japan then China, the fragment file, the verdict and what is still open, the canon beside the
history; a contradiction of the canon goes to the GM through `escalation-check` first. The last reply's task runs `make impl-check
F=488`.

## D9 - The queues, after 487's

488's three queues run after 487's three have landed, never beside them (the containers' memory). Each follow-up batch runs after the queue before it, and T01 after 487's last queue: the plan's choice (D1), so that no page session's embed run is beside it. The order: T01 (pass a's batch) ->
queue 1 (`make page-session BRIEF="<s1-write.md> <c1-check.md>"`; S1b and C1b where the cap sends them) -> the reply on #29; T04 (pass
b's batch) -> queue 2 (S2, C2, then S2b, C2b) -> the reply on #30; T08 (pass c's batch) -> queue 3 -> the reply on #31 and the close.
Briefs S1 and C1 are written now; T05 and T09 write their queues' briefs in the same shape, from the handoffs before them (487's and
488's), naming the keys those wrote.

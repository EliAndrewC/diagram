# Handoff - feature 515, queue b (diagram#53), part 3

Parts 1 and 2 (`qb-handoff.md`, `qb-handoff-2.md`) hold sessions S3 to S4.

## Session S4b (2026-12-23): the brief's three items done; one question split; a continuation written

SECTIONS CHANGED:
- SECTION=0519/what-did-a-lantern-cost (h3 lantern-other-towns; h3 lantern-andon and lantern-stone moved out)
- SECTION=0525/what-did-a-standing-lamp-or-a-stone-lantern-cost (new, split off 0519, which had reached 20,070 bytes; h3 lantern-andon, lantern-stone)
- SECTION=0520/what-did-a-brazier-cost-and-the-means-of-making-fire (h3 brazier-medieval new; brazier-other, fire-making)
- SECTION=0524/what-did-an-hours-light-cost-in-america-and-europe (new, comparative; h3 light-america, light-ancient, light-budget)
VERDICTS (new or changed; every SILENT is PROVISIONAL):
- Q3 paper hand lantern, before 1790: price SILENT. The word is in a dictionary of 1444; the folding kind probably no earlier than the 1570s or 1580s, by an Edo writer whom Mitamura reports (0519). A shrine's lamps ATTESTED ONLY FOR To-ji 1384: 1,900 mon, read as two lamps, 19 days of its men at 100 (0519).
- Q3 andon: an estimate of 1871, outside the window, about 6 ryo for red-glass ones, their number not printed (0525). The rest of S4's verdicts for andon and stone stand, now in 0525.
- Q4 brazier before 1603: ATTESTED for To-ji, 1446-1466, about 100 mon each (110 to 100), their stuff unsaid, about a carpenter's day of 1482; a stand 360 mon; in rice about 889 and 1185 (0520).
- Q4 brazier, for a day at a Noh of 1848: 1 monme. That it is hire is this project's guess, said so on the page (0520).
- Q4 striker, flint: ATTESTED ONLY FOR To-ji's accounts, 25 and 20 mon, 1475-1540; 1541-1800 SILENT. Sulfur at Kanazawa 1419, 1424. Tinder: a mon's worth, mid-1800s; before 1800 SILENT (0520).
- Light elsewhere (item 3): written, 0524, from Nordhaus alone; it lifts no verdict.
GRID, still empty: Q3 a hand lantern's price before 1790; andon before 1764; a poor household's lamp; any village. Q4 the 1500s and 1700s before 1764, any village, any shop's price for a wooden or metal brazier, bronze, lacquer and porcelain at any date.
WHERE THE BRIEF OR THE PASS READ WRONG:
- NDL 994202, frame 47, is of 1871, not 1868. Its ten bow lanterns are about 10 ryo 2 bu for the lot; no number stands beside the andon. A servant of the same papers had 2 ryo 2 bu a month (frame 46).
- NDL 754978 is by Shoji Nangeki (1793-1857), who calls the Tenpo years recent. The library's edition of 1866 has four volumes, the print of 1892 ten; the tinder is in the ninth.
- The medieval database is not empty: its field 史料 searches document titles, 品名・貨幣 the goods. Record links die with the session, so a note names the record number and the search word.
- Left out: record 030607 (flint, 1540; it contradicts itself, 20 and 30 mon); 019158, which repeats 019157; the 火打 of 1155 and 1194, statues' ornaments. Seen and not used: 012802 (1237, two lamps for Itsukushima at 200 hiki of silk), 012855 (tongs at To-ji, 1492, 50 mon).
CANON: S4's list in part 2 stands for 0519, 0520 and 0525; nothing contradicts it, and nothing on 0524 is canon.
LEADS, one try each: the medieval database, used. Nara's brazier guild: one web search, no price beyond the database's stand of 1475. Mitamura, frames 23-34: used. Yoshii steels: HTTP 429 again, and a web search with nothing. A Qing pawnshop's book: a web search, nothing. The other parts of *Bukka kakiage*, 2587571, 2587572, 2587574, and the returns of 1864, 2587576: machine text searched, no hit.
SEARCHES OWED: archive searches 515d-1 (0519, 0525) and 515d-2 (0520), on launch.md's HOLD.
NEW KEYS (four): rekihaku-medieval-prices-db, hosho-kanjin-noh-1848-ndl-2540722, shoji-kashoku-yodo-ndl-754978, hoki-bunrui-30-ndl-994202. Shared entries changed: mitamura-1943-edo-banashi, nordhaus-1996-lighting-price-indexes.
IMPLEMENTATION-CHECK LINES:
- 0519: S4's line stands (the grep run again: no code decides a price).
- 0520: S4's line stands (likewise).
- 0525: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'lantern|chochin|andon' l7r pool
- 0524: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'lantern|chochin|andon' l7r pool
FOR THE MERGE:
- `kinsei-chiho-keizai-9-ndl-1171252` (pages2, 46370), frame 178 (p. 342), Gushichan district, Ryukyu, 1861, read on the image: 「同貳拾貳貫文 ... 上燒火鉢拾壹ツ」, eleven glazed braziers for 22 kanmon, 2 each, and 「同貳百貫文 丁に貳拾貫文つゝ あんどん十丁」, ten andon at 20 kanmon each. A craftsman had 11 kanmon (frame 177): 0.18 day and 1.8 days. Its money compares with nothing in Japan, so only the days serve. For 0520, h3 brazier-other, and 0525, h3 lantern-andon. Used for: "what a glazed brazier and a standing lamp cost in Ryukyu in 1861, beside a craftsman's pay".
- pages3 holds NDL 2587573 as `bukka-kakiage-3-1842-ndl-2587573` (46820); this tree has it as `bukka-kakiage-ndl-2587573` (46760). One scan, two keys: keep one.
- S4's lines in part 2 stand, with this change: Akita's andon of 1850 (`watanabe-onomatsu-ndl-980789`) goes to 0525, its basket lantern to 0519.
WAITS ON: S4's lines in part 2. None of the six keys the brief names stands in this tree yet.
FOR A CORRECTION TASK: none. 0490 and 0491 say no price is found before 1710 for lamp oil and before 1616 for candles; the medieval database has both. The continuation corrects them: its rows are in `passes/s4b-medieval-oil-and-candles.md`.
CHECKS RUN: source-reader, six agents. Noh 9 items: 7 READ, 1 CONTRADICTED, 1 NOT-FOUND. Shoji 15: 11 READ, 4 CONTRADICTED. Hoki 15: 12 READ, 3 CONTRADICTED. Mitamura 4: 3 READ, 1 NOT-FOUND. Nordhaus 15: 12 READ, 1 CONTRADICTED, 2 NOT-FOUND. Database 8 notes: 7 READ, 1 CONTRADICTED. All corrected, 53 EDIT blocks, none refused; no reader has read the corrected words, nor the servant's pay added from frame 46 (the reader's own finding, read again by the session on the image). Then `make record`, `make glossary`, `question-sizes` (none over), `money-candidates CHECK=1` (0 owed). 0525's moved notes are recorded on S4's readings.
CHECKS OWED (C2), by `make record-owed UNANSWERED=1`: quote-check on 0519 (23 units), 0520 (34), 0524 (7), 0525 (14); translation-check on 0519 (20 pairs), 0520 (31), 0525 (11); record-format and intro-check on all four; source-applicability on the four new entries and the two shared ones. 0490's are as S4 left them.
SCANS (pid: frame hash): 2540722: 48 4eb4815e4f70, 49 6b9f3edded0c, 50 8d9fe60e2c50. 754978: 64 2055bd2926a8, 116 c9b1b9662d0e. 994202: 46 8fff6eb8d70f, 47 24ab452c0d39. 1042111: 29 2e6fccec517f, 30 56adb3bd58f9. The library's entry for the edition of 1866: d88fbba09256. The database: e117df066011 (its search page), a136733eb866 (its description).
NOT-CHECKED by `make quote-verbatim`: every passage from the scans and the database (the archived pages hold neither text nor records; the records as served were read by the source-reader), and eight of Nordhaus's, whose tables and line breaks the archived text breaks up. Read them by hand; www.nber.org refused the live page (403).

## Session S4c (2026-12-23): the brief's three items done; nothing left for a continuation

SECTIONS CHANGED:
- SECTION=0528/what-did-lamp-oil-and-candles-cost-before-1603 (new; h3 medieval-lamp-oil, medieval-plain-oil, medieval-candles, medieval-oil-candle, medieval-light-china)
- SECTION=0490/what-did-lamp-oil-cost (one bullet of h3 lamp-oil-towns-country, the verdict comment, note oil-silent)
- SECTION=0491/what-did-candles-cost-who-burned-them-and-how-did-they-compare-with-oil (the bullet on 1616, the verdict comment, note candle-silent)
- SECTION=0501/how-long-did-lamp-oil-burn (one sentence naming 0524)
VERDICTS (all in 0528; every SILENT is PROVISIONAL):
- Q1 lamp oil before 1603, by the sho: ATTESTED ONLY FOR temples' and a retired emperor's rites, 1256-1335 (40 to 170 mon) and To-ji's shrine lamps, 1483-1485 (155 to 231), about 1.4 to 2.1 days of the shrine's own carpenters; in rice 1056-1230 (7 to 20 sho).
- Q1 its kind (rapeseed, sesame, perilla, fish): SILENT. Perilla oil by name ATTESTED ONLY FOR umbrellas, Nara 1460, 300 mon.
- Q1 hours a measure: SILENT. A night's oil: 5 go at the mourning rites of 1305; about 0.6 go at To-ji's shrine in 1483, by this project's arithmetic.
- Q2 a candle before 1603: ATTESTED ONLY FOR To-ji and its Kuze estate, 1421-1511 (25 to 30 mon), Kamakura 1567 (10), Utsunomiya 1593 (5): four or five to a day's pay each time. Size, weight, wax and hours SILENT.
- Q2 against oil: an hour SILENT; one candle was two or three nights of a shrine's lamp, by this project's arithmetic.
- China before 1368: lamp oil by weight SILENT; a scholar's 4 or 5 cash of oil a night (Southern Song); court candles 150 and 400 cash (1067-1085); birch torches about 20 cash at most (1085-1100).
GRID, still empty: oil by the sho after 1485; any shop's price; any village or poor household; a candle's size; a Kyoto laborer's wage between 1384 and 1603 (the record 016046, 1424, 70 mon a man, is roofing work and names no laborer).
WHERE THE BRIEF READ WRONG:
- Nara's 600 mon of 1482 (031530) is headed 平田庄田率御油, a levy by field area: read as a due and not a price, and said so on the page.
- The Kyoto oil of 1297-1301 is in Daigoji's papers, for To-ji's rites; that of 1297 is an allowance cut from a higher sum. Candles "1511", "1514", "1499" and "1504" are the years the accounts were settled.
- The list has oil sums after 1485 (122 rows of 1486-1603, none with a quantity): To-ji's yearly 575, 700 and 864 mon.
CANON: S4's list in part 2 stands; nothing here contradicts it.
SEARCHES: the database by 油, 蝋燭, 番匠, 人夫, 作料, 手間, 賃, the wages by year; four web searches on Song prices; full-text searches of zh.wikisource.
SEARCHES OWED: 515c-1 and 515c-2 (0528), on launch.md's HOLD.
NEW KEY (one): wugou-song-lighting-rujia (47420), archived. Shared entry changed: rekihaku-medieval-prices-db.
IMPLEMENTATION-CHECK LINES:
- 0528: no code implements it - consumed by gm-assistant's money skill; searched: grep -rnIiE 'lamp.?oil|candle' l7r pool (its only hits are glossary entries)
CHECKS RUN: source-reader, three agents, 39 notes: 38 READ, 1 CONTRADICTED (plain-1298, whose papers); 65 EDIT blocks applied, one of them by hand. No reader has read the corrected words, nor the third passage of song-candles, which the reader itself supplied. All 53 quoted originals were matched to the records by a script before those edits.
CHECKS OWED (C2), by `make record-owed UNANSWERED=1`: on 0528, source-reader on the one note song-wage (thepaper-2022-song-prices, the passage 0293 cites), quote-check (44 units), translation-check (40), record-format, intro-check; source-applicability on the new entry and on rekihaku-medieval-prices-db. 0490, 0491 and 0501 are owed as S4 left them, plus the changed words.
RECORDS FOR THE CHECKS: `passes/s4c-records-as-served.txt` holds every database record 0528 cites; copy it into the bundle's pages/.
NOT-CHECKED by `make quote-verbatim`, expected: every passage from the database, whose archived page holds no record.
LEADS NOT FOLLOWED: the old texts behind the essay, for a direct citation: *Shuzhai laoxue congtan*, juan 4 (the oil; the man is Qiao Xingjian of Dongyang) and *Xu zizhi tongjian changbian*, juan 446 (the torches), both on zh.wikisource, which refused automated reads (HTTP 429); *Song huiyao jigao* (the candles), not found online; Cheng Minsheng's *Songdai wujia yanjiu*, a book.
FOR THE MERGE: S4's and S4b's lines stand; none new.
WAITS ON: S4's lines in part 2.
FOR A CORRECTION TASK: none.

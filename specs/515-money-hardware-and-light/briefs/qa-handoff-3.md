# Handoff of queue A, third file (feature 515, diagram#52 Q4)

Load this file when: you check or continue questions 0513 to 0515. The earlier sections are in `qa-handoff.md` and `qa-handoff-2.md`, which stand.

## Session S2c

The continuation of S2b. **None of its four items was added.** Chinese Wikisource answered HTTP 429 to the first page asked (12:45 PM) and to the one retry the brief allows (12:53 PM); nothing else was asked of it. No new question, no new key. The archive-search hold was still ON: 515b-1 and 515b-2 stay OWED, and every SILENT is PROVISIONAL.

- SECTION=0514/what-did-a-cooking-pot-or-kettle-cost (wording and one note's date; no figure added)
- 0515 is unchanged.

### Verdicts

None changed. S2's and S2b's stand.

### What changed on 0514

- The round arbiter's `accept` on `round:source-reader|q:0514@3` stood already on develop (75beba1db7). Its edits are in: the bronze pot is 14.2 monme with the second copy's 14.8 beside it; the 1844 prices are "filed", and the page says the return does not call them wholesale or shop prices; the gaol's 1867 is quoted from 2548392 frame 90. The scarcity of iron and the spoutless cast boiler were off the page before this session; the ward headman's signature is in the note of frame 23.
- "Two figures were found", not "survive", in "And on the frontiers?": item 1 below makes it three.
- Develop was merged into this tree, since `make check-bundle` refused without it.

### Checks (S2c)

- source-reader on 0514: `liaodong-zhi-ndl-942662`, `huangqing-zouyi-ndl-1071391`, `rinseishi-9-ndl-1242708-2` and `edo-gaol-accounts-ndl`, 4 READ on their images; three wordings applied. The arbiter's ruling did not mention the first three, which had no reading before this one.
- `make record-checked` answered all 37 cited notes of the page from that bundle, but only those four were read this time; the others rest on rounds 1 and 2.
- `make record CHECK=1`, `make record`, `make glossary`, `make question-sizes`, `make money-candidates CHECK=1`: exit 0.
- Owed to C1: as S2b lists them, on 0514 and 0515 as they now stand.
- The four notes' images: `/tmp/l7r-check/515a-0514-sr-s2c-b/images`, all archived.

IMPLEMENTATION-CHECK LINES: S2's stand. Canon: S2b's stands. Leads not followed: none new.

FOR THE MERGE: S2's stand, among them the entry `44790-rinseishi-9-ndl-1242708.html`, which the source-reader raised again (it says nothing of the Hongu account of 1835).

WAITS ON: S2's two. FOR A CORRECTION TASK: S2's; nothing new.

### STILL OWED: the four Chinese texts

Each is a line or two, read on its page before it is cited, ONE page at a time with `make source-pages`, and only once Chinese Wikisource answers again. S2b saw these passages in raw page text or a search extract only.

1. **0514**, "And on the frontiers?" ("Three figures were found, none of them a price"): early in the Kangxi reign (1662-1722) an iron pot was bartered for as many sables as would fill it, and by the time the traveler Yang Bin wrote, one sable took two pots. Key `liubian-jilue`, https://zh.wikisource.org/wiki/柳邊紀略 : 「康熙初易一鐵鍋必隨鍋大小布貂於內滿乃已今且以一貂易兩鍋矣」. Settle the writer's date from the preface, and take the mention of it out of the comment in the note `pot-china-absence`. Then a source-reader on that note alone.
2. **0515, China, "Could he be paid in food?"** A legend, no sum: a pot mender who wandered Sichuan after the throne was seized in 1402 took cash, cloth or rice as offered, and asked no money if he was fed. Key `gujin-tushu-jicheng-kaogong-205`, https://zh.wikisource.org/wiki/欽定古今圖書集成/經濟彙編/考工典/第205卷 , quoting the 遜國記: 「補鍋，或與錢布米，不擇當食時與之食，即不復索錢」.
3. **0515, China, "Was the charge fixed?"** Key `shenbao-1897-07-31` (tag period=modern-preindustrial), https://zh.wikisource.org/wiki/申報/1897/07/31 : near Hangzhou, a drunken firewood seller could not agree with a roadside tinker on the price of mending his pot, ran off with the stove and was struck dead: 「見道旁有補鍋匠某乙正爲人修整銅罐甲有破鍋一隻亦欲補綴因論價不合甲乘醉將其火爐取之飛奔而去」.
4. **0515, China, "What did mending a bowl cost?"** A neighbor, never the pot's price: key `shenbao-1890-11-02`, https://zh.wikisource.org/wiki/申報/1890/11/02 : a hotel servant at Shanghai owed a mender 95 cash for riveting porcelain, the pieces not counted: 「需釘貲九十五文將瓶作抵」. Beside it the porter's day of about 200 cash in the handbook of 1892 (0419): about half a day, this project's arithmetic.

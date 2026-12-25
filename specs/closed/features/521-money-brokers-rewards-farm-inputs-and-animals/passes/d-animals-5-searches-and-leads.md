# 521 queue C, second half, pass 5: searches, leads, ranked sources, traps

Load this file when: you write or check diagram#65 Q2, Q3 or Q4.

## Archive searches

KEY=521d-1, 521d-2, 521d-3: **all three done 2026-12-24**, exit 0. None is owed; no verdict here is PROVISIONAL for want of one. P4 read their hits by term and figure, not every meaning hit. The hold was off (`F521/briefs/launch.md`), so shared.md's section 5 line on it was out of date; the pass agents were told to run none, so that one search ran at a time.
- **521d-1**: `zhang-wenqin-2010-jiading`, eggs, chickens and wages in one book of the 1690s; `adachi-1978-shenshi-nongshu`, hens in a model budget; King's market list. **521d-2**: no price of a dog. **521d-3**: `takagari-jawiki` alone.

## Searches run, 2026-12-24

Four `research-pass` agents: hens and eggs, dogs, hawks, then ONE narrow second pass on lapdogs' sums and eggs before 1820, which found both. That is the two rounds allowed.
- **Unreadable**: Alcock vol. 2 (a stub); the 1845 list of China port prices (403); Ni's thesis on Canton (timeout); Chinese Wikisource for 清稗類鈔 098 and 九章算術 (429); economy.guoxue.com/?p=2996 (502); Hotta on Sendai's falconers and 史林 89-3 (no pdf served); Yakumo's town history; an Aomori blog (403).
- **No price by a text search**: Kaempfer (poor machine text, so weak evidence), Thunberg vol. 4, Black, Hildreth, Harris on dogs, Gray on dogs, Perry on fowls.
- **Not opened**: Dejima registers, 鸚鵡籠中記, 藤岡屋日記, 多聞院日記, Frois, *Manpo ryori himitsubako*, the *Shenbao*, Heusken, Siebold, 放鷹 (1931) itself, 松前町史.
- **Ledger**: `research/source-attempts.jsonl` holds the reads made through the tool; NDL images, archive.org images and most pdfs were fetched directly: record each when cited.
- **Saved pages** are under `/tmp/l7r-pass/521d/` (q2 to q4, r2) and do not last: archive before reading.

## Leads not followed, best first

- **Q4**: the printed 梅津政景日記, 29th of the 12th month of Genna 3, for 140 or 40; 松前町史 史料編 1 (松前蝦夷記 whole, and the custom of 1681 and 1711); 会津若松市史 8 (the cash book of 1595); 放鷹 (1931) for a hawk's daily ration, which would answer a year's keep; the 會典 on the 養鷹鷂處.
- **Q2**: 小平市史料集 29, 村入用, the primary for 1720; 八幡市史, 1223134/122 and /124, eggs bought by the basket in 1864-65; 福岡県史 on the egg scheme's buying price; 魚納人調, volumes 1-4 (2587570 beside them), Edo's egg suppliers; the *Chinese Commercial Guide* on Taiwan, 300 eggs a dollar (date unchecked).
- **Q3**: Nezaki, 生類憐みの世界 and 犬と鷹の江戸時代; Odate in 所沢市史研究 3, the villages' dog money; 狆育様療治 and 狆秘伝書 themselves; Francis Hall's journal (archive.org, `japanthroughamer0000hall`); Nishina's books for the bird shops' prices.

## Ranked sources ("new" = no entry in any page tree by pid, file name or title; grep again before reserving)

**Q2**: 1. 御用書留帳, 2562335 (new); 2. `zhang-wenqin-2010-jiading` (standing); 3. 異国船渡来一件, 2548137 (new); 4. Cocks's *Diary* (new; also Q3); 5. `shimoda-consul-supplies-ndl-3432458` (standing); 6. Koji ruien, animals, 897897 (new pid); 7. `shen-bang-wanshu-zaji`, `gao-shouxian-jiuqing-wuliao`, `adachi-1978-shenshi-nongshu`, `king-1911-farmers-forty-centuries`, `hakata-tsu-yoroku-ndl-1213869` (standing, no key spent); 8. Saris (new); 9. Toyotsu's town history (new); 10. 八幡市史 (new).

**Q3**: 1. Nezaki 2005 (new; also Q4); 2. Rennie vol. 2 (new; vol. 1 stands); 3. Alcock vol. 1 (new; also Q2); 4. Nishina's foreword (new); 5. the Nakano library's answer (new); 6. Hodgson (new); 7. Musashi-Murayama's newsletter (new); 8. `inugoya-jawiki` (standing); 9. Bell (new); 10. Fortune, *Yedo and Peking* (new).

**Q4**: 1. Yamana's thesis (new); 2. Mizobuchi 2025 (new); 3. 將軍の鷹狩と江戸の鳥問屋 (new); 4. the Kanazawa booklet (new); 5. 會典則例 卷164 (new, a sister volume's pattern); 6. Nezaki on the court nobles and on the Kyoho revival (new, two or three papers); 7. 柳邊紀略 (new); 8. `takagari-jawiki` (standing).

**The first session's ten keys**, so that no question waits whole: Yamana, Mizobuchi, the Edo feed paper, the Kanazawa booklet, 2562335, 2548137, Cocks, Nezaki 2005, Rennie vol. 2, Alcock. The rest go to the continuation, 會典則例 卷164, Koji ruien 897897, Saris and Nishina first: until then China's hawk, who ate eggs and "no ordinary dog had a price" are thin.

## Traps

- **Q2. Coin.** 832 mon for 100 eggs at 8 is right: strings of 96. The 12.96 of 1854 is 13.5 the same way. 調銭 and 丁銭 are full count. An egg of 1820 and one of 1854 lie either side of 0287's changes in copper: dates, not a trend.
- **Q2. Who paid.** The sums of 1613, 1616, 1854 and 1856-57 were all paid by or for foreigners; only 1820, 1720 (second hand) and the street egg are not. 18 to 20 mon at Shimoda is no Japanese buyer's price.
- **Q2.** 2 mon (1727) is a tax's rate. A blog's 「鶏卵 十三匁」 is an egg's WEIGHT, and its "174 to 33 mon" for ten eggs is garbled: use neither. The Kodaira figure is the blog's report.
- **Q2, China.** The food accounts of Jiading carry no year (the dated part is 1692-1698). Its 25 cash is a small chicken. 水雞 beside it is a FROG. A cash at about 0.001 tael is the author's finding for that book. The 0.035 and 0.15 tael of the manual's hens are a historian's budget. The famine egg of 1901 is a famine's.
- NDL's machine text reads 鶏 as 鶴 and 玉子 as 王子.
- **Q3.** 1655's 1 bu and 10 monme is a feed dog's price made a fine's base: never "a hunting dog cost 25 monme". A keep is not a price. 分 is a quarter ryo in the villages' 金2分 and a tenth of a monme in 銀二分. The library's answer misprints 宝永 as 寛永. Rennie did not buy the 20-dollar dog: Collier says he did.
- **Q3.** Alcock's and Hodgson's sums were ASKED and refused. One scan of Hodgson reads as shillings; the page has pounds. Nishina's "nobody anywhere" is a modern author's sweep, and Aizu's dog contractors stand against it. 金 in "fifty *jin*" is silver taels only by custom.
- **Q4. The sum of 1617**: 140 ryo on p. 525, 40 on p. 283 of the same thesis. Never one without the other.
- **Q4.** The 10 to 30 ryo is what a lord paid his own retainer for a wild bird: not what a lord in the south paid, and not a trained bird's price. 鳥屋 "mewed" means moulted in keeping. 山祝 is a reward, not a sale. The hawk money of a domain is its income. `takagari-jawiki`'s figure may be the same report again.
- **Q4.** Stipends were paid by rank, in koku and rations; no source divides them by hawk. The mews' bills lack a count of hawks. The Qing's 30 taels is tax remitted. The dates 475 and 1297 rest on search extracts: read the page first.
- No figure of Europe or Korea was sought; none was found that a comparative question could use (the ransom in `takagari-jawiki` is a tale's).

## For the write session's handoff

FOR A CORRECTION TASK: none that a source demands. 0111 has no price or keep; its question may name the two new ones by file once they land.

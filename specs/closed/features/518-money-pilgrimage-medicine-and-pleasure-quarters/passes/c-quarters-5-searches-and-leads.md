# 518-c: searches, leads, ranked sources and traps

Load this file when: you write or check any of diagram#58 Q1 to Q4. Session P3, 2026-12-23. Five passes: one a question, and a second for Q3.

## Archive searches owed

The hold was ON (`briefs/launch.md`, read 2026-12-23), so none ran. All four are OWED, commands there: **518c-1** (Q1), **518c-2** (Q2), **518c-3** (Q3), **518c-4** (Q4). Each SILENT and "not found" in files 1 to 4 is provisional until its own has run.

## Searches run

- **Q1**: about 60 term sets in NDL's full-text search (寺銭, 筒取, 口銭, 四一半, 弐朱賭 and the like), 12 web searches, whole texts of 歧路燈, 清稗類鈔 087, 唐國史補, Gray, Culin.
- **Q2**: about 25 web queries (ranks, bills, post towns, Nagasaki, Shanghai, Ming prices), NDL full text of eight books.
- **Q3**: about 60 NDL phrasings (身請, 身受, 請出, 根引, 飯盛), web searches in three languages; then the second pass on named leads and the first batch of Shenbao hits.
- **Q4**: about 45 NDL queries (請状, 身代金, 年季, 女衒, 追借, 押帳, 賣良為娼), about 20 web queries.
- **Ledger**: most NDL frames, wikisource and PDF texts were fetched directly, not by `make source-pages`, so they stand on no ledger. Archive and record each page as you cite it.

## Read by the search session itself

Q1: 2550541/22, 2549324/28, 2549290/46; Gray and 清稗類鈔 087 in the text. Q2: 2592408/24 and /40, 2592407/19, 1452887/103 and /104. Q3: 2572602/56 and /57, 897840/39, 772579/31, 2589614/15, 992967/50 and /51, 1213723/312 and /313. Q4: 1460486/90, /91 and /169, 987826/108, 1258019/430; the 梅本記 and Kinu passages in the text.

**What the reading corrected**: in the 1847 guide the black-bar mark says the attendant is NOT included (不申), the upper marks are glossed yobidashi, and one line had been left out; the woman of Hodogaya is Shima, not Ema; the 1810 contract's house is not named by its editor, so "Yoshiwara" is a guess.

## Unreadable

- zh.wikisource through `make source-pages`: 429. Raw text by `?title=<t>&action=raw`, one page at a time, worked for some; at the end of the second pass it refused.
- Takashio on the Tanabe domain's gambling rules (k-rain.repo.nii.ac.jp); two Kyoto University PDFs; 史林 104; the Tokyo archives' PDF on post-town women (no text layer); the Hosei paper on the guides; Henriot's article on HAL (bot check); samurai-archives.com; the Macmillan page on San Francisco's contracts.
- 梅本記's PDF answered this session's own plain download with a short web page; the agent's fetch had worked. Try `make source-pages` first.

## Leads not followed, best first

1. **More volumes of 例書, 赦帳, 大赦調書** at NDL: the same kind of entry as Q1's and Q3's best (stakes, terasen, buy-outs with sums).
2. **Shenbao**: about 160 more issues matched the Q3 terms; also the likeliest for sum AND term in Q4 China.
3. **Stanley, *Selling Women*; Usami Misako on post towns' women; Shimoju; Maki**: tables of contracts. A review of Usami is said to give 70 per cent of Kawasaki's and Kanagawa's terms at 3 to 10 years: https://hosei.ecats-library.jp/da/repository/00011404/shigaku_55_iwahashi.pdf . Read the page.
4. **The guides themselves**: 一目千軒 (1757), NDL pid 2534037; 澪標 (1798), 2534204; 吉原細見 of several years. In Kanbayashi, frames 95-98 (Shinmachi 1783, 1798) and 111-152 (the provinces).
5. **色道大鏡, vol. 13**, for Shinmachi in 1678.
6. **刑案匯覽** and Sommer for sums in Qing cases (Q1, Q3, Q4); the Hong Kong commission's Blue Book of 1882 for contracts.
7. **滬游雜記, 淞南夢影錄** for Shanghai's grades about 1876-83; Hershatter and Henriot on fees.
8. **世事見聞録** in its own print, for samurai's gambling and daughters sold; 鸚鵡籠中記 for a retainer at play.
9. 博奕仕方風聞書 (in 未刊随筆百種), read only through Osatake; 宮武外骨 on gambling, no full text found.
10. A buy-out deed of 1858 at Okegawa, Edo-Tokyo Museum no. 90372286, https://www.edohakuarchives.jp/detail-225828.html : no text shown.
11. Ramseyer 1991 on Tokugawa contracts, whose reading is contested: his figures' source is unchecked.

## Ranked sources

Registry keys were grepped over all eleven page trees by address, 2026-12-23. "New" = no tree holds it. Ten new keys a write session: the lists put the best first.

**Q1**
1. 例書, 2549290 (frames 46, 19-21): new. The 2 per cent.
2. 南撰要類集, 2550541: new. Kozuke 1815-16.
3. 手限赦例書, 2549324: new. Fukagawa 1771.
4. `oshioki-reiruishu-1466438`: stands, in this tree.
5. 大赦調書, 2572687: new. Retainer's house, about 1826.
6. 赦帳, 2549115: new. 1821 and 1822.
7. 古事類苑's gambling pages, 897706: new.
8. Gray 1878, vol. 1: new. Vol. 2 is `gray-1878-china-2`, held in `pages10`: another volume, another key.
9. 清稗類鈔 087: new scroll.
10. 1466240 (1805, ward headmen): new. Then 歧路燈.

**Q2**
1. `morisada-litters-ndl` (book 22, 2592408): stands. Frames 24, 40, 29, 42, 43, 47.
2. `morisada-manko-21-ndl` (2592407): held in `pages7`. Frames 6, 9, 19, 34, 35. Refused until it lands: `FOR THE MERGE:`.
3. Kanbayashi 1927, 1452887: new. Shimabara 1801 and more; serves Q3 too.
4. 色道大鏡, 991280: new. 1678; serves Q3 too.
5. 古事類苑 人部, 897840: new; serves Q3's best deed.
6. `yoshiwara-jawiki`, `meshimori-jawiki`: stand; for terms alone.
7. 清稗類鈔 091: 517's queue C. See its handoff for the key.
8. Wang Tao's 附錄: new. Find a better text than the web copy.
9. 今古奇觀 at Gutenberg: new; a story.
10. Tsuji 2022 for the song of the 1400s: new.

**Q3**
1. 大赦調書, 2572602: new. 110 ryo. (Another volume of the title than Q1's 2572687.)
2. 古事類苑 人部, 897840: as in Q2. 350 ryo.
3. 吉原考証, 2589614: new. 500 ryo.
4. 横浜市史稿 風俗編, 1213723: new. Hodogaya; serves Q4.
5. 江戸花街沿革誌, 992967 (first volume by its frames) and 987826: new. Limit, deeds, broker's cuts; serves Q4. Settle whether they are one work's two volumes.
6. 翁草, 772579: new. 1,500 ryo.
7. Bakhvalova: new. 5, 30 and 40 ryo; serves Q4.
8. 申報 1887/11/11, then 1882/06/23, 1883/05/07: new issues under the standing pattern `shenbao-YYYY-MM-DD`.
9. 色道大鏡, 991280: as in Q2.
10. 板橋雜記; 海上花列傳: new.

**Q4**
1. Nakayama 1935, 1460486: new. Contracts of 1808, 1810, 1852, 1866.
2. 梅本記, Yokoyama 2016: new. Debt made into years.
3. 保土ケ谷区郷土史, 1258019: new. 1853, 1854.
4. 江戸花街沿革誌, 987826: as in Q3.
5. The law, 787015: new. 1666, 1698.
6. Case of 1752, 1444630: new. A year for 3 ryo.
7. 大清律例 scroll 33: look at `daqing-luli-*` first.
8. 申報 1887/11/11: as in Q3.
9. Andrew and Bushnell 1907: new.
10. The order of 1239, 932805: new.

`nightless-city-1899` (517's queue C) was in no tree's registry at this grep.

## Traps

**All**
- NDL's machine text of handwriting is unsafe: 賭 comes out as 緒 or 諸. Nothing marked OCR is cited unread.
- For 1452887 the machine text's page number is one below the image frame.
- A year in an animal's name alone (亥) was turned into a date by the agent. Show the ground.
- Every ryo is its own year's. Convert by 0287, and an Edo sum of the 1800s stands beside both 0250's and 0275's wage.
- The two Edo wages differ threefold: "a day's wage" without its source says nothing.

**Q1**
- 2 per cent is one ronin's card game, not a rule for dice. 4, 5 and 10 per cent are of the 1920s and 1930s.
- Kozuke's 200 mon a ryo lumps interest and cut.
- Terasen, interest, a seat fee and a gift to the host are four. A sum "a session" is not a share.
- Gold stakes come mostly from rigged games. 50 mon was the law's own line (0406), so sums near it may be the charge's.
- Low retainers' stakes say nothing of a daimyo's.
- "Seven per cent" is of WINNINGS in Gray; the notes' twentieth or fifteenth too.

**Q2**
- 37 and 74 for the Edo tayu are one price, for a day and for day and night. "27" is a print's slip.
- 58 and 76 at Shimabara are one price, without and with the attendant.
- 1775's tayu existed on paper only.
- A mark belongs to its year's guide. Do not carry 1847's to another.
- Kyoto's price about 1850 was paid less a fifth; Edo's street and segment prices were paid over.
- The Edo teahouse's commission is the house's cost, no line on the guest's bill.
- 清稗類鈔's changsan banquet of 1 yuan with 5 for servants is probably a digit lost (517's pass says the same). Do not use it.
- Changsan's 3 is a call or a night by the source's date.
- An evening's total is ours, not a bill.

**Q3**
- 樽代, "cask money", IS the price in a deed.
- 100 ryo (Usugumo) and 200 (Takao) are what the buyer pays if they part.
- There were several Usugumos, Takaos and Segawas; 1787's Segawa is not the one bought out in 1775, for whom no sum was found.
- Shima's 3 ryo 2 bu bought seven weeks.
- "Limit of 500 ryo" is one author's report and guess. The deed of 1822 at 500 proves nothing of it.
- 千金 is "a fortune". 身價 may be the price at entry.
- Shenbao tells what parties said in court.

**Q4**
- The sum is for the whole term, not a year, and is often paid to a brother, an uncle, an employer or a false father.
- *Mizukin*: handed over in 1810's contract, kept back by the house in the book of 1894. Do not merge them.
- 1866's 3 ryo 2 bu is in a debased ryo, and the paper's origin is unknown.
- The Umemotoya's women speak as the accused, of a notorious house.
- An adoption, a pawn, a service and a sale are apart: 1849's Nao is an adoption with no term.
- China's lean horses were sold as concubines.
- Three of the seven post-town papers left the Edo townspeople or an employer, not a taxed village.

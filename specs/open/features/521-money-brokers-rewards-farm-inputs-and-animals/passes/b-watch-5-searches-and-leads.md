# 521-b file 5 - searches, leads, ranked sources and traps (diagram#63)

Session P2, 2026-12-24. One round of four passes, then P2's own reading of 18 page images and 14 web texts. No second round was dispatched: no open lead was both reachable and better than what was found.

## Archive searches
**None owed.** KEY=521b-1, 521b-2, 521b-3 and 521b-4 all RAN on 2026-12-24 (each exit 0), from `launch-searches.md`. P2 sorted their hits by the questions' key words in the printed passages; it did not open every source printed. What they added: two Shen bao rewards and Hong Kong's (file 1, S11), the 600 dollars of Shunde (file 2, S2), Wanping's and Yongping's watchmen (file 3, S12). For the handoff: `done 2026-12-24`, all four.

## Ranked sources (the write sessions take them in this order)
"new" = not found in this tree on 2026-12-24. The NDL numbers marked + were grepped over all ten other page trees too, and none held one. Grep every one again before reserving.

**S2 (Q1 and Q4), ten new keys at most:**
1. Q1: 1877134+, the opinion of 1819 and the order of 1723 (file 1, S1, S3): one key for both. new
2. Q4: 2587898+, the inquiry of 1867 (file 4, S1). new
3. Q1: 9640909+, the magistracy's account of 1865 (S2). new
4. Q4: 9640904+, Yoshiwara's account of 1847 (S2). new
5. Q1: 1902248+, the arson boards and 1598 (S4, S8). new
6. Q4: 1213869+, Hakata (S5). new
7. Q1: 2548668+, murder and the constables (S7). new
8. Q1: 大清律例 ch. 23 (S9). new (`daqing-luli-09` and `-14` are other chapters)
9. Q1: 祥刑典 ch. 96, and 57 or 60 (S10). new
10. Q1: Shen bao 1892/06/23, murder with both sums (S11). new
- Standing, free: `osadamegaki-hyakkajo-1905-ndl` (the 30 pieces), `shenbao-1892-07-19` (a boat robbery).
- For the continuation, first Q1's Shen bao 1882/12/12 and 1891/10/30 (escape: without them that cell is empty); then Q4 2588468+ (S3); 為治一得編 and Yuan Mei's letter (S8, S9); 965798 (Osaka); Q1 2547452+.

**S3 (Q2 and Q3), ten new keys at most:**
1. Q2: Shen bao 1905/04/15 (the cake seller). new
2. Q2: Shen bao 1904/03/05 (the rich houses). new
3. Q2: Shen bao 1904/01/18 (the merchant). new
4. Q3: 2587071+, the watchmen of 1791 (S2). new
5. Q2: Antony 2021 (S4). new
6. Q2: Turner (S3). new
7. Q2: 1920226, Kai 1546 (S9). new
8. Q3: 2587558+, Azabu Nagamatsucho (S5). new
9. Q3: Shen bao 1881/12/24, Nanchang (S10). new
10. Q2: Shen bao 1880/02/26 (the boatwomen). new
- Standing, free: `shoho-jiroku-ndl` (Q3's best: koma 18, 20, 21), `osaka-shi-shi-2-ndl` (koma 107-109), `machi-nyuyo-kakiage-2-ndl`, `machi-nyuyo-kakiage-6-ndl-2587561`, `shen-bang-wanshu-zaji`, `chinese-repository-vol4-1835`. The Daming and Yongping quotas are pages of the 古今圖書集成 in the archive: look which key holds each.
- For the continuation: Shen bao 1904/05/22 (4,000 paid in full), 1902/07/07, 1893/11/26 (Tianjin); 1213801 (the village); Glasspoole and Yuan in one volume; 倭變事略; 2587563+; 2587560+.

## Searches run
- The four above; NDL Lab's full text by phrase; Chinese Wikisource's search and issues of the Shen bao; the web in English, Japanese and Chinese. About 270 tool calls in the four passes.
- P2 re-read on the image: 1877134 k95, k116; 9640909 k326; 1902248 k134; 2548668 k122; 2571343 k20, k21; 2587071 k22; 980476 k108; 2587557 k83; 2587898 k48, k49, k56; 9640904 k100; 1213869 k135, k144; 1920226 k177; Turner pp. 20-21. **No reading failed.** Added by P2: the table of 1865 in full, the 96-coin count of 1736, the offence of 祥刑典 57.
- Fetches by curl left rows in `research/source-attempts.jsonl`, committed with this file. Most pages have no outcome on the ledger: `make source-outcome` when citing.
- A grep of the Japanese lead words over every page tree was stopped at its time limit. A narrower one, over this tree's registry and what each other tree adds to staging, took its place: no source on these four questions. The other trees' passes and questions were NOT searched by word.

## Unreadable or refused
- Antony's "Piracy and the Shadow Economy" (its site refused); his books and Reed's, no full text reached. Restricted to libraries: 9640739, 9576473. The 旧事諮問録, Sakuma Osahiro and Abe Yoshio on Kinjuro: no full text reached.

## Leads not followed, best first
1. Q2: Antony's Table E.2, "Amounts of Ransoms paid to pirates, 1796-1809": travelers and vessels, perhaps the fisherman. A download-list candidate.
2. Q4: Yokokura Tatsuji, 与力・同心・目明しの生活, p. 43, and Inagaki Fumio, 考証「江戸町奉行」の世界, p. 111: both are said to print what a constable paid. The same.
3. Q1: 2532915, more constables' rewards, with 1786 (koma 9, 20-28, 67-69): would fill the 1700s.
4. Q3: 2572447 koma 24 (1865, night watchers' wages); 897593 (Okawa Bridge's under-watchmen, 3 kan a month); 2587071 koma 153 (50 kan 892 mon from shops); 大阪市史 vol. 5, another Osaka ward's account.
5. Q3: Gray, `gray-1878-china-1` and `-2`, and Doolittle vol. 2, `doolittle-1865-social-life-2`: not opened. Doolittle vol. 1 has no pay.
6. Q2: 藤木久志, 雑兵たちの戦場; 甲陽軍鑑; 籌海圖編; 刑案匯覽; the Dan-Xin archive.
7. Q4: Reed, Talons and Teeth; Abe on Kinjuro; 2587898 koma 47 and 54-59.
8. Q1: Edo's wanted notices (人相書): no sum met.

## Traps
**All four**
- A *mai* of silver is 43 monme, an oban is counted 10 ryo by name; 白銀三拾枚 is about 21½ ryo, never 30 ryo.
- 1 ryo is 60 monme only by the legal count: in the 1860s it was much more (0287), and 6 kan 732 mon in the account of 1865.
- 鳥目 and 青銅 are copper coin. 貫 is a thousand mon by name, 960 coins where the hundred is 96.

**Q1**
- S1 is an opinion with the reply that it was settled so. The 30 pieces were for one arsonist, whatever the number of captors. The ward's relief came on top.
- The sums of 1865 and 1813-1837 are constables', no townsman's; those of 1865 are by the CASE, S7's by the MAN.
- 1719 was for capture alone; 1722 and 1742 for capture or information.
- 奸細放火兇徒 is spies, arsonists and ruffians in one phrase, a security matter: name it so. 20 taels to the police, 50 to a commoner.
- The code's 強盜 is robbery by open force, 竊盜 theft: two crimes, two sums. The Ming's 2,000 guan of 1426 is paper, worth little.
- 1891's 2,000 dollars was for the two men still out: whether for both or each is not said.
- Rewards to officers at fires stand in the same list of 1865 (13 to 15 ryo): not for arsonists.

**Q2**
- Dollars, taels and strings of cash: three moneys. 百金 and 八百金 in the paper mean dollars by their context; 千金 in 1555 is silver, and may be a phrase.
- "By report" (聞) is not paid. 750 and 2,100 are two families; the 2,100 for two men, the 90 for two women, the 600 of Shunde for two.
- The 富户 of 1904/03/05 is said of the countryside's fear afterward, not of Feng and Zhou in so many words.
- Turner: 2,500 against 7,150 and 6,000; Glasspoole: 7,654 against 4,200 and goods. Give all, choose none.
- The women's 600 to 6,000 was asked; the 40 is a sale. The 15,000 taels is a lump.
- Kai's captives were war's. 一貫 or 十貫 turns on the copy.
- The Shen bao's cases of 1895-1910 are inside the window (China to 1912), and most come from round Shanghai: not all of China.

**Q3**
- 1736: averages by petitioners with an interest; the money taken was about twice the pay. Do not say the shops' money equaled the pay.
- "2 kan 226" is a man, "3 kan 450" a ward's 1.55 men. The second class of shop reads 表 but should be 裏: say "a second, lower class of shop".
- 1789 was a year of 13 months. The 772.59 already HOLDS the one gate keeper's 194.1: do not add it.
- Osaka's 2 kan 700 and 4.5 monme stand on two lines. Its year is unknown. 役 is a duty unit.
- 3 kan (1791) is the pay BEFORE the cut; "500 mon each" is taken as the amount cut, from the sense and the second copy: read that copy (koma 149) before stating what was left.
- 自身番 is the watch HOUSE, 書役 its clerk, 番人 or 〆切番人 the gate's keeper, 夜番 the night man, 火之見番 the fire lookout.
- The Chinese county quota is a tax line for the office's own men. Nanchang's 1,200 was ordered, 300 to 500 paid.
- Kawachi's grain is by the house, for an outcaste guard.

**Q4**
- The Edo wage came from the brothels' quarter, not from the magistracy or the constable: the finding most at odds with the common story. The file says "out of sight".
- 1 bu is the bottom of the scale and 1 ryo 2 bu the top. The 77 to 87 ryo on the slip are the patrol CONSTABLES' (a year), not the helpers'.
- 700 and 300 make the 1,000 of 1847; the second 1,000 is an estimate for more men.
- The file of 1867 says 手先; "okappiki" is the stories' word. Say so.
- Hakata's 目明し were a town's appointed men on a wage: not Edo's.
- China's 捕役 were on the county's roll. Only 線 (informants) match the question, and no sum was found.
- Novels (半七捕物帳) and television are the source of most sums on the web.

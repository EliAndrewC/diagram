# 510-b file 5 - searches, gaps, leads, owed archive searches

## Searches run
- **Record**: grep of the question pages for 漁村, 漁場, 入漁, 磯猟, 禁漁, 種川, 漁戶, 湖案, fishing village: nothing on these four questions in the visible pages.
- **NDL full text** (lab.ndl.go.jp), one phrase each, only the first 50 to 100 books: 磯猟は地附, 沖は入会, 三十八職, 四十四ヶ浦, 御菜八ヶ浦, 御菜浦, 種川, 漁場出入, 漁場争論, 漁場論, 海境出入, (漁場争論 / 漁場出入 / 浦境出入 / 海論 / 漁論) with 入用, 入漁料, 請浦, 網代山, 網代運上, 旅網, 他国網, 三面川鮭, 鮭川運上, 鮭川入札, 青砥武平治, 漁猟を専, 漁獵ヲ專, 漁猟を業, 漁業を專, 羽田獵師町, 品川獵師町, 農漁兼, 浦方家數, 加子浦, 水主役, 堅田獵師, 諏訪湖漁業, 海公事, 出府入用.
- **CiNii**, 13 queries: seven titles, none opened. **Web**, six: salmon river; village registers; suit costs; Poyang; Huguang; Qing fishing bans.
- **zh.wikisource**: search and some ten chapters; four not found under the names tried (大明會典 36, 大明律集解附例 5, 明史 81-82, 福建省例).

## Read, did not bear
北越河魚調査報告 (NDL 842772: salmon habits); 水産調査資料 4 (1234204: Yamaguchi's fishery history, searched for money only); 茨城県水産誌 1 (1067597: searched for suit costs only; has a village's accounts with license fees and a trip over a 漁場出入, koma not read); Yasumuro on Sajima (modern); Ota on Taihu fishermen (after 1912); Xu Bin on Hubei, 1950s.

## Could not be read
- Liu Shigu, on Qing rules of catch on Poyang and the trade in water-surface rights (crlhd.xmu.edu.cn, two PDFs): 404. The best lead for China in all four questions. By a search extract only (EXTRACT ONLY, not citable): lineages, not persons, held most waters; surface rights were let, let for ever or sold outright, by shares.
- Kyushu University PDFs on Amakusa's fixed shores (定浦制; 2328842 and 7177149): empty reply. For villages holding the sea in return for boatmen's service.
- 史林 82-6 on Miyazu's rulings: refused.

## Leads not followed
- **防長風土注進案** (NDL 周防国風土記, 長門國風土記): every shore village's houses, people, boats, catch, about 1842. Counting all volumes would answer question 1's share of a province.
- **吉備温故秘録** (NDL 1913045): my count can be cleaned against the images; fishing villages are told by 四季共漁.
- 旧藩時漁業裁許例 (900989): some 60 rulings; I used about 15. Koma 18-19, strangers' four-boat nets and the shores of Miura; 49, Hiroshima and others, clams; 89-91, Kojima.
- 富津漁業史 (802579): koma with four Futtsu suits, arrests at the magistrate's (入牢), and a storm at sea; the likeliest place for a suit's bill.
- 東京市史稿 產業篇 2-3 (1915637, 1915653): the eight shores' origin; 港灣篇 4 (1915672).
- 岡山県古文書目録: Munakami's ruling of 1702.
- 喜多村俊夫, 漁場経営法より見たる近世堅田漁師の特質, 経済史研究 20-4 (1938); 東浅井郡志 4 (1242755): Katata papers from 1571 on; 近江愛智郡志 4: Katata boatmen's armed attack on a festival.
- 松浦茂樹, 三面川のサケ漁と「種川の制」, 河川レビュー 43-2 (2014): for the lease series.
- 後藤雅知's book on fishing society; the paper on Hakozaki's suits (2018), on Haneda's live-fish pens (1974), and on Awa (all CiNii).
- China: 太湖備考 on fishing boats' classes; 徐斌 2008 on Ming fishery stations in Huguang; Yu of Duchang's genealogy, in Li Min.
- Europe: nothing searched.

## What bears on the standing record
- **0398** (boat dues): Hatsushima's boat-duty rice was 11 bales a year for an island, 1765; Sanuki's flag-silver 10 monme a line fisherman; the Qing beam limits (1 zhang, 20 hands; Guangdong 5 chi, 5 hands) sit beside its beam tax. The same rules of 1741 say boat dues are for offshore fishing or cargo boats.
- **0405 / 0415**: the lower Tone's 1,400 ryo lease of 1712-15 is a license figure not in either, to my reading.
- **0001**: S1's median of 52 houses for inland villages (547 entries, OCR) is an independent check on a farming village's size.
- **0411** (great nets): the unpunished deaths of file 4, if its page wants them.
- For feature #44: a tenth on strangers' nets (Choshu, 1640s; 2 in 10 on 旅網 in another province by NDL 1914759, extract only); one fifth license at Akashi, 1768.

## Owed archive searches (not run: memory)
```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=510b-1 Q="How many households, people and boats did a coastal fishing village have, and what share of a province's households fished?" Q_JA="漁村の家数・人数・漁船数、浦方の数、半農半漁の村、漁家の割合" Q_ZH="漁村 戶數 口數 漁船數 沿海 漁戶 佔比" TERMS="漁村|戸数;漁船|艘|家数;浦方|家数;加子浦;半農半漁;漁戶|戶;fishing village|households;fishermen|boats"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=510b-2 Q="Who held the right to fish a shore, bay, river or lake, and what did leave or a license cost?" Q_JA="磯は地付、沖は入会、漁場の占有、入漁の料金、請浦、網代運上、漁業鑑札" Q_ZH="漁戶 河泊所 漁課 湖池 承佃 漁船執照 水面權" TERMS="磯|入会;漁場|運上;入漁;網代|運上;御菜浦;鮭川|運上;河泊所;漁戶|漁課;漁船|執照;fishing rights;fishery|license"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=510b-3 Q="Was overfishing known before modern times and what closed seasons, gear bans or boat limits were set?" Q_JA="乱獲、禁漁期、新規漁具の禁止、小魚、種川、口明け、殺生禁断" Q_ZH="禁漁 數罟 細網 魚苗 產卵 放生池 禁捕" TERMS="禁漁;種川;鮭|減;小晒網;口明;殺生|禁断;数罟;禁捕;放生池;fine nets;closed season;overfishing"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=510b-4 Q="How did villages fight over fishing grounds, how were the suits ruled and what did they cost?" Q_JA="漁場争論、裁許、海境、訴訟入用、出府費用、網を切る、喧嘩" Q_ZH="漁場 爭訟 湖案 械鬥 判決 訟費" TERMS="漁場|争論;漁場|裁許;海境|裁許;訴訟|入用|漁;湖|械鬥;漁戶|爭;fishing ground|dispute;fishermen|lawsuit"
```

## Ledger
The pages quoted are recorded `pending` (18), those that did not bear `nothing-found` (7), those refused `unreadable` (3).

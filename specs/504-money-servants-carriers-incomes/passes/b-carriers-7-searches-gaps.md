# 504-b file 7 - the grid, the searches, what was not read, leads

## Grid: what was found (X price and wage beside it; x a price, thin or a neighbor; - nothing)
| | Before 1600 | 1600s | 1700s | 1800-1868 | China Ming | Qing to 1850 | 1850-1911 |
|---|---|---|---|---|---|---|---|
| Porter in town, day | - | X ceiling 1659 | x Nagoya 1739 | X ceiling 1843 | - | - | X |
| Porter in town, job | - | X Niigata 1699 | - | X Edo 1842, Hyogo 1863 | - | - | X |
| Porter on the road, private | x lump sums | - | - | X through-hire | - | x 1694 | X |
| Porter's year; days worked | - | - | - | record 0366 only | x Henan month | x state bearers | x month |
| Common kago or chair, fare | - | x fiction | X 1739 | X | X c. 1600 | x 1694, 1802 | X |
| Rich house's litter-men, pay | - | - | - | X | - | X state bearers | x |
| Bearers' share | - | - | X litter rent 1726-44 | X mansion men | x sublet | - | x Hankou |
| Litter, to buy | X 1600 | - | x 1730, 1789 | X 1809, 1838 | - | - | x Canton 1867 |
| Letter, far, ordinary | - | - | X | X | - | - | X |
| Letter, far, express | - | - | X | X | - | - | x Hankou |
| Letter in a city or next town | - | - | - | X (paid sums) | - | - | X |
| River or sea ferry, a person | X | X | X | X | x 1570 | X 1669, 1821 | X |
| Boat with boatman | - | X | X | X | - | x 1694 | X |
| Ferryman's or boatman's pay | - | x rice | x rice | X month 1863-65, rice 1840 | X 1597 | X state ferrymen | x 1867 |

## The archive searches
All were run under the shared lock, one at a time, with LIMIT=500 RECORD_LIMIT=200.
- **KEY=504b-2** (palanquins; terms 駕籠賃; 駕籠舁; 辻駕籠; 四つ手駕籠; 宿駕籠; 駕籠|代金; 陸尺|給金; 六尺|給金; 駕籠かき|賃; 轎錢; 轎夫|工; 轎價; palanquin|fare; sedan chair|hire): finished, 108 of 108 sources in one batch. Opened from it: Chow 2010 (Ming wages), Timkovski vol. 2, the Oishi paper on the 1842 list, the LSE paper. Seen in the printed passages only: a village's share of 陸尺給金, 1829 (16 ryo over nine villages, 53/539d0fda2d5b), Peng and Suining post stations' chair-bearers (cd/cdb8124bbb9c: 泗亭驛 12 men 172.8 taels, so 14.4 a man). A second call under the key was not made.
- **KEY=504b-3** (couriers): **not finished, no result.** It had the lock for 35 minutes and had printed nothing when memguard killed an l7r-embed process of this worktree at 11:50 (memory cap); I then stopped it and did not start it again. **KEY=504b-4** (ferries) and **KEY=504b-1** (porters): **never started**, for the same reason. Their terms, ready to use when memory allows, are in /tmp/l7r-pass/504-b/rs/run1.sh. Until they run, a source found by meaning only may be missing for couriers, ferries and porters.

- **In place of those three, a plain text scan** of every text.txt and .pdf.txt in the source archive (/diagram/.tooling/source-archive), first 12 hits a source with a sum of money within 150 characters. Couriers: 飛脚賃, 飛脚屋, 町飛脚, 仕立飛脚, 飛脚代, 民信局, 信資, 酒力, courier. Ferries: 渡船賃, 渡し賃, 川越賃, 川越人足, 蓮台, 船頭給, 水主給, 渡守給, 渡夫, 渡錢, 船錢, 三十石船, 猪牙, ferry, boatmen. Porters: 相対賃, 雲助, 仲仕, 持夫, 夫賃, 車力, 小揚, 軽子, 挑夫, 腳夫, 腳價, 腳錢, 槓夫, porter. It printed 65 passages from 33 texts; all were read. New from it: Makishima 2016 and Momoma village (file 3 S11, S12), Matsuura's Xixing ferry (file 6 S7b). The rest repeat what the record has or give no carrier's price. It finds words, not meanings, so a source that uses other words is missed.

## Pages outside the archive
- About 60 NDL items were read in their machine text or on the image through the library's own full-text search, with the words 駕籠賃, 四ツ手, 駕籠 損料, 陸尺, 六尺, 飛脚賃, 仕立飛脚, 幸便, 日雇賃銭, 使日雇, 車力賃, 小揚, 仲仕, 仲士, 川越賃, 台札, 渡守給, 水主給, 船賃, 夫賃, 轎夫, 轎賃, 挑夫賃, 信資, 渡錢 and others; about 15 archive.org English books; zh.wikisource search (轎錢, 轎價, 轎夫 工食, 信資, 信力, 渡夫 工食, 渡錢, 船錢); some 12 papers in PDF.
- **Pages that did not bear**: Doolittle, Dyer Ball, Walks in the City of Canton (no prices); jour-21.1.A03; the Shanghai Jiaotong PDF (scan, no text); Osaka city history vol. 4 (no porter price in the passages opened).
- **Could not be read**: Zhou Lin's article on Chongqing porters (kfda.qfnu.edu.cn, 403); an article at crlhd.xmu.edu.cn; core.ac.uk 511316637; Kansai University KU-1100 (150 bytes returned); Kyoto University JOR_74_3_389 and shirin_063 (a web page came instead of the PDF); eprints.soas.ac.uk (did not resolve).
- **Morisada in the print edition the record cites (NDL 991467), koma 74, 317, 326**, which the notes of 0275 name as "horse and palanquin fares; the Osaka porters of the 追補": the text download is refused (403) and the page image gave 404, so I did not read them. I read the same work's manuscript volumes (NDL 2592390-2592425) instead; the litter passages are there (2592419 koma 19, 21; 2592408 koma 13), **the Osaka porters' passage was not found in them.**

## Flags on my own figures
- 1739 account: the year is inferred (file 1 S6). 1812-17 contract: the plain man's last digit is unclear (file 1 S12). 1863 Yoroi account: the machine text prints Bunka 3 (file 4 S24).
- Courier fares of 1746 and 1753: the book's two printings differ; I follow the fuller one (file 3).
- Every "distance mine" and every (arithmetic) is mine and not in a source.
- The 1842-43 Edo prices are ordered-down ones; the 5th-month column of 1842 was itself already a cut.

## Against pages the record already holds
- **0278** says no rate was found for a load by cart near a road: Edo cartage of 1842 is a cut without a load (1,000 mon to 916), so it does not answer it; one paid haul does, 100 mon for 4 bales of rice in Edo (file 1 S15).
- **0260** has the official station fares only; the private side is now file 1 S6, S8, S11-S13. Nothing I read contradicts it.
- **0361** (menservants) has no Edo litter-man (陸尺) in the text I searched; file 2 S13-S16 gives him, at 7.5 to 13 ryo, above the ranks around him in the same 1843 list (足軽 3 ryo 2 bu 2 shu, 中間 about 3).

## Leads not followed
- Morisada, printed edition, koma 317 and 326 (above): the Osaka 仲仕.
- Shoho jiroku (NDL 2571308-2571360, 53 volumes): scanned by pattern for a carrier's word near a sum, 20 passages, all read; its petitions on small trades deserve a full reading. Volume NDL 2571321 koma 43 has the town's contract porters at 2 of silver a man (OCR unit unsure, sheep year, perhaps 1715).
- A 四ツ手 kago maker's price may stand in the other headmen's lists (NDL 2587573 and the volumes beside it).
- The merchants' route books themselves, 示我周行 (1694), 士商類要 (1626) and 一統路程圖記 (1570), for Ming and early Qing chair, porter and boat fares; I have them only through the LSE paper.
- The Ba county archive's porters' guild cases (腳力, 1800s), for the guild's cut.
- Shimada city history and the Oi crossing museum for a crosser's yearly income.
- NDL 2548721 koma 49: running costs of a 1,200-koku ship with its captain's and sailors' pay (1850s).
- Fuzhou chair fares in Shenbao, 1883-1911, and the Nanchang chair shops, 12 April 1882.

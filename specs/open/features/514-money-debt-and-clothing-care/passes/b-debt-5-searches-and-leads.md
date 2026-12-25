# 514-b file 5 - searches and leads (diagram#50 Q2 and Q3)

## Archive searches owed (none was run: the hold)
All as `make research-search LIMIT=500 RECORD_LIMIT=200 ...`
1. KEY=514-b2 Q="how a creditor collected a debt: pledge, guarantor, seizure of goods, installments, dunning, service for debt" Q_JA="借金 催促 身代限 切金 相対済し 質地 流地 請人 質物奉公 居催促" Q_ZH="索债 追债 违约不还 准折 典妻 中人 保人 坐索 营债" TERMS="身代限|切金;相対済|相對濟;質物奉公|質奉公;居催促|催促;準折|准折;典妻|質妻;坐索|索逋;負欠私債|私債"
2. KEY=514-b3 Q="bankruptcy, share paid to creditors, debt cancellation edicts, rice brokers, Hong merchants' debts" Q_JA="分散 割賦 棄捐令 札差 徳政 分一 町人考見録 大名貸" Q_ZH="倒帳 倒賬 折還 攤還 行欠 商欠 除放 私債" TERMS="分散|割賦;棄捐|札差;徳政|德政;大名貸|考見録;倒帳|倒賬;商欠|行欠;除放|蠲免"

## Tried
- NDL Lab book search, first pages: 町人考見録, 切金, 身代限り, 分散, 全国民事慣例類集, 札差, 棄捐令, 質流地, 相対済し, 質物奉公, 年季奉公人請狀, 貧乏旗, 蔵宿師, 居催促, 借金乞, 二百五十年賦, the 1719 order's phrases. Phrases of two words return nothing.
- Chinese Wikisource through its search, slowly: 私債 with 除放 and 免, 倒賬 with 攤還 and 三成, 倒閉 with 折還, 典妻, 索債 with 自縊, 坐索, 典身, 倒騙, 賣妻 with 償債, 索逋, 除夕 with 債主.
- Web: bunsan dividends; Koken roku; Hong debts (twice); Baxian debt suits; pawned service; dunning samurai; Doolittle and Smith; pawned wives; Chinese bankruptcy (twice). The posting of a samurai's gate: nothing found.

## Read, did not bear
Kobe J87 (settlement of trade); Sikora's lecture on Koken roku (no sums); Uchida on the Canton guild and a paper on Ningbo merchants (fetched, not searched to the end); Kotobank pages reached by a wrong number (three, other words).

## Could not be read
Dykstra on Chongqing insolvency (record page only); Lowenstein's dissertation (a page, not the PDF); Wee Meng Seng (a bot check); Leiden chapters on the Canton debts (2963191, 2963196, 2963197); hkintexts (a browser check); Kyushu 27_p049 and 2702_p077 (empty). A person's browser may get them.

## Ranked sources
Registered already, by a grep of `research/sources` for the address: 786945 (40800-zenkoku-minji-kanrei-ruishu), Doolittle 2 (38780-doolittle-1865-social-life-2). Not found by address: Kasuya, Zhang, Smith, Huang's article 151, and pids 1061123, 949623, 1182003, 897691, 897692, 1259420, 800619, 1262064, 1441795; the rest unchecked.
PDFs, NDL texts, archive.org texts and Wikisource were fetched with curl, not `make source-pages` (it reads no PDF; Wikisource refused it), so the ledger knows them only through the attempts hook.
**Q2**: 1. Kasuya 2008 (installments, counts of suits, order dates, Osaka against Edo). 2. *Koji ruien* 897691, koma 44-50, 62 (orders). 3. *Koji ruien* 897692, koma 5-14 (pledged land). 4. *Da Qing luli* 14 (likely cited already by 507). 5. Noson shakaishi ronko 1259420, koma 133-135 (two contracts). 6. Huang ch. 6 (507 uses it: S12). 7. *Dai Nihon kaheishi* 800619, koma 74, 78-79. 8. Hu Shi. 9. Smith 1899. 10. Shen bao 1887/04/11.
**Q3**: 1. Koda 1061123, koma 41-51. 2. Koken roku 949623, koma 89-108. 3. Nakada 1182003, koma 57-64. 4. Minji kanrei ruishu 786945, koma 252-261. 5. Shen bao 1884/05/18. 6. Morse 2-4. 7. Zhang (JGH). 8. Ishinshi 1262064 (Satsuma). 9. Koji ruien 897692, koma 50-58. 10. Jianyan yaolu 165.

## Traps
- **Pawned service**: the editor says the debt vanished at the end of the term; both contracts say the principal is repaid. The 1810 paper's first page (koma 133) is OCR.
- 1 *bu* (歩) of a *bunsan* is a tenth here, as 四歩 with 半 and 11 kanme against 2.5 show; but one line has 一ぶ in kana, and Saikaku's 四分五厘 "each on top" was not turned into a sum.
- Koken roku dates are "years ago" counted from a text of the 1720s: all mine to within ten years. It is a book of warnings and no sample.
- "One house in ten years" is what elders said about 1877-80 and is a division, not every bad debt.
- 1719: refusal, not cancellation. Kasuya's list has nine Edo dates and the encyclopedia eight; name both.
- The 1721 order is dated Kyoho 6/12, so January 1722 by the Western calendar: the "1722 order" is this one. That it was dropped in 1723 I take from the heading of the new rule, whose enclosure I did not read. The riots in Dewa and Echigo were not met.
- 1789: four or five years are counted differently (loans "of six years ago and more", to Tenmei 4 = 1784).
- Medieval lines are poor OCR; who paid the tenth of 1454 is not said in the line itself.
- The legal rate after 1842: 507's S85 has 12%, the 1941 handbook 10%; and 20% as the cap before 1736 (same koma 168).
- Smith prints "looking for his creditor" where the sense wants "debtor".
- Shen bao is a transcription without page images seen; the 50-80% is an official arguing against such cuts.
- Morse is OCR throughout, and "before 1760" (vol. 2, 1780 terms) may be misread.

## Best leads not followed
- *Shoji kanrei ruishu* (commercial customs, 1883): Osaka's own word on divisions; Osaka city histories for real dividends.
- 札差 manuscripts 2548653-4 and 札差条目 2548780-1: the brokers' own papers of 1789 and 1843.
- 御仕置例類集 1466438, koma 148-149: punished cases of sit-in and "improper" dunning (Nagasaki, 1797).
- *Seji kenbunroku* and *Seken munezanyo* in full, for townsmen's collecting.
- Sommer, *Polyandry and Wife-Selling*, chapter on prices; Ch'en Kuo-tung, *Insolvency of the Chinese Hong Merchants*; Cambridge University Library's Jardine papers (a dividend of 4 June 1843 on Hengtai, Kingqua, Mowqua).
- The Qing household law on dian (conditional sale) in *Da Qing luli* 9.

## For the pass on Q1 and Q4
- Kasuya p. 14 or so: Konoike's assets, 1670: 59% to merchants, 19% to lords; 1706: 9% and 66%; and its net worth hardly grew in the 1800s.
- Koda koma 39-48: brokers' rate 18% (1778), 12% new and 6% old (1789), 10% offered (1842); 7% over 25 years at the loan office, the rest then cancelled.
- Koken roku: Kyoto houses' loans lord by lord (file 3).
- Zhang: Hong merchants paid 18-20% a year; Morse 3: near 40% in need.
- Shen bao 1887/04/11: a depositor's 1% a month, cut in the 6th month; 1883/01/26: 1.5% a month.

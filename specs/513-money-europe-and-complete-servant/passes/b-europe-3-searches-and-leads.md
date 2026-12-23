# 513-b 3. Searches and leads

## Archive searches owed (on hold in this pass)

- `make research-search LIMIT=500 RECORD_LIMIT=200 KEY=513-b1 Q="What did the gold florin pass for in soldi, and what did a laborer earn a day, in Florence, Lucca and Marseille in the 1300s?" Q_JA="14世紀のフィレンツェ・ルッカ・マルセイユでフィオリーノ金貨は何ソルドで、日雇いの日当はいくらか" Q_ZH="十四世纪佛罗伦萨、卢卡、马赛的弗罗林金币值多少索尔多，小工日工资多少" TERMS="florin|soldi;florin|sous;Marseille|wage;Lucca|florin;フィレンツェ|賃金;佛罗伦萨|工资"`
- `make research-search LIMIT=500 RECORD_LIMIT=200 KEY=513-b2 Q="What did a year's basket and a laborer's day cost in silver in European cities about 1500, 1650, 1750 and 1820?" Q_JA="1500・1650・1750・1820年頃のヨーロッパ諸都市で生活費バスケットと日雇い賃金は銀何グラムか" Q_ZH="1500、1650、1750、1820年前后欧洲各城市的生活篮子与小工日工资值多少克白银" TERMS="Allen|basket;welfare|ratio;Amsterdam|wage;silver|laborer;実質賃金|ヨーロッパ;实际工资|欧洲"`

## Searches run

A grep of research/sources and research/questions for nuffield, gpih, iisg, Goldthwaite, Malanima, Smail: only Asian files and Clark's England; no European city series. Records 0249, 0288, 0297, 0298 read. Web searches (English, French, Italian): Allen's data files; Legal Plunder with florin, wage; Goldthwaite's appendix; Marseille day wages; Provencal sol coronat silver; Lucca wages, Lucca coin silver; Michaud, Earning Dignity; Lopez Losa and Piquero; Ridolfi; Rota and Weisdorf; Malanima on Naples; IISH; the florin's weight. MEMDB queried by place (Lucca, Marseilles, Provence, Aix, Florence, Avignon, Pisa) and by currency (Lucca soldo; Provence's coronat, reforciat, gros, parva moneta).

## Read, did not bear or not used

- Italy_Florence_14thc.xls, `wages`: its "Silver grams" (0.26-0.77 g a day for craftsmen) cannot be right beside its own 0.48-0.78 g a soldo and 5-18 soldi a day. **Do not use that column.** Its soldi are usable.
- The Medieval Review on Legal Plunder: no coin or wage figure. Smail 1996 (Common Violence): fines, one house price.
- Munro 2004 (MunroDat2004.pdf): England and the southern Low Countries. Harsch 2019: wool workers by the year; used for the florin only.
- LASI dossier: one search extract called it Lucca's cathedral; the document is Florence's Santa Maria del Fiore.
- Ridolfi WP, Rota and Weisdorf: charts, no table for the cities asked.

## Could not be read

- Smail, Legal Plunder (2016): no open copy. Its notes on money and wages remain unread; so do his Accommodating Plague (paywall; n. 37 sends to Rolland) and his Lucca/Marseille articles on DASH (405 or empty).
- Braid, Holy Spirit Hospital of Marseille, 14th century (open access at Firenze UP, 979-12-215-0347-0_8, and HAL hal-04573252): both hosts answered with a bot check. Abstract, TEXT (ideas.repec.org): "Only construction workers started to receive meals in addition to wages in the 1360s."
- OpenEdition (pup/18117 Arles; efr/34585 Marseille 1348-85; pup/6724): bot check. Fitzwilliam's florin record: certificate error (EXTRACT: CM.151-2000, 3.46 g). CEPR DP14295, Ridolfi's thesis, ADDI data file, Smail's bibliography page: refused or not found. Numista: 403.
- Allen 2001, Table 2 (laborers): the PDF's text layer has no figures; the spreadsheet was read instead.

## Leads not followed, best first

1. **Braid's chapter, opened by hand in a browser**: hospital accounts, day wages at Marseille through the 1300s. It would fill Marseille's row.
2. **Rolland, Monnaies des comtes de Provence (1956)**: silver in the sou coronat, gros and denier.
3. Michaud, Earning Dignity (Brepols 2016), and her chapter on Marseille farm contracts 1349-1400, which has a chart of decennial nominal wages.
4. Lucca: Blomquist's and Baldassarri's work on Lucca's coin (Baldassarri, Le monete di Lucca); Meek, Lucca 1369-1400, for wages.
5. Goldthwaite 1980, pp. 429-38, on the page: the files here are transcriptions of his appendices, by two hands that agree where compared.
6. MEMDB's Florence list past 600 rows, for 1390-1500.
7. Lopez Losa and Piquero's data file for Madrid about 1650, where Allen has no laborer.
8. Sandgruber or Pribram for a Vienna basket about 1820; Hauser for Paris 1787-1839.
9. Craftsmen: Allen's craftweb.xls (media/2136) has the same cities; only laborers were taken here.
10. Hanauer 1878 for Strasbourg's own money.

Ledger: spreadsheets and papers used are recorded "pending" (to be turned to cited by the session); blocked pages "unreadable". Working copies: x/ and xl/ in this directory; scripts lab.py, raw.py, coin.py, sp.py, sp2.py.

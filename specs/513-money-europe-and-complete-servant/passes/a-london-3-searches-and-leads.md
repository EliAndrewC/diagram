# 513-a Searches and leads

## Owed archive searches (meaning search was on hold)

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=513-a-q1 Q="cost of a laborer's year of goods, day wages, coins and cottage rent in London and southern England 1815-1835" Q_JA="一八二〇年代ロンドンの労働者の生計費と日当、貨幣、家賃" Q_ZH="1820年代伦敦劳工的生活费、日工资、货币与房租" TERMS="London|wage;basket|respectability;subsistence|oats;shilling|silver;sovereign|gold;cottage|rent;bricklayer|laborer"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=513-a-q2 Q="comparing European and Asian consumption baskets, and linking historical price indexes into a modern consumer price index" Q_JA="欧州とアジアの消費バスケットの比較と物価指数の接続" Q_ZH="欧洲与亚洲消费篮子的比较及价格指数的链接" TERMS="basket|calorie;bread|rice;index|splice;index|chain;CPI|1913;RPI|1947;welfare|ratio"
```

`make archive-find` was run only for KEY=allen-2009 (nothing held). Record entries 0249, 0252-0254, 0286, 0288, 0297 and 0298 were read; 0291, 0299 and 0300 were not opened.

## Pages read that carry the findings (left "pending" on the ledger for the session to cite)

- Allen's data page: https://www.nuffield.ox.ac.uk/people/sites/allen-research-pages/ (London file is /media/2139/london.xls; laborers' file /media/2138/labourersxls.xls; craftsmen /media/2136/craftweb.xls; other cities listed there)
- Allen 2001: https://www.nuffield.ox.ac.uk/media/2150/allen-greatdiv.pdf (scan with a text layer; the figures of its Tables 2, 4, 5, 6 and 7 are missing from the text layer and were not read)
- Allen et al. 2011, published version: https://www.nuffield.ox.ac.uk/media/2157/allen-wagesprices.pdf (its Table 5 prints an oil row, 5.2 kg and 3 kg, that the 2009 working paper leaves out)
- Allen 2013: https://www.nuff.ox.ac.uk/Economics/History/Paper115/allen115.pdf
- Allen 2004 (Lockyer): https://www.nuffield.ox.ac.uk/media/2164/allen-lockyer.pdf
- Allen 2017, reply to Stephenson: https://nyuad.nyu.edu/content/dam/nyuad/academics/divisions/social-science/working-papers/2017/0006.pdf
- Bassino and Ma 2005 (address in file 2)
- Clark's file: https://gpih.ucdavis.edu/files/England_1209-1914_(Clark).xls ; silver file: https://gpih.ucdavis.edu/files/Silver_value_of_1273-1977.xls
- Clark, farm wages: http://faculty.econ.ucdavis.edu/faculty/gclark/papers/farm_wages_&_living_standards.pdf
- Clark 2002, "Shelter from the Storm" draft: http://faculty.econ.ucdavis.edu/faculty/gclark/papers/housecost.pdf (indexes and ratios; no table of rents in pounds)
- Bowley 1900: https://archive.org/details/wagesinunitedkin00bowl (pages n45, n52, n95, n96 and the folding table n166 read as images)
- ONS paper: https://web.archive.org/web/2016id_/http://www.ons.gov.uk/ons/rel/elmr/economic-trends--discontinued-/no--604--march-2004/consumer-price-inflation-since-1750.pdf
- Bank of England 1994: https://www.bankofengland.co.uk/-/media/boe/files/quarterly-bulletin/1994/inflation-over-300-years.pdf
- Hansard 1851: https://api.parliament.uk/historic-hansard/commons/1851/apr/08/lodging-houses
- The Act, the Gazette, Jevons, Eversholt, Officer and the Bank's calculator: addresses in files 1 and 2 (Jevons is https://www.econlib.org/library/YPDBooks/Jevons/jvnMME10.html)

Files saved: /tmp/l7r-pass/513-a/raw/ (spreadsheets, PDFs and their text, page images). Spreadsheets and most PDFs were fetched with curl, since `make source-pages` could not read a PDF text layer here.

## Cautions for whoever records this

- london.xls heads its wheat, barley and oats "Shillings & Pence/Bushel", but the values are a QUARTER's (8 bushels): wheat 68s. 6d. in 1825 against Clark's 8.5s. a bushel.
- Its fixed 36d. and 60d. are a conventional rate repeated for years, not yearly observations.
- Its sugar column is priced but not in the index.
- The Bowley machine text turns "s." into "5" ("95." is 9s.); use the images.
- The gold sovereign's weight was not read in a primary document of 1816-17; the Act refers to the Mint indenture, which was not found. The Bill text at china.gold.org is a Bill with blanks, not the Act.

## Read, did not bear

- Allen, "Pessimism Preserved" (national indexes and shares; rent share debate only).
- Clark 2005, "Condition of the Working Class" draft (rent 8 percent of workers' spending; no 1820s London figure).
- 1834 Poor Law Report, chapters 3, 5, 6, 15 at econlib (parish payment of rents, mostly Wales and Sussex totals; no cottage rent of a southern county).
- Worcester thesis, chapter 3 (poor relief; no rents).
- iamkate.com inflation page (secondary use of the ONS paper).

## Could not be read

- Hasbach, English Agricultural Labourer (McMaster PDF): download failed.
- BLS Monthly Labor Review 2014: access denied.
- Hoffman, Jacks, Levin and Lindert 2002 (eScholarship): a web page came back, not the PDF.
- Allen 2009 book, Allen 2015 article, Humphries and Weisdorf, Feinstein 1998, Schwarz 1985: not openly found; Schwarz's and Feinstein's figures reached here only through Allen's file. Humphries 2013 (Discussion Paper 91) was saved but not read.

## Web searches run

Allen London data file; O'Donoghue 2004 (three wordings); Allen 2015; Bowley county wages; Clark 2002; Coinage Act 1816 (two wordings); sovereign and shilling weights; Officer and splicing; London room rents 1820s; basket critique (two wordings); cottage rents 1834 and 1824; Hoffman 2002.

## Best leads not followed

1. The Rural Queries (Parliamentary Papers 1834, vol. 30 and on) should ask each parish the annual rent of cottages: the source for Surrey, Sussex, Kent and Hertfordshire cottage rents about 1832.
2. The Select Committee on Labourers' Wages, 1824 (HathiTrust record 008597317), for the printed text of the Woburn evidence and other counties' rents.
3. Eichholtz, Korevaar and Lindenthal, seven cities' rents since 1500 (Cambridge land economy working paper 2019-01): London rent levels.
4. Statistical Society of London's survey of Westminster, 1840: weekly room rents, nearest to the 1820s.
5. The Royal Mint indenture of February 1817 and the sovereign proclamation of 1817 (London Gazette) for the sovereign's weight in a primary text.
6. Allen 2009, The British Industrial Revolution in Global Perspective: may print the subsistence cost for London through the 1800s (not seen).
7. Horrell, household consumption patterns and the CPI, England 1260-1869 (LSE blog 9 February 2024): a chained index with changing budgets, perhaps a direct answer to the splicing question before 1870.

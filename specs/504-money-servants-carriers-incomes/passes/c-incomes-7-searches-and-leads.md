# 7. Searches run, pages that did not bear, leads not followed (all four questions)

## The archive searches

- **The four meaning searches are owed.** KEYs 504c-1 (peddlers, shopkeepers), 504c-2 (fishermen, sailors), 504c-3 (miners, woodcutters, charcoal burners) and 504c-4 (women's work) were to be run for me; the log says they were stopped at 12:40 for memory, "all eight owed". No batch of any of them was read. I started none myself.
- **In their place, a plain text scan**: one process over all 3,878 archived text files, for the words of each trade within 60 characters of a word of pay or income and a number, in Japanese, Chinese and English. Outputs /tmp/l7r-pass/504-c/scan/q1.txt to q4.txt. I read q1 and q3 whole, q2 and q4 after filtering. A second scan looked for shop profits, tag fees, sewing, washing and weaving pay: one hit, not bearing.
- **What such a scan misses**: a source that gives the figure in other words, tables whose cells are far from their heading, and page images with no text. A source already in the archive may therefore still answer a SILENT here, above all for the small shopkeeper and the piece rates.

## The web

71 different queries in Japanese, Chinese and English, on all four questions. About 100 papers and pages were fetched, some empty; most were searched for wage and income words and read only where those stood, not read through. The ones that bore are in the S lines. PDFs were fetched with curl, since `make source-pages` does not read them; the hook logged them. Outcomes are recorded with `make source-outcome` for the pages below; the cited ones are left to the session.

## Read and not bearing

- City archives' guides to the Tokyo shishiko, 0601ooedo 03, 04, 05, 11, 12 (www.soumu.metro.tokyo.lg.jp): peddlers and waste-paper buyers described, no taking.
- Rekihaku 95, papers 04 and 08 on Kiryu; Shitennoji 57-03 on Kiryu: contract weaving described, no rate.
- Kyoto University economics 55-3, 57-4, 74-2 on Kiryu and Ashikaga: modern period or no rate.
- Murakushi, Hosei 49-4, on miners' brotherhoods; IDE papers unu23 and unu24 on mine labor: no premodern wage.
- Nakano Yoshifumi on Iwami's population (Shimane 0404report1_1): no wage.
- Shirakawabe on Settsu farms (Toyogaku 57, 60); Tokyo University kenkyushitsu kiyo 3 and 5; Yokoyama's guild documents; Seijo on paper money; serai.jp; toyokeizai.net 811137 (paywalled after the opening).
- Eyferth, IRSH 2012, on homespun: 1940s on. Chinese family history chapter (m.mokecn.com 14598): the days a woman's textile work would feed, already in Li Bozhong; no other sum.
- NDL 2548721 koma 49 and 50: not ship costs (see file 3).

## Could not be read

- Chang Jianhua on the Qing tofu trade (m.thepaper.cn 28193412): 403.
- Wang Yuesheng on Yangzhou market towns from the criminal cases (qsyj.ruc.edu.cn 2011-2): abstract page empty.
- Nakayama on tatara ironworks (Hiroshima 34328, 42560); a Kyushu catalog paper on whaling (150304_p060); a Qufu paper; Academia Sinica bihp 72.1; Kobe kn-4; Hitotsubashi D07-231: empty or not a PDF.
- core.ac.uk copies: 403.

## Leads not followed

1. **Shi 1987, p. 79**, behind Yu and van Nederveen Meerkerk's Table 1: its first row does not subtract rightly.
2. **沈氏農書** in full: what the 90 taels of cost for two weavers held.
3. **Yamada's** book on the Hoshino house, behind Matsuura: the accounts of contract reeling themselves.
4. **Ogi Shin'ichiro** (荻慎一郎) on Edo miners, for Ani, Innai, Ashio and Iwami wages; 相川町史資料集 10 for the convict drainers' allowance.
5. **守貞謾稿**, the volumes on peddlers and shops, and **文政年間漫録** in 未刊随筆百種, for the peddler in the first text; **柳庵雑筆** at NDL. I found no open full text by search.
6. **東京市史稿産業篇** for 1648-1659: the orders on the tags, for their fee.
7. **滇南礦廠圖略** and Wang Song's 礦廠采煉篇 for the monthly hands (月活) of the Yunnan mines, who had a wage where the brothers had a share.
8. Tanimoto (archive 4288c884928c, marked not to be quoted) on household by-work in Choshu and Kawachi, and the 防長風土注進案, for women's earnings by village.
9. Hiroshima 25301 and 25464 (house ledgers), offered by a search for small traders' books and not opened.
10. 開港期 shop and peddler accounts in the town histories on adeac.jp, which gave the 1842 Nagata table.

## What looks wrong or can be filled in the record

- **0357** says there is no dated wage for a ship's hand. Two sources already in the archive have them: 9ecf4b5633e3 (about 1835) and 6d315f58f23d (1852, 1855-63); see file 3.
- **0279** says no count of burner-days was found. The Chikusa book has one, for ironworks charcoal: about 15 man-days to a kiln of 1,000 kan (S3 of file 5).
- **The queue's lead NDL 2548721 koma 49** does not hold a 1,200-koku ship's costs.
- The Sado report prints wrong western years for at least two entries (明暦元年 as 1665; one Kyoho 13 entry): cite by era year.

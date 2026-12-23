# Archive searches owed, pages without use, leads not followed

## How this pass was made
Web only, plus `grep` over `research/questions/` and `research/sources/`; no archive search, by order. About 95 addresses were tried and some 75 opened, most of them searched for sums rather than read through. `make source-pages` refuses every PDF ("no text layer can be read here"), so PDFs were fetched with `curl` and read with `pdftotext`; their outcomes were put on the ledger with `make source-outcome`, the used ones as `pending` for the session to cite. Japanese history written for print in vertical columns comes out of `pdftotext` with lines interleaved: every Japanese quotation from S5, S10, S14, S15 and S20 should be checked on the page image before it is cited. S14's tables were checked on the image.

## Archive searches owed (run with `make research-search` when memory allows)
- KEY=506b-1 Q="What did a wedding cost each family: betrothal gifts, go-between, feast, procession, any fee to marry?" Q_JA="江戸時代の婚礼費用、結納金、仲人への礼、祝言の入用はいくらか" Q_ZH="明清婚礼费用、聘礼、媒人谢礼多少" TERMS="婚礼入用|祝言|結納;結納金|樽代|帯代;仲人|媒人|十分一;聘礼|聘金|財禮;yuino|wedding cost|betrothal"
- KEY=506b-2 Q="What did a bride bring, trousseau and dowry in money, and what share of a family's income was it?" Q_JA="持参金、土産金、敷銀、嫁入道具の額と家計に占める割合" Q_ZH="清代嫁妆数额、奁田、占家庭收入比例" TERMS="持参金|土産金|敷銀;嫁入道具|箪笥|長持;化粧田|持参田;嫁妝|奩田|妝奩;dowry|trousseau|jisankin"
- KEY=506b-3 Q="What did birth, naming, first shrine visit, coming of age and the sixtieth birthday cost a household?" Q_JA="出産、七夜、宮参り、髪置、袴着、元服、還暦の祝いの費用" Q_ZH="满月、洗三、冠礼、做寿的花费" TERMS="七夜|宮参り|産婆;袴着|髪置|帯解|七五三;元服|烏帽子親|前髪;還暦|年賀|六十賀;滿月|洗三|做壽;genpuku|midwife|birthday feast"
- KEY=506b-4 Q="What did a prayer, an amulet, an exorcism or a diviner's reading cost?" Q_JA="祈祷料、護摩料、御札、御守、初穂、狐憑き落とし、占いの見料、山伏への布施はいくらか" Q_ZH="祈禳、符箓、驱邪、算命、卜卦的价钱" TERMS="祈祷料|祈禱料|護摩料;初穂|御札|御守|御祓;修験|山伏|陰陽師;見料|売卜|易者|八卦;卦金|算命|符籙|打醮;kito|amulet|diviner|exorcism"

## Cells still empty after this pass
- Muromachi and Sengoku: all four questions. One search for prayers (山科家, 多聞院日記) gave only papers without sums.
- 1600s: a wedding total; every dowry but Saikaku's; every rite of a child; every household prayer.
- 1700s: a wedding of any class; a commoner's dowry.
- Classes: the poor commoner's wedding in money; a middling townsman; a domain samurai of modest rank; great houses.
- Ming China: all four questions, but a novel's word (below).

## Pages opened that did not bear
- Marriage: Yoda on the Ichikawa weddings (KJ00007208939, menus only); Takagi's papers on letters of divorce (senshu-u 6362, 6074, 4900) and meiji 863; Hachinohe weddings (hirosaki 1477); kanazawa-u 6703; tokushima-u 2001347; Osaka-Kyoto thrift orders (Shirin 86-3) and Edo's 1683 notice (ooedo10): no sums; Yoshidaya diary (ygu 3425): gifts of food only; youth-group studies (bukkyo DB52, shiga-u 9622); the Met Museum essay (daimyo only, seen in search results, not opened).
- Samurai budgets: Kyoto economics papers 129947, 128592, 128490, Shirin 44-6; tohoku-gakuin bk2011.
- Life rites: Shirin 103-2 (births in the Yamamoto diary 1676-1720: who helped, no money); waraku 315825 (births in the Ono diary, 1750s: none).
- Prayers: Rekihaku 247-2 (Nara diviners' texts), 174-12; kwansei 26962 (yearly fortunes, Matsumoto domain); omu 2984 and Hayashi Makoto in English (Nanzan 1368, 875): the Tsuchimikado license without its price; kogakkan 317 and 587, osaka-u 27208, mie-u 13375 on the Ise agents; bunkyo 293 (Mitsumine clubs: members' gifts of 500 mon or 2 shu in 1861 to a stone or hall, not a talisman's price).
- China: lishiyushehui 61 (modern dowries); ahnu (Song); sinica 14lai; Yuan and Ming codes in search results.

## Pages that could not be read
hermes-ir (Hitotsubashi 15845), kobe kn-3-1 and kn-4-7, nagoya honbun_9_8_1, kyushu-u 1573 and 1546823, toyama 04_1997, city.ise onshi.pdf, aichiu 11288 (Hada village's prayers against cholera, 1858: likely to hold sums), core 230535611 (diviners of Kai), sinoss 20130325, qsyj 2006-1 (Mao Liping, "清代的嫁妆": the most wanted Chinese paper), chicago 11952, escholarship qt66b8435f. Most answered with an error page to `curl`; a browser may open them.

## Leads not followed
- Morita Toyoko (森田登代子), 『近世商家の儀礼と贈答』 (2001): the Okada house of Kyoto, all the rites of a life with gifts and sums. In print only; the best single book for Q1 to Q3.
- Isoda Michifumi, 『武士の家計簿』 (2003): reviews opened in search results print no sum for the wedding or the boy's rites; the book must be seen.
- The Kajimaya "永代慶事録" (Edo-Tokyo Museum 98002624): coming-of-age and sixtieth-birthday costs, unprinted in S14.
- The diaries behind S1 (『東海市史』資料編 7), S8 (Kuwana and Kashiwazaki) and S12 (Sekiguchi, printed by Yokohama): each kept money day by day.
- Doolittle, vol. 1, chapters on marriage and children, read here only where a coin is named; a full reading may give gifts in kind.
- *Jin Ping Mei*, ch. 61 (Ming novel, set in the Song): 「每命卦金三錢」, a noted diviner's 0.3 tael a life-reading, https://zh.wikisource.org/wiki/金瓶梅_(崇禎本)/第61回 ; *Shuihu zhuan*, ch. 61: 「卦金白銀一兩」, 1 tael, a trick price. Seen in search results only; a novel's word, the only Ming figures met.
- Soldiers' wedding grants (紅白事銀): *Shenbao* 13 March 1881 has a garrison's yearly 1,000 taels for weddings and funerals together; the grant to one man was not found.
- Huizhou account books (Wang Zhenzhong), Guo Songyi, Wang Yuesheng: not online.
- Doors not tried: ADEAC's city histories one by one, Morisada manko's chapter on marriage, Narita-san's published papers, Ise's great kagura fees.

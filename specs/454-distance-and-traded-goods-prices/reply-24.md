# Draft: the reply on diagram#24 (454 T06)

DRAFT for the coordinating session: run it through `escalation-check` before it is posted; nothing below has been posted.
Everything under the line is the comment's body.

---

**Answer to #24 - what distance did to the price of traded goods (feature 454)**

The four questions are answered in fourteen new money questions in the record, in the issue's order: question 1, then 3, then 2 and 4.
Each part below gives the fragment file, the verdict for each figure (ATTESTED, ATTESTED ONLY FOR <the narrower case>, NOT ATTESTED or
SILENT, as `research/money-requests.md` defines them) and what is still open. A figure the record has only a neighbor for is SILENT, with
the neighbor named. Every price is given first in its source's units. Every conversion to grams of silver, every ratio, share or distance
the source does not state is this project's arithmetic: the silver in a coin is from 0287 and 0289, and a distance is a straight line
between the modern places unless the source gives one. The fragments say what the history was. What the gap is in Rokugan is for the money
skill and the GM.

Already in the record, and not repeated here: land and river freight (0280, which now points to 0355 and 0356), how far goods traveled
(0281), how tea traveled (0282), a famous good far from home (0283, which now points to 0339, 0340, 0344 and 0345), and charcoal far from
its kilns (0279).

No code decides a traded good's price, a freight or a ship: `make impl-check F=454` reports nothing missing, and each question's search
is in `specs/454-distance-and-traded-goods-prices/implementation-check.md`.

## Question 1 - the price where a good was made against the city that used it

**The canon beside it:** `setting/l7r.md`, Ministry of Revenue: *"the typical effective tariff is about 15% of declared sales value"*,
charged at the gate of the city where goods are sold. The ledger's charcoal rows price a far market as the kiln price plus freight, *"a
15% tariff per border and a merchant's margin"*. And the Sparrow: *"tea, which can always be sold to raise moneys needed to buy the food
which the Sparrow cannot grow themselves"*.

### Japan

Files:
- `research/questions/0339-what-did-raw-silk-and-iron-cost-where-they-were-made-against-the-city-that-used-them.html`
- `research/questions/0340-what-did-sugar-and-tea-cost-where-they-were-made-against-osaka-and-edo.html`
- `research/questions/0341-what-did-safflower-and-rice-cost-where-they-were-grown-against-kyoto-and-osaka.html`
- `research/questions/0342-what-did-imported-sugar-spices-and-medicines-cost-at-nagasaki-against-kyoto-and-osaka.html`
- `research/questions/0343-what-did-the-sugar-of-ryukyu-sanuki-and-awa-cost-to-bring-to-osaka.html`

| good and ends | verdict | ratio (city over producer) | silver by weight | distance and how it traveled |
|---|---|---|---|---|
| Raw silk, Maebashi (Joshu) against Kyoto (0339) | ATTESTED, 1830-1849 | 1.01-1.28, in ten of thirteen years 1.02-1.15 (arithmetic on two series in ryo a kan: 1830 5.986 against 5.256; 1836 6.028 against 5.844; 1849 7.333 against 6.889) | 1830: 133 g of silver a kg in Kyoto against 116 g; 1836: 133 against 129 | about 335 km; carried by contract couriers, paid by bills; the road and the carriage rate not given |
| Raw silk, the Fukushima (Shindatsu) district against Kyoto (0339) | ATTESTED, 1818-1849 | about 1.2-1.4 in every year but 1841 (0.98), from the source's own index (132 in 1818, 143 at most in 1826) | 1818: 163 g a kg in Kyoto against 123 g | about 520 km; as above |
| Raw silk, Shinshu against Kyoto (0339) | SILENT | - | - | - |
| Raw silk, the carriage to Kyoto (0339) | SILENT as a rate | only one courier branch's freight totals of 1839 | - | - |
| Iron, Izumo or the Chugoku tatara iron against Osaka (0339) | ATTESTED ONLY FOR Harima (the Chigusa works of Shiso district), an operator's undated model year no later than 1736-1741: the cost to make against the expected Osaka sale, not two prices paid | split bar 72.74 against 83.9 monme a 32-kan load, 1.15; long bar 60 against 68.4, 1.14; the carriage, about 7 monme a load, about a twelfth of the Osaka price | split bar 1.05 g a kg at the works against 1.21 g in Osaka at the coinage of 1736 (1.82 against 2.10 at that of 1714-1736); the coin is not stated | about 114 km; pack horse to Yamasaki, the rest of the road not given |
| Iron, Izumo and Iwami (0339) | SILENT as a pair | producer end only, the 1830s: about 37.7-40 monme a load of pig iron, no Osaka price, no load weight | - | - |
| Sugar, Satsuma's black sugar from Amami against Osaka (0340) | ATTESTED ONLY FOR the islanders' rice-exchange terms, 1830 | a koku of rice took 4.2-6.4 times the sugar it would at Osaka's rate (a prefectural booklet after a 1983 study); a 2018 paper says 6.2 where its own figures make about 9; a wiki summary says about a third of the Osaka worth, at second hand: all three given | Osaka's sugar about 1.9-2.6 g a kg in the 1830s; what the islander got about 0.2-0.3 g | about 905 km by sea; freight paid in sugar, 10-17.5 kin in 100 by island (1745) |
| Sugar, Ryukyu against Osaka (0343) | SILENT | no price at either end; the freight in kind to Kagoshima, 23.57 kin in 100 (1807) | - | by sea, through the Ryukyu-kan at Kagoshima and Satsuma's Osaka warehouse |
| Sugar, Sanuki white sugar against Osaka (0343) | SILENT | no sale in Osaka, no dated Sanuki price; freight about 2.2 then 2.6 in 100 of the price (about 1858, this project's reading), a domain levy of 2 in 100 | - | about 140 km across the Inland Sea |
| Sugar, Awa white sugar (0343) | SILENT | nothing found | - | - |
| Tea, Uji or Suruga against Edo or Osaka (0340) | SILENT | one end at a time: the shogunate's fixed payment to Uji's tea masters from 1642 (78, 52 and 26 monme a kin by grade), Edo's everyday leaf tea in 1842 (88-500 mon a kin), one Edo shop's handbill of 1852; different teas, so no ratio | not paired (Uji's 1642 payment about 104-312 g a kg; Edo's 1842 leaf tea about 1.1-6.3 g) | - |
| Neighbor: imported white sugar, Nagasaki against Kyoto (0342) | ATTESTED ONLY FOR one import in 1692, from a short general-reader article | 97 monme for 100 kin at Dejima against 140 at retail in Kyoto, 1.44; carriage 10.76 monme, about 8% of the Kyoto price | 4.9 g a kg at Dejima against 7.0 g in Kyoto | about 565-600 km, by ship to Osaka's wholesalers |
| Neighbor: safflower, Yamagata against Kyoto (0341) | ATTESTED ONLY FOR one shipper's cost (landed or purchase) against its Kyoto sale, 1737-1759, and another house's landed cost against its invoices, 1822 | 1.33, 1.20, 1.27, 1.04, 1.20 and 0.92 in six years; 0.99-1.24 on the lots of 1822; the wholesalers took 18% of the sale in 1738 and 1% in 1822 | about 40-62 g a kg in Kyoto (1737), 28-48 g (1822) | about 545 km, down the Mogami river, by sea to Tsuruga and on to Otsu; freight about 2% of the landed cost |
| Neighbor: rice, Fukui against Osaka (0341) | ATTESTED, 1780s-1830s | Osaka about 1.1-1.25 times Fukui | - | about 165 km |
| Spices, incense woods, medicinal roots in Japan (0342) | SILENT | one search each for pepper, cloves, aloeswood, sandalwood, rhubarb and licorice found no pair | - | - |

### China

Files:
- `research/questions/0344-what-did-tea-raw-silk-and-sugar-cost-in-china-where-they-were-made-against-the-city-that-bought-them.html`
- `research/questions/0345-what-did-sugar-cost-in-taiwan-and-chinas-cities-and-incense-woods-and-medicinal-roots-beside-it.html`

| good and ends | verdict | ratio | silver by weight | distance and how it traveled |
|---|---|---|---|---|
| Tea, Fujian (Wuyi) against Canton (0344) | ATTESTED ONLY FOR the hills against the export merchants at Canton, the contract season 1824-1826 (Ball 1848) | 11.91 taels a picul left for the tea in the hills against 20.5 delivered at Canton, 1.72 (and 1.71 on the advance contract); the gap of 8.59 taels was carriage and duties about 46%, interest 32%, packing 15%, the tea-factors 7% | 7.3 g a kg in the hills against 12.5 g at Canton (6.6 and 11.3 on the second contract) | about 700 km; river and porters over two passes, six weeks to two months |
| Tea, the Wuyi farmer against Shanghai (0344) | ATTESTED ONLY FOR the farmer against an export port, 1846-1849 (Fortune 1852); the farm price is undated | about 4 taels a picul against about 11 at Shanghai, 2.75; 2.1 with the export duty taken off | 2.4 g a kg against 6.7 g | 1,860 li in 28 days by land, river and canal; about 645 km by Fortune's own better guess; carriage about 13 g of silver for 100 kg carried 100 km |
| Tea, Fujian or Anhui against Beijing (0344) | SILENT | Beijing's end only: Songluo 0.2 tael a jin in 1736, ordinary black tea 1 tael a jin in 1821 | - | - |
| Raw silk, Jiangnan against the north (0344) | SILENT | Beijing's list of 1736 alone, 0.9 tael a jin (about 55 g a kg); the nearest pair is two ports, Ningbo 1.2-1.3 times the Company's Canton contract in 1757 | - | - |
| Sugar, Guangdong or Fujian against the Yangzi or Beijing (0345) | SILENT | nearest: Taiwan's sugar about 1723, 0.8-0.9 tael (black) and 1.3-1.4 (white) for 100 jin, the freight to Suzhou about a twelfth of white sugar's price, no Suzhou price; Shanghai and Beijing city prices alone | Taiwan about 0.5 and 0.8 g a kg | about 1,070 km by sea junk by way of Xiamen |
| Sugar, Takow (Taiwan) to Yokohama (0345) | ATTESTED ONLY FOR that route, one cargo of 1871, a Japanese port | $2.43 against $4.30 a picul, 1.77; freight about $0.44 a picul sold; the account's gross margin 8% | 1.1 g a kg against 1.9 g | about 2,350 km of sea |
| Spices, incense woods, medicinal roots in China (0345) | SILENT | city prices alone (sandalwood, aloeswood, yujin) | - | - |

**What is still open in question 1:** the Uji and Suruga tea pair (three leads tried once in the write session: the 1852 handbill read
whole, a Kyoto tea-industry history, the Suruga producers' dispute with the Edo tea wholesalers); the Shinshu silk districts; an Osaka
price for Izumo's iron in the 1830s; the Kagawa paper on Sanuki's sugar, about half of it searched only on its page images; any Awa sugar
price; a Huzhou or Suzhou silk price of the same year as a northern one; a Guangdong sugar price beside a city's; and the Hunan-Suzhou rice
benchmark, a lead not read.

## Question 3 - what a trader kept

**The canon beside it:** `setting/l7r.md`, interest: 15-20% a year in the cities and about 25% in the countryside, fees included; and the
15% gate tariff above.

Files:
- `research/questions/0352-what-did-a-wholesaler-between-producer-and-city-keep.html`
- `research/questions/0353-what-did-a-voyage-return-to-a-shipowner-who-bought-cargo-at-one-port-and-sold-it-at-another.html`
- `research/questions/0354-what-did-a-chinese-junk-voyage-return-to-its-owner-and-crew.html`

| figure | verdict | the figures |
|---|---|---|
| A wholesaler's (ton'ya's) net margin as a percent of selling price, Japan (0352) | SILENT as a net figure for any independent wholesaler | nearest: the commissions, ATTESTED - Kyoto thread-and-silk 1% from each side, Osaka cotton 1.3%, Edo down-sake 3% (a dictionary, no year); Osaka's Edo-bound oil 0.8% added, about 0.79% of the price (no year); Osaka fresh fish 1795, a net commission of about 11.5-12.2% of the auction price, out of which the wholesalers paid advances and bad debts; four-handed-net fish 10% (1816); dried fish 9% in 1841, 4% the wholesaler's own; a buying agent 1% (1795); Kyoto's safflower wholesalers 18% of the sale in 1738 (0341) |
| A buying house's margin, Japan (0352) | ATTESTED ONLY FOR the Mitsui house's Kyoto buying store, whose prices were set inside the house | gross 2.3-7.2% on cost by line of goods; net about 2.9% of the selling price in the first half of 1743 and 2.7% in the second half of 1818 |
| A shipowner trading on their own account: return per voyage as a percent of cargo value (0353) | ATTESTED ONLY FOR one Iwami ship, the Sumiyoshi-maru, 1855 and 1863 | single cargoes -1.0, 6.8, 7.1, 13.5 and 25.9% on cost; a round voyage's net after interest and costs 2.1-2.2% of its sales, 2.3% of its cost |
| The same, in ryo (0353) | ATTESTED | the Kocho-maru, 1863: about 830 ryo net (932 of its trading gain on the southbound leg); "a thousand ryo a voyage" as a saying of the 1830s, real voyages 10-20% short by one historian's reckoning; the cargo's value not given |
| Carrying for hire, against buying cargo (0353) | ATTESTED in words (undated): carrying for hire earned a fixed freight, buying cargo a higher profit at a larger risk; the Higaki and Taru ships mainly carried for hire, the Kitamaebune bought and sold. A for-hire carrier's margin: ATTESTED ONLY FOR the Hagi domain's rice about 1855-1856 | the captain kept 4.7% of the freight to Osaka and 10.1% on the Hagi run (shares of the freight, not of the cargo) |
| Voyages a year, Japan (0353) | ATTESTED | a Kitamaebune one round trip a year Osaka-Hokkaido (undated); the Iwami ship four voyages in 1857; an Awa ship 16 in four years. Higaki and Taru ships: SILENT as a count; their run took 32 days on average in 1673-1679 and 12 in 1836-1837 |
| Loss to wreck (0353, 0354) | ATTESTED ONLY FOR the Taru ships in the last Edo years, about 1 sailing in 100; one Fujian fleet of 1728, 3 of 19. The Kitamaebune: SILENT | - |
| China's coastal and Yangzi merchant houses (0352, 0354) | SILENT for any house's accounts | nearest: the Canton Hong merchant on tea, about 30% on cost, about a quarter of the selling price (Ball); Fujian's brokers at most about 5% (early 1700s), 6% on exports and 5% on imports about 1800; Lianghuai salt merchants about 10% of sales, a historian's reckoning; "5% a run, two runs a year" in a salt-trade record of the early 1820s |
| A junk voyage's return (0354) | ATTESTED ONLY FOR single cargoes and historians' estimates | 1831, one junk at Tianjin: over 100% on sapanwood and pepper, 50% on calicoes, the basis not said; about 100% on capital in the early-1800s domestic trade and about 20% in the Taiwan-Amoy rice trade (Ng's estimates); 100-200% expected on a 1730s Nanyang cargo; Tonkin silk at Nagasaki 117-167% on its purchase in 1682, before costs; 200-400% once, shrunk to a tenth about 1850 (Parkes) |
| Voyages a year, China (0354) | ATTESTED | Amoy's junks one round trip north a year and several short runs to Taiwan; Shanghai's richest owners three or four to Guandong (1862-1874); 2.12 clearances a junk from Shanghai in 1844 |
| The interest on cargo money (0353, 0354) | ATTESTED, beside the canon's 15-20% | overseas voyage loans from Nagasaki and Hirado 1626-1638, 25-40% for one voyage, three Chinese bonds 50-80%; a share in a sake ship read as 12% a year (1855); bottomry at Canton about 1850, 20-25%. A coastal cargo loan's rate in Japan: SILENT |

**What is still open in question 3:** any independent wholesaler's net profit; a rate of interest on a coastal cargo; the Kitamaebune's
loss rate; and any Chinese coastal or Yangzi merchant house's accounts.

## Question 2 - coastal sea freight

**The canon beside it:** the ledger's river row from 0280: *"freight by secondary river, Qing (Cheng's estimate, late 1600s), 100 kg
carried 100 km: 4 sen to 5 sen"*; and `setting/l7r.md`, the Yasuki Estates *"are at the edge of Earthquake Bay, and are therefore the
main harbor city for southern Rokugan"*.

Files:
- `research/questions/0355-what-did-carrying-goods-by-sea-cost-along-japans-coasts-and-how-long-did-a-voyage-take.html`
- `research/questions/0356-what-did-a-coastal-junk-charge-along-chinas-coasts-and-how-long-did-it-take.html`

| route and figure | verdict | the figures (silver for 100 kg carried 100 km is this project's arithmetic on a labeled distance) |
|---|---|---|
| Osaka-Edo, Higaki and Taru ships: freight (0355) | SILENT with a year | only 0280's undated sake standard, about 60 monme for 10 horse-loads |
| Osaka-Edo: voyage days (0355) | ATTESTED | Higaki ships 32 days on average in 1673-1679 and 12 in 1836-1837; Taru ships from Nada 10-76 days in 1868, two weeks to a month on average; the new-sake race 9 days in 1866 and about two weeks in 1868; about 650-700 km |
| Domain rice to Osaka, the Hagi ships (0355) | ATTESTED, about 1855-1856 and 1838-1851 | 6.4% of the rice to Osaka, a 30-day round trip, about 0.7 g; 6.7% round to Hagi, about 2.2 g; base rates of 489.6-983.9 monme on 100 koku in 1838-1851, about 0.8-1.6 g; another province's ship 1.5 times the domain's rate (1764) |
| The Sea of Japan route, castle rice (0355) | ATTESTED ONLY FOR the shogunate's rice | Sakata to Osaka 9 monme a koku net (1835), about 0.5 g; to the Morioka domain's ports 7-13 ryo on 100 koku, about 1.1-1.5 g; Niigata to Edo 20 ryo 2 bu on 100 koku by the western route (1848); Iwami to Edo 900 monme-1 kan, to Osaka 550-600 (first half of the 1800s) |
| The Sea of Japan route: voyage days (0355) | ATTESTED ONLY FOR the castle-rice ships | Osaka to Sakata empty 52 days on average (29-173), Sakata to Edo loaded 58 (32-104), 1835-1846; Niigata to Edo 81 in 1860 |
| The Kitamaebune's own freight (0355) | NOT ATTESTED as a freight trade: they earned by selling what they carried. Their voyage days: SILENT | - |
| The shogunate's rates by port under Kawamura Zuiken (1671-1672) (0355) | SILENT | later rates by port, above |
| North of the Yangzi, the sand junks (0356) | ATTESTED ONLY FOR one Shandong junk chartered whole in 1862 and the state's rate; a sand junk's commercial rate SILENT | under 0.85 tael a shi of beans, Niuzhuang to Jiangnan; the state's 0.55 tael a shi Shanghai-Tianjin; steamers 0.3881 in 1902 |
| Fujian and Taiwan (0356) | ATTESTED | the state's 0.036 tael a shi a stage across the strait (1787); Amoy's 1891 survey: about 30 cents a picul from Tainan, about 5 g; 150 cash a picul to Quanzhou; goods north per bag or piece, far above the steamers' |
| China: voyage days (0356) | ATTESTED | Shanghai-Tianjin a little over ten days (1826); Ningbo-Tianjin 6-10 days, three voyages a year (1882-1891); drift records 10-91 days by run, Jinjiang-Tianjin 15 days (1861); about four months a voyage north from Amoy and two to Tainan (1891) |
| Sea freight against river and pack horse (0355, 0356) | ATTESTED in words: overland rice went at several times or more the freight by water. In figures, this project's arithmetic across two countries | the Japanese rice freights, about 0.5-2.2 g, sit near 0280's Qing river rates (0.6 main, 0.8 secondary) and at a fourth to a fourteenth of its pack horse (7.9 g); the Amoy-Tainan junk freight, about 5 g, is six to eight and a half times those river rates |

**What is still open in question 2:** an Osaka-Edo freight rate with a year; Kawamura Zuiken's own rates by port; a sand junk's commercial
rate per shi; and the Kitamaebune's voyage days (the castle-rice ships are the nearest).

## Question 4 - coastal ships

**The canon beside it:** the Imperial koku, *"1 koku = 48 gallons (180 liters) of rice"* (`setting/l7r.md`, Money). The history's koku of
burthen is not that unit: after 1669 a koku of burthen was counted by weight, 40 kan or about 150 kg, so a ship of 1,000 koku carried about
150 tonnes (a modern booklet, 0357). China's junks were counted in shi.

Files:
- `research/questions/0357-how-big-was-a-coastal-trading-ship-in-japan-who-crewed-it-and-what-did-it-cost.html`
- `research/questions/0358-how-big-was-a-coastal-junk-in-china-who-crewed-it-and-what-did-it-cost.html`

| figure | Japan (0357) | China (0358) |
|---|---|---|
| Burthen | ATTESTED: mostly about 250 koku early in the period, 1,000 koku for the Higaki ships in the early 1800s, 1,400-1,800 for the late Taru ships (summaries); the Tanbaya ship 750 and 800 koku (1781); the Hagi ships 330 and 150 koku (about 1855-1856) | ATTESTED: sand junks 1,400-1,500, 800-900 and 400-500 shi by class (1825), 965 shi on average in the 1826 shipment, 1,000-2,000 shi on the Shanghai register; Fujian's bird-ships 1,600-3,000 shi (1825); about 72 kg to a shi by Ng's conversion (this project's arithmetic) |
| Crew | ATTESTED: 16 for 1,000 koku (the 1735 rule); 15-16 for 1,600-1,700 koku (1853); 10-12 for the Tanbaya's 800 koku (1781); 5 for 330 koku and 3 for 150 at Hagi | ATTESTED: 16-22 on Ningbo junks of 1727-1841; 16 on a Suzhou sand junk (1827); 20 on the Shandong junk of 1862; Fujian's limits of 1703, 14-28; 20-30 by size in southern China (1897) |
| Crew pay, silver a month | ATTESTED ONLY FOR the Hagi domain's model voyages about 1855-1856: about 55 monme (about 54 g) a month to Osaka, 25 monme on the Hagi run, paid in rice. The Higaki, Taru and Kitamaebune hands: SILENT with a date (undated scales: 1-1.25 ryo a year for a hand, besides a share of the cargo) | ATTESTED ONLY FOR southern China in 1897: 2-3 a month for an ordinary sailor (written as yen; about 53-80 g if the coast's silver dollar, this project's assumption). A sand junk's sailor: SILENT |
| Build cost | ATTESTED: the Katoku-maru, 900 koku, 53 kan 480 monme of silver in 1789 (about 92 kg of silver); about 1,000 ryo for 1,000 koku in 1844 (an encyclopedia, no footnote) | ATTESTED: a sand junk 7,000-8,000 taels (the essay "On shipping the southern grain by sea", Qi Yanhuai's by one historian, Bao Shichen's by another: both given), a large one over ten thousand; a Zhejiang sea junk 5,000-6,000 taels; Fujian over a thousand to several thousand, a sea-going junk 4,000-5,000 by Lan Dingyuan |
| Working life | ATTESTED from modern works: about 20 years with repairs, up to 30; the Taru ships sold off after 12-13 years (a Tenpo-era record, through a booklet) | SILENT for a sea junk; the nearest, the tribute-grain boats' ten-year rule |
| Charter | SILENT by the voyage or the month: a ship was hired by freight per koku; another province's ship cost the Hagi domain 1.5 times its own (1764) | ATTESTED ONLY FOR one Shandong junk chartered whole in 1862: 400-odd taels Ninghai to Niuzhuang and 535 taels Niuzhuang to Jiangnan. By the month: SILENT. The state's sand-junk hire of 1825 paid per shi of grain, its figures differing by whose they are (0.05 tael in Qi's essay, the Shanghai intendant's 0.7, Bao's 0.4, 0.56 in practice): all given, unreconciled |

**What is still open in question 4:** a dated wage for a hand on a Higaki, Taru or Kitamaebune ship; a sand junk's sailor's wage; a sea
junk's working life; any charter by the month; Qi Yanhuai's terms of reckoning (a Chinese search pass for them is a lead); Bao Shichen's
essay read whole; the Hagi document's own figure for the captain's share (1.3046 koku, against the 0.80006 of the historian's corrected
table that the record cites); the Tanbaya ship's sail in its 1781 inventory; and the earlier section of Matsuura 1988 on the Ningbo junks
driven ashore.

## The canon

No finding contradicts the canon, and nothing here edits it. Two things for the GM to read beside it:
- The ledger's charcoal model adds freight, a 15% tariff per border and a margin to the kiln price. The pairs found ran about 1.0 to 1.4 (one year of silk and one of safflower below 1) over about
  115 to 545 km in Japan, freight inside the gap (raw silk, iron, safflower, rice), and 1.7-2.75 for tea over 650-700 km in China, where
  carriage, duty and interest made most of the gap. That is history beside a Rokugani rule, not a contradiction of it.
- The canon's koku is 180 liters of rice by volume; a ship's koku of burthen was a weight, about 150 kg (0357 says so in its opening).

---

Drafted by the diagram session for feature 454 (T06); gm-assistant verifies and closes the issue.

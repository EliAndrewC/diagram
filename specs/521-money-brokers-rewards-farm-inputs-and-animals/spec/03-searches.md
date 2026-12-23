# 521 - The searches this spec's lists rest on

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. Two scripts of 2026-12-23, any case, each term a regular expression.

## The record

Over each question's visible text (its tags and comments taken out), in this tree and every page tree together (`/diagram/.worktrees/pages*`).
Acceptance scenario 5's lists were read out of these hits and the questions they link to. The write session sorts every hit again, held or
false, in its handoff.

- diagram#62 Q1, terms `fortune[- ]?tell\w*|divin(er|ers|ation)|onmyoji|陰陽師|占い|易者|算命|auspicious day|lucky day`, returns 7: 0233 0307 0390 0393 0394 0417 0428.
- diagram#62 Q2, terms `geoman\w*|feng ?shui|風水|家相|地師|堪輿`, returns 15: 0008 0035 0041 0048 0050 0071 0072 0078 0215 0224 0227 0235 0236 0245 0388.
- diagram#62 Q3, terms `go-betweens?|matchmak\w*|nakodo|仲人|媒人|媒酌|媒婆`, returns 8: 0352 0391 0392 0404 0407 0415 0417 0479.
- diagram#62 Q4, terms `kuchiire|口入|hitoyado|人宿|慶庵|employment (agen\w*|broker\w*)|placement broker\w*|placement (house|agen\w*)|seal fee|servant.{0,3} brokers?|牙婆|薦頭|labor agenc\w*`, returns 7: 0115 0126 0364 0380 0382 0383 0384.
- diagram#63 Q1, terms `rewards?\b|bount(y|ies)|informers?|褒美|訴人|懸賞|賞格|賞銀|wanted (man|men|criminal)`, returns 12: 0305 0307 0316 0380 0388 0434 0436 0449 0454 0455 0460 0498.
- diagram#63 Q2, terms `\bransom\w*|kidnap\w*|abduct\w*|勒贖|擄人|綁票`, returns 0: none.
- diagram#63 Q3, terms `watchm[ae]n|night watch|watch[- ]?box|watch ?houses?|clapper|jishinban|自身番|木戸番|番人|更夫|打更|fire watch`, returns 21: 0023 0096 0133 0138 0156 0157 0160 0193 0194 0203 0204 0307 0308 0317 0377 0399 0401 0423 0431 0435 0515.
- diagram#63 Q4, terms `thief-takers?|okappiki|岡っ引|目明|meakashi|constables?|捕快|informants?`, returns 10: 0114 0118 0167 0168 0169 0193 0331 0361 0479 0529.
- diagram#64 Q1, terms `fertili[sz]ers?|hoshika|干鰯|oil ?cakes?|油粕|bean ?cakes?|豆餅|金肥`, returns 27: 0009 0010 0014 0018 0023 0042 0047 0061 0073 0077 0078 0101 0127 0129 0131 0146 0174 0304 0312 0332 0411 0413 0414 0420 0467 0473 0498.
- diagram#64 Q2, terms `night ?soil|下肥|糞尿|shimogoe`, returns 16: 0010 0020 0023 0028 0042 0047 0057 0101 0127 0131 0159 0171 0174 0193 0225 0467.
- diagram#64 Q3, terms `seed[- ]?rice|rice seeds?|cotton ?seeds?|種籾|種子|seed loans?`, returns 6: 0018 0304 0318 0321 0501 0506.
- diagram#64 Q4, terms `plow(ing)? (ox|oxen|day|animal)|hir(e|ed|ing) (an? |the )?(ox|oxen|cattle|horse|buffalo)|代掻|牛耕|draft animals?|rented by the season`, returns 20: 0045 0048 0188 0193 0195 0254 0257 0259 0260 0278 0280 0281 0282 0311 0366 0369 0372 0383 0384 0419.
- diagram#65 Q1, terms `\box(en)?\b|cattle|buffalo(es)?|\bcows?\b|耕牛`, returns 42: 0006 0013 0018 0025 0037 0042 0045 0048 0055 0061 0063 0064 0066 0077 0081 0082 0127 0128 0131 0171 0188 0193 0195 0197 0200 0205 0282 0312 0328 0332 0340 0360 0369 0372 0403 0435 0461 0462 0473 0482 0491 0503.
- diagram#65 Q2, terms `chickens?|\bhens?\b|\beggs?\b|poultry|鶏|玉子|卵|雞`, returns 21: 0025 0045 0048 0049 0111 0174 0185 0252 0254 0262 0291 0315 0327 0377 0435 0454 0457 0461 0462 0508 0535.
- diagram#65 Q3, terms `\bdogs?\b|lapdogs?|狆|猟犬|\bhounds?\b`, returns 12: 0041 0045 0111 0162 0193 0217 0222 0258 0384 0386 0428 0527.
- diagram#65 Q4, terms `falcon\w*|\bhawk(s|ing)?\b|goshawks?|鷹`, returns 4: 0111 0204 0450 0491.

## The canon

Over `setting/l7r.md`, `setting/budgets.md`, `setting/RokuganHistory.md` and `gm-assistant/setting/government.md` in `/host-l7r-repo`: the number
of lines in each, in that order. The lines that bear stand in acceptance scenario 4; the others speak of another thing (a vow, a flower, a month).

- diagram#62Q1/2, terms `fortune[- ]?tell|soothsay|\bdivin(er|ers|ation)\b|geomanc|feng ?shui|astrolog|auspicious`: 55, 1, 0, 0.
- diagram#62Q3, terms `go-between|matchmak|nakodo|dowr(y|ies)`: 7, 0, 0, 0.
- diagram#62Q4, terms `\bbrokers?\b|employment|hiring hall`: 2, 0, 0, 0.
- diagram#63Q1/2, terms `\bbount(y|ies)\b|\brewards?\b|ransom|kidnap`: 115, 4, 0, 0.
- diagram#63Q3/4, terms `watchm[ae]n|night watch|\bdoshin|informants?\b|informers?\b|thief-?taker|fire ?watch`: 2, 0, 0, 0.
- diagram#64, terms `fertiliz|night ?soil|manure|owaiya|\bseeds?\b`: 7, 2, 2, 0.
- diagram#65Q1, terms `\box(en)?\b|cattle|buffalo|\bplow\w*|\bcows?\b`: 16, 3, 1, 0.
- diagram#65Q2, terms `chickens?|\bhens?\b|\beggs?\b|poultry`: 5, 0, 0, 0.
- diagram#65Q3/4, terms `\bdogs?\b|\bhounds?\b|kennel|falcon|\bhawk(s|ing|ed)?\b`: 16, 0, 0, 0.

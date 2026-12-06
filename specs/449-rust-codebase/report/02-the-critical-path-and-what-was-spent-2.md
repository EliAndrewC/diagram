## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | agents | agent minutes | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| T185 | 6 | 81 | 47398.6 | 170.0 | 588.4 | 52.2 | 0 | 2 | spec-fidelity 3, general-purpose 1, escalation-check 1, claims-triage 1 |
| T186 | 3 | 34 | 26144.4 | 129.5 | 476.1 | 52.6 | 0 | 1 | spec-fidelity 2, general-purpose 1 |
| T196 | 2 | 23 | 20136.4 | 72.4 | 305.2 | 23.0 | 0 | 0 | general-purpose 1, spec-fidelity 1 |
| T187 | 48 | 97 | 72650.8 | 359.2 | 1408.5 | 121.8 | 0 | 0 | quote-check 14, record-format 13, impl-drift 5, modal-triage 3, general-purpose 2, claims-triage 2, source-reader 2, modal-depiction 2, spec-fidelity 1, modal-form 1, modal-research 1, source-applicability 1, translation-check 1 |
| T195 | 6 | 55 | 30874.2 | 138.4 | 531.1 | 28.1 | 0 | 0 | general-purpose 1, escalation-check 1, spec-fidelity 1, claims-triage 1, impl-drift 1, record-format 1 |
| T198 | 9 | 57 | 29741.5 | 232.5 | 641.7 | 68.4 | 0 | 0 | general-purpose 3, work-budget 2, spec-fidelity 2, impl-drift 2 |
| T200 | 1 | 1 | 107.0 | 5.0 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T201 | 6 | 30 | 15747.9 | 117.2 | 470.0 | 48.8 | 0 | 2 | spec-fidelity 4, general-purpose 1, work-budget 1 |
| T202 | 25 | 191 | 190023.0 | 682.2 | 1237.3 | 68.8 | 0 | 0 | impl-drift 14, general-purpose 4, claims-triage 3, quote-check 2, record-format 2 |
| T204 | 6 | 63 | 38740.0 | 199.0 | 412.0 | 48.8 | 0 | 2 | spec-fidelity 3, escalation-check 2, general-purpose 1 |
| T207 | 2 | 27 | 15115.8 | 58.4 | 342.3 | 26.1 | 0 | 0 | general-purpose 1, spec-fidelity 1 |
| T205 | 2 | 55 | 43563.8 | 114.2 | 546.1 | 40.1 | 0 | 0 | general-purpose 1, spec-fidelity 1 |
| T206 | 3 | 14 | 6893.6 | 47.4 | 187.5 | 29.8 | 0 | 1 | spec-fidelity 2, general-purpose 1 |
| T208 | 4 | 27 | 14027.3 | 119.1 | 586.8 | 42.1 | 0 | 0 | spec-fidelity 2, general-purpose 1, work-budget 1 |
| T152 | 35 | 159 | 249502.8 | 612.4 | 1355.0 | 75.9 | 0 | 2 | impl-drift 17, modal-depiction 7, general-purpose 2, spec-fidelity 2, round-arbiter 1, claims-triage 1, modal-triage 1, quote-check 1, record-format 1, modal-form 1, modal-research 1 |
| T209 | 9 | 57 | 44815.2 | 181.5 | 693.7 | 57.8 | 0 | 3 | spec-fidelity 4, impl-drift 3, general-purpose 1, claims-triage 1 |
| T156 | 1 | 7 | 7863.4 | 30.5 | 167.8 | 12.8 | 0 | 0 | general-purpose 1 |
| T210 | 2 | 6 | 1888.4 | 14.8 | 0.0 | 0.0 | 0 | 0 | general-purpose 1, spec-fidelity 1 |
| T211 | 4 | 23 | 14918.6 | 64.9 | 340.3 | 35.0 | 0 | 0 | impl-drift 2, general-purpose 1, spec-fidelity 1 |
| T212 | 5 | 46 | 58730.7 | 174.5 | 606.5 | 51.5 | 0 | 0 | general-purpose 1, spec-fidelity 1, round-arbiter 1, claims-triage 1, impl-drift 1 |
| T213 | 4 | 27 | 59367.3 | 105.5 | 522.9 | 18.5 | 0 | 0 | spec-fidelity 3, general-purpose 1 |
| T157 | 1 | 8 | 6910.5 | 28.9 | 207.1 | 18.9 | 0 | 0 | general-purpose 1 |
| T218 | 4 | 43 | 27964.7 | 168.0 | 682.1 | 54.6 | 0 | 0 | general-purpose 2, spec-fidelity 1, work-budget 1 |
| T223 | 4 | 30 | 26159.0 | 93.7 | 479.2 | 50.2 | 0 | 1 | spec-fidelity 2, general-purpose 1, work-budget 1 |
| T219 | 1 | 1 | 107.9 | 3.6 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T224 | 4 | 31 | 34135.3 | 111.9 | 483.4 | 29.4 | 0 | 0 | general-purpose 1, claims-triage 1, spec-fidelity 1, impl-drift 1 |
| T220 | 8 | 46 | 67447.4 | 178.4 | 1064.4 | 53.8 | 0 | 1 | impl-drift 3, spec-fidelity 2, general-purpose 1, claims-triage 1, round-arbiter 1 |
| T227 | 3 | 57 | 18829.8 | 91.7 | 345.1 | 34.6 | 0 | 1 | spec-fidelity 2, general-purpose 1 |
| T225 | 4 | 17 | 17708.9 | 76.2 | 61.7 | 10.8 | 0 | 0 | general-purpose 1, spec-fidelity 1, escalation-check 1, round-arbiter 1 |
| T221 | 5 | 91 | 170194.8 | 309.3 | 1564.3 | 71.1 | 0 | 1 | spec-fidelity 2, general-purpose 1, claims-triage 1, impl-drift 1 |
| T229 | 3 | 20 | 4778.1 | 33.6 | 31.7 | 6.8 | 0 | 1 | spec-fidelity 2, general-purpose 1 |
| T222 | 5 | 48 | 46118.1 | 135.3 | 504.9 | 32.3 | 0 | 0 | spec-fidelity 4, general-purpose 1 |
| T230 | 4 | 50 | 59054.0 | 174.6 | 1110.4 | 37.7 | 0 | 0 | general-purpose 1, claims-triage 1, spec-fidelity 1, impl-drift 1 |
| T231 | 4 | 36 | 32376.7 | 119.7 | 394.2 | 26.8 | 0 | 1 | spec-fidelity 2, general-purpose 1, escalation-check 1 |
| T232 | 4 | 51 | 37926.3 | 188.8 | 665.0 | 35.5 | 0 | 0 | general-purpose 2, escalation-check 1, spec-fidelity 1 |
| T233 | 1 | 26 | 14214.0 | 75.4 | 302.5 | 19.0 | 0 | 0 | general-purpose 1 |
| T226 | 9 | 44 | 22835.5 | 132.5 | 619.6 | 48.5 | 0 | 1 | impl-drift 4, general-purpose 2, spec-fidelity 2, work-budget 1 |
| T234 | 1 | 24 | 11910.8 | 49.9 | 263.1 | 17.3 | 0 | 0 | general-purpose 1 |
| T237 | 2 | 34 | 29271.5 | 137.4 | 486.4 | 31.7 | 0 | 0 | general-purpose 1, spec-fidelity 1 |
| T236 | 15 | 105 | 43907.7 | 397.6 | 1206.3 | 142.7 | 0 | 4 | spec-fidelity 5, work-budget 4, impl-drift 4, general-purpose 2 |
| T239 | 4 | 22 | 11539.3 | 60.8 | 458.9 | 40.1 | 0 | 0 | impl-drift 2, general-purpose 1, spec-fidelity 1 |
| T238 | 6 | 84 | 77795.0 | 292.4 | 955.2 | 73.2 | 0 | 3 | spec-fidelity 4, general-purpose 2 |
| T242 | 2 | 23 | 16194.3 | 56.4 | 317.1 | 22.5 | 0 | 0 | general-purpose 1, spec-fidelity 1 |
| T241 | 7 | 81 | 62146.7 | 225.2 | 915.6 | 68.5 | 7 | 1 | spec-fidelity 4, general-purpose 2, round-arbiter 1 |
| T244 | 6 | 58 | 52254.6 | 155.0 | 223.4 | 34.0 | 11 | 3 | spec-fidelity 4, general-purpose 2 |
| T158 | 7 | 134 | 108099.3 | 338.1 | 833.3 | 91.5 | 0 | 1 | general-purpose 5, spec-fidelity 2 |
| T203 | 2 | 38 | 31429.7 | 95.6 | 121.0 | 12.9 | 7 | 0 | general-purpose 1, spec-fidelity 1 |
| T216 | 3 | 39 | 10807.3 | 47.2 | 147.1 | 14.2 | 7 | 0 | round-arbiter 1, general-purpose 1, spec-fidelity 1 |
| T240 | 6 | 52 | 28840.9 | 114.0 | 109.2 | 11.9 | 7 | 0 | impl-drift 3, general-purpose 1, claims-triage 1, spec-fidelity 1 |
| T243 | 5 | 29 | 24370.1 | 101.9 | 633.3 | 37.7 | 7 | 2 | spec-fidelity 3, general-purpose 1, escalation-check 1 |
| T235 | 7 | 45 | 25235.9 | 105.2 | 503.2 | 63.5 | 7 | 2 | spec-fidelity 3, work-budget 2, general-purpose 1, impl-drift 1 |
| T197 | 31 | 175 | 84983.9 | 326.7 | 689.6 | 83.4 | 7 | 2 | modal-research 4, modal-form 4, impl-drift 4, round-arbiter 3, modal-depiction 3, spec-fidelity 3, general-purpose 2, source-reader 2, claims-triage 2, quote-check 1, record-format 1, translation-check 1, modal-triage 1 |
| T228 | 4 | 7 | 534.2 | 20.5 | 32.5 | 15.2 | 7 | 1 | spec-fidelity 2, escalation-check 1, modal-form 1 |
| T250 | 37 | 88 | 38040.9 | 289.4 | 674.6 | 94.8 | 7 | 4 | source-applicability 5, spec-fidelity 5, quote-check 5, record-format 5, impl-drift 4, source-reader 4, general-purpose 2, modal-triage 2, work-budget 2, modal-form 2, translation-check 1 |
| T248 | 24 | 48 | 15816.2 | 165.2 | 544.6 | 74.3 | 7 | 2 | record-format 4, quote-check 3, source-reader 3, translation-check 3, spec-fidelity 3, round-arbiter 2, general-purpose 2, modal-form 2, modal-research 1, modal-triage 1 |
| T253 | 4 | 20 | 13874.5 | 67.5 | 45.4 | 11.1 | 7 | 1 | spec-fidelity 2, round-arbiter 1, general-purpose 1 |
| T251 | 3 | 21 | 9552.3 | 71.3 | 116.7 | 21.2 | 7 | 0 | general-purpose 1, escalation-check 1, spec-fidelity 1 |
| T246 | 6 | 13 | 1856.1 | 36.4 | 246.9 | 33.0 | 7 | 0 | work-budget 2, modal-research 1, modal-form 1, spec-fidelity 1, source-reader 1 |
| T249 | 10 | 48 | 29589.7 | 143.0 | 245.8 | 46.7 | 7 | 2 | impl-drift 5, spec-fidelity 3, general-purpose 2 |
| T247 | 48 | 109 | 89961.8 | 392.3 | 1106.9 | 118.9 | 7 | 2 | impl-drift 35, general-purpose 3, spec-fidelity 3, record-format 2, escalation-check 2, quote-check 1, modal-research 1, round-arbiter 1 |
| T265 | 20 | 103 | 66666.7 | 350.9 | 1071.7 | 147.2 | 7 | 4 | impl-drift 7, spec-fidelity 5, general-purpose 2, modal-form 2, claims-triage 1, building-review 1, glyph-check 1, size-audit 1 |
| T273 | 2 | 20 | 20358.5 | 66.3 | 98.5 | 8.3 | 7 | 0 | general-purpose 1, spec-fidelity 1 |
| T258 | 7 | 47 | 41131.4 | 158.1 | 171.3 | 31.2 | 7 | 1 | round-arbiter 3, general-purpose 2, spec-fidelity 2 |
| T268 | 0 | 0 | - | - | - | - | 7 | 0 |  |
| T269 | 0 | 0 | - | - | - | - | 7 | 0 |  |
| T254 | 24 | 73 | 48290.6 | 246.9 | 383.8 | 57.9 | 7 | 2 | impl-drift 6, record-format 3, modal-depiction 3, spec-fidelity 3, general-purpose 2, quote-check 2, modal-triage 2, claims-triage 2, round-arbiter 1 |
| T266 | 0 | 0 | - | - | - | - | 7 | 0 |  |
| T270 | 0 | 0 | - | - | - | - | 7 | 0 |  |
| T262 | 2 | 27 | 5511.6 | 41.3 | 122.1 | 15.2 | 7 | 0 | general-purpose 1, spec-fidelity 1 |
| T255 | 0 | 0 | - | - | - | - | 7 | 0 |  |
| T256 | 0 | 0 | - | - | - | - | 7 | 0 |  |
| T257 | 0 | 0 | - | - | - | - | 7 | 0 |  |
| T267 | 0 | 0 | - | - | - | - | 7 | 0 |  |
| T272 | 0 | 0 | - | - | - | - | 7 | 0 |  |
| T263 | 6 | 31 | 17809.4 | 69.1 | 87.0 | 8.8 | 7 | 0 | claims-triage 2, impl-drift 2, general-purpose 1, spec-fidelity 1 |
| T271 | 4 | 10 | 5528.1 | 29.7 | 67.0 | 4.9 | 7 | 0 | impl-drift 2, general-purpose 1, spec-fidelity 1 |
| T264 | 3 | 5 | 2264.4 | 13.7 | 0.0 | 0.0 | 7 | 0 | general-purpose 1, spec-fidelity 1, impl-drift 1 |
| T274 | 31 | 119 | 61341.0 | 374.4 | 1540.9 | 143.6 | 7 | 0 | general-purpose 5, quote-check 4, impl-drift 3, record-format 3, translation-check 3, source-reader 3, claims-triage 2, source-applicability 2, research-pass 1, building-review 1, spec-fidelity 1, escalation-check 1, round-arbiter 1, modal-triage 1 |
| T261 | 87 | 196 | 82771.3 | 573.8 | 2024.7 | 232.5 | 7 | 2 | quote-check 16, record-format 15, modal-triage 9, modal-research 7, spec-fidelity 6, source-reader 5, modal-form 5, modal-depiction 5, translation-check 4, general-purpose 3, round-arbiter 3, impl-drift 3, research-pass 1, source-applicability 1, escalation-check 1, glyph-check 1, size-audit 1, building-review 1 |
| T252 | 17 | 39 | 22808.9 | 135.7 | 181.3 | 24.3 | 9 | 0 | record-format 5, quote-check 4, source-applicability 2, modal-triage 2, general-purpose 1, spec-fidelity 1, impl-drift 1, source-reader 1 |
| T259 | 16 | 79 | 52330.1 | 238.5 | 785.1 | 69.0 | 3 | 0 | impl-drift 4, general-purpose 2, record-format 2, quote-check 2, research-pass 1, spec-fidelity 1, claims-triage 1, round-arbiter 1, modal-triage 1, modal-depiction 1 |
| T275 | 32 | 119 | 89568.8 | 432.1 | 1128.5 | 110.9 | 3 | 0 | impl-drift 6, building-review 5, modal-form 4, modal-research 4, modal-depiction 3, round-arbiter 2, general-purpose 2, research-pass 2, spec-fidelity 1, claims-triage 1, glyph-check 1, size-audit 1 |
| T277 | 2 | 5 | 171.4 | 10.7 | 50.2 | 20.7 | 3 | 0 | impl-drift 2 |
| T278 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T276 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T279 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T280 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T281 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T260 | 9 | 72 | 66813.3 | 237.9 | 502.6 | 36.4 | 3 | 4 | general-purpose 2, spec-fidelity 2, impl-drift 2, research-pass 1, claims-triage 1, modal-form 1 |
| T289 | 111 | 207 | 125666.6 | 739.8 | 1543.9 | 128.3 | 3 | 5 | record-format 25, source-reader 24, quote-check 22, source-applicability 11, translation-check 10, modal-triage 6, spec-fidelity 6, general-purpose 4, research-pass 3 |
| T300 | 1 | 22 | 5753.0 | 67.5 | 267.9 | 29.1 | 3 | 0 | general-purpose 1 |
| T284 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T282 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T295 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T296 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T283 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T285 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T286 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T287 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T290 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T291 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T297 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T298 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T299 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T292 | 17 | 138 | 107113.7 | 384.3 | 817.2 | 72.0 | 3 | 2 | impl-drift 6, general-purpose 4, spec-fidelity 3, claims-triage 2, research-pass 1, round-arbiter 1 |
| T303 | 9 | 57 | 32384.7 | 107.1 | 577.4 | 56.2 | 3 | 0 | impl-drift 2, round-arbiter 2, research-pass 1, claims-triage 1, general-purpose 1, modal-research 1, modal-depiction 1 |
| T293 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T294 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T301 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T302 | 101 | 164 | 102642.8 | 586.5 | 846.6 | 93.2 | 3 | 1 | record-format 28, quote-check 20, source-applicability 14, source-reader 12, modal-triage 10, translation-check 8, general-purpose 4, spec-fidelity 2, round-arbiter 1, research-pass 1, escalation-check 1 |
| T311 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T308 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T305 | 1 | 0 | 53.6 | 2.8 | 0.0 | 0.0 | 3 | 0 | escalation-check 1 |
| T304 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T306 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T307 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T309 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T310 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T312 | 7 | 111 | 86360.4 | 290.2 | 851.0 | 87.1 | 2 | 2 | general-purpose 3, spec-fidelity 1, round-arbiter 1, claims-triage 1, impl-drift 1 |
| T317 | 38 | 118 | 35016.1 | 186.8 | 84.9 | 8.5 | 3 | 2 | quote-check 9, record-format 9, source-reader 6, translation-check 4, modal-triage 4, source-applicability 3, general-purpose 1, impl-drift 1, modal-depiction 1 |
| T327 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T319 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T318 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T322 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T323 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T324 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T313 | 0 | 0 | - | - | - | - | 2 | 0 |  |
| T314 | 0 | 0 | - | - | - | - | 2 | 0 |  |
| T315 | 0 | 0 | - | - | - | - | 2 | 0 |  |
| T316 | 0 | 0 | - | - | - | - | 2 | 0 |  |
| T320 | 0 | 0 | - | - | - | - | 2 | 0 |  |
| T321 | 0 | 0 | - | - | - | - | 2 | 0 |  |
| T325 | 0 | 0 | - | - | - | - | 2 | 0 |  |
| T326 | 0 | 0 | - | - | - | - | 2 | 0 |  |
| T330 | 96 | 186 | 107218.0 | 684.4 | 1664.0 | 188.6 | 4 | 5 | source-reader 28, source-applicability 24, quote-check 8, translation-check 8, record-format 8, spec-fidelity 6, general-purpose 3, modal-depiction 3, modal-triage 2, modal-research 2, round-arbiter 1, claims-triage 1, impl-drift 1, modal-form 1 |
| T333 | 20 | 12 | 1739.3 | 51.6 | 27.3 | 6.3 | 4 | 0 | record-format 7, quote-check 5, translation-check 3, source-reader 3, source-applicability 1, modal-triage 1 |
| T328 | 14 | 90 | 82952.0 | 355.7 | 704.2 | 72.8 | 4 | 2 | spec-fidelity 4, impl-drift 4, general-purpose 3, research-pass 2, claims-triage 1 |
| T340 | 9 | 38 | 5636.4 | 124.3 | 441.1 | 88.1 | 4 | 0 | building-review 5, glyph-check 3, round-arbiter 1 |
| T337 | 0 | 0 | - | - | - | - | 4 | 0 |  |
| T331 | 0 | 0 | - | - | - | - | 4 | 0 |  |
| T336 | 0 | 0 | - | - | - | - | 4 | 0 |  |
| T329 | 0 | 0 | - | - | - | - | 4 | 0 |  |
| T332 | 0 | 0 | - | - | - | - | 4 | 0 |  |
| T334 | 0 | 0 | - | - | - | - | 4 | 0 |  |
| T335 | 0 | 0 | - | - | - | - | 4 | 0 |  |
| T338 | 0 | 0 | - | - | - | - | 4 | 0 |  |
| T339 | 0 | 0 | - | - | - | - | 4 | 0 |  |
| T341 | 19 | 104 | 81496.7 | 364.8 | 789.7 | 81.3 | 0 | 2 | general-purpose 4, impl-drift 4, spec-fidelity 3, modal-form 3, research-pass 2, modal-research 2, modal-depiction 1 |
| T350 | 1 | 0 | 27.9 | 1.7 | 0.0 | 0.0 | 0 | 0 | escalation-check 1 |
| T342 | 43 | 95 | 55085.0 | 331.5 | 1116.1 | 143.9 | 0 | 2 | record-format 9, quote-check 7, modal-triage 5, source-applicability 5, modal-depiction 4, spec-fidelity 3, general-purpose 2, source-reader 2, translation-check 2, modal-research 1, claims-triage 1, impl-drift 1, modal-form 1 |
| T349 | 10 | 33 | 21660.4 | 126.9 | 427.4 | 36.0 | 0 | 0 | claims-triage 3, impl-drift 3, general-purpose 1, modal-form 1, modal-research 1, modal-depiction 1 |
| T351 | 52 | 342 | 271172.4 | 1328.4 | 3056.6 | 358.9 | 5 | 2 | general-purpose 8, impl-drift 8, building-review 7, glyph-check 7, modal-form 4, modal-depiction 4, round-arbiter 4, spec-fidelity 3, claims-triage 3, research-pass 2, modal-research 2 |
| T364 | 0 | 0 | - | - | - | - | 5 | 0 |  |
| T356 | 0 | 0 | - | - | - | - | 5 | 0 |  |
| T367 | 1 | 11 | 23489.0 | 78.7 | 143.4 | 11.4 | 5 | 0 | fork 1 |
| T352 | 0 | 0 | - | - | - | - | 5 | 0 |  |
| T353 | 0 | 0 | - | - | - | - | 5 | 0 |  |
| T354 | 0 | 0 | - | - | - | - | 5 | 0 |  |
| T355 | 0 | 0 | - | - | - | - | 5 | 0 |  |
| T357 | 0 | 0 | - | - | - | - | 5 | 0 |  |
| T359 | 0 | 0 | - | - | - | - | 5 | 0 |  |
| T363 | 0 | 0 | - | - | - | - | 5 | 0 |  |
| T365 | 0 | 0 | - | - | - | - | 5 | 0 |  |
| T366 | 0 | 0 | - | - | - | - | 5 | 0 |  |
| T368 | 0 | 0 | - | - | - | - | 5 | 0 |  |
| T358 | 93 | 222 | 107174.3 | 622.1 | 1223.2 | 116.9 | 5 | 1 | record-format 18, source-reader 16, quote-check 15, translation-check 9, source-applicability 7, modal-research 7, modal-triage 6, modal-depiction 5, general-purpose 3, modal-form 2, spec-fidelity 2, research-pass 1, escalation-check 1, impl-drift 1 |
| T370 | 0 | 0 | - | - | - | - | 5 | 0 |  |
| T362 | 0 | 0 | - | - | - | - | 5 | 0 |  |
| T369 | 0 | 0 | - | - | - | - | 5 | 0 |  |
| T361 | 0 | 0 | - | - | - | - | 5 | 0 |  |
| T360 | 0 | 0 | - | - | - | - | 5 | 0 |  |
| T377 | 8 | 82 | 66710.2 | 310.2 | 479.3 | 83.1 | 1 | 3 | spec-fidelity 4, general-purpose 3, round-arbiter 1 |
| T379 | 3 | 2 | 1241.2 | 13.2 | 0.0 | 0.0 | 5 | 0 | spec-fidelity 1, modal-research 1, modal-depiction 1 |
| T383 | 35 | 214 | 158865.9 | 786.4 | 1903.1 | 229.0 | 1 | 1 | glyph-check 8, general-purpose 6, impl-drift 6, building-review 6, round-arbiter 5, claims-triage 2, spec-fidelity 2 |
| T384 | 1 | 30 | 28746.6 | 143.5 | 96.2 | 13.5 | 1 | 0 | general-purpose 1 |
| T391 | 1 | 2 | 781.0 | 13.1 | 0.0 | 0.0 | 1 | 0 | general-purpose 1 |
| T388 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| T371 | 233 | 404 | 199485.3 | 1555.0 | 3491.0 | 376.0 | 1 | 1 | record-format 45, source-reader 44, quote-check 34, source-applicability 31, translation-check 22, modal-triage 15, modal-form 8, modal-research 8, modal-depiction 7, general-purpose 5, research-pass 4, impl-drift 4, claims-triage 2, spec-fidelity 2, intro-check 1, round-arbiter 1 |
| T385 | 1 | 0 | 54.4 | 1.9 | 0.0 | 0.0 | 1 | 0 | impl-drift 1 |
| T372 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| T382 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| T381 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| T376 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| T373 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| T375 | 35 | 145 | 91207.8 | 495.0 | 1437.0 | 179.2 | 1 | 1 | building-review 8, modal-depiction 7, impl-drift 5, claims-triage 4, general-purpose 3, spec-fidelity 2, modal-triage 2, Explore 1, record-format 1, modal-form 1, modal-research 1 |
| T402 | 4 | 11 | 7398.7 | 44.7 | 181.4 | 14.4 | 1 | 0 | round-arbiter 1, escalation-check 1, general-purpose 1, fork 1 |
| T401 | 1 | 7 | 2089.9 | 15.3 | 72.5 | 3.6 | 1 | 0 | research-pass 1 |
| T392 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| T395 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| T397 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| T398 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| T394 | 9 | 37 | 13216.5 | 132.0 | 504.7 | 44.4 | 1 | 1 | spec-fidelity 2, research-pass 1, modal-triage 1, impl-drift 1, round-arbiter 1, modal-form 1, modal-research 1, general-purpose 1 |
| T399 | 8 | 48 | 45756.0 | 186.1 | 231.7 | 23.9 | 1 | 1 | spec-fidelity 3, general-purpose 2, impl-drift 2, claims-triage 1 |
| T409 | 28 | 33 | 10591.8 | 134.4 | 297.1 | 25.0 | 1 | 0 | source-reader 7, quote-check 6, record-format 6, translation-check 3, general-purpose 2, claims-triage 1, modal-form 1, modal-research 1, intro-check 1 |
| T403 | 8 | 22 | 8933.8 | 57.3 | 95.8 | 13.5 | 1 | 0 | impl-drift 3, research-pass 1, round-arbiter 1, modal-depiction 1, general-purpose 1, spec-fidelity 1 |
| T407 | 2 | 3 | 452.6 | 7.2 | 40.3 | 6.3 | 1 | 0 | round-arbiter 2 |
| T400 | 2 | 1 | 242.7 | 5.0 | 0.0 | 0.0 | 1 | 0 | impl-drift 2 |
| T378 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| T415 | 5 | 22 | 18466.6 | 90.6 | 165.9 | 25.5 | 1 | 1 | spec-fidelity 2, impl-drift 2, general-purpose 1 |
| T416 | 7 | 17 | 12887.5 | 86.0 | 327.7 | 16.2 | 1 | 1 | impl-drift 3, spec-fidelity 2, general-purpose 1, claims-triage 1 |
| T419 | 6 | 49 | 32910.3 | 167.4 | 482.8 | 47.6 | 2 | 0 | general-purpose 2, spec-fidelity 2, claims-triage 1, impl-drift 1 |
| T421 | 8 | 44 | 32142.5 | 175.5 | 985.0 | 59.2 | 2 | 0 | general-purpose 3, research-pass 1, spec-fidelity 1, claims-triage 1, impl-drift 1, escalation-check 1 |
| T424 | 5 | 25 | 10449.5 | 75.5 | 321.4 | 28.4 | 9 | 0 | general-purpose 2, spec-fidelity 2, impl-drift 1 |
| T423 | 9 | 93 | 54791.5 | 343.3 | 719.1 | 79.6 | 7 | 1 | general-purpose 3, spec-fidelity 2, claims-triage 2, impl-drift 2 |
| T418 | 5 | 21 | 10515.7 | 68.8 | 333.3 | 37.2 | 6 | 1 | spec-fidelity 2, general-purpose 1, claims-triage 1, impl-drift 1 |
| T422 | 20 | 20 | 3004.9 | 88.1 | 147.0 | 28.4 | 6 | 0 | source-reader 6, source-applicability 3, impl-drift 2, quote-check 2, record-format 2, spec-fidelity 1, claims-triage 1, intro-check 1, translation-check 1, round-arbiter 1 |
| T420 | 9 | 56 | 31900.4 | 209.1 | 547.7 | 64.3 | 1 | 1 | impl-drift 4, general-purpose 2, spec-fidelity 2, claims-triage 1 |
| T426 | 52 | 142 | 60474.6 | 542.8 | 2122.0 | 153.5 | 0 | 1 | record-format 11, impl-drift 10, general-purpose 9, quote-check 9, spec-fidelity 2, claims-triage 2, escalation-check 2, modal-research 2, round-arbiter 1, modal-triage 1, modal-depiction 1, modal-form 1, research-pass 1 |
| T427 | 9 | 112 | 62537.7 | 284.9 | 932.5 | 81.4 | 0 | 0 | general-purpose 3, research-pass 2, spec-fidelity 1, claims-triage 1, impl-drift 1, escalation-check 1 |
| T429 | 4 | 37 | 34964.7 | 124.5 | 300.3 | 14.8 | 0 | 0 | general-purpose 1, spec-fidelity 1, impl-drift 1, escalation-check 1 |
| T430 | 17 | 71 | 27182.5 | 221.1 | 881.0 | 92.7 | 0 | 0 | general-purpose 4, spec-fidelity 4, impl-drift 4, escalation-check 2, source-applicability 2, claims-triage 1 |
| T432 | 39 | 109 | 49729.2 | 319.1 | 818.6 | 128.2 | 0 | 4 | source-reader 11, source-applicability 9, spec-fidelity 4, general-purpose 3, quote-check 2, record-format 2, translation-check 2, modal-depiction 2, impl-drift 2, round-arbiter 1, claims-triage 1 |
| T431 | 8 | 50 | 27081.5 | 141.4 | 288.7 | 36.1 | 0 | 0 | general-purpose 3, spec-fidelity 3, claims-triage 1, impl-drift 1 |
| T433 | 8 | 47 | 27106.9 | 127.4 | 372.4 | 27.2 | 0 | 1 | general-purpose 3, spec-fidelity 3, claims-triage 1, impl-drift 1 |
| T434 | 9 | 65 | 34331.4 | 190.8 | 880.7 | 85.5 | 0 | 1 | general-purpose 3, spec-fidelity 3, impl-drift 2, claims-triage 1 |
| T435 | 20 | 56 | 44615.2 | 232.2 | 497.6 | 33.8 | 0 | 0 | general-purpose 4, impl-drift 3, record-format 3, escalation-check 2, spec-fidelity 2, quote-check 2, round-arbiter 1, claims-triage 1, modal-triage 1, modal-depiction 1 |
| T436 | 1 | 1 | 144.8 | 5.2 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T417 | 16 | 101 | 57838.2 | 276.8 | 886.4 | 63.2 | 1 | 0 | general-purpose 9, spec-fidelity 4, impl-drift 2, claims-triage 1 |
| T439 | 9 | 34 | 10669.3 | 86.4 | 312.7 | 33.1 | 0 | 0 | message-check 3, spec-fidelity 2, spec-amend 2, general-purpose 1, escalation-check 1 |
| all | 2860 | 15808 | 11607466.8 | 47961.4 | 137342.4 | 12761.2 | 56 | 228 | |

the critical path: 42393 min of wall clock; beside it, the agents' own minutes summed: 15808 min over 2860 agents, 11607466.8k tokens in and 47961.4k out (78 with no count), the advisor's own 137342.4k in and 12761.2k out beside them (78 with no count); rework: 56 refused landings, 228 plan re-rounds (feature 451 T10, D7)

booked by: carried 40938 min, the mark 1077 min, named 378 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 489 min, an agent 9018 min, a monitor alone 21 min, none 1507 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 155 | 12.4 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 1.5 | 0.0 | 0.3 | 0.0 | 0.0 | 10.5 | 0.0 |
| T123 | 1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T90 | 1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T153 | 2 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 |
| T154 | 2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T425 | 28 | 2.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.3 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 |
| T001 | 15 | 1.6 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 1.3 | 0.0 |
| T002 | 9 | 0.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 0.4 | 0.0 |
| T003 | 44 | 2.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 2.1 | 0.0 |
| T004 | 63 | 5.8 | 3.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 2.7 | 0.0 |
| T005 | 76 | 3.9 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 3.4 | 0.0 |
| T006 | 138 | 7.1 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.0 | 0.0 | 6.3 | 0.0 |
| T007 | 60 | 6.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 6.6 | 0.0 |
| T008 | 34 | 5.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 5.1 | 0.0 |
| T009 | 53 | 5.6 | 1.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 4.0 | 0.0 |
| T010 | 34 | 5.0 | 2.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.7 | 0.0 |
| T011 | 5 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 |
| T012 | 36 | 5.1 | 1.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.6 | 0.0 |
| T013 | 107 | 20.3 | 2.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 17.5 | 0.0 |
| T014 | 22 | 19.2 | 1.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.8 | 0.0 | 0.0 | 17.4 | 0.0 |
| T015 | 14 | 4.8 | 2.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.6 | 0.0 |
| T016 | 23 | 13.6 | 2.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 11.5 | 0.0 |
| T017 | 16 | 6.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 6.0 | 0.0 |
| T018 | 13 | 8.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 8.7 | 0.0 |
| T019 | 13 | 5.7 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.6 | 3.6 | 0.0 |
| T020 | 10 | 6.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 6.1 | 0.0 |
| T021 | 18 | 7.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 7.7 | 0.0 |
| T022 | 3 | 2.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.0 | 0.0 |
| T023 | 10 | 8.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 8.3 | 0.0 |
| T024 | 9 | 8.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.9 | 0.0 | 0.0 | 6.2 | 0.0 |
| T025 | 25 | 8.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 8.8 | 0.0 |
| T026 | 7 | 4.2 | 1.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.4 | 0.0 |
| T027 | 32 | 9.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 9.2 | 0.0 |
| T028 | 30 | 9.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.0 | 0.0 | 8.4 | 0.0 |
| T030 | 10 | 3.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.9 | 0.0 |
| T031 | 16 | 4.6 | 2.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.0 | 0.0 |
| T046 | 10 | 8.6 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 8.3 | 0.0 |
| T047 | 16 | 3.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.2 | 0.0 | 0.0 | 1.5 | 0.0 |
| T039 | 15 | 4.9 | 3.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 | 0.0 | 1.1 | 0.0 |
| T049 | 15 | 4.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.7 | 0.0 | 0.0 | 3.1 | 0.0 |
| T034 | 3 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 |
| T041 | 13 | 1.3 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.9 | 0.0 |
| T038 | 42 | 7.3 | 1.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.6 | 0.0 | 0.0 | 1.8 | 0.0 |
| T042 | 2 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 |
| T040 | 22 | 5.8 | 1.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.5 | 0.0 | 0.0 | 1.5 | 0.0 |
| T037 | 10 | 4.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.4 | 0.0 | 0.0 | 2.7 | 0.0 |
| T035 | 18 | 7.0 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.5 | 0.0 | 0.0 | 3.2 | 0.0 |
| T036 | 13 | 5.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.7 | 0.0 | 0.0 | 3.7 | 0.0 |
| T044 | 11 | 4.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.0 | 0.0 | 4.1 | 0.0 |
| T045 | 22 | 7.9 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 4.0 | 0.0 | 0.0 | 3.5 | 0.0 |
| T029 | 43 | 259.1 | 3.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.8 | 0.0 | 0.0 | 253.4 | 0.0 |
| T048 | 6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T053 | 32 | 6.6 | 4.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.0 | 0.6 | 0.5 | 0.0 |
| T050 | 57 | 33.0 | 15.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 17.4 | 0.0 |
| T051 | 35 | 8.3 | 2.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.8 | 0.0 | 0.0 | 4.3 | 0.0 |
| T052 | 95 | 27.9 | 9.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 18.6 | 0.0 |
| T054 | 33 | 17.4 | 9.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 7.0 | 0.0 |
| T060 | 23 | 26.8 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 26.7 | 0.0 |
| T061 | 22 | 13.6 | 0.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.9 | 4.8 | 0.0 | 2.4 | 1.9 | 0.0 |
| T062 | 31 | 9.0 | 1.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 3.1 | 0.0 | 0.0 | 4.3 | 0.0 |
| T063 | 107 | 33.0 | 8.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.6 | 0.0 | 0.0 | 22.1 | 0.0 |
| T72 | 43 | 23.6 | 0.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 6.7 | 0.0 | 0.0 | 16.4 | 0.0 |
| T064 | 63 | 16.2 | 1.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 5.1 | 0.0 | 0.0 | 9.6 | 0.0 |
| T065 | 115 | 32.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.1 | 0.0 | 0.0 | 32.7 | 0.0 |
| T066 | 108 | 35.2 | 3.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.1 | 0.0 | 0.1 | 31.5 | 0.0 |
| T067 | 118 | 19.9 | 11.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 8.8 | 0.0 |
| T73 | 33 | 9.3 | 9.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.2 | 0.0 |
| T068 | 78 | 48.9 | 29.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 4.5 | 0.8 | 14.4 | 0.0 |
| T74 | 35 | 3.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 3.4 | 0.0 |
| T75 | 37 | 9.8 | 5.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 4.1 | 0.0 |
| T76 | 34 | 11.2 | 4.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 6.8 | 0.0 |
| T77 | 81 | 52.6 | 6.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 46.1 | 0.0 |
| T069 | 35 | 11.1 | 3.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 7.8 | 0.0 |
| T071 | 69 | 20.0 | 2.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 17.6 | 0.0 |
| T78 | 47 | 14.4 | 4.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 10.3 | 0.0 |
| T070 | 38 | 2.9 | 1.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.5 | 0.0 |
| T79 | 107 | 23.7 | 11.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 11.6 | 0.0 |
| T80 | 65 | 7.4 | 5.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.7 | 0.0 |
| T81 | 94 | 16.9 | 10.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.3 | 0.0 | 0.0 | 5.9 | 0.0 |
| T85 | 3 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 |
| T86 | 245 | 122.4 | 7.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.3 | 1.6 | 0.0 | 112.8 | 0.0 |
| T87 | 305 | 698.5 | 10.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.2 | 0.0 | 0.0 | 687.3 | 0.0 |
| T88 | 404 | 91.4 | 12.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.3 | 0.2 | 0.0 | 0.0 | 77.7 | 0.0 |
| T89 | 246 | 31.2 | 12.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.1 | 0.0 | 0.0 | 18.9 | 0.0 |
| T82 | 443 | 60.5 | 34.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.1 | 0.0 | 0.1 | 25.0 | 0.0 |
| T92 | 380 | 69.5 | 13.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.2 | 0.0 | 0.0 | 55.3 | 0.0 |
| T94 | 56 | 6.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.1 | 0.0 | 0.0 | 5.7 | 0.0 |
| T93 | 163 | 7.8 | 2.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.2 | 0.7 | 0.1 | 4.5 | 0.0 |
| T95 | 108 | 55.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.0 | 0.0 | 0.0 | 55.5 | 0.0 |
| T96 | 354 | 92.7 | 3.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.1 | 0.0 | 0.0 | 88.3 | 0.0 |
| T101 | 256 | 41.4 | 34.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.6 | 0.0 | 0.2 | 5.7 | 0.0 |
| T103 | 188 | 7.4 | 1.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.1 | 0.0 | 0.6 | 5.0 | 0.0 |
| T102 | 16 | 6.7 | 3.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.1 | 0.0 | 0.0 | 2.7 | 0.0 |
| T97 | 38 | 2.6 | 1.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 1.4 | 0.0 |
| T99 | 86 | 8.0 | 1.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.1 | 6.0 | 0.0 |
| T104 | 9 | 2.0 | 0.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 0.0 | 1.1 | 0.0 |
| T100 | 64 | 22.0 | 5.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 0.0 | 16.6 | 0.0 |
| T98 | 57 | 11.2 | 7.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 2.0 | 1.7 | 0.0 |
| T105 | 129 | 39.1 | 13.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 2.9 | 0.0 | 0.0 | 22.2 | 0.0 |
| T107 | 9 | 1.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.8 | 0.0 | 0.0 | 0.0 | 0.8 | 0.0 |
| T106 | 35 | 3.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.6 | 0.0 |
| T109 | 29 | 6.8 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 0.0 | 6.4 | 0.0 |
| T108 | 124 | 5.4 | 1.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.2 | 0.0 | 0.0 | 3.7 | 0.0 |
| T110 | 26 | 1.7 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 0.0 | 1.4 | 0.0 |
| T111 | 34 | 5.6 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.0 | 0.0 | 0.0 | 4.1 | 0.0 |
| T112 | 18 | 4.8 | 0.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.0 | 0.0 | 0.0 | 3.2 | 0.0 |
| T113 | 46 | 8.3 | 0.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 | 0.0 | 0.0 | 7.1 | 0.0 |
| T114 | 11 | 2.3 | 0.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.9 | 0.0 | 0.0 | 0.0 | 0.7 | 0.0 |
| T115 | 40 | 17.2 | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.9 | 0.0 | 0.0 | 0.0 | 15.4 | 0.0 |
| T116 | 46 | 12.5 | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.8 | 0.0 | 0.0 | 0.0 | 10.9 | 0.0 |
| T83 | 154 | 10.2 | 5.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 4.8 | 0.0 |
| T117 | 16 | 1.5 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.1 | 1.0 | 0.0 |
| T118 | 194 | 51.2 | 0.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.7 | 0.0 | 0.0 | 49.7 | 0.0 |
| T119 | 17 | 1.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.8 | 0.0 | 0.0 | 0.0 | 0.0 |
| T120 | 40 | 6.9 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.6 | 0.0 | 0.0 | 6.1 | 0.0 |
| T122 | 162 | 29.2 | 2.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.2 | 0.0 | 0.0 | 26.6 | 0.0 |
| T121 | 384 | 76.1 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.1 | 0.0 | 0.1 | 75.2 | 0.0 |
| T124 | 52 | 2.9 | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.1 | 0.0 | 0.0 | 1.8 | 0.0 |
| T125 | 40 | 1.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.2 | 0.0 |
| T126 | 30 | 0.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.0 | 0.0 | 0.2 | 0.0 |
| T91 | 165 | 12.3 | 3.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.2 | 0.0 | 0.1 | 8.2 | 0.0 |
| T127 | 451 | 12.6 | 3.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.3 | 0.0 | 0.0 | 9.1 | 0.0 |
| T129 | 173 | 8.3 | 5.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.2 | 0.0 | 0.0 | 2.4 | 0.0 |
| T130 | 86 | 3.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.1 | 0.0 | 0.0 | 3.3 | 0.0 |
| T134 | 203 | 17.9 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.1 | 0.0 | 0.0 | 17.4 | 0.0 |
| T131 | 274 | 23.6 | 7.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 0.2 | 16.1 | 0.0 |
| T141 | 18 | 3.5 | 2.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.7 | 0.0 | 0.0 | 0.1 | 0.0 |
| T132 | 152 | 11.3 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.6 | 0.0 | 0.0 | 10.3 | 0.0 |
| T133 | 84 | 7.9 | 3.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.8 | 0.0 | 0.0 | 3.6 | 0.0 |
| T136 | 134 | 5.6 | 2.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.7 | 0.0 | 0.0 | 2.4 | 0.0 |
| T139 | 143 | 21.3 | 4.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 16.8 | 0.0 |
| T135 | 212 | 8.4 | 4.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.1 | 0.1 | 0.1 | 3.3 | 0.0 |
| T137 | 196 | 11.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.2 | 0.0 | 0.0 | 10.8 | 0.0 |
| T142 | 260 | 18.2 | 5.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 1.2 | 0.3 | 0.2 | 11.0 | 0.0 |
| T143 | 181 | 23.5 | 11.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 11.8 | 0.0 |
| T144 | 191 | 19.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 19.0 | 0.0 |
| T145 | 397 | 29.0 | 7.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.8 | 0.0 | 0.0 | 20.5 | 0.0 |
| T146 | 504 | 83.8 | 4.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 79.1 | 0.0 |
| T159 | 52 | 1.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 1.1 | 0.0 | 0.1 | 0.2 | 0.0 |
| T161 | 144 | 3.4 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.7 | 0.0 | 0.0 | 2.3 | 0.0 |
| T147 | 410 | 60.5 | 1.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.9 | 0.0 | 0.0 | 58.1 | 0.0 |
| T162 | 28 | 7.0 | 1.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 1.1 | 0.0 | 0.0 | 4.2 | 0.0 |
| T138 | 293 | 26.9 | 9.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.8 | 0.1 | 0.0 | 16.1 | 0.0 |
| T148 | 460 | 66.0 | 1.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.8 | 0.0 | 0.3 | 0.0 | 63.5 | 0.0 |
| T163 | 13 | 2.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.7 | 0.0 | 0.0 | 1.4 | 0.0 |
| T149 | 439 | 46.9 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.7 | 0.0 | 0.0 | 45.3 | 0.0 |
| T164 | 260 | 33.1 | 6.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.7 | 0.0 | 0.0 | 26.0 | 0.0 |
| T165 | 260 | 23.9 | 10.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.7 | 0.0 | 0.0 | 12.8 | 0.0 |
| T166 | 296 | 18.3 | 0.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 2.6 | 0.0 | 0.0 | 14.7 | 0.0 |
| T160 | 403 | 83.4 | 3.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.6 | 0.0 | 0.0 | 79.4 | 0.0 |
| T167 | 1121 | 159.9 | 1.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.7 | 0.0 | 0.0 | 157.1 | 0.0 |
| T168 | 203 | 18.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.7 | 0.0 | 0.0 | 17.3 | 0.0 |
| T169 | 178 | 37.0 | 4.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.7 | 0.0 | 0.0 | 31.2 | 0.0 |
| T170 | 210 | 15.4 | 1.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 13.8 | 0.0 |
| T172 | 24 | 1.6 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.3 | 0.0 |
| T173 | 93 | 4.1 | 2.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.0 | 0.0 | 1.1 | 0.0 |
| T174 | 179 | 15.9 | 1.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 14.2 | 0.0 |
| T175 | 370 | 33.9 | 18.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 15.6 | 0.0 |
| T176 | 154 | 2.3 | 0.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.0 | 0.0 | 0.8 | 0.0 |
| T178 | 238 | 24.5 | 6.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 18.5 | 0.0 |
| T150 | 682 | 90.7 | 15.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 74.7 | 0.0 |
| T151 | 399 | 29.8 | 8.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 21.0 | 0.0 |
| T180 | 157 | 18.9 | 4.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 | 0.0 | 14.5 | 0.0 |
| T182 | 1160 | 63.0 | 13.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.0 | 3.2 | 2.6 | 0.0 | 43.3 | 0.0 |
| T183 | 141 | 8.2 | 4.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.5 | 0.0 |
| T184 | 309 | 16.0 | 2.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 12.9 | 0.0 |
| T188 | 253 | 19.5 | 7.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.0 | 0.0 | 11.9 | 0.0 |
| T189 | 107 | 6.4 | 2.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.0 | 0.0 | 3.6 | 0.0 |
| T190 | 78 | 2.2 | 1.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.1 | 0.0 | 0.5 | 0.0 |
| T191 | 142 | 7.3 | 3.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.1 | 0.0 | 3.3 | 0.0 |
| T192 | 168 | 13.3 | 3.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.8 | 0.0 | 0.3 | 0.1 | 0.0 | 8.9 | 0.0 |
| T193 | 177 | 21.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 21.1 | 0.0 |
| T194 | 397 | 46.7 | 1.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.3 | 0.0 | 0.0 | 42.1 | 0.0 |
| T185 | 215 | 42.5 | 6.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 36.1 | 0.0 |
| T186 | 115 | 2.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 2.8 | 0.0 |
| T196 | 135 | 3.9 | 2.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 1.6 | 0.0 |
| T187 | 276 | 15.9 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 6.4 | 0.3 | 0.0 | 9.2 | 0.0 |
| T195 | 151 | 24.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.2 | 0.0 | 24.6 | 0.0 |
| T198 | 220 | 5.9 | 0.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 5.2 | 0.0 |
| T199 | 4 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 |
| T200 | 7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T201 | 111 | 2.9 | 1.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 1.0 | 0.0 |
| T202 | 496 | 57.9 | 9.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.1 | 0.0 | 47.5 | 0.0 |
| T204 | 202 | 21.9 | 6.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 15.9 | 0.0 |
| T207 | 107 | 12.4 | 9.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.7 | 0.0 |
| T205 | 189 | 28.5 | 9.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 19.0 | 0.0 |
| T206 | 75 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.0 |
| T208 | 81 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.0 |
| T152 | 512 | 29.5 | 7.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.3 | 0.1 | 0.0 | 20.8 | 0.0 |
| T209 | 208 | 14.3 | 8.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 5.7 | 0.0 |
| T156 | 68 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 |
| T210 | 34 | 3.8 | 3.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.1 | 0.0 | 0.2 | 0.0 |
| T211 | 104 | 6.5 | 5.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.2 | 0.0 |
| T212 | 219 | 9.8 | 4.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 5.4 | 0.0 |
| T213 | 205 | 6.7 | 5.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 1.3 | 0.0 |
| T157 | 50 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 |
| T218 | 174 | 4.9 | 3.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 1.1 | 0.0 |
| T223 | 155 | 5.9 | 4.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.1 | 0.0 | 1.6 | 0.0 |
| T219 | 17 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.1 | 0.0 |
| T224 | 176 | 7.8 | 4.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 | 0.2 | 0.0 | 0.0 | 2.6 | 0.0 |
| T220 | 261 | 8.3 | 3.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.1 | 0.1 | 0.0 | 4.4 | 0.0 |
| T227 | 139 | 36.8 | 11.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 25.1 | 0.0 |
| T225 | 133 | 4.1 | 0.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.4 | 0.0 |
| T221 | 365 | 24.9 | 8.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.0 | 0.1 | 0.7 | 0.0 | 15.0 | 0.0 |
| T229 | 61 | 14.2 | 9.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 4.8 | 0.0 |
| T222 | 215 | 12.1 | 3.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 6.0 | 0.0 | 2.9 | 0.0 |
| T230 | 221 | 7.1 | 3.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.1 | 0.0 | 3.3 | 0.0 |
| T231 | 187 | 8.8 | 5.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.2 | 0.0 |
| T232 | 222 | 8.9 | 5.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.6 | 0.0 |
| T233 | 63 | 2.8 | 1.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.5 | 0.0 |
| T226 | 183 | 6.8 | 4.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.1 | 0.0 | 0.0 | 1.7 | 0.0 |
| T234 | 85 | 8.8 | 6.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.7 | 0.0 |
| T237 | 128 | 5.4 | 4.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.2 | 1.2 | 0.0 |
| T236 | 249 | 11.9 | 11.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.0 | 0.0 | 0.4 | 0.0 |
| T239 | 99 | 4.7 | 3.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.0 | 0.1 | 0.0 | 0.0 | 0.2 | 0.0 |
| T238 | 344 | 23.8 | 17.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 | 0.0 | 6.4 | 0.0 |
| T242 | 116 | 20.4 | 5.4 | 2.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.9 | 0.0 | 0.0 | 11.5 | 12.0 |
| T241 | 368 | 88.4 | 21.4 | 15.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.8 | 0.0 | 0.3 | 50.8 | 70.8 |
| T244 | 242 | 162.3 | 75.7 | 3.1 | 0.0 | 0.0 | 0.0 | 27.0 | 8.5 | 10.6 | 0.0 | 0.2 | 37.2 | 151.1 |
| T158 | 334 | 141.3 | 62.7 | 20.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.0 | 2.0 | 55.0 | 120.9 |
| T203 | 173 | 81.8 | 37.5 | 6.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 | 1.4 | 35.7 | 68.4 |
| T216 | 101 | 101.3 | 4.0 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 96.7 | 81.1 |
| T240 | 156 | 36.8 | 16.2 | 3.9 | 0.0 | 0.0 | 0.0 | 1.1 | 0.0 | 3.6 | 0.0 | 0.3 | 11.7 | 16.4 |
| T243 | 147 | 12.0 | 6.6 | 2.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.0 | 0.0 | 2.2 | 9.0 |
| T235 | 146 | 30.4 | 9.1 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.5 | 0.0 | 0.1 | 18.4 | 20.4 |
| T197 | 379 | 272.5 | 8.3 | 6.0 | 0.0 | 0.0 | 0.0 | 4.9 | 16.4 | 10.4 | 0.2 | 0.5 | 225.9 | 183.1 |
| T228 | 60 | 5.9 | 3.3 | 1.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 | 0.0 | 0.4 | 5.0 |
| T250 | 304 | 116.6 | 7.2 | 5.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 5.7 | 0.0 | 0.0 | 98.4 | 99.2 |
| T248 | 180 | 8.1 | 2.8 | 1.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.1 | 0.0 | 0.0 | 1.3 | 4.9 |
| T253 | 71 | 7.9 | 2.6 | 2.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.0 | 0.0 | 2.1 | 3.9 |
| T251 | 80 | 4.7 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 4.1 | 4.2 |
| T246 | 54 | 1.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.1 | 0.0 | 1.0 | 0.0 |
| T249 | 232 | 19.3 | 2.8 | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 7.1 | 0.1 | 0.2 | 8.2 | 14.3 |
| T247 | 531 | 58.7 | 15.5 | 7.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 14.7 | 0.0 | 0.0 | 20.9 | 33.1 |
| T265 | 339 | 23.7 | 12.4 | 3.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.6 | 0.0 | 0.2 | 3.6 | 13.7 |
| T273 | 119 | 8.0 | 1.8 | 1.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 5.1 | 3.9 |
| T258 | 211 | 34.9 | 14.9 | 9.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.7 | 0.0 | 0.0 | 9.8 | 29.9 |
| T254 | 252 | 128.6 | 4.6 | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.1 | 0.0 | 0.2 | 119.8 | 124.2 |
| T262 | 2 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 |
| T263 | 108 | 66.2 | 21.2 | 1.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.7 | 0.0 | 0.0 | 41.6 | 61.4 |
| T271 | 55 | 6.8 | 1.8 | 4.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.7 | 0.0 | 0.0 | 0.4 | 5.1 |
| T264 | 42 | 14.4 | 2.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.0 | 0.0 | 11.2 | 12.5 |
| T274 | 555 | 105.9 | 9.4 | 5.9 | 0.0 | 0.0 | 0.0 | 6.2 | 0.0 | 5.6 | 0.6 | 0.2 | 78.0 | 41.9 |
| T261 | 743 | 112.2 | 4.9 | 7.7 | 0.0 | 0.0 | 0.0 | 5.4 | 0.0 | 16.0 | 1.9 | 0.2 | 76.2 | 60.7 |
| T252 | 189 | 22.9 | 5.4 | 2.3 | 0.0 | 0.0 | 0.0 | 1.1 | 6.9 | 2.5 | 0.2 | 0.0 | 4.3 | 8.3 |
| T259 | 261 | 19.9 | 5.9 | 4.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.0 | 0.1 | 0.0 | 6.2 | 10.4 |
| T275 | 471 | 130.3 | 2.5 | 1.8 | 0.0 | 0.0 | 0.0 | 0.8 | 0.0 | 1.6 | 0.0 | 0.1 | 123.5 | 102.3 |
| T260 | 350 | 115.8 | 1.5 | 2.2 | 0.0 | 0.0 | 0.3 | 1.0 | 5.9 | 6.1 | 0.0 | 0.1 | 98.7 | 103.6 |
| T289 | 988 | 273.6 | 5.2 | 8.8 | 0.0 | 2.6 | 0.3 | 5.5 | 0.0 | 73.0 | 43.5 | 0.1 | 134.8 | 132.8 |
| T292 | 325 | 105.3 | 14.0 | 5.3 | 0.0 | 0.4 | 0.2 | 0.3 | 0.0 | 2.1 | 0.0 | 0.0 | 83.0 | 81.6 |
| T303 | 459 | 66.0 | 1.6 | 3.7 | 0.0 | 0.0 | 0.1 | 0.3 | 0.0 | 2.8 | 0.2 | 0.0 | 57.3 | 40.7 |
| T302 | 929 | 310.9 | 12.4 | 11.0 | 0.0 | 3.1 | 0.3 | 11.9 | 0.0 | 71.5 | 50.5 | 0.0 | 150.2 | 163.8 |
| T305 | 2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T312 | 467 | 153.0 | 4.5 | 2.8 | 0.0 | 1.3 | 0.6 | 13.3 | 22.4 | 7.4 | 59.5 | 0.2 | 41.1 | 54.6 |
| T317 | 318 | 203.6 | 2.6 | 3.1 | 0.0 | 3.8 | 0.2 | 1.0 | 0.0 | 36.2 | 26.0 | 0.1 | 130.7 | 82.5 |
| T320 | 57 | 1.7 | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 | 0.1 | 0.3 | 0.0 |
| T330 | 434 | 242.0 | 1.1 | 0.3 | 0.0 | 0.0 | 0.2 | 0.6 | 0.0 | 12.2 | 0.5 | 0.1 | 227.1 | 222.8 |
| T333 | 78 | 6.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.8 | 1.7 | 0.0 | 1.3 | 0.0 |
| T328 | 563 | 111.4 | 6.0 | 4.6 | 0.0 | 1.4 | 0.7 | 2.9 | 4.4 | 56.8 | 7.3 | 0.3 | 27.0 | 20.3 |
| T340 | 98 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.2 | 0.0 |
| T341 | 417 | 71.3 | 1.7 | 4.2 | 0.0 | 2.0 | 0.3 | 1.3 | 1.1 | 1.2 | 0.0 | 0.1 | 59.5 | 61.9 |
| T350 | 2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T342 | 353 | 102.4 | 1.8 | 1.5 | 0.0 | 1.0 | 0.0 | 0.0 | 0.0 | 25.3 | 12.2 | 0.2 | 60.3 | 51.4 |
| T349 | 103 | 1.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.7 | 0.0 | 0.0 | 0.4 | 0.0 |
| T351 | 1479 | 131.6 | 18.1 | 10.5 | 0.0 | 4.6 | 0.5 | 20.7 | 11.4 | 6.4 | 1.8 | 0.8 | 56.7 | 93.8 |
| T367 | 45 | 5.8 | 3.5 | 1.4 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 4.8 |
| T358 | 785 | 261.2 | 4.1 | 8.1 | 0.0 | 1.3 | 0.2 | 0.0 | 0.0 | 67.6 | 44.8 | 0.1 | 135.0 | 90.7 |
| T377 | 366 | 257.2 | 15.5 | 5.5 | 0.0 | 0.9 | 0.0 | 0.0 | 0.4 | 135.4 | 50.7 | 0.2 | 48.4 | 65.2 |
| T379 | 4 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 |
| T383 | 1012 | 193.2 | 20.1 | 13.8 | 0.0 | 7.1 | 0.5 | 13.7 | 1.4 | 5.4 | 0.0 | 0.1 | 131.1 | 147.4 |
| T384 | 149 | 5.9 | 2.5 | 2.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.7 |
| T391 | 11 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 |
| T371 | 1646 | 542.3 | 1.4 | 1.1 | 0.0 | 0.9 | 0.1 | 0.3 | 1.2 | 51.8 | 62.9 | 0.1 | 422.6 | 337.5 |
| T375 | 631 | 131.2 | 5.6 | 6.8 | 0.0 | 0.0 | 0.6 | 1.5 | 1.2 | 2.0 | 0.3 | 0.0 | 113.1 | 25.6 |
| T402 | 8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T401 | 25 | 1.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.4 | 0.0 |
| T394 | 41 | 1.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.0 |
| T399 | 159 | 118.9 | 1.7 | 0.7 | 0.0 | 0.0 | 0.0 | 0.3 | 1.2 | 23.0 | 0.0 | 0.1 | 91.8 | 94.1 |
| T409 | 184 | 12.3 | 0.6 | 0.0 | 0.0 | 0.0 | 0.0 | 3.0 | 0.0 | 3.5 | 0.4 | 0.0 | 4.8 | 3.6 |
| T403 | 34 | 0.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.0 |
| T407 | 13 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T415 | 110 | 6.1 | 1.6 | 1.0 | 0.0 | 0.0 | 0.0 | 1.2 | 1.4 | 0.5 | 0.0 | 0.0 | 0.5 | 3.4 |
| T416 | 97 | 0.7 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 0.4 | 0.0 |
| T419 | 101 | 4.5 | 1.5 | 1.1 | 0.0 | 0.0 | 0.1 | 0.2 | 1.1 | 0.1 | 0.0 | 0.0 | 0.3 | 2.1 |
| T421 | 236 | 3.2 | 0.4 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 2.6 | 0.3 |
| T424 | 61 | 4.6 | 1.1 | 0.6 | 0.0 | 0.5 | 0.0 | 0.0 | 0.4 | 0.6 | 0.0 | 0.0 | 1.4 | 2.3 |
| T423 | 215 | 40.4 | 28.7 | 1.9 | 0.0 | 0.9 | 0.0 | 0.1 | 3.2 | 0.5 | 0.0 | 0.0 | 5.2 | 19.8 |
| T418 | 145 | 49.0 | 1.7 | 1.0 | 0.0 | 0.4 | 0.0 | 0.0 | 3.2 | 0.4 | 0.0 | 0.0 | 42.2 | 41.5 |
| T422 | 95 | 63.0 | 0.9 | 0.2 | 0.0 | 0.0 | 0.0 | 1.5 | 13.9 | 23.8 | 20.4 | 0.0 | 2.4 | 15.8 |
| T420 | 175 | 11.4 | 5.6 | 2.9 | 0.0 | 0.6 | 0.2 | 0.1 | 0.9 | 0.7 | 0.0 | 0.0 | 0.5 | 2.6 |
| T426 | 678 | 344.1 | 4.7 | 0.5 | 0.0 | 0.0 | 7.0 | 0.3 | 0.0 | 103.3 | 38.2 | 0.2 | 189.9 | 184.8 |
| T427 | 256 | 129.1 | 8.6 | 3.0 | 0.0 | 0.7 | 0.2 | 0.2 | 0.8 | 46.4 | 12.7 | 0.0 | 56.5 | 60.7 |
| T429 | 258 | 25.3 | 7.7 | 4.1 | 0.0 | 0.0 | 0.3 | 0.2 | 1.0 | 0.3 | 0.0 | 0.0 | 11.7 | 8.9 |
| T430 | 334 | 221.6 | 1.3 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 71.1 | 33.5 | 0.0 | 115.4 | 103.3 |
| T432 | 270 | 70.2 | 10.1 | 4.0 | 0.0 | 0.0 | 21.7 | 0.4 | 0.8 | 2.5 | 0.0 | 0.0 | 30.7 | 44.4 |
| T431 | 128 | 7.0 | 3.0 | 1.2 | 0.0 | 0.0 | 0.2 | 0.1 | 0.6 | 1.1 | 0.0 | 0.0 | 0.7 | 3.0 |
| T433 | 137 | 18.0 | 2.5 | 1.6 | 0.0 | 0.0 | 0.3 | 0.2 | 0.7 | 0.7 | 0.0 | 0.0 | 12.0 | 11.7 |
| T434 | 173 | 21.4 | 2.2 | 2.2 | 0.0 | 0.3 | 1.9 | 1.2 | 0.6 | 1.2 | 0.0 | 0.0 | 11.8 | 8.7 |
| T435 | 288 | 87.4 | 2.6 | 2.2 | 0.0 | 0.0 | 2.1 | 0.4 | 0.8 | 25.5 | 9.2 | 0.0 | 44.7 | 44.9 |
| T436 | 15 | 5.3 | 1.5 | 0.0 | 0.0 | 0.0 | 0.1 | 0.1 | 0.8 | 1.3 | 0.0 | 1.4 | 0.2 | 0.9 |
| T417 | 250 | 51.9 | 14.6 | 6.7 | 0.0 | 1.0 | 4.0 | 2.1 | 1.4 | 0.8 | 1.4 | 0.1 | 20.0 | 36.9 |
| T439 | 76 | 16.9 | 3.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 6.0 | 0.0 | 0.0 | 7.1 | 9.1 |
| T374 | 2 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 |
| all | 52826 | 11005.7 | 1376.4 | 257.3 | 0.0 | 34.8 | 43.1 | 136.9 | 140.6 | 1088.8 | 499.4 | 22.4 | 7406.2 | 3856.5 |

runs: 52826 Bash calls of every session and agent (861 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 597 refused before running; phases tied to no run: 1142 (232.4 min)


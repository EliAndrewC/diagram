# Feature 521's archive searches - the commands

Load this file when: `launch.md` says the hold is OFF and a search of this feature is owed.

The hold, how each is run (alone, under the lock) and each one's state are in `launch.md`.

In `TERMS`, `;` parts one set from the next and every word of a set joined by `|` is REQUIRED. The Japanese and Chinese words are what is searched for; the search briefs give the reading and meaning of the chief ones.

Queue A:

Queue A:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=521a-1 Q="what a fortune-teller's reading and a yin-yang diviner's choice of an auspicious day cost" Q_JA="占いの見料、陰陽師の日取り・方位鑑定の謝礼" Q_ZH="算命、擇日的謝金" TERMS="陰陽師|謝礼;日取|謝礼;売卜|文;易者|見料;方位|見料;算命|文;擇日|謝;fortune-teller|cash;lucky day|fee"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=521a-2 Q="what a geomancer charged to site a house or a grave" Q_JA="家相見・方位鑑定の謝礼、家相図の代金" Q_ZH="風水先生、地師看陽宅、擇墓地的謝儀價銀" TERMS="家相|謝礼;家相|両;家相図|代;地師|謝;風水|謝儀;堪輿|兩;葬地|地師;geomancer|dollars;geomancer|fee"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=521a-3 Q="what a marriage go-between was given, by class, as a sum or a share of the dowry" Q_JA="仲人・媒酌人への謝礼、持参金の十分一" Q_ZH="媒人謝禮、媒錢，占聘金幾分" TERMS="仲人|謝礼;媒酌|礼金;持参金|十分一;仲人|一割;媒人|謝;媒錢|兩;媒人|文;matchmaker|fee;go-between|dowry"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=521a-4 Q="what an employment broker took for placing a servant or laborer, from which side, and as what share of the wage" Q_JA="口入屋・人宿の口銭、判賃、周旋料、給金の何割" Q_ZH="牙婆、薦頭介紹傭工的佣金，占工價幾成" TERMS="口入|判賃;人宿|判賃;口入料|給金;奉公人|口銭;肝煎|給金;薦頭|工錢;牙婆|銀;servant|broker fee"
```

Queue B:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=521b-1 Q="what the authorities paid for information leading to an arrest and for capturing a criminal, by the crime" Q_JA="訴人への褒美、盗賊・火付・人殺しの召捕り褒美の額" Q_ZH="緝拿盜賊、告發的賞銀、賞格" TERMS="訴人|褒美;褒美|銀;高札|褒美;火付|褒美;召捕|褒美;懸賞|銀;賞格|兩;緝獲|賞銀;reward|informer;reward|capture"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=521b-2 Q="what kidnap ransoms were in recorded cases, by the victim's class" Q_JA="身代金、人質・捕虜の買戻しの額、かどわかし" Q_ZH="擄人勒贖的贖銀，海盜、土匪綁票" TERMS="勒贖|兩;勒贖|元;擄人|贖;海盜|贖;捕虜|貫文;身代|買戻;人取|貫;ransom|pirates;ransom|dollars"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=521b-3 Q="what a town's night watchman earned and what a ward paid a year for its watch box and fire watch, per household" Q_JA="番人・木戸番の給金、自身番・火の番の町入用、一軒あたり" Q_ZH="更夫工食、打更錢，每戶攤派" TERMS="番人|給金;木戸番|給;自身番|入用;番太|給;火之番|給;垣外番|銀;更夫|工食;打更|錢;watchman|wages"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=521b-4 Q="how magistrates' informal helpers and thief-takers were paid, and by whom" Q_JA="岡っ引・目明しの給金、同心からの手当、引合の礼金" Q_ZH="捕役、線人的工食與規費" TERMS="岡引|給;目明|給;目明し|扶持;手先|小遣;道案内|給;引合|礼金;捕役|工食;okappiki|paid;runner|fees"
```

Queue C, first half:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=521c-1 Q="what dried sardines, oil cake and bean cake cost as fertilizer, and how much went onto a tan of rice or cotton in a year" Q_JA="干鰯・油粕の値段と、米・綿一反あたりの肥料代・投入量" Q_ZH="豆餅價錢，每畝用肥、肥料錢" TERMS="干鰯|一反;肥料|一反;油粕|匁;木綿|肥代;綿作|干鰯;豆餅|每畝;豆餅|文;肥料|畝;fertilizer|tan;bean cake|mu"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=521c-2 Q="what farmers paid towns for night soil, per household or per boatload, and who collected the money" Q_JA="下肥代、一軒一年・一艘あたりの値段と受取人" Q_ZH="糞價、每船每擔，挑糞錢" TERMS="下肥|代金;下肥|一艘;下肥|一ヶ年;屎尿|代銀;肥船|両;下掃除|代;糞|每擔;糞|船;night soil|price;night soil|boat"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=521c-3 Q="what the seed rice and the cotton seed for a tan cost" Q_JA="種籾一反あたりの量と代金、綿種の値段" Q_ZH="每畝稻種、棉籽的用量與價錢" TERMS="種籾|一反;籾種|一反;種籾|升;綿種|一反;綿実|匁;種貸|利;稻種|每畝;棉種|斤;seed rice|tan"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=521c-4 Q="what hiring an ox or a horse with its driver for a day of plowing cost" Q_JA="牛耕・代掻きの賃銭、牛馬の一日の雇い賃、鞍下牛の小作料" Q_ZH="雇牛耕田每日每畝的價錢、牛租" TERMS="代掻|賃;牛|賃銭;牛耕|一反;雇牛|銀;鞍下牛|米;牛租|石;耕牛|雇;hire|ox plowing;buffalo|hire"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=521c-5 Q="what a plow or cart ox and a water buffalo cost, and its keep for a year" Q_JA="農耕牛・車牛の値段と一年の飼料代" Q_ZH="耕牛、水牛的價銀，每年餵養之費" TERMS="牛|代銀;牛|売券;牛市|匁;耕作牛|両;車牛|代;牛|飼料;耕牛|兩;水牛|價;養牛|每年;ox|taels"
```

Queue C, second half:

```
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=521d-1 Q="what a laying hen and eggs cost, and who ate eggs" Q_JA="鶏・鶏卵の値段、玉子を食べた人々" Q_ZH="雞、雞蛋的價錢" TERMS="玉子|文;鶏卵|文;鶏卵|匁;鶏|代;庭鳥|文;雞蛋|文;雞|每隻;eggs|mon;eggs|cash"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=521d-2 Q="what a guard dog, a hunting dog and a lapdog cost" Q_JA="番犬・猟犬・狆の値段と飼育代" Q_ZH="獵犬、看家狗、哈巴狗的價錢" TERMS="狆|両;狆|代金;犬|代銀;猟犬|両;鷹犬|代;犬|養育金;哈巴狗|兩;獵犬|價;lapdog|dollars"
make research-search LIMIT=500 RECORD_LIMIT=200 KEY=521d-3 Q="what a trained hawk cost, its keeper's wage and its feed, and who was allowed to hunt with one" Q_JA="鷹の値段、鷹匠の給禄、餌代、鷹狩を許された者" Q_ZH="獵鷹的價銀、養鷹之費、鷹戶折銀" TERMS="鷹|代金;鷹|両;巣鷹|褒美;鷹匠|扶持;鷹|餌代;餌鳥|代;鷹場|免;海東青|銀;鷹戶|折;hawk|price"
```

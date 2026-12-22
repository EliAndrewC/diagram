<!-- page-load: kind=check -->
# Brief - feature 488, session S0C: the archive searches pass c left unfinished (T08)

You are a FRESH session for one job: finish three searches of our own archive for the street food and fruit questions (diagram#31). You write no question, no registry entry and no reply. Work in this tree (`/diagram/.worktrees/pages3`, the third pages tree: where any rule you were given names `/diagram/.worktrees/pages`, read this tree). Other queues of this feature run beside you in trees of their own: edit nothing outside this one.

**Why.** Pass c (`specs/488-money-horses-arms-street-food/passes/c-street-food-1-stall-food-japan.md`, `-2-stall-food-china-and-stall-keepers.md`, `-3-fruit-and-leads.md`) searched the archive under three keys and stopped early when the search was killed for memory, each with sources unprinted (its last lead).

## The job

1. Read the pass files, for what the searches already found and which sources the pass opened. The searches' own words, from the pass's session log, are below: use them as they stand.
2. For each key in turn, in the order below, run the command. Under a KEY a call never prints a source it has already shown, but a key's list lapses after a day, so the pass's own batches will print again: leave out what the pass files already read. Ask for the rest in one large batch, `LIMIT=500 RECORD_LIMIT=200`, as queue 1's session did (one load of the model a key, and it was not killed); then call the key once more, and go on until a call prints no new source. Send each output to a file in your scratchpad and read it there.
3. ONE ARCHIVE SEARCH RUNS AT A TIME ON THIS MACHINE (its model takes 1.1 to 1.4 GB; several research sessions run at once today). Run every `make research-search` and `make semantic-find` under `flock /home/agent/.cache/l7r-archive-search.lock`, as the commands below do, never two of your own together. Another queue's search may hold the lock for some minutes: that is a wait, not a fault. Where a guard refuses `flock`, run it without and say so in the file. Run each search in the background and wait for its notice (the first in a tree may also build the search program), never under a timeout.
4. If a search is killed for memory, do not start it again at the same size: record how far it came, and go on.
5. Read what bears as the pass read it: the passage itself, its place and its date. Scan each printed source's full text (`/diagram/.tooling/source-archive/<hash>/`) for the words beside a price, a wage or a count, and read the passages found. Say in the file how the sources were read; a scan is not a reading end to end. A garbled text layer is read on its page image.
6. Write `specs/488-money-horses-arms-street-food/passes/c-street-food-4-archive-followup.md`: for each key, every batch read with its count and what is left, each bearing source with its key or address and archive hash, its verbatim passage (with a translation marked as one), place, date, its limits, and which of the issue's questions it bears on; what stays SILENT; and the leads not tried. Mark every sum of your own "(arithmetic)". These are leads for session S3, not citations. Never edit the pass files. Keep it under 20,000 bytes, or cut it into two parts at a heading.
7. Tick nothing. Commit in this tree, the message opening `488: `, and end. Do not push. Your last message is one paragraph.

## The searches

**KEY=488c-streetfood** (Q1; 44 sources unprinted, 2026-12-14):

```
flock /home/agent/.cache/l7r-archive-search.lock make research-search LIMIT=500 RECORD_LIMIT=200 KEY=488c-streetfood Q="What did street food cost in Edo: soba or udon from a night stall, rice balls, grilled eel, tempura, dumplings, roasted sweet potatoes, a meal at a cheap eating house" Q_JA="江戸の屋台 そば うどん 一杯 十六文 天ぷら 鰻 団子 焼芋 一膳飯屋 値段" Q_ZH="清代北京 小吃 价格 饭馆 一碗 面 文 钱" TERMS="soba|蕎麦|そば|二八;udon|うどん|饂飩;tempura|天麩羅|天ぷら;団子|dango;焼芋|焼き芋|sweet potato;一膳飯|煮売|nimeshi;屋台|振売|棒手振|peddler;小吃|饭馆|面馆"
```

**KEY=488c-fruit** (Q3; 74 unprinted):

```
flock /home/agent/.cache/l7r-archive-search.lock make research-search LIMIT=500 RECORD_LIMIT=200 KEY=488c-fruit Q="What did fruit cost in Edo-period towns from peddlers and greengrocers: persimmons, pears, mandarin oranges, peaches, melons, by the piece and season" Q_JA="江戸時代 水菓子 八百屋 振売 柿 梨 蜜柑 桃 西瓜 真桑瓜 値段 一つ 文" Q_ZH="清代 水果 价格 柿子 梨 橘 桃 西瓜 每个 文 小贩" TERMS="水菓子|mizugashi;八百屋|yaoya|greengrocer;柿|persimmon;蜜柑|mikan|mandarin;西瓜|watermelon;梨|pear;真桑|瓜;水果|果子|鲜果;橘|柑"
```

**KEY=488c-trade** (Q2; 62 unprinted):

```
flock /home/agent/.cache/l7r-archive-search.lock make research-search LIMIT=500 RECORD_LIMIT=200 KEY=488c-trade Q="How much did an Edo street peddler or food stall keeper take in a day and keep after costs; how many bowls a soba stand sold a night" Q_JA="棒手振 一日の売上 儲け 元手 夜鷹そば 一晩 何杯 屋台 稼ぎ" Q_ZH="清代 小贩 每日 收入 本钱 摆摊 卖 一天 赚" TERMS="棒手振|振売|bote;元手|元銭|資本;売上|稼ぎ|儲;夜鷹|夜鳴|夜蕎麦;小贩|摊贩|货郎;本钱|赚"
```

**What the pass left SILENT, so what to look for hardest:** rice balls; grilled fish on a skewer; dango; a sweet potato by the portion; tempura by the skewer; a soba stand's portions a night; a food stall's takings, costs, charcoal and rent; Beijing and Yangzi street food by the portion; Edo and Osaka fruit by the piece or the dozen, and how its price moved with the season; who sold fruit in Peking.

**One source by hand.** `oishi-1966-tenpo13-bukka-kakiage` (`/diagram/.tooling/source-archive/gm-copies/keizai_2_2_69_128.pdf`), the Edo price returns of 1842: its text layer is garbled, so no search can clear it, and the pass did not open its returns (14), (25), (28), (36), (38), (41) to (43), (49) and (54). Open their name pages as page images, say what each prices, and give any food or fruit row, the name and the price pages both read. (Return (38) is straw, read by queue 1's session.) It also names (19), はんぺん by the piece.

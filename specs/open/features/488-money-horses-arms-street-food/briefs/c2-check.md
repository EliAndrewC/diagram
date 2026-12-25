<!-- page-load: kind=check -->
# Brief - feature 488, session C2: check and apply

You are a FRESH session for one feature's record checks. This brief is the whole of what you need. Work in this tree (`/diagram/.worktrees/pages`, the pages tree). The research record's `CLAUDE.md` applies to you above all.

**One archive search at a time on this machine** (its model takes 1.1 to 1.4 GB; several research sessions run at once today): run every `make research-search` and `make semantic-find` as `flock /home/agent/.cache/l7r-archive-search.lock make ...`, never two of your own together; where a guard refuses `flock`, run it without and say so in the handoff.

**You run beside other queues of this feature.** Queue 1 (horses, diagram#29) works in `/diagram/.worktrees/pages2`, queue 2 (swords and armor, #30) in `/diagram/.worktrees/pages`, queue 3 (street food and fruit, #31) in `/diagram/.worktrees/pages3`. You are queue 2: you write in `/diagram/.worktrees/pages` alone. The others' files may be read there, never edited. Two rules keep the trees from colliding:

1. **Pages and entries that are not yours.** Never edit one of these, not a word, a note or a `Used for:` line; a change one needs goes in your handoff, under a line `FOR THE MERGE:`, with the file and the exact words.
   - Queue 1's questions: `0369-what-did-a-farm-horse-or-packhorse-cost`, `0370-what-did-a-samurais-horse-or-a-war-horse-cost`, `0371-what-did-a-horse-cost-to-keep-for-a-year`, `0372-how-many-years-did-a-horse-work-and-what-was-an-old-one-worth`, any it splits off them, and every registry entry it reserves (Kudo, the msystem blog, note.com's Tenmabayashi page, Kawamoto, Kubota 2016, the Kanehira review, Dai 2024, Huc's Travels in Tartary, 清史稿 卷141, kotobank 馬飼料, Yamamoto's Tokaido fares, Kanazawa 2022).
   - Existing entries queue 1 may bring up to date: `abele-2018-kawata`, `michie-siberian-overland`, `rockhill-1891-land-of-the-lamas`, `mingshi-80-chafa`, `timkovski-1827-travels-vol2`, `oishi-1966-tenpo13-bukka-kakiage`, `zhifangdian-zhenjiang-arrows`, `qingshigao-124-qianfa`, `staunton-1797-embassy`, `hoofcare-japanese-hoof-sandals`, `pingyao-yamen`, `visitbeijing-jimingyi`, `jimingyi-visitbeijing`, `nishitani-2023-chusei-nogyo`, `fortune-1843`, `yang-2013-hankou-copper`.
   - Queue 3's: the three street food and fruit questions it reserves, its new entries, and these existing ones: `takabe-2012-tokoname-ryutsu`, `handa-museum-otsukawa-1842-prices`, `nichimen-soba-shinagaki`, `kobayashi-2017-kahei-shi`, `tanigama-2014-edo-sumo`, `muraoka-edo-izakaya`, `boj-imes-edo-ichiryo`, `nippon-com-2020-botefuri-morisada`, `nippon-com-2020-sushi-morisada`, `nerima-kushi-meisaicho`, `feng-erkang-2010-xiaoyezhu`, `ruiju-kinsei-fuzokushi-jo`, `ruiju-kinsei-fuzokushi-ge`, `morisada-manko-4-ndl`.
   - The shared wage and rate pages, no queue's: 0250, 0257, 0275, 0287, and the entries they rest on (`bassino-ma-2005`, `gao-shouxian-jiuqing-wuliao`).
   - Feature 487's: 0360 to 0368.
   Any other EXISTING question or registry entry: before you edit it, `git -C <each other tree> status --short -- <the file>` and `git -C <each other tree> log --oneline staging..HEAD -- <the file>`; where either prints a line, another queue holds it, and your change goes in the handoff too. Citing a shared entry's key in your own notes is always free; only the entry's own file is not. An existing glossary term's file is under the same rule.
2. **Numbers and keys come from `make reserve`, never from you.** `make reserve KIND=question KEY=<heading id>`, `KIND=registry KEY=<k> URL=<u> TAGS="..."` and `KIND=glossary KEY=<term>` take the next number under one host-wide lock, over every tree under `/diagram/.worktrees/` and the shared ledger, so two trees never get one number. Never pick a number from `ls`, never copy a file to a new number, never `make fragment-move` to a number `make reserve` did not give you; a split's new question is reserved the same way. Take the number it prints, whatever it is (gaps are fine). Where it REFUSES a key as "already being defined in" another tree, do not reserve a second key for the same source or term and do not edit that tree: leave the source uncited (its finding, passage and URL in the handoff under `FOR THE MERGE:`), or write the term out in plain words.
   **Yours to edit:** your four new questions and their files, your new registry and glossary entries, `kibi-gunsho-2-sakushuki`, `rinseishi-booklet-9-kashimo`, `kawato-2020-sengoku-weapons`, `daqing-huidian-zeli-130`, `daqing-huidian-zeli-122`, `tan-lun-memorials-07`, `wubian-qianji-05`, `ehime-kenshi-joka-shokunin`, `shichiya-kotobank`, `komonjokan-shokunin-sho`, and 0276, for the checks' fixes to what S2b changed.

**Your bundles.** `make check-bundle` writes to `/tmp/l7r-check/key-<key>` and `/tmp/l7r-check/q-<n>` by default, one place for every tree: give every bundle its own, `OUT=/tmp/l7r-check/488q2-<key or n>-<check>`, and every `make source-pages` an `OUT=` in your scratchpad.

**The loaded host** (feature 487's sessions met each of these): never put `make archive` or `make apply-edits` under a timeout - give `make archive` its own background run and wait for its notice (killed in its git commit, it re-hashes 7 GB); the record commands may take two to eight minutes each; `make record-owed` takes ONE number in `Q=` (with several it prints "no record check is owed", which is false); never `pkill -f` a word pattern (it killed a landing's test run).

**What moved.** Session S2 wrote the four sword and armor questions (diagram#30), and its continuation S2b corrected 0276's day wages of 1665 (T06), in commits opening `488: `; you check both (the runner starts S2b before you). The handoff is `F488/briefs/q2-handoff.md`: its `## Session S2` and `## Session S2b` sections, read with `make lines`; they name the questions, the sections, the keys and the checks already run. If the S2b section is not there, 0276 is not done: check S2's units and say so under `STILL OWED:`.

**Not yours:** any unit outside those handoff sections. Feature 487's units (0360 to 0368) may be owed in this tree; leave them alone. 0276's blocks that S2b did not change are not yours to reword.

**Read against.** Each question quotes the issue's canon line as the issue's and never applies it to a figure. A sword's price says mounted or bare as its source does, and a bare blade never stands under "mounted and ready to wear". Tsuyama's figures of 1665 are ceilings for work, not prices paid; an origami is an appraisal, the Jintan rate of 1646 a tax commutation, the Qing schedules official prices. Sengoku figures carry no verdict. Pawning in general and the Qing bans never lift the verdict on the second-hand share. Where an Edo price stands beside a laborer's day, both Edo wages (0250's Mitsui laborer, 0275's tobi) stand beside it. In 0276 every day wage of 1665 is one the page image of p. 125 bears, and nothing in it, in its notes or its comments still says the register sets none.

## The procedure (check, apply)

1. `make record-owed UNANSWERED=1 Q=<n>`, one question at a time, names the units the delta owes; plain `make record-owed` names every unit of the tree, others' too. In ONE message, in the FOREGROUND, dispatch one agent per owed unit of yours, each from its own bundle (`OUT=/tmp/l7r-check/488q2-<key or n>-<check>`) and naming its own MANIFEST.md. Four or more of one check go as ONE `check-wave` workflow; where the Workflow tool is not in your tools (a headless page session), launch them by hand with `WAVE_OK`.
   - quote-check: `make check-bundle Q=<n> FOR=quote-check OUT=...`, after `make quote-verbatim Q=<n>`. Scans go with `IMAGES=`, rendered from the archive copy at the hash and page the handoff gives (the write session's own renderings are gone): the Tsuyama register's images R0000075 to R0000077 and R0000080 (NDL pid 1912986), the Kashimo booklet's pages, the Kiyomaro caption, Gao's table 16, and any other the handoff names. A passage quote-verbatim leaves NOT-CHECKED is read on its image.
   - source-reader: on each new note, `make check-bundle KEY=<k> WHOLE=1 OUT=...` - only where the write session did not already run it (its handoff says).
   - source-applicability: on each new registry write-up, `make check-bundle KEY=<k> OUT=...`.
   - record-format and intro-check where owed; translation-check on each pair `make translation-owed` names.
2. Run `make apply-edits FROM=<each output_file>`; it settles nothing for a reply whose first line does not name its check, so put the check's name there, and join one check's replies in one saved file. An EDIT to a page or entry that is not yours (rule 1 above) is not applied: skip it (`SKIP=`) and put it under `FOR THE MERGE:`. In one message, apply by hand only what it refuses or lists as `EDIT: none`. Then `make record CHECK=1`, `make record`, `make glossary` and `make question-sizes` once, and answer each check with `make record-checked`. Commit each fix with a message opening `488: `.
3. Re-check once only what moved. A check's third round on one subject goes to the round arbiter first, on that round's own trigger (`make arbiter-bundle TRIGGER="round:<check>|q:<n>@3"`); where a ruled round is still refused in this tree, close it through `make arbiter-ask`, as feature 487's queues did, and name the refusal in your last line. Do not push.
4. Append one line per check to `F488/briefs/c2-checks.md` with `make append` (create it if absent), then a line `FOR THE MERGE:` joining the handoff's and your own, then a last line `STILL OWED:` naming anything left (`make page-check` for new glossary terms among it). Your last message is one paragraph.

## Not a step of yours: session S2b's brief

It stands here for session S2, which copies it to the runner as its continuation (T06). C2 does not do it; read it for what S2b was asked.

<!-- S2B BEGIN -->
<!-- page-load: kind=assertions -->
# Brief - feature 488, session S2b: 0276's day wages of 1665 (T06)

You are a FRESH session for one correction, and any items the session before you left. This brief is the whole of what you need. Work in this tree (`/diagram/.worktrees/pages`, the pages tree). The research record's `CLAUDE.md` applies to you above all. The paragraphs "One archive search at a time on this machine", "You run beside other queues of this feature", "Your bundles" and "The loaded host" of `F488/briefs/c2-check.md`, and "The rules" of `s2-write.md` beside it, bind you too: read them first.

**Why.** `research/questions/0276-what-did-a-kitchen-knife-cost.html` says no wage of 1665 was found, and its `wage-1665-absence` note that "the register of 1665 itself sets no day wage for any craftsman". Pass b read p. 125 of that same register (`kibi-gunsho-2-sakushuki`, NDL pid 1912986, image R0000080) in NDL's machine reading only: 「日用賃の定…御國にて一日役一人に付、上一匁、賄にては六分。中八分、賄にては五分。」 and 「大工上一匁中八分下六分」 - day labor, top 1 monme (0.6 with meals), middle 0.8 (0.5 with meals); carpenters 1, 0.8 and 0.6.

## Your items

- `0276`: its day wages of 1665, and nothing else of it.

## The procedure

1. `make research-claim Q=0276 FEATURE=488` (refused where another session holds it: then stop, and say so in the handoff). Run `make question-sizes` and note 0276's `wc -c`: 21,425 bytes on 2026-12-14, so text is replaced, not added.
2. Read p. 125 on its page image (`https://dl.ndl.go.jp/api/iiif/1912986/R0000080/full/2400,/0/default.jpg`, archived first with `make archive URL=<u> KEY=kibi-gunsho-2-sakushuki`, then through `make source-pages`); the `## Session S2` section of `F488/briefs/q2-handoff.md` says what S2 read there. Read enough of the pages on each side to say whose rates these are and whether they carry the register's date of the eighth month of 1665.
3. **Where the image bears the rates**, 0276 gives them, cited to the register: its answer, its Evidence comment's silence list, the paragraph "What was a day's pay then?", the `wage-1665-absence` note (removed, or narrowed to what is still not found: a wage of neighboring Okayama) and the `wage-arithmetic` note's line for 1665 (8 monme against the register's own day). The Kyoto wages of the 1650s stay only where they still say something the register does not. A passage that ruled the register silent goes. Then `source-reader` on the new note from a bundle with `IMAGES=`.
4. **Where it does not bear them**, 0276 is left as it is, and the handoff says why.
5. `make record CHECK=1`, `make record`, `make glossary`, `make question-sizes` and `make money-candidates CHECK=1`; 0276's size after. Commit with a message opening `488: `.
6. Append a `## Session S2b` section to `F488/briefs/q2-handoff.md` (`make append`): `- SECTION=0276/<id>`; what the image reads, cell by cell; what changed in 0276, or why nothing did; the size before and after; the checks owed; which of S2's four new questions set the register's swords beside another wage and should now name this one; `FOR THE MERGE:`.
7. Release the claim (`make research-claim Q=0276 FEATURE=488 STATUS=done`). Do not push. Your last message is one paragraph.
<!-- S2B END -->

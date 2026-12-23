# Feature 507, queue C - what the check session C3 found and did (diagram#37)

Load this file when: you land queue C of feature 507, or run what its last line names. Questions 0495, 0496, 0497, 0498, 0511, 0516 and 0521; the handoff is `qc-handoff.md`.

## Checks

- intro-check, one round, seven questions: 7 INTRO-OK. The setting's claims in the intros (the Temples of Ebisu and Jurojin and their bathhouses, `l7r.md` 7351) were matched with `make canon`; no intro of a money question carries a footnote for them.
- translation-check, round 1, 330 pairs: 22 LOOSE and 5 WRONG. Four of the WRONG were two originals stored as one, now split; the fifth had its original stored short. Round 2, 346 pairs: 343 FAITHFUL, 3 LOOSE, applied.
- quote-check, round 1, every owed note, nothing unreadable and no figure contradicted by its source: 0495 10 SUPPORTS, 5 PARTIAL; 0496 (two agents) 22 and 8; 0497 17 and 5; 0498 (two agents) 21 and 16; 0511 (two agents) 17 and 19; 0516 13 and 6; 0521 1 and 6. Most PARTIALs were a year, a place or a lender that stood only in a comment; it now stands in the note.
- record-format, rounds 1 and 2: 45 vocabulary findings, then 4; no session note, no history. New glossary terms are the files 37580 to 37830 and `37910-swallow's nest`; `fish money` and `jiashen` are widened.
- source-applicability, 63 write-ups, all APPLICABLE-WITH-LIMITS; 30 had a limit missing, overstated or wrong and 4 a wrong tag, all now mended.
- quote-check, round 2, on what moved in 0516 and 0521: nothing unsupported; one character of an original and one joint between passages mended.
- source-reader: `shichiya-kotobank` (0498), `yamagata-keizai-shiryo-5-ndl` (0496) and `fortune-1843` (0521), all READ; two footnotes moved. On ten sources the guard refused the dispatch, since a bundle by key carries another question's closed rounds. The arbiter ruled `accept` (ask:507c-source-reader-shared-keys): their units stand on quote-check's reading, and each answer says how the passage was read. The other notes listed again had been read by a source-reader in the session that wrote them; only a later check's corrections moved their words, and their answers say so.

## What changed in what the pages say

- 0495: a doctor's fee before 1600 is no longer called unknown outright: a tale has Hideyoshi give 1,000 pieces of gold and 1,000 of silver. The women's doctors were banned at some time in 1830-1844, not in 1842, and most of their work was ending pregnancies. An ordinary doctor's charge for coming is among what the search did not find.
- 0496: the 100 mon of about 1790 was one well-known hairdresser's price, not that of "the best known". The Sakai laborer's wage is linked to 0402, which holds it.
- 0497: washing took two-fifths to three-fifths of a laborer's day, not a third to three-fifths.
- 0498: a loan on a town house was cheaper than one on farmland, not the cheapest of all. The Mitarai clubs are named as one port's.
- 0511: the loan of 30 taels was made early in 1833, not in 1832. The Five Emperors of Fuzhou are explained: gods of cholera and other epidemics.
- 0516: the midwife who names her mother-in-law's pay is given what the older woman got on the third day, 5 taels and two bolts of silk.
- 0521: the 6 cash holds for Shanghai and Zhapu, not for "the ports near Shanghai". The rate of 1,000 cash to a dollar is given its source, a letter from Canton of 1837.
- No verdict of the handoff changed.

## Left as they are

- 0521: the castaways' text says that 24 cash "were paid" for washing hair, not whether for each man; "four times the price of a bath" takes it as each man's.
- 0521: Fortune gives 1,000 to 1,200 cash to a dollar at Shanghai. The page keeps Canton's 1,000, since the wage it is set beside is Canton's; at 1,200 a bath is 1/28 of the day, not 1/23.
- 0498: the 6,500 mon to a ryo used for the pawn scale of 1842 is named in the arithmetic note, without a citation of its own.
- `mitamura-1930-edo-seikatsu-ndl` and `komine-1939-medical-fees-ndl` name one doctor by different readings; the note says so.

FOR T07: 0315 says a bath was 8 mon from 1841. The order at the end of 1841 made it 8, on the 18th of the 5th month of 1842 it became 6 for all, and leave of the 4th month of 1846 made it 8 again (NDL 2539997 frames 27-28): add the four years at 6. A link to 0496 is wanted at its bath bullet, and to 0498 at its day-money bullet.

FOR T08: 0261's silence on a kimono's sewing has an answer in 0497 (Sakai 1842, 80 to 130 mon). 0251 can point to 0498's section on loans against land. 0497's washing bullet should link to 0485, which covers washing and re-dyeing from the same Sakai list. Nothing for 0256, 0264, 0268 or 0307.

FOR A CORRECTION TASK: 0376 says that in 1701 interest was "about half the loan a year"; a magistrate's paper of 1842 (NDL 1465941 frame 42) has 50 percent only for copper loans up to 1 bu, a little over 32 to 2 ryo, 24 to 10 ryo and 8 to 100 ryo. The source-reader has two more on 0376: "2 percent a month on clothes and 3 on goods" should read "3 on tools and furnishings" (道具類), and "For pledges of every kind, an encyclopedia says," should read "Of pledges in general, an encyclopedia says,". 0417: the 50-tael passage of *Jin Ping Mei* to be added to its note `jin-ping-mei-cihua`, the 20 taels being the bride-price promised. 0394: "to save his dying wife is offered" to become "to save one of his wives, who is dying, is offered". 0483: "some ten tailors are called in".

FOR THE MERGE: develop was merged here twice, as `make check-bundle` asked. `specs/413-money-tooltip-on-the-record/backfill.md`: keep both sides. `l7r/diagram/interactive/assets/glossary.json` and `research/assets/glossary-variants.txt` are written by `make glossary`: on a conflict take either side and run it. Four archive rows may differ only by capture time: join their `keys` and `notes`. Two registry entries now name one source, `gaiyu-congkao-33` (from develop) and our `zhao-yi-gaiyu-congkao-33`: one should go. From the handoff, still to be done once no page tree holds the entry (on 2026-12-23 other trees held all of these but `38600`):
- `39590-sakai-nesage-1842-ndl`: add frames 3, 17, 48, 66, 87, 89 and 91 of NDL 2588495 to its addresses and READ comment, and to its use "what medicine, a bath, a hairdressing, a massage, sewing, washing and a pledge cost at Sakai in 1842".
- `38990-morisada-manko-6-ndl`: add frame 21, and to its use "what a masseur charged in the three cities".
- `40130-xingshi-yinyuan-zhuan`: add chapters 4 and 49, and to its use "what a women's doctor and a midwife were given in a rich house, in a story".
- `40110-jin-ping-mei-cihua`: add parts 02 and 03, and to its use "a doctor's fee, a midwife's and a barber's gift, in a story".
- `38600-hongloumeng-gutenberg`: add chapter 51, and to its use "what a great house gave a doctor".
- `0450-fortune-1843`: add to its use "what a public bath cost at Shanghai in the 1840s".
- `39680-xiong-2015-qimen-household`: add to its READ comment tables 2, 5 and 6, and to its use "what the same household paid for medicine, a midwife and an umbrella mended".
- 0496's bath section takes the bullet on Yoshida Shoin's bath money of 1851, worded in the handoff's session S3b.
- 0503 is now in this tree. Its intro and 0511's should point to each other, and 0511's `borrowing-china-not-found` should say "no pawnshop's own rate" and name 0503 for the historians' averages. 0511 stands at about 19,700 bytes, so its link must be short.
- 0497's `massage-china` section takes a line naming 0477, 0483 and 0485. Its `washing-mending-price` section takes a link to 0515 (a tinker) and to 0522 (umbrellas), whose files are not in this tree; "Prices were found only for grand ones" then becomes "Prices for re-papering one umbrella were found only for grand ones".

STILL OWED: `make page-check` for the 27 new glossary terms and the two widened. The guard's refusals: source-reader on ten shared sources was refused as "the round arbiter closed source-reader|q:0384 (accept)" and the like for 0402, 0365, 0367, 0410, 0442, 0417 and 0405, and as past the cap for 0415 and 0409, and is closed by ask:507c-source-reader-shared-keys; the third rounds of record-format on 0495, 0496 and 0521 and of translation-check and quote-check on 0498 are closed by ask:507c-record-format-tail and ask:507c-last-tail, and those of record-format and translation-check on 0516 by ask:507c-0516-tail. That last ruling stands in the tree `coordinator` (935a2afe9a) but did not reach staging: its filing stopped at three constants of other tooling with no `covers:` line; once they have one, run there `make file-staged MSG="arbiter: the ruling on ask:507c-0516-tail recorded" FILES="specs/507-money-dues-upkeep-services/arbiter.jsonl"`. One pair, `kato-1998-kinyu-shijo-6#1` (0498), has had no translation-check reading, only the arbiter's comparison with the Japanese as stored. `doolittle-1865-social-life-1` (0516), the passage 0365 also cites, has had quote-check but no source-reader: the guard refused it for 0365's closed rounds, no ruling names it, and it is the one unit `make record-owed` still lists. The archive searches 507c-1 (0495, 0516), 507c-2 (0496, 0521), 507c-3 (0497) and 507c-4 (0498, 0511) are on hold: every SILENT and NOT ATTESTED stays PROVISIONAL.

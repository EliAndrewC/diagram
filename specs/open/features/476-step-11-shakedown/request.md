# The GM's request

Filed 2026-12-06, when the session reported on the features it had been working.

The GM, 2026-12-06 (verbatim):

> after the current validation action completes, then please give me a overview of which of the features that we have been working are closed and which of them we should make sure to close out now. Because I know that oftentimes when a feature grows very large, then some of its files get large enough that they end up being very token inefficient because later agents end up reading things that contain a lot of details that are no longer relevant. And if we're talking about task number 278, then I expect that feature 468 probably has a bunch of stuff and that it and possibly a few other features can be closed and their remaining work moved into new features that will not have this problem. And actually, that's something that you could look at right now, even before the validation lands.

The session's answer between them (2026-12-06, measured): 468 278/281 (live tasks.md 4.6K, plan.md 15.5K; archives about 1.3 MB), 470 165/167 (2K, 6K), 463 192/195 (live tasks.md 39K, plan.md 105K), 449 431/435 (31K, 113K, the port paused for the T437 talk). Builders are refused the archives and get one plan section at a time; plan reviews and spec-fidelity read a live plan.md whole, so the reading cost sits in 463 and 449. It proposed 468#2 (a follow-ups feature taking 470 T86 and 468's later findings, 470 closing now and 468 once T279 and T280 land) and 463#2 (step 11 as its own feature, 463 closing).

and, on that answer:

> Okay. I think I still like closing those things for tidiness, even if it does not end up saving tokens. And... So I think I would like to... Close out... 468 and 470 in addition to 463 and 449. And that means we can make step 11 its own feature with a fresh... Small plan.

So 476 receives feature 463's step 11 - its open tasks T034 and T94 - with a FRESH, SMALL plan (not 463's plan sections copied whole); each old box points here, none dropped, and 463 closes. Step 11 is the first shakedown run (feature 463's migration.md, specs/463-develop-branch-layout/migration.md); its start still waits on the GM's go, question 463#1.

This feature was asked for by the GM, so it is approved by the asking (the GM 2026-10-18: *"you should treat features that I have asked to be filed as automatic approval, and therefore you should not ask in the future"*).

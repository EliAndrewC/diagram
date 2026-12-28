# Request: the software factory becomes a project of its own, and the maps stay here

The GM's words as they typed or dictated them, copied whole from the session's transcript. The headings and the paragraphs outside the quotations
are the session's.

## 2026-12-28, 9:42 AM ET: the split proposed

> Something I'd like to prioitize this week, ideally starting today: I'd like to pull the software factory stuff we're working on now out into its own separate project and keep the map stuff here.  What do you think about that?  Has our design and implementation stabilized to thepoint where that's more doable than when we were still in the middle of all of the reorgs and cleanups and process decision rewrites?

The session answered yes, with what it had counted on `staging` that morning: of 98 Rust packages 96 are tooling and 2 map code, none of the 96
built on the map code, `building_maps` built on 8 of the shared tooling ones; about 670 of 4,700 tooling source files (by a search for some fifteen
words) and 61 of 297 process decisions name maps, research or the setting; many tools hold this project's folder names; at least 515 of the 632 open
standalone tasks are tooling's; the maps and research are about 19,000 of 45,000 files. New process decision folders: 81 on 12-25, 53 on 12-26, none
since. It proposed:

1. **Draw the line**: sort every file, rule and task into factory, map project or project settings, mostly by a program.
2. **Stop new ties**: a check that refuses new factory code that names the map project.
3. **Remove the existing ties**: names and folders move into each project's settings.
4. **Prove it**: the factory run on a small, unrelated sample project, the real test of whether it is separate.
5. **Move it** to a repository of its own with its history; the map project then uses a fixed version of the factory and upgrades when we choose.

Builders work on through steps 1 to 4 and are paused for the move alone. Steps 1 and 2 could start that day; step 3 is the unknown, not to be
estimated before step 1 is done. The research tools stay with the maps, since they serve the research record. It offered to file this as a feature
and begin on step 1.

## 2026-12-28, about 10 AM ET: the approval

> yes please

## 2026-12-28, about 9:52 AM ET: its name

The GM asked for ten Rokugan names and was given them, `Karo` among them as "the steward who runs the household so the daimyo doesn't have to".

> I like `karo` a lot so let's go with that.  Depending on the kanji it can mean either the assistant or a furnace / boiler which also seems appropriate.

The session answered with three readings: 家老 (*karō*), a chief retainer, who runs the household for their lord; 火炉 (*karo*), a furnace or firebox;
過労 (*karō*), overwork, as in 過労死 (*karōshi*), death by overwork. The first and third have a long *ō* and the second does not, though all three are
written alike in plain letters.

> True, we should add this subtlety and the third meaning to our notes and whatnot which explain the project name.

So the project's own page on its name holds all three with their kanji, and says which vowel is long.

## 2026-12-28, about 10:25 AM ET: its repository

> https://github.com/EliAndrewC/karo/ now exists as the eventual destination of the karo software factory and your PAT has access to push to it..

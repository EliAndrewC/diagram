<!-- Part 2 of feature 503-top-level-tidy's request.md, the GM's words verbatim, whole dated sections (477 T294); the index there lists every part -->

## 2026-12-22, about 10:44 AM Eastern: docs/records/, to be weighed before it is decided

"Another separate thing for 503: the docs/records/ directory looks like a big mess to me."

"Some of it looks like it is specific to maybe, like, one past feature and can just go away. Uh... Some of it is measurements... Which look like they don't really belong here and probably belong either under, like, a process decision measurement or something, or maybe under, like, an actual feature or standalone measurement task subdirectory or something. Uh, I don't know. I mean, I haven't, like, looked at everything, but I see files like phase1closed.md, and that just looks like there's a bunch of temporary stuff that was never cleaned up. And that makes me think that this entire folder doesn't belong to anything that should stick around, and that the parts of it that are worth s- worth salvaging should be moved somewhere else. Does that sound right to you? Like, what do you think about all of that? I don't want to just tell you to do that as part of this feature without having, like, looked in depth, but I want to know what you think, and the feature can handle that work, presumably. Like, whatever work it is that should be done."

NOT SETTLED: the session's view is given in reply; his answer goes here. Measured: 2,206 files, 52.6 MB (work-budget 127 files 25 MB,
newest 2026-12-08 or before; measurements 1,756 files 21.6 MB in 237 units; review-ledger 252 files 4.8 MB; the rest about 1.3 MB).
This touches item 8 of the contents (old measurements archived by month): moving them to what they were made for would replace it.

## 2026-12-22, about 10:47 AM Eastern: docs/guidance/ dissolved, on the session's judgment

"I agree, uh, with regards to the guidance directory. I agree that not every paragraph should be a decision. Um, I don't want you to show me the result before anything moves. Like, I want you to proceed, but can you just proceed and be smart about it? Like use your judgment about what should be a decision and what shouldn't be. Um, if you feel like you do need some direction on that, then we could talk at a high level about what the standard is, so that you will be able to apply it in a sensible way. And since this is, like, an overhaul feature, then overhaul features can include their own types of adversarial subagent checks. So we could help develop one. Like, I could help you develop one, and we could develop that together if you feel like that's something that is needed because you don't think you'll be able to do a good job kind of without my input. That's fine. No shame in admitting that if so. But if you feel like you can just apply a sensible standard, then you're free to do that."

SETTLED: docs/guidance/ goes, no showing him the sort first. The standard the session told him it will use: a DECISION is a choice that
could have gone otherwise, that makes a wrong result when broken, and that something can hold (a check, a citation in the code, or a
checklist question); rules serving one choice share one decision. The rest is reference (moved beside what it describes) or dead (deleted).
The feature's own adversarial check: a reader who did not do the sort looks for a rule filed as reference, a fact dressed as a decision,
two decisions that are one, and anything lost.
The session's proposal for docs/records/, told him the same turn and awaiting his yes: the folder goes. A measurement moves to the decision,
the feature or the standalone task it was made for (one serving several stays with the first, the others pointing to it); logs that tools
write and read go to one place of their own; finished one-time files are deleted once what still cites them is changed.
Checked: Phase 1 and 2 closes (figures also in 449's measurements.json), 301's rewrite map (code still reads it), work-budget's 127 run
files (a view reads the newest). 52 of the 244 measurement units are cited nowhere but in the long index pages or a spec.

## 2026-12-22, about 10:54 AM Eastern: docs/settings/, his questions; the session's view first

"Now, there is a settings directory underneath docs, which I must say is a really, really weird place to put a settings directory. Like, settings are not documentation, so why is that there? I feel like there should be a .settings directory at the top level of the repo, and that's where the settings should go. And, like, I wouldn't even think that that would be, like, a checked-in thing, you know? Uh, like, I would expect that that's where we would, like, override defaults, not where we would set things. Now, with that being a .settings-defaults/ directory which is checked in and has all of the "default" settings and then a .settings/ directory with the "overrides" but I dunno, that honestly seems a bit much.  Like, this might be something where I'm just not familiar with how things go in Rust. But in Python, the convention is usually that the code has a default. You know, I mean, it might be a default through, like, a config spec or something, but, like, there is just a default, and then your settings files only contain the things that you have had to set because there is not a default, or that you've had to override. And I don't know, the way that we're doing it seems weird to me, but maybe I'm the one with weird expectations because the projects I've worked on just are structured differently than this one, and what we've done here is good?  What do you think?"

"And then I notice that there are at least three different types of setting files here. We have TXT files, which is a very weird way to do settings. We have JSON files, which is a very normal way to do settings. And then we have JSONL files, which, uh, JSONL files are a normal type of file, but it is actually really not what I would expect for a settings file in particular. Um, do we feel like this is something that we can or should standardize? And for that matter, has anyone audited these settings files to see if, like, they are all actually still used, or do we have some that are sitting around that just haven't been touched in a long time and no one is using them?  What do you think about all of this?"

"I would love to make this cleanup part of feature 503, although rather than just having you add it to the feature, I would like to hear what you think first."

NOT SETTLED: his answer to the session's view goes here. It would replace item 6's "settings all in one place (docs/settings/)".
Measured: 15 files. Every one is named by code. Real settings: 4 (switches.json, builder-policy.txt, status-line.txt, step-back.json).
Lists of exceptions a check allows, tool-written: md-size, process-citation, tested-behaviors, gm-attribution (0 bytes: done),
claims-deferred, coverage-exempt (0 entries: done), md-rolling (a list by hand). Data: claims-ports, known-seeds (none now), ratchets, work-budget.

## 2026-12-22, about 11:00 AM Eastern: the dot directories and dot files audited

"And then in terms of feature 503, I think the only thing left is our dot directories. And dot files. So for instance, we have a lot of agents defined in our .claude directory. And, uh, I don't know, are all of them used? Like, are they all still good? I also don't see a CLAUDE.md here in this agents directory, and there should probably be one, uh, I don't know, to serve as an index or something. But maybe not. Maybe that's kind of pointless for agents, because maybe the agents are self-explanatory. Uh, I would hope that in the long run, every agent would reference the specific process decisions and process decision rules that it, like, exists to carry out and abide by, if that makes sense. But that's probably something that's really more part of the, uh, um process decision rewrite and whatnot. So hopefully that is, like, already happening as part of that, uh, feature or whatever."

"But I would definitely like an audit of that as part of feature 503. As well as just, like, are the contents of our .cargo directory, and by that I mean the contents that are checked in especially, and our .tooling directory still good? And... Clippy.toml and our .gitignore and our .gitattributes, are those both up to date? Like or do they have just a bunch of legacy cruft that we could delete just to make them cleaner? You know, I would like for all of that to be considered as part of feature 503."

First look that morning, the audit itself is 503's: of the agents, those run since 2026-12-12 (as far back as the transcripts go) against those not
are in the session's `tmp/ag.py`; `perf-audit` says itself that it has nothing to run. `.gitignore` is mostly history in comments, with lines
for Python tools gone. `.gitattributes`: live but for feature 250's line, to check. `.cargo/config.toml` and `clippy.toml`: right, long comments.

## 2026-12-22, about 11:10 AM Eastern: settings and records settled, the list complete, and how it is to be worked

"Okay. Yeah. Uh, I approve of what you're saying about settings, but can we make it a .settings/ directory instead of a settings/ directory?"

"And then assuming that we lock that in as a decision and then add it to feature 503, I think that means that I'm done with the things that I would like to see touched or reorganized or whatever as part of feature 503. So, um, this is going to be a fairly large feature. This is an overhaul feature, I guess. Um, and so it's going to require some consideration, and I think that some of the things will be kind of annoying because they'll require us to change our tooling and do recompiles and stuff, and then that fights for real builders. But some of these are just documentation changes that can use doc slots. And so when planning this feature, then I would like for us to figure out what can be done soon so that we can knock out, like, some of this right away pretty much because it's just documentation changes. It's just stuff that doesn't require recompiles, that can kind of land on staging very quickly as a result of doc, uh, fixes, you know? And then the larger stuff can get queued appropriately, you know. That stuff will get queued up, but, uh be sort of like low priority because actual fixes probably come first, you know? Also, I would expect that things like deleting unused scripts would be things that we could do in a documentation tree. Does that sound right to you? I would hope that we could."

"And yes, uh, it is all right to remove the records folder, moving what's still useful and deleting the rest. And I think I answered your question about the settings folder, which is that, yes, it's good, but it should be .settings/ unless there's some reason not to do that."

SETTLED: `.settings/` at the top level, checked in, TOML, defaults in the code and the file only what differs; the lists and data that are
no settings move beside the tools that use them, the finished ones and finished trials' switches go. docs/records/ goes: what is still useful
moved, the rest deleted. The list is complete and work may start once the feature is filed: what compiles nothing first, in documentation
trees; the rest queued at low priority, below real fixes.

## 2026-12-22, about 11:15 AM Eastern: comments in code are documentation work

"And documentation tasks are able to edit comments, right? Like, comments in code. So, like, things that say mode A or mode B or whatever, like, we can edit code comments that refer to that without that becoming an actual task that requires, uh com- compilation, right? I mean, I understand that editing comments won't result in a recompile, but that recompile can happen on staging and should be safe for us to do."

# The GM's request, as written

Feature 503: the repository's top level tidied. NOT TO BE WORKED YET: the GM will say more of what he wants in it.

## 2026-12-22, about 9:49 AM Eastern, opening the question

"Looking at our dotfiles in ./ then are we able to get rid of .mypy_cache .specify and .pytest_cache ?

And also under ./ what about lost+found and development-secrets.ini-example ?  Can those go too?  I'd like to clean up the repo and get rid of older files we don't need or use anymore and reorganize it to be easier for me to navigate"

And, while the session looked: "l7r-guard-permits.jsonl looks like it belongs under ./docs/settings/ - does that sound right?  Assuming it's even still a valid file, of course."

What the session answered: the three dotfolders were deleted from /diagram the same morning (all untracked); `lost+found` is the disk
image's own folder, empty, and stays; the root's `l7r-guard-permits.jsonl` is a copy committed by accident, the guard's own standing in
the git directory; and it proposed deleting the dead leftovers (that file, `.ruff_cache`, `.rust-ext` and their `.gitignore` lines),
archiving finished specs, splitting the Makefile, archiving the old measurements by month, moving `legacy-hand-authored-pool/` under
`pool/`, and moving what is still used of `.clones` into `.tooling`.

## 2026-12-22, about 9:55 AM Eastern, his answer (the approval)

Dictated; "permats" is "permits".

"Yes, I would like to not see the development secrets.ini.example. And, I mean, since it is just a .example, then I think I would rather just have our, like, deploy instructions or whatever explain how to create that file, 'cause I, I assume that that's essentially something that exists for when we deploy this container somewhere else or whatever. Like, I'm not sure, but I just don't see a reason for it to exist at the top level. And as long as it's documented, then I think it can just go. And yeah, I agree that we can just delete L7R guard permats. And yeah, deleting the dead leftovers is good, and cleaning up our .gitignore is good. Um, I think moving finished specs into an archive is actually something that is already planned as part of the standalone task feature, so I think we can ignore that. I do agree that splitting up the Makefile is a good thing to do, although I think that should be its own separate, like, task, because that seems like that's less about ease of browsing and that's more about, like, token efficiency. Like, we're probably overpaying for editing the Makefile. We should kind of split that up into Makefile includes that could maybe be in a subdirectory or something. Uh, just the same way we split up our Rust files or our tests or our, uh Markdown files or things, you know? And then there could be, like, an index saying where things live and, like, which where you look to find the pieces. And yeah, I'd love to get rid of .clones because that is kind of an old thing. And so yeah, go ahead and file a feature for this. Don't start working it yet, and I will talk more about things that I want to be in it.

Though yes that should include moving legacy-hand-authored-pool into a new pool/legacy/ directory."

He did not answer the proposal to archive the old measurements by month: it is open, not approved.

## 2026-12-22, about 10:05 AM Eastern: the l7r/ directory, and scripts/ (questions, nothing approved yet)

"I have some questions about the l7r/ directory.  This was originally where our Python module was, because our Python module was, like, at a top level, it was the L7R module. And so, that's why that was there. But it's a little confusing to me that that directory is still there, and it looks like it has some non-Python remnants of stuff. So, as part of this, like, kind of just reorganization feature, how hard would it be for us to, like, reorganize that? Like, what is actually still in there, and then where would it make sense for that other stuff to go?

Also, um, I'm concerned that this might be an annoyingly big change if we have hardcoded, uh, some file paths around or whatever. But like, we have a scripts directory, but then it turns out that I think most of what's in there now is actually compiled Rust tools rather than scripts. And so I wonder if that directory should be called Tools rather than Scripts, because that makes it much less confusing, you know? Like, how hard would that be, do you think?"

Measured for the answer (git grep over the tree's own files, specs/ and docs/records/ left out): `l7r/diagram` stands in about 260 files,
1,400 mentions, 400 of them in docs/settings; `scripts/` in about 925 files, 4,300 mentions. `scripts/` holds shell, 7,422 lines, and no compiled tool.

## 2026-12-22, about 10:15 AM Eastern: builder instructions to docs/, l7r/ to map-data/ (approved)

The session had answered: `l7r/` is data the Rust reads (pop-up and glossary texts, the building types, `knobs.json`), to move to a
folder it called `map-data/`; `scripts/` holds shell and keeps its name, but its builder instructions could move to `docs/`.

"Okay. If the only thing under scripts are actually scripts, then that's great. Yes. However, I do agree that Markdown files that are not like a CLAUDE.md should go under Docs. So yes, I would like to, uh, have builder instructions go under Docs. And yes, moving L7R into map data does seem like a good idea. And I mean, presumably, that would involve a little bit of reorganization as well, because like, there are some empty directories there that have only, um, PyCache subdirectories, and, uh, I would think that something like knobs.json would either go away completely or become part of our settings. Like, I think it would be good if our settings were just, like, basically all in one place, you know? And I don't think we need a diagram subfolder of L7R, which would become map data, right? Stuff like that. I mean, you can use your best judgment, but yes, uh, map data (map data -> map-data/) is a good name."

Measured that morning, for the spec's next round (written once he has said the rest):
- `knobs.json` sets nothing: it is the deleted Python engine's list of knobs, exported 2026-11-07, read for a map page's conditions and
  the review bundles (`rust/gate/crates/registry/src/conditions.rs:32`, `rust/mode_a/src/page/explain.rs:82`); the rolls and weights
  are in the Rust (`rust/phases/src/driver.rs`). So the first choice is that it goes away, its readers asking the Rust's own registry.
- The empty folders under `l7r/` stand in /diagram only, untracked: 36 `__pycache__` folders, 375 `.pyc` files.
- Files that read as settings and stand outside `docs/settings/`, each to be judged: `scripts/gates/room_table.json`,
  `scripts/gates/closed-before-375.txt`, `scripts/tool-registry.json`, `scripts/container/*.pin`, `.tooling/affects.json`.
  `types.json` is map data. `clippy.toml`, `.cargo/config.toml` and `.claude/settings.json` stand where their tools look for them.
- Not a script under `scripts/`: the 11 Markdown files of `scripts/container/` (about 80 files name them).

## 2026-12-22, about 10:20 AM Eastern: the measurement records by month (approved); more to come

"Yeah, archiving old measurement records by month does seem like a good idea. And yes, there are more things that I'm going to want in the future, uh, which I am kind of looking through now, and I will let you know as I go, and then I'll let you know when I'm done. Thanks."

So the spec's next round, and its review, wait for him to say he is done.

## 2026-12-22, about 10:30 AM Eastern: the Python caches (done outside the feature), and which scripts are still needed (for the feature)

"Can we clean up any PyCache directories that, like obviously we no longer need because we stopped using Python? And then if that means that their parent directory, like, no longer needs to exist and is not tracked in Git, then we delete that as well. I feel like there's a bunch of those, both under scripts and maybe in a few other places as well, and I would like to get those cleaned up. Um, if we could do that outside of this new feature that we're filing, then that would be great, but we can make it part of the feature if that is easier."

Done the same morning in /diagram, all untracked: every `__pycache__` but the one in `.rust-ext/`, which goes with that folder here, and the
folders they left empty. `l7r/diagram/.gencache/registry_rows.json` (104 KB, untracked, of the old Python engine) was left for this feature.

"When I see a file like scripts/gates/closed-before-375.txt it screams "legacy" and I expect it can probably be removed, and then potentially some of the tooling that uses it can be removed. Like, one of the things that I would like maybe for our feature to do is look through all of our scripts and see which of them we actually still need, which we still use. Are any of them tied to like, processes and procedures that are still things that we care about? Or are some of them just, like, dead or temporary or old, and we can get rid of them, you know? There's like a cognitive overhead to keeping stuff around, you know?  So we should probably add that to, uh, this new feature that we're filing for the, like documentation and repository cleanup and whatever."

"w.r.t. scripts/measure/ I think that measurement scripts are like a category of thing that, um, don't they usually become part of process decisions? Like, process decisions have their own measurements and measurement scripts, don't they? So should that still be there? If not, then we should put that into feature 503."

Seen that morning (git grep; first signs, not verdicts - the feature's reading of every script rules):
- `closed-before-375.txt`: 250 features closed before the closing report existed, let off it. Read by `rust/gate/crates/reviews/src/reviews/closing.rs`
  and written by `rust/gate/crates/cohort/src/close_check.rs --write-grandfathered`; named in `docs/process/FEATURE_CLOSES_WITH_REPORT/decision.md`.
  Both go with it where 498's `specs/closed/` can say the same.
- `scripts/measure/inline-census.sh` counts the Python left inside shell scripts, for feature 449's port, which is finished: likely dead,
  with its make target and `tests/hooks/census-guard-inputs.txt`.
- `scripts/measure/callgrind.sh` is a general profiler run by hand on any gate tool, tied to no one decision: if kept, not under `measure/`.
- Little named elsewhere: `gates/one-gate.sh`, `records-move.sh`, `gates/room_table.json`, `pages/pull-queue.sh`, `gates/verify_wait.sh`,
  `reviews/layout_carry.sh` (an old layout's caches). `scripts/CLAUDE.md` still lists `record/`, which holds nothing.

## 2026-12-22, about 10:37 AM Eastern: CLAUDE.md, "Mode A" and "Mode B", and a guide for each folder that needs one

"So, I just opened up my CLAUDE.md for this entire project, and right off the bat, the literal first sentence is this:

> This repository is the diagram project of the GM's L5R worldbuilding: building plans (Mode A) and settlement maps (Mode B), deliberately one package (docs/guidance/maps/package-boundary.md).

So two things. Number one, I don't think that calling things mode A or mode B is ever a good idea, because then you just have to remember, and by you I mean me, but also you, like which mode is which. So, like, we should just have, like, settlement maps and building plans. Although building plans isn't quite right either, because a plan file implies a certain type of map. So it's really, like, misdescribed, you know? Our building maps are not just maps of individual buildings, they are maps of buildings and compounds. And then our settlement maps are maps of settlements. But then more than that, this says deliberately one package, but I'm pretty sure that that's, like, a reference to the old Python code, which, like, implies that the very first sentence of our CLAUDE.md is just wrong. Now, I have not thoroughly reviewed our CLAUDE.md, but my inclination is to think that we probably have kind of assembled it over time, and that it has drifted, and that it really needs, like, a thorough review to see whether it is accurately describing in an efficient way, like, what the project is, and is it providing the information that a new Claude Code session or anything that reads it actually needs? This should definitely become part of Feature 503, and to be honest, this feels like the kind of thing where we probably need some kind of adversarial subagent check for it. Because just saying, "Eh, here's what seems right. I think we did a good job," kind of, like, doesn't work very well. Whereas having some kind of documentation reviewer to say, like, "Hey, this still doesn't look right. This still doesn't conform to our standards," seems good. Um, this is probably the kind of thing that we frankly need, like, a process decision for. But, um, maybe we could hand this, like what I'm saying here, off to our process reviewer notes, and then we can worry about that part later. But as part of Feature 503, we can at least try to clean up our CLAUDE.md, and maybe that should include any other CLAUDE.md files, and maybe that should include figuring out which directories should get a CLAUDE.md file but don't currently have one. Because if you're, like, editing files in a directory, it helps to have, like, a basic understanding of what's there and, like, when you should open one file or another in order to save tokens. And then that kind of CLAUDE.md file probably shouldn't be very large, because you don't want to load a whole lot of extra context in needlessly when you already know what you're doing, but it can save some work. You know? Uh, and again, the process reviewer can maybe figure out a more comprehensive set of, like, rules for this and how that gets checked and what, like, subagent checks should apply what standards to. But for now, if we're just doing an initial sweep, which I would like to do now, then I feel like we can make this work. Like, we can do something sensible to just put our project into a good state as part of Feature 503."

Found that morning: he is right about the sentence. `package-boundary.md` records a decision of 2026-08-27, docs only, not to split the
Python package `l7r.diagram`, deleted since. "Mode A" / "Mode B" (and `mode_a`, `mode-a`) stand in about 270 files outside specs/ and
records, 161 of them under `rust/`, one crate and one program among them: text is cheap to change, the crate and its command are a
rename of their own. 138 CLAUDE.md files stand; 51 of 79 crates have one. The standing check he describes is the process reviewer's (RN-234); here, the
sweep, with one adversarial reader who did not write the text.

## 2026-12-22, about 10:45 AM Eastern: docs/gm-rulings.md goes, its rulings process decisions

"everything about docs/gm-rulings.md and the associated docs/gm-rulings/ directory Looks like it either should just go away completely or be converted into process decision rules, like process decision idents, right? Because there's no longer a reason to have, like, a separate setup for, like, documented GM rulings that's, like, outside our normal way of tracking what decisions we've made and what the source of those decisions are and why they were made and what the history is, which is entirely what our process decision stuff is all about. So that should be cleaned up as part of feature 503. Like, anything that is not already a process decision can become a process decision, you know?"

Read that morning, headings only: one index file and twelve parts, about 223 KB, 163 entries, of three kinds:
- his words behind the process reviewer's notes (most of parts 4 to 12, headed `RN-nnn`), which each note points to: they go with the
  decision the note became, or with the note while it is uncovered;
- rulings on how we work: into the decision that applies them, as its source and history, or a new decision where none does;
- rulings that are no process: the setting's facts (burakumin neighborhoods inside a city's wall, a provincial city's 3,000, Ryusei's
  lineages) and how maps are drawn (true size, the aqueduct's banks). The session's proposal, to be put to him: these go to the guidance
  or the research page that applies them, not into process decisions.
The check on GM attributions (`rust/gate/crates/checks/src/checks/gm_attributions.rs`), four agent files and about 40 guidance and process
documents name the files as where his words stand: each is re-pointed, no words lost. New decisions go through the conversions' own
procedure, so this part waits for the conversion rollout to run cleanly again.

## 2026-12-22, about 10:42 AM Eastern: true size IS a process decision; docs/guidance/ to be weighed before it is decided

"Well you mention "guidance" and indeed there is also a guidance directory underneath our docs directory, and that one does not look as obviously wrong, but I am curious what you think about it. Like, in general, it seems like the whole point of our process decisions is that they are the guidance. Like, they are the guidance, and the checklists that they have are the guidance, and I just am extremely and increasingly skeptical that having guidance just in Markdown files in that way is useful. And so, I don't want to just tell you to get rid of it, because I do want you to tell me what you think before we decide what we put into Feature 503 about this."

"Now, I think that... You're right that setting and map rulings are not necessarily process decisions, although they can be, because a process is not just tooling for, like, our software factory that we're building. Our process can be, like, the process of building maps or the ways that we put that stuff into place. Um, and, like, I think we've talked about how in the long run we want that to be its own kind of category, so that when we extract the software factory stuff that we're doing into its own separate repo, that we kind of leave behind stuff that is map-specific. Uh, but I do agree that some of what is there probably does not belong as process decision rules, and that can go into other places, such as, uh, research or whatever. Um, I think that maps being drawn at true size does sound like a process decision to me, though. Like, that is the kind of thing that we would need some sort of enforcement on, even if that enforcement is just, like, part of our checklist or whatever. I mean, I would think that that would result in being, like, a process decision that gets cited in the actual code. Like, I'm, I'm actually kind of surprised to hear you say that, um, maps being drawn at true size is not a process decision, because that sounds like practically the definition of a process decision. That is something that deeply affects our map implementation. Unless you just meant that they aren't process decisions about our, like, general software tooling and how we build things. But as I've said, process decisions can cover both sorts of things."

SETTLED by this: how maps are drawn is a process decision, in a map category of its own that stays when the tooling is extracted. The
"third kind" above is only facts about the setting. It replaces the session's proposal there.
NOT SETTLED: docs/guidance/. Told him, for his answer: 71 files, 732 KB (maps 339, engine 233, research 160); about 40 of 2,262 recent
transcripts opened one (map and most research work on hold, and a reviewer's bundle is not counted); engine/gate.md still names Python
trees deleted 2026-11-07, usage/part-1.md is headed "roughly to scale" over the true-size ruling. Proposed: dissolve it - each rule a process
decision (map ones in the map category), what is no decision (drawing measurements, building programs) reference beside what it describes,
the dead part deleted; sorted file by file first, with the sorting shown to him.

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

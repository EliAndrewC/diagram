# 484 - docs/ and dev/ cleanup: an index, one documentation home, files kept small

The GM's words, verbatim (dictated). Substitutions: none needed.

## The request (2026-12-07)

> Speaking of CLAUDE.md files,
>
> It seems like most of our directories don't have them. Now, I don't want to make it sound like I think that every subdirectory of the project should get its own CLAUDE.md file, because I don't think that that is the case, because that would be very wasteful. But when I look at a subdirectory like the dev subdirectory, then there is really nothing that says what all of the different things here are for, what they are doing, and most of the subdirectories don't have that either. And that makes it seem like both a human and a future Claude Code session would likely need to have some kind of index with an explanation of what the different subdirectories are and what the different files are and when you would need them. This should be brief, but contain just enough information to know when to look. And then a subdirectory CLAUDE.md can have more information about which files there you would want to look at or why, et cetera.
>
> I also think that we need to do some documentation cleanup, because, for instance, we have a ./docs/ directory and also a ./dev/ Directory, but there does not seem to be any principled distinction between what is in one versus what is in the other. And I suspect that the answer might simply be that, in fact, we shouldn't have these two different directories and that things should be combined into one. But I am curious what you think.
>
> It also seems to me that many of the files and directories within these subdirectories are outdated, and I don't know if some of them are even really used anymore. And for example is ./dev/rust-gate/ Still used for anything? I mean, the last updates were last month, and there is no CLAUDE.md file in the directory saying what it is for. And frankly, this looks like the kind of thing that I thought we were now saving into our separate diagram-tooling-state repo. Is that not so?  Same question for ./dev/idle-log/
>
> ./dev/measurements Looks real and is actively being updated. But why is this not in the diagram tooling state? Like, why is this not in a separate repository? And there's also no explanation in, like, a CLAUDE.md here for what this is. And if these are measurements that we do want to be in this repository, then if they relate to any of our process idents, like our process decisions, then shouldn't they go into the process decisions ident subdirectories? Like, you store the measurements that you used and how they led you to make the decision kind of all in the same place?
>
> Some of these files are absolutely enormous, so big that I cannot even view them in GitHub such as dev/review-ledger.md And this makes it seem like this is like a ticking time bomb, where we have some files that are just growing much bigger, and if you or our subagents need to start looking at them, it's gonna just chew through tokens, you know? I mean, I thought that we had some project guidelines that prevented files like this from getting overly large, but... I know that we have other remediations as well.
>
> But this seems like a concern. And to be honest, one of the things that makes me scared to have you go through and review all of the files and directories in our docs and dev folders is that if you just do the naive thing and read all of them, then you might burn through all of my tokens for the week. You know what I mean?
>
> In fact, just to be safe, I probably want to set a soft cap of 25% now, just in case something goes horribly wrong, so that in the worst case, we'll only eat up a little bit of our weekly usage doing this.
>
> In general, do you think that I should personally go through and look at all of these files and figure out what should happen with each one and make a recommendation? Or do you feel like you are able to make some recommendations to me as part of this feature that we're talking about? Or maybe what I'm talking about here should be a different feature. I'm not sure. Like a general documentation cleanup feature that is distinct from the feature that is specifically about making our process ident directories contain information in a structured and intelligible and standardized way that is easy for both humans and LLMs to parse. The thing is, these things are related because we do need to pull in what's tracked elsewhere, as you say. So maybe we should just do it all at once. What do you think?

## The coordinating session's answer (checked by escalation-check: 6 KEEP, 1 MERGE, 1 corrected)

1. Soft cap: set to 25% (hard stop 30%) on the account this session runs on, which reads 19% now, so about 6 points of headroom. The other account's cap stays 80% (it reads 76%; lowering it below that would fire at once).
2. Measured without reading contents (ls, du, git log, grep for references - near-zero tokens): docs/ is 28 files, 1.2 MB; dev/ is 2,113 files, 72 MB. Only dev/idle-log and docs/guards have a CLAUDE.md. dev/review-ledger.md is 4.1 MB in one file (11,564 lines). dev/measurements is 18 MB in 1,175 files, last changed today. dev/rust-gate is 864 KB, 95 files, last changed 2026-11-07; live code names it (rust/gate/crates/cohort/src/cohort.rs, `RUST_LOG = "dev/rust-gate"`) besides feature 444's specs, so it is probably still written or read. dev/idle-log is 76 KB, last changed 2026-11-28, and code names it in three places (the idle-tests guard, the gate's rustc `kept.rs` records list, the feature report's sources), so it is live.
3. docs/ vs dev/: the root CLAUDE.md does state a split ("docs/ is the repository's process; dev/ is engine development and the append-only run records"), but dev/ also holds process material (review-ledger.md, process/, guard-messages.tsv, audits/). The split that seems to matter is by kind: guidance someone reads to know how to work; records that tools append to; generated artifacts. The tooling-state repo today holds only git-directory state (the record-checks answers and l7r-events logs, pushed after each landing - docs/worktrees.md), no committed dev/ files; it is one candidate home for records. My lean: docs/ keeps guidance, records get one home (here or tooling-state) by whether anything reviewed cites them, and dev/ dissolves - but the inventory should decide, not my lean.
4. Measurements into the ident dirs: agreed for any measurement a process decision rests on - the decision, its numbers and how they were got in one place. Engine and performance measurements no ident cites stay apart.
5. The review ledger: no size bar covers it (the file-scale check counts lines in .rs files only; the other bar is on research question pages). Programs read it fine; the danger is an agent Read-ing it. Fix: split it (by month or by feature) and put every .md under a size bar - by bytes as well as lines, since the ledger's 4.1 MB is only 11,564 lines - the check refusing growth past it.
6. You don't need to review every file. I can do it cheaply: an inventory from metadata alone - per path its size, last change, what code, Makefile targets or docs reference it, and whether a tool writes it. That sorts most paths into live-tool-written, live-read-by-people, or dead, with no file contents read. Only the doubtful ones get a short read, capped. You review a one-page table of recommendations (keep / move / merge / delete, each with its evidence), not the files.
7. One feature or two: I'd make the cleanup its own feature (484), run its inventory first, and let 483's pilot use it. 483 is a format standard rolled out to 104 ident dirs, one pilot first as you asked; the cleanup moves and deletes things and may move some to another repo, and mixing them makes one feature too big to review. The inventory is the shared piece, so it runs once and feeds both. Shall I file 484 (not worked, as with 483)?

## His filing, and his view on two documentation directories (2026-12-07)

> yes please - And for what it's worth, my opinion is that we need a very compelling reason to maintain two separate documentation directories for two different types of documentation. And that if we want to divide up different things like this, then we can accomplish that through different nested levels of a docs directory. But I'm extremely skeptical about having two different directories for project documentation, particularly when it is not remotely obvious from the directory names what separates them. But sure, go ahead and file it.

Status: filed (question 483#1, answered yes), not worked. Its inventory runs first, from metadata alone, and feeds 483's pilot; the specifics are talked through with the GM before any spec is drafted.

## On the inventory, and on his words in the docs (2026-12-07)

> I feel like your inventory should probably look at some of the contents of the files, just to basically see what's in them, but without reading the entirety of those files. Also, one thing that I think is relevant to both 483 and 484 is the convention of recording my words. Now, this is a useful part of the way that we use Spec Kit, because when a feature is being implemented, it is important to capture what my words are to make sure that our feature reviewer, both before and after a feature or task is implemented, is able to check whether or not what we implemented is what I asked for. However, I am extremely skeptical that having my words scattered throughout our documentation, like in our process ident directories and in just all the various places where I am seeing them, is useful. I feel like this probably just consumes tokens and space by essentially repeating information. Now, if we want to refer to the feature where something was implemented, then that seems fine, because then if there is ever a need to go look at what my words were, we will know how to look that up. But I've got to say, including my words in, like, just all of these different places seems wasteful to me. So I'm curious what you think about that question.

The session agreed: his words live in a feature's request.md (and docs/gm-rulings.md for rulings no feature recorded); elsewhere a
pointer, with a short inline phrase only where the exact wording is the rule. The inventory takes a capped peek at contents.

## Order (2026-12-07)

> Okay. I think we should do 484 first. What do you think? And do you think that there's more that we need to talk about first?

## Go-ahead for the spec (2026-12-07)

The session's answer (escalation-checked) set the spec's defaults: the inventory (metadata for every path, plus a capped peek of
the first 40 lines or 2 KB and the headings for each loose file and a small sample of a folder of many similar files, under a hard
token budget stated in the spec, stopping and reporting at it); one docs/ tree nested by kind (guidance, records tools append to,
generated artifacts) with short CLAUDE.md indexes and the root CLAUDE.md naming every top-level folder with "look here when";
records kept in the repo where something reviewed cites them, uncited logs to the tooling-state repo, a process decision's
measurements into its ident's folder; one size bar for every .md in bytes and lines, review-ledger.md split by month; his words
in request.md and docs/gm-rulings.md alone, a pointer elsewhere; and the order - the inventory and his review of its one-page table
(keep / move / merge / delete, each with its evidence, nothing deleted without his yes), then the moves, then the indexes and the bar.

> Sounds good. Please proceed with that. Thank you.

## The size bar (2026-12-07)

> Wouldn't file size be better than line count?  Something like 20 KB?

The session agreed: bytes are what a reader's tokens track (review-ledger.md is 4 MB in 11,564 lines), and 20,000 bytes matches
the research record's existing page bar. Measured that day: docs/ has 15 of 27 .md files over 20 KB, dev/ 30 of 582.

## Go-ahead to build (2026-12-08)

> please proceed with 484 - I skimmed the spec and it looks okay, though the proof is in the pudding, so we'll see how it turns out, and I can give feedback afterwards

## No gate on moves and deletes (2026-12-08)

> To be clear, because we are using version control, it's not really that big of a deal if we delete things and then push those deletes, because the things are recoverable if we decide to undelete them later. So you don't need to worry about nothing moving or getting deleted until I've said yes. And in fact, I think that you should proceed with making the moves and deletes, and then I can review more easily how it looks when you're done, which is easier than reviewing the table. So please make that change to the plan.

## One process folder, and a per-file audit (2026-12-08)

> I don't like having a docs/process folder and then a docs/guidance/process folder as separate things.
>
> And in general have we audited each file and directory to see whether it still needs to exist?

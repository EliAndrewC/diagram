# 483 - the process ident directory's format

The GM's words, verbatim (dictated). Substitutions: none needed. The trailing "Um," and "Uh," fillers are kept as he said them.

## The question (2026-12-07)

> Okay, that's great to hear. Thanks. Um, I guess what I'm curious about is a few things as I'm looking at some of these directories. And that's basically whether or not what we have here is the right format. So for example, I guess every one of these directories is named for the ident that it is, which I think that makes sense. That seems like exactly what we want, because that means we know how to find something. And then it looks like they all have three files. Uh, maybe some of them have more. I have not checked. But it looks like we've got, I think, 105 different process idents, or actually I think it's 104 now that I'm looking at it. And, and then the ident.json file seems pretty sensible to me. You know, it's brief, it's mechanically parsable. That seems great. And then there's a decision.md and a history.md. And the history, I'm a little bit unclear whether this is like the format that we want. And I'm also a little unclear for the decision. I personally find the decision file to be difficult to read, because it's these like large blocks of text in tables such that even though it looks like it's got all the right information, I feel like I as a human would struggle to ingest this. But it might be that an LLM like yourself has no trouble parsing this, understanding this, and that this just kind of has everything that you need in a format that you find useful, that you will easily be able to do stuff with this going forward. So what do you think about that? Because I am dubious, but I am looking at this from the perspective of if I, a human, were reading this, then I would want the information laid out differently. But to you as an LLM, it might just be that tables filled with giant rambling paragraphs of text are pretty much just the same to you as well-formatted sections and subsections and paragraphs and things of that nature that are extremely well organized, you know? What do you think?

## The coordinating session's answer (checked by escalation-check: 3 KEEP, 1 REWRITE)

Measured on main at 22c14a227c, 2026-12-07: 104 decision.md files; 92 carry an "Its guards" table (rule | mechanism) whose rule
cell is a whole paragraph, each table row one physical line; the median file's longest line is 1,246 characters, the longest 6,930,
and 32 lines run past 2,000 characters. A search hit returns the whole row, the file reader truncates lines past 2,000 characters,
an edit must match a unique string inside a 7 KB line, and two changes to one row conflict in git as one whole line. The cell mixes
the rule, its why, the GM's quoted words, the feature history and the enforcement. history.md's dated, append-only form is right,
but today's entries are provenance alone ("moved verbatim from docs/guards/05-guard-table.md at cdf0f71b88"); the incidents and
earlier rulings still sit inside decision.md's cells, since 481's plan (D12-D14) moved the rows verbatim. Proposed: fixed sections
with short paragraphs (the rule; why; enforced by; escape; trigger / re-measure; knobs, a short table only), the dated rulings moved
into history.md, a length check in check-process-idents, and the 104 files restyled in waves, each checked to lose no fact (481's
SC-002). Nothing in 479 or 481 fixes decision.md's internal layout. Restyling makes the process claims citing these files owed a
re-check (report-only while the claims switch stands at report).

## The direction he gave, and the filing (2026-12-07)

> Okay. That's good to know. I think that a good way to go about cleaning this up is probably not to do it all at once, but to do it maybe for one thing, and then I can review it. And then once we agree that what we have makes sense... For, like, a single one of these idents, then and only then can we roll it out to the rest of them. And I think part of this will likely involve having us... Perhaps even pull in some things that are currently being tracked elsewhere that would then become part of that directory. And also, I feel like one of the things that should likely be in this directory is a CLAUDE.md file, right? I mean, is there any reason to have what we have in decision.md rather than in a CLAUDE.md? I guess the reason to not use a CLAUDE.md is if we think that we are going to end up touching or otherwise dealing with files in that directory in circumstances in which we do not want to load that directory's CLAUDE.md into our context. So when that happens, then we want to keep things out of our CLAUDE.md. And certainly, if we do have a CLAUDE.md in each of these ident directories, then we would want to keep it light, keep it small and terse, and not put more information in than we need. And then if there is information that, for example, is currently in decision.md that we want to keep, but that we don't want loaded every time, then we would put that somewhere else. But I'm just trying to figure out what the best practice should be here for this kind of thing, you know? So yes, file it as a feature. No, do not work it, and then let's talk through what we want the specifics of the feature to be before we move forward.

Status: filed, not worked. No spec is drafted until the GM and the coordinating session have talked the specifics through.

## 483#0 / 483#2, answered (2026-12-07): the rule reaches the code that cites it

The session explained the gap (a `// PROCESS: <IDENT>` citation beside a cited setting; the ident's CLAUDE.md never loads for a
builder editing that file) and recommended leaving it out of 483. The GM's answer:

> Actually, I think that this is a good idea because this feels like something that it would be mechanically checkable. Right? Like, it is useful for us to have these one-line comments because they allow us to find all of the places where a thing comes up. So I think that not only should we do that, then yes, we should include this in 483, because this is deeply tied to what the format folder is supposed to all be about.

So 483 includes the one-line summary on each citation, held to the ident's own summary by a mechanical check.

## 482 folded in (2026-12-08)

Asked (482#0) whether to fold 482 - the format of dev/process/coverage-sources.md, stored file or printed on demand, and the same
for other hand-kept reference lists (specs/482-coverage-sources-format/request.md) - into 483 when the two are talked through:

> yes definitely

So 483 takes 482's open questions; 482 closes as folded into 483 once 483's spec carries them.

## The overnight pilot (2026-12-08)

> Okay. And then do you think that you will be able to do the other feature, the 483 that we folded 482 into, once we're done with this? I mean, not the whole thing, obviously, but do you think you could pick that one representative ident and then take a run at producing what you think it should look like? So that in the morning, after you're done with both, after letting this run overnight, we can review both of them together and then see whether and how to proceed?

> And also do whatever other parts of 483 it makes sense to do in advance of that review, of course.

## The talk-through, recorded (2026-12-08)

The 2026-12-07 status line above ("No spec is drafted until ... talked the specifics through") is met: the talk-through ran in
the conversation of 2026-12-07/08, and its outcome is below. The session's answers here were each escalation-checked; the GM
answered 483#0/#2 (in scope, "mechanically checkable"), 482#0 ("yes definitely"), asked for the overnight pilot, and said "do
whatever other parts of 483 it makes sense to do in advance of that review".

### The session's answer on CLAUDE.md and the layout (escalation-checked: 3 KEEP, 4 REWRITE, 1 CUT)


A. When a CLAUDE.md loads: Claude Code loads a directory's CLAUDE.md when a file in that directory is read with the Read tool. Grep and bash reads don't load it, and neither does check-process-idents, which reads by program. Who reads an ident's files: a session following a `PROCESS: <IDENT>` citation from code, a builder editing the ident, the process-drift and process-assessor checks, the round arbiter. Each of them wants the rule in context, so auto-loading a terse card costs nothing they would not read anyway. The one costly case is a sweep that Read-s many idents, such as a process-drift wave: each read pulls in its card, so the card must stay small (about 1-1.5 KB) and must never hold the rationale. The project already works this way: research/CLAUDE.md auto-loads and carries "the RULES and an index", and the reasons (your words, the incidents, the measurements) sit in docs/research-record-rules.md, read on demand. docs/process-decisions.md is kept on-demand for the same reason, so that options we turned down never land in auto-loaded context. So my answer to "is there any reason to keep decision.md rather than a CLAUDE.md" is no: the rule goes in CLAUDE.md, and the reasons go in a file read on demand.

B. A CLAUDE.md does not solve the real entry point. Someone editing rust/guard/x.rs with `PROCESS: X` in it never opens dev/process/X/, so nothing auto-loads there. Getting the rule to that reader is a separate question (the citation could carry a one-line summary, or a hook could print the card).

C. Proposed layout per ident:
   - CLAUDE.md: the rule card. The rule (1-3 sentences), enforced by (bullets), escape (when fair), trigger, then an index of the other files, each with its "load when".
   - ident.json: unchanged.
   - why.md: the incidents and your words, opening "Load this file when: changing, disputing or re-measuring the rule."
   - history.md: dated entries, including the rulings and feature references now inside decision.md's table cells.
   - Where the ident has them: measurements.jsonl and self-assessment.md (REVIEWER_CALIBRATION already does).
   - decision.md goes away, split into CLAUDE.md and why.md. That reaches beyond the files: check process-idents requires decision.md (docs/process-idents.md, the file table), and process claims are fingerprinted on, and bundled with, each cited ident's decision.md. The checker, the claims fingerprint and the process-drift bundle all move to the new files with it.

D. Pulling in what is tracked elsewhere. The candidates are each ident's entry in docs/process-decisions.md (the dated decision records, with numbers and declined options), its rows in docs/gm-rulings.md and dev/audits/, and the arbiter rulings that name it. The pilot will show how much exists per ident and whether moving it or pointing to it is better.

E. The pilot: I'll pilot COORDINATOR_ONLY_ORCHESTRATES. 92 of the 104 decision.md files share its shape (an "Its guards" table), and at 7.6 KB, with one 3.5K-character cell, it tests splitting the rule from its reasons. (WHO_MAY_WRITE_WHERE and ROUND_ARBITER_RULES_AT_TRIPWIRE are larger, at about 10.4 KB each.) If you'd rather test pulling in the extra files first, REVIEWER_CALIBRATION is the one that already has measurements and a self-assessment.

F. Question for you: should this feature also take on getting the rule to the citation site (B), or leave that for later?

### The citation summary, as the session laid it out after 483#0/#2 (2026-12-07)

- One source: each ident's ident.json gets a `summary` field, one line of about 80 characters; the CLAUDE.md rule card opens with
  that same line.
- The citation: `// PROCESS: REVIEWER_CALIBRATION - re-measured every 100 landings; change only with a new measurement`. A grep for
  `PROCESS: <IDENT>` still finds every place the rule applies, and each hit now explains itself.
- The check: check-process-idents refuses a citation whose summary differs from its ident's `summary`; its error prints the exact
  line to paste.
- Rewording: a make target rewrites every citation of an ident from ident.json.

### The overnight plan, as the session answered the GM's request (2026-12-08)

- After 484's moves: 483's spec (482 folded in), scoped to one pilot ident; then the pilot built: the CLAUDE.md card opening with
  the summary, `summary` in ident.json, why.md (incidents and reasoning, pointers to the GM's words), history.md (the dated rulings
  out of the old table cells), the ident's measurements moved into the folder, and every code citation carrying the summary.
- check-process-idents accepts both the old and the new layout during the rollout, and holds each citation's summary to the
  ident's, so the other 103 idents keep passing; the process claims' fingerprint and the process-drift bundle follow both layouts.
- The pilot ident: COORDINATOR_ONLY_ORCHESTRATES (the guard-table shape 92 of 104 share).
- 482's part: a short written proposal for coverage-sources.md's format beside the pilot, not built.
- The other 103 idents and their summaries wait for the GM's review of the pilot.

## The GM's review of the pilot, 2026-12-09 (COORDINATOR_ONLY_ORCHESTRATES's CLAUDE.md)

> > A promise to do better is not enforcement: a guard holds it.
>
> Is that line really necessary? I mean, that's always true about everything, and so I'm nervous about putting a sentence like that into, like, every single process decision.

> I also notice we've got this section:
> ```
> Files here
>
> why.md - load when changing, disputing or re-measuring the rule.
> history.md - load when tracing when a part was added.
> measurements/ - load when re-measuring what the guard sees.
> ```
>
> In addition to the fact that, that leaves out the ident.json file, then I wonder whether this section is necessary at all for process decision directories that contain only the standard files and subdirectories. So, like, I understand why we wouldn't mention ident.json, because that is a mechanical file that is always there. But if Y.md and history.md are files which are always present, and if a measurements directory is something that we always expect to be present, then I don't think we should waste the space or tokens specifically listing it.
>
> I will review the other files next to see if I have similar feedback on them.

> For the history.md file, I see that I am still being quoted, which I thought we had decided not to do anywhere except the specs.
>
> Similarly, this line seems like waste when it is similarly true every time:
>
> > Append-only: one dated entry a change.
>
> I'm shocked to hear that a measurements directory isn't standard. Like, shouldn't every one of these idents have measurements that we would take when reviewing them? I mean, I understand that not all of them currently have measurements today because we've just created most of them, and the things that we ported to become process decisions with their own idents are often things for which we did not already have historical measurements that we were able to copy in. But shouldn't it be the case That literally all of these can be measured? What am I missing?
>
> More generally, I don't really like what I'm seeing for most of these history entries. They are mostly saying what, like we did a thing. And to some extent, we are saying why in some cases, but not others. And So I think that what actually goes into a history file should be quite different than what we have here. The idea behind this kind of history file is so that when we are making changes later, we can look at things like what was already considered and measured. And thus, when we are considering a change, we can see, for example, whether we had previously considered making that change and what led us to reject it, and whether or not that kind of logic still applies or if our circumstances are now different, et cetera. But nothing that's in this file that I'm seeing looks useful. The format is wrong, and I can't imagine this actually being worthwhile. So it doesn't seem like it would do anything other than consume time and tokens.
>
> Also, I don't understand why we are having section headings at the top of these files like this one:
>
> > COORDINATOR_ONLY_ORCHESTRATES: history
>
> That provides no information that the directory path does not already give us, so why is it even there? The same thing should apply to our other files in the process identifier screen.

> For `why.md`:
>
> > Load this file when: changing, disputing or re-measuring the rule.
>
> It seems completely pointless to say when you should load a file at the top of a file that would already need to have been loaded for you to have that information. So this just seems counterproductive.
>
> This seems like always-true information we don't want to repeat every time:
>
> > The rule and its guard are in CLAUDE.md beside this file; the dated changes are in history.md. This file holds the reasons: the incidents behind each part, what each part refuses and passes in full, how the escapes are shaped, and how the guard was checked.
>
> More generally, this file looks extremely verbose and contains a lot of information that is way above and beyond what we need, and which, if anything, is likely to confuse someone looking at it in the future. One of the first things that it does is say where the GM's words are located, rather than simply listing the originating spec kit feature and tasks where this can be found. So, that is already very wasteful. But then, we go on to give what is essentially a history of how this came about, talking about the first incident and the rules, the second incident, later rules, et cetera. We go on for paragraphs talking about how we got here, rather than opening a document that is called why.md with a description of why we are doing this and why it is implemented this way. Do you understand how this entire file is just fundamentally misstructured, laid out wrong, and is not conveying the right information?
>
> Finally, the kept elsewhere and pointed to section looks like something that shouldn't be in this document specifically, even though it is a useful thing for us to have. Quite frankly, this looks like something that should be probably another JSON file that is mechanically assembled, rather than something that goes into a Markdown file that we have to hand edit.

> I'm not going to bother looking at the measurements directory scripts and figures in detail, but I would expect a few things out of a measurements subdirectory that I don't see here. One is that I would expect that directory to itself have a subdirectory containing measurement results.  And then measurements/results/ would itself have a subdirectory for each time we did an evaluation and actually used our measurement tools to take measurements e.g. measurements/results/2026-12-09_08:13:54 or something.  That seems like the correct place for what I see now as the results.md file.
>
> Though frankly, that file looks like it itself contains a combination of things that I would expect to be in the history file, because they are conclusions that we have drawn based on the measurements that we have taken. And then also a high-level explanation that I would expect to belong in why.md, and then actual data that I would expect to be here. And then a where the open parts live section that really doesn't belong here, and belongs, I guess, as the index of things that we are referencing and that reference this. So this entire file is just a complete mess. And I think that we need a well-thought-out and structured way that the measurements directory for any given process decision is laid out. I would expect that the, our history file would itself be an index or contain an index of each of the measurements that we have taken. And beyond that, this is such a mess that it's hard for me to even say what it should look like, to be perfectly frank.

> Also, with regards to the measurements directory, I expect that the measurements directory probably needs its own index or CLAUDE.md or what have you, probably a CLAUDE.md, of what tools it actually has, so like what scripts it used or if it's entirely making use of built-in tooling, which is great. Then just a brief explanation of what that tooling is and how it was invoked and how it should be invoked, et cetera. Just so that when looking at the measurements in the future, it's clear what we're looking at and whatnot. But again, this should be a very short CLAUDE.md because it might get loaded a lot. And indeed, it will be loaded anytime we look at our measurements. And to be honest, I'm not even 100% sure that it should exist, because in cases where the history index could simply say in a sentence or two how things were gathered and the s- there are no custom scripts that need explanation, then we can omit a CLAUDE.md. But in cases where we do have to write custom tooling, then we probably have like a CLAUDE.md that explains it.

> Do you feel you have enough feedback from me now to go over this reference process decision and then update your pilot proposal while I am at work so that when I get back, I can take another review of it, and then we can keep iterating until I like what I see prior to telling you to move forward with updating all of the other directories to match this format? Does that sound good?

(The session's answer to his "What am I missing?" on measurements, 2026-12-09: nothing - every ident should be measurable; ident.json's self_assessment accepted "none" and 55 of 105 idents took it, mostly those ported with no historical figures, so the format should require one and make measurements/ standard.)

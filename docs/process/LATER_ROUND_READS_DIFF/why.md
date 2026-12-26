A re-read of unchanged text is review time paid for twice. The reviewer's contract already said that a later round reads only what
changed, and both rounds of one small amendment still read every file end to end, 363 s of a 700 s change (measured 2026-09-14). The
dispatches had asked for more than the rule: a whole spec, and questions about all of it. So the tooling rewrites the dispatch, and no
session has to remember. The round is never refused for being a later one.

`later_round_rewritten` covers a prompt that names a `specs/open/features/<feature>` directory the tree holds. With no such name, or a directory that
is not there, the dispatch passes as written, since there is nothing to diff. Two other holds can stop a later round before it is
rewritten: `STALE_TERMS_SEARCHED`'s search for old values and `ROUND_ARBITER_RULES_AT_TRIPWIRE`'s round cap. Each is its own decision,
in `docs/process/`.

`changes_read_alone` ends in a grep because the instruction to scan the rest for contradictions invited a full read. A change can still
make another passage false, so the passages that share its ids and terms are read. A passage no hit names is not. The bound is on time
more than on tokens: two bounded rounds ran 109 s and 102 s against 229 s and 160 s for full ones (measured 2026-09-14), but a hit is
read in full. A whole-spec question in the session's prompt is answered from the diff and a grep.

`mode_told_apart` lets the two other reviews through because each needs a whole reading: a plan review finds the plan's decisions itself,
and an exception check comes before any later round. The marks are the contract's heading forms. A line opening `MODE` is
read for the words "plan" and "exception", since there the session is naming its own review. What no mark decides is a spec review.

`routed_to_verify` exists because the later round is a narrower job, and the twin's contract is about half as long. A hand dispatch of
the twin is the same review, so it gets the same rewrite, snapshot and count. To have the whole spec read, use the escape.

`verdict_recovered` takes the newest transcript of either reviewer whose prompt names the feature. Other agents' transcripts are passed
over: the agent that runs a review cycle names the feature too, and its reply is no verdict. A transcript that names
no agent type is read as a reviewer's, so that a harness that stopped writing the type would leave the guard reading the newest
transcript of any agent, rather than finding no verdict at all. The guard's own test fixtures write no type either. Transcripts are the session's own, so a new session finds none and falls back on the spec's
Review history, which the session wrote; the preamble says so, for the reviewer to judge the items against the request. The history read
is that of the newest dated spec part (`spec-<date>.md`) that has one, else `spec.md`'s. With neither, the preamble says none was found.

`snapshot_base` keeps a copy of the directory as the last reviewer was given it, so the diff is exactly what changed since that reading.
It is kept in the checkout's common git directory, `review-round/<feature>/`, so it is never committed and every work tree of the
checkout shares it. The message for a recorded round with no snapshot comes once because that same dispatch takes one.

A limit of `later_round_rewritten`'s diff: where a review cycle froze the request at its start, the request's files are left out,
because words added to them later are the next amendment's. That rule is not this decision's: a decision still to be written will hold it.

`unheld_named` exists because the snapshot holds only `md`, `json`, `txt`, `py`, `html` and `csv` files of at most 2,000,000 bytes
(`SNAP_MAX_BYTES`, a CONVENTION no source sizes). A change to any other file is missing from the diff, and the reviewer could be told
that nothing changed. The guard keeps such a file's digest in `unheld.json` beside the snapshot, not its text, and the reviewer reads the
file where an item rests on it. A file now within the size that was over it is named and left out of the diff, which would show it as
all new. A snapshot from before the digests were kept cannot tell what changed, so it says that once.

`spent_when_sent` is needed because every guard judges a dispatch and none knows of another's refusal. The write waits until all of them
have passed it.

`pass_restarted` follows from a spec being accepted: what comes after is an amendment, with rounds of its own. The arbiter's accept, or
its finding of a process fault, on one of the pass's rounds ends the pass as a FAITHFUL does. A close the session records counts only when its Review history entry says FAITHFUL, is new since the last dispatch, and names an arbiter's ruling on this pass (`@<round>`)
that accepts, finds a process fault or directs the close. Without that condition a line the session wrote alone would reset the count.
NOT-REVIEWABLE at round 1 means the substance was never read, so the next dispatch passes as written and stays round 1. At a later round
there was an earlier reading to compare with, so the dispatch is rewritten and keeps its number.

`full_read_escapes` is for a spec so changed that a diff misleads, such as one restructured. The two other
holds are asked of it as of any later round, each with its own escape: a full reading is the dearest kind of round, so it is the worst one
to spend on text left stale, and one that was not counted would let a review go on past its cap. The snapshot is still taken, so the
round after it has a base. The round takes the next number, or opens a new pass where the last one was accepted. Where no snapshot
stands it is round 1, and nothing is searched. A reason is two words and eight characters or more, `GUARD_ESCAPE_STATES_REASON`'s floor for every guard's escape, a
ruling, not measured; a shorter one is refused as none. It is logged. For anything less than a whole reading, send the dispatch
plainly and let it be rewritten.

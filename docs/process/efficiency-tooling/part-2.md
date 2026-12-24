# The efficiency tooling, in one picture - part 2 of 4

Part 2 of [efficiency-tooling.md](../efficiency-tooling.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T35).

## 3. The command is refused, corrected, or answered before it runs

The `PreToolUse` guards, most of them about efficiency. **The rule is
that a refusal is the LAST resort**, because a refusal costs a model round trip - the exact thing it
is trying to save. The ladder: REWRITE where the guard already knows the compliant command; TEACH FOR
FREE where a block cannot be avoided but the lesson can arrive earlier; refuse only where the action
is destructive or the refusal is itself the content.

<!-- PROCESS: EXPENSIVE_RUN_NOT_REPEATED.streak_refused_once -->

| guard | the degenerate case it exists for | what it does now |
|---|---|---|
| **`measure-hooks`** | *"rerunning five minutes of tests after many small quick changes"* | counts expensive runs (`make done FULL=1`; `make test-full` left with pytest, feature 449 T213) since the last thing that made the numbers stale - an **engine edit** or a **commit**. A *test* edit deliberately does NOT reset it. Blocks the **second**; the **first** carries the batching reminder for free. Escape `MEASURE_OK` |
| **`gate-hooks`** | `quick` and `done` chained, the cheap run repeated inside the expensive one | `quick` + `done` in one command are **combined**, not refused (its `-k` subset block left with pytest, feature 449 T213). Escape `GATE_OK` |
| **`batching-hooks`** | many single-call turns - the dominant cost | a rolling window: 3 of the last 6 turns each a single quick read-only call blocks the next recon-shaped one. **Warns one turn early**, free - and since feature 249 the notice speaks on ANY single-call turn at one below the bar, a folded or backgrounded command included, because the window counts round trips whatever their shape and a notice that carried the block's shape test stayed silent on exactly the folded recon the playbook asks for. Since 2026-09-26 it speaks on every such turn AT OR ABOVE one below the bar and says a folded command still counts: at exactly one below, a session that heeded it by folding stayed loaded, heard nothing more, and was refused cold on a later bare read (29 of the 42 blocks since 249 that the transcripts hold came 3+ turns after the last notice). And since the GM's option A the same day, only a BARE single read fills the window at all: a folded, heredoc or test-run command has already batched, and a run of them is usually a dependent chain no message could merge - 71% of the turns before those blocks were folded single commands, and after a block sessions mostly sent another. The bar re-arms higher after each firing and decays back |
| **`make-only-hooks`** | reaching an expensive path around `make`, where the cheap question cannot be asked first | refuses an engine entry point, a bare cargo or binary and a foreign makefile and NAMES the target; **rewrites** an engine entry point a one-line `$(RUN).<module>` recipe wraps into that target, the table derived from the Makefile at hook time (feature 212); its pytest branch (a targeted run rewritten into `make test-file`) left with pytest (feature 449 T213) |
| **`no-poll-hooks`** | burning wall clock watching a job the harness will notify you about | refuses a busy-wait; **corrects** a self-matching `pgrep` to the bracket form; **permits** a backgrounded loop whose condition reads a FILE (the `setsid --fork` shape). Escape `POLL_OK` - which permits the WAIT and nothing else: an escaped command's self-matching `pgrep` is still bracketed (GM 2026-09-08, after an escaped waiter looped for hours on a finished gate) |
| **`pair-hooks`** | the independent review running AFTER the gate, adding its whole runtime to the wall clock - and running AT ALL when nothing about a settlement's layout moved (feature 231) | since feature 383 the gate **runs as typed** and asks no review lookup: a review comes due at the feature's hourly checkpoint (`make tick`'s hold) or at the landing, and `make verify` writes the snapshot and one prompt per owed unit (features 212 and 231 rewrote the gate into `make verify` and held the turn's end; both retired). A review dispatch still asks which units are owed, by `l7r-gate reviews owed` (449 T89). Escape a dispatch's `PAIR_OK` |

| **`shell-check-hooks`** (feature 236) | a command that cannot work being sent anyway: the failure costs the command, a model turn reading it, and a second attempt | refuses BEFORE the command runs, with the parser's own message, on four rules that each record separately - it does not PARSE (`bash -O extglob -n`, the options the tool's own shell can enable, because plain `bash -n` refuses work the tool runs); a backtick span bash would EXECUTE, which no parse can see because it is valid syntax; a `git commit -m` with a double quote, a newline or a second `-m`, naming `git commit -F - <<'EOF'`; and a co-author trailer addressed to anything but ours. Measured on 238 real commands: 2 parse refusals, both of which had also failed at run time, 0 false positives. Escape `SHELL_CHECK_OK` |

| **`review-round-hooks`** (feature 249, GM 2026-09-14) | a `spec-fidelity` round after the first re-reading the whole spec - two rounds of one small amendment read every file end to end and were over half of an eleven-minute change, with the contract already saying "only rereviewing the new stuff" | **rewrites** a spec-review dispatch (MODE 2/3; a plan review or an exception check passes untouched) for a feature it has seen before: the previous round's verdict verbatim from the session's own subagent transcript and the diff of the feature directory since that dispatch are PREPENDED to the session's prompt with the MODE 3 instruction, so the reviewer reads those and grep hits only, whatever the session wrote. The first dispatch snapshots silently. Escape `REVIEW_ROUND_OK="<reason>"` for a deliberate full re-read |
| **`make agent-census`** (feature 251, GM 2026-09-19) | nobody knew which subagent check the tokens went to - the tiering question was being argued from intuition | reads every subagent transcript: runs, turns, input, output, thinking and the model each run ACTUALLY used, per agent type; usage folded per message id at its maximum (a transcript repeats a message per content block). First finding: input is 75-90% of a check's cost, and the largest consumer is the ad-hoc `general-purpose` agent - 72 runs dispatched with no model, 62 of them on Fable |
| **`make quote-verbatim` / `record-prepass` / `size-table`** (feature 251) | the mechanical first step of three checks done by a model turn by turn - and done WORSE: a model reads tokens, not characters | three scripts run BEFORE `quote-check`, `record-format` and `size-audit`, their output named in the agent's prompt. On its first slice the verbatim script found two character differences a recorded Opus run had missed and showed one of that run's DIFFERS to be false (the live page carries the quoted characters) |
| **the batching line in seven agent contracts; `make source-pages`** (feature 255, GM 2026-09-19) | a check's cost is its turns times its context (251 R9), and six tooling candidates claimed to cut one or the other | each candidate re-run on RECORDED cases and kept only if it hit every recorded finding for less. ONE stood: "send the reads, greps and fetches you already know you need in ONE message" - a later review round in a third fewer turns and a quarter less weight, nothing missed. Every candidate that cut what a check READS (registry entries handed to `source-applicability`, scoped text for `record-format` and `quote-check`, `review-facts` and a shorter contract for `settlement-review`) LOST recorded findings and was reverted: what a judging agent reads on its way to a finding is part of how it finds it. `make source-pages` saves a page's full text where a fetch gives an extract - with it `source-reader` missed nothing and corrected a recorded false CONTRADICTED, at a quarter more weight, so it was put to the GM, who adopted it (2026-09-19): the session runs it BEFORE `source-reader` and the agent greps the saved pages. The fixed context measured: the project `CLAUDE.md` is 5.0 k tokens of every subagent's first turn and the memory index 6.7 k; the appended system prompt does not reach a subagent (`specs/255-cheaper-checks-by-tooling/research.md`). **The FINDING in this row stands; its CRITERION is no longer the bar.** "Hit every recorded finding" assumes two runs of one check agree, and feature 260 measured that they do not - three runs of `record-format` on one entry agree on eight terms and differ in the tail, in every condition. A scoping change is judged now by whether every candidate `make record-prepass` raised was ruled on in both conditions (`docs/guidance/research/research-record-rules.md`, "What proves a cheaper check is still a good check") |
| **`omitClaudeMd: true` in every defined agent** (feature 256, GM 2026-09-19) | every subagent was handed the root `CLAUDE.md`, the nested ones its reading pulled in and the session's memory index on its first turn and re-read them on every turn after - 47-67 k tokens of fixed context, most of it written for a session and not for a check | one frontmatter line per agent file, after each rule a check leaned on was MOVED into its contract (a rule-by-agent table over all three files). Proven on recorded findings with the agent dispatched as a real subagent: nothing missed on three cases, the first turn down from 55-63 k tokens to 8-12 k, the weight down a quarter. An ad-hoc agent keeps the files. Eight more agents were then paired (ten of twelve in all), each reply scored finding by finding by an independent reader: BOTH legs of most pairs caught what the other missed - a single run of a judging agent is not a stable oracle - and two losses were one-sided: `entry-drift`, repaired by moving the research doctrine's point into its contract (re-run DRIFTED), and `spec-fidelity`, not settled, which keeps the files - the session measured that and recommended it, the GM approved - until a three-samples-a-leg run can tell the field from variance. The tier test enforces the field on every other agent file (`specs/256-defined-subagents-without-claude-md/research.md`) |

**Two static checks joined the CHEAP phases in the same feature**, on the same reasoning one rung
down: `l7r-gate check house-style-delta` is a `make quick` phase (a British spelling in the delta or
in an untracked file, which is where they were arriving once the corrector only saw `Edit`), and
`l7r-gate check spec-lint` runs in `static` and at push (a measured figure with no research pointer, a
withdrawn figure still standing, an orphaned `FR-`/`SC-`, a stale task list). Both are cents against
the thing they save: twenty `spec-fidelity` rounds over two features cost 91 minutes, and at least
eight of those findings were mechanical.

**Every guard's ESCAPE is an invocation too, since feature 169.** Every token matched in a COMMAND goes through
the escape rule (`hm_escape.py escape <TOKEN>` then; the guard's `l7r_base::escape` since feature 449); before that they were bare substring tests, so a grep for a token or a
commit message quoting it escaped the guard - and, in `measure` and `gate`, also reset the state that
decides whether the NEXT expensive command is refused. `main-tree-hooks` joined the roster in the same
feature: a bare `cd` into the mirror root (`/diagram`, the one checkout) followed by a write or a commit, which none of the three
existing main-write guards could see because none of them sees a `git commit`. **Feature 204
(2026-09-07) turned it from a refusal into a REWRITE**: it judges where a write LANDS (`hm_tree.py` then, the guard's `l7r_records::tree` since feature 449,
the command's own cds, variables and subshells walked from the payload's cwd) and moves one that would
land in main to the session's clone (since feature 463, the coordinator's tree `/diagram/.worktrees/coordinator`) with `additionalContext`, because its own firing log showed 173
refusals in a week of which 2 were the shape it was built for. The same feature made EVERY guard's
firing record carry the session name (resolved at firing time), the cwd, the tool and the full command,
and added `make guard-log` to list them.

The others (`discard`, `guard-file`, `repo-safety`, `source-block`, `readme`, `clone-sync`,
`no-branch`) are protective rather than economic and stay refusals by design; the reason for each is
in `specs/164-guards-that-correct/research.md` R3.

## 4. The Makefile's own refusals

Different in kind: each asks for a DECISION, which no substitution can supply.

| refusal | what it wants |
|---|---|
| **the reference settlement gates everything expensive** | `test`, `done` and `maps` roll Inashiro FIRST and stop there if it is red. Escape `REF_OK`, which demands a written reason |
| **`make maps` picks its own scope** (the Python one retired with its engine, feature 444 T39; rebuilt over the Rust sweeps by 449 T252, `rust/gate/crates/pool/src/maps.rs`) | after a failed run (or none), each tier's reference map alone - Inashiro, county-magistracy-example - stopping at the first problem, widening once clean; after a clean one, every tier whole (the tests and pool sweep of `rust/mode_a`, the crate of the building and compound maps, the pool hamlets and the cohort), every failure reported. `SCOPE=reference|all`, `TIER=` |
| **`FULL=1` prompts and defaults to CANCEL** | a written justification, logged with the date, target and commit |
| **the switches** (`claims-*` / `port-*`) | a `REASON=`, committed |
| **a gated push** (`make gated-check`, engine code in the delta; `docs/process/PAID_CI_RUN_CONDITIONS/`) | a merge with `main` that does not conflict, a complete feature, a green check since the last edit, and a green local `make done` of exactly the engine content the merge lands. Escape `EXPEDITE_OK`, a reason, for the two green ones alone |

`research.md` R6 of feature 164 enumerates all ten and finds exactly one convertible - the number
claim, fixed in feature 165.

## 5. Take the cost off the critical path

- **Background the final gate and never poll it**; act on the completion notification. Detach a long
  run with `setsid --fork` (plain `setsid` does not fork when it is not a process-group leader, so
  the run stays a child of the tool call and dies with it).
- **`make verify`** names the review checks the delta owes (feature 294: their OCCASIONS, never a moved
  manifest), writes one prompt per owed unit with its snapshot, and starts the gate in the background; the
  units are dispatched once it is green (`docs/process/reviews.md`).
- **Idle tests**: after 60-120 minutes of idle time (staggered per session, restarted on a laptop
  resume), the session's tree runs the whole gate detached and the verdict opens the next prompt. Once per
  idle, never on unchanged content, aborted the moment a prompt arrives.

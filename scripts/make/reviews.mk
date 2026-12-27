# The reviewers' bundles, verdicts, waits and costs.

# PROCESS: SPEC_AMENDMENT_ONE_CYCLE.earlier_reply_skipped
wait-reply:     ## [project] a dispatching agent's wait for its agent's reply in its own turn (468 T33): a nested Agent dispatch is always asynchronous, so the dispatcher (spec-cycle) runs this in the same turn - it waits up to 160 s a call for the agent's FINAL message in FORM (verdict: a VERDICT: line; spec-fidelity: a line opening FAITHFUL, CHANGES REQUIRED or NOT-REVIEWABLE; spec-amend: a COMMIT: or NOT SETTLED: line; plan-review, a builder's plan review, 477 T407: a line opening CLEAR or BLOCKED; the close-out cycle's, 485 T56: process-format, process-drift, claims-triage, round-arbiter, decision-quiz, builder - each its agent's own reply line), an interim stop never counted, saves it whole to REPLY, exit 0; exit 3 while owed - run it again; PRIOR, for an agent resumed by SendMessage (477 T390), the reply saved for its previous prompt, which is then no reply   FORM=verdict|spec-fidelity|spec-amend|plan-review|process-format|process-drift|claims-triage|round-arbiter|decision-quiz|builder OUTPUT=<the launch's output_file> REPLY=<file> [PRIOR=<file>]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews wait-reply "$(FORM)" "$(OUTPUT)" "$(REPLY)" $(if $(PRIOR),"$(PRIOR)",)

# PROCESS: REVIEWER_NOTE_NEVER_LOST.marks_in_shared_store
note-mark:      ## [project] say where a note for the process reviewer stands (530 T09): one line added to the store of the marks, l7r-note-marks/marks.jsonl of the git common directory, which is not checked in; no line there is ever changed or removed, and a note's last mark counts. STATE= full (EVIDENCE=), unmeasured (EVIDENCE= FIGURE="<what would settle it, or none known>"), partly (EVIDENCE= LEFT=), not-begun (AS=rule|text|question|list|tool TOUCHES="<files>", or WHY=), waits (ON="reviewer | GM: <question> | F529 FR-007 | F528.T12 | S123"), overtaken (BY_NOTE=<note or file> QUOTE="<his later words>") or no-ask (WHY= [CARRIED_BY=<note>]); evidence is <IDENT>.<rule>, a list's question (checks.md#5), a file or a commit, and one that cannot be found is refused; a note leaving full or unmeasured needs WHY=; UNDO=<note> WHY= writes the mark before the last again; TAKE="<files>" takes in files of marks, one JSON line each, oldest first, a file with a bad line refused whole and a line no newer than its note's last mark passed over   NOTE=RN-233 STATE=... | UNDO=RN-233 WHY="..." | TAKE="<files>"   [BY=<task or session>, else the task that holds the tree]
note-mark: export MARK_FIGURE = $(value FIGURE)
note-mark: export MARK_ON = $(value ON)
note-mark:
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews note-mark $(if $(NOTE),--note "$$NOTE") $(if $(STATE),--state "$(STATE)") $(if $(EVIDENCE),--evidence "$(EVIDENCE)") $(if $(FIGURE),--figure "$$MARK_FIGURE") $(if $(LEFT),--left "$$LEFT") $(if $(AS),--as "$(AS)") $(if $(TOUCHES),--touches "$(TOUCHES)") $(if $(WHY),--why "$$WHY") $(if $(ON),--on "$$MARK_ON") $(if $(BY_NOTE),--by-note "$(BY_NOTE)") $(if $(QUOTE),--quote "$$QUOTE") $(if $(CARRIED_BY),--carried-by "$(CARRIED_BY)") $(if $(BY),--by "$$BY") $(if $(UNDO),--undo "$(UNDO)") $(if $(TAKE),--take "$(TAKE)")

# PROCESS: REVIEWER_NOTE_NEVER_LOST.pointer_names_the_note
note-marks:     ## [project] where every note for the process reviewer stands (530 T09): the count and the list of each state of make note-mark, a note with no mark counted as not begun; the coverage-check agent's rulings on the marks as they stand; and each half that lacks the other, a note marked as addressed by a decision or a list that does not say "Answers RN-233 with <rule>", or such words about a note with no such mark; NOTE=RN-233 prints one note's marks and rulings, oldest first   [NOTE=RN-233]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews note-marks $(if $(NOTE),--note "$$NOTE")

# PROCESS: REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked
coverage-bundle: ## [project] the process reviewer's adversarial coverage check, its bundles (479 T04, 530 T09): for each note make note-mark marked full or unmeasured (or those IDS names, whatever their state), its original words whole - a passage's block and the session's text kept with it - and what its mark rests on, each once a bundle: a decision's directory, a question list or a tool's file whole, a commit's message and file list; 8 items a bundle under l7r-coverage/<stamp>/ of the git common directory, one coverage-check dispatch line a bundle; informal, read by no gate   [IDS="RN-001,RN-002"]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews coverage-bundle $(if $(IDS),--ids "$(IDS)",)

coverage-checked: ## [project] record a coverage-check reply (479 T04, 530 T09): each ruling one line of kind: ruling in the store make note-mark writes - note, ruling, why, left, the evidence and the mark it judged, the tree's commit - against the bundle its BUNDLE line names; a reply missing an item or naming one not asked, a ruling outside CAPTURED, PARTIAL and MISSED, one with no WHY, or a PARTIAL with no LEFT refused whole, nothing written  FILE=<the agent's reply, saved whole>
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews coverage-checked "$(FILE)"

# PROCESS: COVERAGE_FLOOR_FULL.exempt_record
coverage-exempt: ## [tests] the engine files the Rust port replaces, exempt from the coverage floor (docs/settings/coverage-exempt.json; feature 448, the GM 2026-11-02); PRUNE=1 drops the stale entries   [PRUNE=1]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" coverage-exempt list $(if $(PRUNE),--prune,)

modal-bundle: ## [project] the files a modal check reads (modal-form, modal-research or modal-depiction), copied out of the repository with the prepass and, for modal-research, the Entry pages, the candidates and the question record for grep; for modal-depiction, the drawing pages, the claims citing them and a crop of the glyph - feature 319; refused while a check before it in the order (form, research, depiction) is owed - feature 375 amendment 3   KIND=<class or key> FOR=modal-form|modal-research|modal-depiction [OUT=<dir>] [CHECK_ORDER_OK="<why>"]
	@if [ -z "$$KIND" ]; then printf 'make modal-bundle: KIND=<class name or key> is required - e.g. make modal-bundle KIND=Farmhouse FOR=modal-form\n' >&2; exit 2; fi
	$(if $(CHECK_ORDER_OK),$(LOGESCAPE) CHECK_ORDER_OK "$$CHECK_ORDER_OK",@:)
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) scripts/gates/l7r-gate.sh record modal-bundle "$$KIND" --for "$(or $(FOR),modal-form)" $(if $(OUT),--out "$(OUT)",) $(if $(REASON),--reason "$$REASON",)

modal-triage: ## [project] the triage bundle for every pop-up owed only because a page it names moved: the changed blocks beside the kinds naming them, for the modal-triage agent (feature 375; its own agent since 383 amendment 6)   [OUT=<dir>]
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) scripts/gates/l7r-gate.sh record modal-triage --root . bundle $(if $(OUT),--out "$(OUT)",)

modal-triaged: ## [project] record a pop-up triage reply: a kind it names (TOUCHES) is sent on to its checks, every other unit of the bundle answered `triage: untouched`   BUNDLE=<dir> REPLY=<file>
	@if [ -z "$(BUNDLE)" ] || [ -z "$(REPLY)" ]; then printf 'make modal-triaged: BUNDLE=<dir> and REPLY=<file> are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) scripts/gates/l7r-gate.sh record modal-triage --root . record --bundle "$(abspath $(BUNDLE))" --reply "$(abspath $(REPLY))"

modal-prepass: ## [project] the mechanical half of the modal checks for one About-form modal - word band, barred phrases, guesses, Entry files - feature 319   KIND=<class or key>
	@if [ -z "$$KIND" ]; then printf 'make modal-prepass: KIND=<class name or key> is required - e.g. make modal-prepass KIND=Farmhouse\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) scripts/gates/l7r-gate.sh record modal-bundle "$$KIND" --prepass

check-bundle: ## [project] the files ONE check agent reads, copied out of the repository with its prepass output - dispatch quote-check, record-format, source-applicability or source-reader with the MANIFEST it prints   Q=0087 | KEY=edo-enwiki
##  Q=<NNNN>         one question (both pages; a page's file name for one): pages, notes, prepass, quote-verbatim, cited registry entries, the variant index
##  KEY=<key>        one source: its registry entry and its saved page
##  OUT=<dir>        default /tmp/l7r-check/q-<question> or /tmp/l7r-check/key-<key>   EXTRA="<path> ..."   NO_QUOTES=1 skips the fetches   NOTES=<key,key> a RE-check of those notes only   FOR=quote-check|record-format only that check's parts   WHOLE=1 with KEY= the whole page in parts, for source-reader (D19)
##  QUESTION=<q>     with KEY= WHOLE=1: the research question the page is read for, on the sources-consulted ledger (feature 288); REREAD="<why>" where the page was already judged for it
##  FEATURE 311 - a bundle for a check nothing owes is REFUSED (`make record-owed` lists what is owed); FOR=quote-check with no NOTES= holds only the owed notes
##  NOT_OWED_OK="<why>"  build it anyway (a backfill, an audit the GM asked for), recorded in the MANIFEST
##  NEW="<the claim>"    with KEY= WHOLE=1: a source-reader read for a claim not yet in the record
##  IMAGES="[<key>=]<file|dir> ..."  with KEY= or Q=: a scanned source's page images, copied into images/ and listed by name, each named <key>-<page> by its source key (KEY='s where none is given; two of one name refused; feature 395, 477 T68)
##  FOR=intro-check [QS="<n> <n> ..."]  the intro-check bundle, one question or a batch
##  KEYS="<k> <k> ..."  several sources in one source-applicability bundle (the uncited write-ups, feature 312)
	@if [ -z "$$KEY" ] && [ -z "$$KEYS" ] && [ -z "$$Q" ] && [ -z "$(QS)" ]; then printf 'make check-bundle: Q=<question number> (or KEY=<registry key>, KEYS="<k> <k>", or QS= with FOR=intro-check) is required\n' >&2; exit 2; fi
	$(if $(NOT_OWED_OK),$(LOGESCAPE) NOT_OWED_OK "$$NOT_OWED_OK",@:)
	@set -f; $(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" record check-bundle --root "$$(git rev-parse --show-toplevel)" $(if $(KEYS),--keys "$$KEYS",) $(if $(KEY),--key "$$KEY",$(if $(Q),"$$Q",)) $(if $(OUT),--out "$(abspath $(OUT))",) $(if $(EXTRA),--extra $$EXTRA,) $(if $(NO_QUOTES),--no-quotes,) $(if $(NOTES),--notes "$(NOTES)",) $(if $(FOR),--for "$(FOR)",) $(if $(WHOLE),--whole,) $(if $(QUESTION),--question "$$QUESTION",) $(if $(REREAD),--reread "$$REREAD",) $(if $(QS),--qs "$(QS)",) $(if $(NOT_OWED_OK),--not-owed-ok "$$NOT_OWED_OK",) $(if $(NEW),--new "$$NEW",) $(if $(IMAGES),--images $$IMAGES,)

review-accept:  ## [project] record a review finding as deliberately LEFT, with a reason - logged like an escape   MAP=<map> FINDING=<id> REASON="..."
##  MAP=<map>        the pool map whose last settlement-review verdict raised the finding
##  FINDING=<id>     the finding's id, as that verdict record names it
##  REASON="..."     why it is left; at least two words and eight characters
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews prereq accept --clone "$$(git rev-parse --show-toplevel)" --map "$(MAP)" --finding "$$FINDING" --reason "$$REASON" && $(LOGBYPASS) permitted "review-accept $(MAP) $${FINDING}: $$REASON"

review-paired-gate:  ## [project] the settlement-review's paired gate - green, running, red, or probe-failed (the probe of live runs did not run: unknown, never red, its fix on stderr; 474 T02), exit 0 whichever; UNIT= a unit's own, its review tree snapshot's gate where `make verify` took one (451 T164)   [UNIT=<unit>]
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews prereq gate-state --clone "$$(git rev-parse --show-toplevel)" $(if $(UNIT),--unit "$(UNIT)",)

ledger-owed:     ## [project] every check pass logged in this repository with no row in the review ledger, each with the row to add (feature 371); WRITE= writes them from each reply, SUBJECT= (a prompt's head) or AGENT= (agent ids) only those passes, whichever session ran them (S1340), the rest left owed (464 T87); BEFORE= only the passes dated before that day, listed or written, a write taking every session's (502 T71); COMMIT= commits the rows written alone, another cycle's uncommitted rows left in the tree (467 T42)   [WRITE="<where you recorded what you did>"] [SUBJECT="<the passes' prompt head>"] [AGENT="<id> ..."] [BEFORE=<YYYY-MM-DD>] [COMMIT="<message>"]
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews ledger-owed --ledger "$$(git rev-parse --show-toplevel)/$(LOGS)/review-ledger" $(if $(BEFORE),--before "$(BEFORE)",) $(if $(WRITE),--write "$$WRITE" --by-hand $(if $(if $(or $(BEFORE),$(SUBJECT),$(AGENT)),,$(CLAUDE_CODE_SESSION_ID)),--session "$(CLAUDE_CODE_SESSION_ID)",) $(if $(SUBJECT),--subject "$$SUBJECT",) $(if $(AGENT),--agent "$$AGENT",) $(if $(COMMIT),--commit "$$COMMIT",),)

# PROCESS: REVIEW_OWED_ON_OCCASION.dispatch_answered
dispatch-dropped: ## [project] record that a dispatch a guard refused is no longer wanted, so the turn may end (feature 385 T22)   TYPE=<agent type> BUNDLE=<path> WHY="<reason>"
	@"$$(git rev-parse --show-toplevel)/scripts/hooks/l7r-guard.sh" dropped drop --root "$$(git rev-parse --show-toplevel)" --type "$(TYPE)" --bundle "$(BUNDLE)" --why "$$WHY"

review-cost:     ## [project] a finished review agent's wall time and tokens - the ledger's cost cells (feature 294)   AGENT=<agent id>
##  AGENT=<id>  the agent id the Agent tool's result names
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews review-cost --agent "$(AGENT)"

review-census:   ## [project] is each review check pulling its weight? the ledger's totals by check (feature 294)
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews census --root "$$(git rev-parse --show-toplevel)"

# PROCESS: REVIEWER_CALIBRATION.unread_said
# PROCESS: REVIEWER_CALIBRATION.remeasured
reviewer-calibration: ## [project] each reviewer's calibration, one measure for every reviewer (479 T13, plan D22): its runs, pass rate, wording-only fixes, capped rounds by the round arbiter's ruling and the overturns its `reviewer` field records (479 T29) and regression marks naming a change it passed, read against the GUESS lines   [JSON=1]
##  JSON=1   the figures as the one JSON line docs/process/REVIEWER_CALIBRATION/measurements.jsonl records
	@$(UNBUILT) "$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews calibration --root "$$(git rev-parse --show-toplevel)" $(if $(JSON),--json,)

review-verdict:  ## [project] a review check's LAST act - write the unit's verdict record   UNIT=<unit> VERDICT=PASS|NEEDS-WORK|NOT-REVIEWABLE [FINDINGS=<json file>] [SCOPE=change]
##  UNIT=<unit>        the owed unit reviewed (its prompt's UNIT: line; MAP= is the same field)
##  VERDICT=<v>        PASS, NEEDS-WORK or NOT-REVIEWABLE
##  FINDINGS=<file>    a JSON list of {"id", "severity", "what"}; ids default to F1, F2, ...
##  SCOPE=change       a change-scoped round's verdict (`make review-fixed`): written into the record as `scoped`, carrying it if clean
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews prereq verdict --clone "$$(git rev-parse --show-toplevel)" --unit "$(or $(UNIT),$(MAP))" --verdict "$(VERDICT)" $(if $(FINDINGS),--findings-file "$(FINDINGS)",) $(if $(SCOPE),--scope "$(SCOPE)",)

review-fixed:    ## [project] a sheet edit that fixed ONLY building-review nitpicks owes a change-scoped adversarial round, not a full one: writes its prompt (451 T199)   UNIT=<unit> FINDING="<ids>"
##  UNIT=<unit>        the owed building-review unit, after `make verify` snapshotted the sheet as edited
##  FINDING="<ids>"    the nitpick ids of its last verdict the edit fixed; refused if any is not a nitpick, or an error or questionable one is open
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews prereq fixed --clone "$$(git rev-parse --show-toplevel)" --unit "$(or $(UNIT),$(MAP))" --finding "$$FINDING"

# PROCESS: REVIEW_OWED_ON_OCCASION.ruling_discharges
review-discharge: ## [project] the round arbiter's accept recorded as the discharge of owed glyph-checks, each bound to its kind's marks as drawn now: the owed list drops them while those marks stay so (449 T377)   RULING=<trigger> UNITS="<unit> ..."
##  RULING=<trigger>   the arbiter's ruling, an `accept` a feature records (e.g. ask:glyph-occasions-emit-449-T351)
##  UNITS="<u> ..."    the owed glyph-check units it accepts; all or none are recorded
	@if [ -z "$(RULING)" ] || [ -z "$$UNITS" ]; then printf 'make review-discharge: RULING=<trigger> and UNITS="<unit> ..." are required - e.g. make review-discharge RULING=ask:glyph-occasions-emit-449-T351 UNITS="glyph-check--well--county-magistracy-example"\n' >&2; exit 2; fi
	@"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh" reviews discharge --root "$$(git rev-parse --show-toplevel)" --ruling "$(RULING)" $$UNITS

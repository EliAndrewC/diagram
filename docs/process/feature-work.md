# Feature work and the subagent-check TDD procedure

*Project reference, split out of [`../CLAUDE.md`](../../CLAUDE.md) so it is loaded on demand rather than in every session's context. CLAUDE.md keeps the short always-on version of these rules and points here for the full spec.*

**Load this file when:** the GM asks for a new rule that a REVIEW SUBAGENT should enforce (settlement-review, building-review), or you need how feature work goes: its route, its reviews and the GM's rulings on them.

---

**Subagent-check TDD (REQUIRED procedure for improving review subagents)**: when the GM asks for a new rule that a review subagent (e.g. `building-review`) should enforce, or a review missed a defect it should have found, do NOT simply apply the fix and write the rule into the agent. The current artifacts contain the motivating defect - that is the failing test. Procedure:

1. Add only the **general, category-level rule** to the agent definition. Never name the specific instance yet - that would test nothing about whether the check generalizes.
2. Run the agent against the artifact that contains the known defect, unfixed. Where a document of ours gave the wrong value, leave it in place for this run, so that the agent is shown to catch the defect in spite of it.
3. **If it flags the defect**, the rule generalizes: now fix the artifacts and any document that held the wrong value, and only now record the specific instance in the agent definition as a validated example for future runs.
4. **If it misses**, sharpen the general rule and re-run - do not shortcut by naming the instance. Escalation ladder from the first application (2026-07): a trait buried in a checklist gets skimmed; adding a protocol step barely helps; what reliably works is making the agent's **output format demand an enumerated sweep** (a mandatory report section listing every item checked) - models do what the required output structure forces.
5. Record the red/green outcome in the artifact's review log.

**Gotcha (harness behavior)**: agent definitions are snapshotted when the session registers them - mid-session edits to `.claude/agents/*.md` do NOT reach agents launched by type, which silently invalidates the TDD run. When iterating on an agent definition, launch a `general-purpose` agent instructed to Read the definition file and adopt it; the registered type picks up the changes next session.

<!-- PROCESS: HOST_REPO_NO_GIT_WRITES.git_write_refused -->
**Where feature work is committed**: inside the session's own worktree (`/diagram/.worktrees/coordinator`; [`worktrees.md`](worktrees.md), "The layout"), where committing is the session's job - never in the checkout `/diagram` or `/host-l7r-repo`.

---

## Parts

This file is split by its own headings into 4 parts, each within the 20,000-byte bar (484 T05); a section is read in the part that holds it:

- [part-1.md](feature-work/part-1.md): The feature-work doctrine in full; The trial form, dropped
- [part-2.md](feature-work/part-2.md): Regressions and defects: the full rule; Measured, enforced, escalated (feature 375); Review subagents; Models tried
- [part-3.md](feature-work/part-3.md): The development workflow of the root CLAUDE.md, in full
- [part-4.md](feature-work/part-4.md): The development workflow of the root CLAUDE.md, in full (continued: from "A bundle of small tasks pays the fixed cost once" on, 500 T10)

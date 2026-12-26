A few shared agents can serve every decision only if what is particular to a decision reaches them from outside. Written into the agents'
own files, the criteria would need an agent for each decision.

- `criterion_kept_with_decision`: the agent is a field of its own, so that a tool can read it. The heading must
  match `what` exactly, since that is how a section is found for its agent.
  - A self-assessment's reviewer is left out because one agent, `process-assessor`, serves every decision there, and its items are a
    checklist, not a criterion.
- `no_agent_for_one_criterion`: verdicts, reading and tools are what an agent's file fixes, so a criterion that needs none of them changed
  needs no agent of its own. The check sees only that the agent's file is there: an agent made for one criterion, with its file,
  passes it.
- `shared_agent_fed_criteria`: an agent is given only the sections that name it, so that it judges no other agent's criterion.
  - A citation counts on any line of the change's diff, added, removed or beside the edit, because a change that takes a citation out, or
    edits next to one, is governed by that decision too.
  - The text is the one at the last citing change, so a change that writes or alters a criterion is judged by what it wrote.
  - A fix-up's check carries the criteria as the batch's review does, since it judges code in the same way.
  - The tier review was given them first because every landing passes it. The bundles of other agents were to carry them once a
    criterion named those agents.
  - **Where the code falls short**: they were never given them. Each of the 11 criteria declared by 2026-12-25 names an agent other than
    `spec-fidelity`, so none reaches its reviewer in a bundle (measured, `measurements/`). The first to name it,
    `PROCESS_CHANGE_NAMES_ITS_RULE`'s, is in the plan review's bundle. Each `criteria.md` points instead to the place in the
    agent's own file that already asks its question, and the agent judges by that.

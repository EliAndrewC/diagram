# Feature 483: Edge Cases

Part of `spec.md`, moved here whole and unchanged on 2026-12-15 to make room under 484's 20,000-byte bar for the 2026-12-15
amendment's requirements (`spec-2026-12-15.md`), as US2 and US3 were. US9 scenario 1 amends its second bullet.

- Adding a summary to ident.json, rewriting a citation and restyling the pilot each change what the process-claims fingerprint reads
  (ident.json, the citing unit's text, the decision's blocks), so the claims citing the pilot become owed a re-check (report-only
  while the claims switch stands at report, the session's answer).
- A citation in a Markdown file (`<!-- PROCESS: ... -->`) or a shell file (`# PROCESS: ...`) carries the summary the same way,
  inside its comment form.
- A summary containing `-->` would end a Markdown citation's HTML comment early; the check refuses such a summary in ident.json.
- The format doc, `docs/process/process-idents.md`, is rewritten at the rollout; until then pilot.md describes the new layout
  and holds the always-true facts.
- The ident's CLAUDE.md loads whenever a session reads a file in its directory with the Read tool, why.md or a measurement among
  them; a grep, a bash read or check-process-idents does not load it (answer A). The GM named this cost ("The direction he gave");
  a sweep that Read-s many idents is why the card stays about 1-1.5 KB with no rationale (answer A).

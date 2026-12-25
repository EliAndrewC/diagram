## No secret value committed (2026-05-27, the constitution's first text, commit 0eea0aa9b8)

- **Weighed**: the secrets file ignored by git, with a template of empty values kept beside it. The text gives no other option and no reason.
- **Taken**: `kept_in_ignored_file`. Who ruled it is not recorded.
- **Reopens**: a secret found in a commit. Set here, no source giving a trigger.

## The token handed through the environment (2026-08-25, feature 130, commit ed13cd6176)

- **Weighed**: how a push over HTTPS presents the token, the container having no SSH key.
- **Rejected**: the token on the command line, or written into `.git/config`, each for the
  reason `why.md` gives under `token_through_environment`.
- **Taken**: `token_through_environment`, by git's askpass helper. The source archive (feature 309) hands it as a header in the environment, and the
  backup push took the helper in 464 T136. That a push typed by hand uses the container's helper is 463 T88's finding
  (`specs/463-develop-branch-layout/migration.md`).
- **Reopens**: a tool that needs the token and cannot read its environment. Set here, no source giving a trigger.

## An ident of its own (2026-12-25, 528 T81)

- **Weighed**: which decision owns the two rules: `BUILDER_ACCOUNT_BY_KNOB`, `BUILDER_SCRATCH_NOT_COMMITTED`, `UNLANDED_WORK_BACKED_UP`, or an
  ident of its own.
- **Rejected**: `BUILDER_ACCOUNT_BY_KNOB`: it chooses the account a builder runs on. Its keys' file is one case of a secret kept out of the
  repository, and the push's token could move without it.
- **Rejected**: `BUILDER_SCRATCH_NOT_COMMITTED`: it keeps clutter out by refusing it at the hand-in; no refusal stands here.
- **Rejected**: `UNLANDED_WORK_BACKED_UP`: it says when work is pushed. Its push is one of four users of the token.
- **Taken**: this ident, its rules as the code has them today; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T08-13-41Z/` - no tracked file holds a string of a known token's or private key's form, and of the secrets files'
    names only the template of empty values was ever added, on 2026-08-25.
- **Reopens**: a check that reads a commit for a secret is asked for.

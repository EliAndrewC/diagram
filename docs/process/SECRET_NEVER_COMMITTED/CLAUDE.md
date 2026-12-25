No secret's value is ever committed, and a tool never puts the GitHub token on a command line, in git's config or a log

- `kept_in_ignored_file`: the GitHub token a push needs stands in `development-secrets.ini`, which git ignores
  in every directory. It is written by hand at the main checkout's root, where every tree finds it. A document or a refusal shows the
  file's section and key, never a value; a test holds a dummy. No check reads a commit for a secret, so whoever commits looks. Instead:
  put a new secret in that file, or in a file outside the repository; a file of another name in the tree needs its own line in `.gitignore`.
- `token_through_environment`: a tool hands git the token in its environment, by `scripts/git-askpass-token.sh` or, for the source archive,
  as a `GIT_CONFIG_*` header. With no token in the environment, the helper answers from the `github-credentials` file. The token is never
  put on a command line, in a git config file or in a log. Nothing refuses a token placed there, so whoever writes or reviews the tool looks.

Neither rule has an escape. The keys that builders run on are `BUILDER_ACCOUNT_BY_KNOB.keys_in_one_file`'s.

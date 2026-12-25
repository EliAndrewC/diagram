The repository is public, and so is every branch pushed to it, so a value committed here can be read by anyone.

- `kept_in_ignored_file`: git ignores the file, so a new worktree has no copy; the tools therefore look in the main checkout too, and one
  file serves every tree.
  - `.gitignore` stops that one name, and `.env`. A secret in a file of any other name, or pasted into a tracked one, is stopped by
    nothing. Why no check reads a commit for one is not recorded.
  - `github-credentials`, which the container's credential helper reads, holds a GitHub token too. It stands inside git's own directory, where
    nothing can be committed, and is copied from there into the git directory of each builder's tree, where it cannot be
    committed either, with mode 600.
- `token_through_environment`: a command line can be read in `/proc`, and every tree shares the main checkout's git config.
  - It covers the tools' own pushes and every git call of the source archive. A push typed by hand goes through the
    container's helper instead, because the askpass helper serves only a push whose environment names it, and the tools alone set that.
    Why a session's own shell is not given it is not recorded.
  - With no token in the environment, the helper answers git from the `github-credentials` file; that too stays off the command line.
  - Git's own messages may repeat an address with the token in it, so the backup push masks both before it writes its log line.

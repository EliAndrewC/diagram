Comments were taking much space for little use, and most of what was too much in them was history.

- `why_never_history`: a comment that restates the code can only fall out of step with it, and an account of how the code came to be
  makes the file longer, and the code harder to find, for a reader who needs neither; git keeps it.
  - The reason is the one thing the code cannot say, so it outlives the history it was told in. A marker is left alone because a check
    reads its text.
  - It covers the Rust code because that is what the GM asked about: the comments of the scripts, the `Makefile` and the `Cargo.toml`
    files are not held to it. The saved measurement scripts are left out because their dates and numbers are what they are kept for.
  - A comment written since the rewrite can bring the history back unseen. Whether a tool or a reader should hold new comments to the
    standard is open, the process reviewer's note RN-236.
- `one_comment_form`: rustdoc's two forms said nothing the plain one does not, and every tool that reads a comment had to read all three.
  The tools now read `//` alone, so a marker written in another form would not be found.
  - It is asked of the lines a change wrote, so nobody is refused for another's. The hand-in runs no check of its own: it takes only
    work with a green `make builder-checks`.
  - The check reads a saved measurement script's added lines as any other's; the rewrite of every file is of `rust/` alone, so the older
    scripts keep their form. No source gives a reason for either.
  - Clippy reads no doc from a `//` comment, so its two lints that ask for an errors and a panics section are off in `rust/Cargo.toml`.
  - A block doc comment (`/** */`) or a `#[doc]` attribute is not looked for. No source says why; none stood under `rust/` at the last run.
- `no_doctest`: a second kind of test is more to keep for what a plain test does as well, and it runs where neither the coverage nor a
  filtered run sees it.

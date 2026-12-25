A page that is moved, or split into a folder of its own, keeps its links as they were written, and each then points one level off. A
deleted file leaves dead every link to it. Neither shows until a reader follows the link.

- `relative_link_checked`: a dead link is wrong whatever its reason and always has a fix, which is why it has no escape. A link to a
  folder counts, so that a link to a deleted file can be pointed at the nearest folder of its old path.
  - It covers `docs/` and `pool/` because the dead links that led to it stood there. Why the other folders were left out is unexplained, no
    source giving a reason; `specs/` holds dead links in the records of old features.
  - It reads relative links because the dead ones that led to it were relative. Why an absolute path, a reference-style link, a path
    without link brackets and the heading after a `#` are not looked up is unexplained, no source giving a reason.
  - It reads the whole of both folders and not a change's own files, since a file moved or deleted breaks links in files the change did not
    touch. It is therefore asked once a landing, in `make static`, and a builder's own checks do not show it.

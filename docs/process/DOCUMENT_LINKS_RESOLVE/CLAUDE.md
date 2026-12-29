Every relative link in a Markdown file under docs/ or pool/ leads to a file or folder that exists

- `relative_link_checked`: the `md-links` scan of `karo-gate check tree-scans`, a step of `make static`, refuses each relative link in a
  `.md` file under `docs/` or `pool/` whose target is not there, read from the file's own directory. Instead: repoint it at the file's
  present path, or drop the link where the file is gone. No escape.
  - A link to a folder passes where the folder stands. Not asked: a URL, an absolute path, an anchor within the file, whether the heading
    named after a `#` exists, a reference-style link (`[name]: path`), and a path written without link brackets.
  - Words in the form of a link are read as one in a code sample too. Instead: write the sample with a URL or an anchor as its target.

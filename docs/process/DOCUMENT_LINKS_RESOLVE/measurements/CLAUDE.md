- `links.py` reads every tracked `.md` by the scan's own patterns and prints, for each top-level folder, its files, relative links and dead ones;
  then each dead link under `docs/` or `pool/`.
- The bounds: words in the form of a link that are no link, in a code sample, are counted as links. How often the scan has refused a landing is
  not counted.

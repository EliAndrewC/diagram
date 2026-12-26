The research record is written one file to an entry; the pages a reader opens are built from them, never committed

- `file_an_entry`: a question, its notes, its drawing page and a source each have a file of their own.
- `built_not_committed`: `make record` builds the site a reader opens, `research/site/`, and it is not committed. It is built again on the
  main checkout when its parts change. No tool or test reads a built page.
- `built_not_edited`: a built page is not edited. The guard moves such an edit to the one file that holds the text, and refuses it where none or
  several do. Instead: edit that file and build.
- `numbers_at_build`: a footnote has a key, and its number is given by the build, in the order of the page. No number is typed.
- `prefix_reserved`: a new entry's number comes from `make reserve`, and a new file whose number was not reserved is
  refused. **Escape**: `RESERVE_OK="<reason>"`.

The other rules have none. `RESEARCH_POINTER_NAMES_FRAGMENT` says what a pointer names.

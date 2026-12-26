# The builder's report format has moved

Load this file when: never. The format is `docs/instructions/builder-report-format.md`. This pointer stands only until `develop`'s kept
tools read the new place: the promotion that moves the file runs its `builder-steps` check on the tools from before the move, and they
refuse a tree with nothing here (check-4134, 2026-12-26).

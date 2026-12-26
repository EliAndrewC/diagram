A check reads a question whole, so one very long question costs every check of it, again at each round. We decide how long a page is
and where it divides, so the cost is ours to bound.

- **`prose_capped`: 20,000 bytes is about 5,000 tokens, which a check reads in one turn.** It touches only the unusually large, and the
  first question split under it still held its whole argument. The comments count because a check's bundle copies the page with them,
  and they were 19% of the pages' bytes; the notes do not, since one check alone reads them, in batches of its own.
- **`split_by_topic`: a finding must stay with what qualifies it.** A page cut between its findings and its decisions leaves each half
  making claims it cannot support.
- **`claim_not_trimmed`: two pages were once cut to fit and lost claims.** It sees numbers, labels, quotations, names and qualifiers. A
  claim carried in plain words alone passes it, and is left to the page's author and the record's checks.
- **`own_limit`: a few topics cannot be divided without stranding a finding.** An agent judges that, because the author wants the
  answer to be yes.
- **`joins_point`: evidence told again in the other part is a claim with no footnote** to a check that reads that part alone. The first split did
  so twice.

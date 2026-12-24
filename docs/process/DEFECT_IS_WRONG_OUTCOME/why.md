Without this rule a review compares work with what somebody expected, and work that is right is sent back for not matching.

- **`wrong_outcome`: the test is what a reader or a caller meets.** A chain of sub-pixel mismatches was once repaired in code, each
  judged against a convention's own wording, and no reader of a map would have seen any of them. The definition covers a tool's user
  as well as a map's reader, so a check that errs is a defect though no map shows it.
- **`difference_stands`: exactness is a standard nobody asked for.** It returned by way of reviewers and the round arbiter, who
  had not read the ruling, which is why their own agent files carry it.
  - It stops at reproducibility: two runs that differ on one seed mean the generator is not under control, which is a wrong outcome.
- **`claim_restated`: a claim is a sentence about the code**, so where the code is right the sentence is what is wrong. The rule stops
  where a research finding is contradicted, because there the map is wrong.
- **`ported_check_works`: a check's bytes say nothing about whether it catches anything.** Its red fixtures do.
- **`outside_note_filed`: a filed note becomes somebody's work**, so it passes the same test as a defect. The rest are kept because a
  reply is not read again once its answer is recorded. It covers the replies given to `make record-checked` and `make claims-checked`.
  The effect is the check's own word; a wrong outcome listed without one is filed by hand.
- **`effect_named`: the question comes before the fix**, when it is still cheap to leave the thing alone. A mismatch with no effect
  is still reported; only its fix changes.
  - The answer is the author's own word. No tool judges whether the effect named is real.

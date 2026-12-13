//! THE FLOW TEST (feature 486, plan D1; spec US3, FR-009): the real hand-in, the correctness tier's promotion and the steps after them
//! run end to end on one scratch repository with a bare origin, `main`, `staging` and `develop`, each case one failure of 2026-12-13.
//! Only the gate's long runs are stubbed, by the seams the crates' own tests use. A case red on today's code lands
//! `#[ignore = "red until 486 T<n>: ..."]`, and the task that fixes it deletes that line. A later change to the lane, the hand-in, the
//! filing, the promotion, the landing, the ejection or the tick extends it with the case it changes or adds (US3 scenario 7).

#[cfg(test)]
mod tests;

// THE FLOW TEST: the real hand-in, the correctness tier's promotion and the steps after them run end to end on one scratch repository with
// a bare origin, `main`, `staging` and `develop`, each case a way the flow can fail. Only the gate's tools and long runs are stand-ins, by
// the seams the crates' own tests use. A case that is red on the code as it stands lands with `#[ignore]` naming the task that will fix it,
// and that task deletes the line. A change to the lane, the hand-in, the filing, the promotion, the landing, the ejection or the tick
// extends this test with the case it changes or adds.

#[cfg(test)]
mod tests;

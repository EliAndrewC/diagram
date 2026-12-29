// The carry's commit on the real git: its own index, and the swap of HEAD.

use karo_gate_core::ci::fixtures::repo;

#[test]
fn the_real_git_commits_the_carry_s_filings_alone() {
    let dir = repo("carry-own-real");
    super::featured(&dir);
    super::committed_alone(&dir);
}

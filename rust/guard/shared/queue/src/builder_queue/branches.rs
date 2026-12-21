// THE BRANCH REFS A HAND-IN IS READ AGAINST (464 T37, 486 T06; moved down from `policy::on_main` by 499 T90): their own module below
// the facts, the repairs and the policy, so the facts and the repairs read them without naming the policy. `staging`'s is
// `l7r_base::names::STAGING`.

// The ref a hand-in is read against: the clone's origin/main as last fetched.
pub const MAIN: &str = "refs/remotes/origin/main";
// The branch the correctness tier moves to `staging`'s snapshot, ticking nothing since 486 T06 (each hand-in carries its own tick,
// 486 T05); the lane lands its batch on main.
pub const DEVELOP: &str = "refs/heads/develop";

//! 451 T50's cases of a `git clone`, split from `tree/tests.rs` for its file-scale bar (476 T05).

use super::super::walk;
use super::mirror;

/// 451 T50: the shapes T33's dropped addition misread, kept as cases - main-tree#10 and #11 (a clone into the scratchpad, its URL
/// holding `${PAT}`, read at its after5 build as a clone where the shell stood), a `\`-continued clone (its operands on a line the
/// walk reads as a command of its own: its write is not placed, failing open as an unresolvable path does), and a clone into the
/// trees' directory from the mirror.
#[test]
fn a_clone_lands_where_its_operands_say() {
    let (_d, m, _c) = mirror("git-clone");
    let walked = |cmd: &str| walk(cmd, Some(&m), &m, "/home/u").targets;
    // the writes of a command's `git clone` segment: (path, class); and that no other write is the mirror's
    let clones = |cmd: &str| -> Vec<(Option<String>, &'static str)> {
        let t = walked(cmd);
        // every write but the clone's own lands elsewhere
        assert!(t.iter().all(|t| t.how == "read" || t.class == "elsewhere"));
        t.into_iter()
            .filter(|t| t.segment.contains("git clone"))
            .map(|t| (t.path, t.class))
            .collect()
    };
    let sp = "/tmp/claude-1000/-diagram/x/scratchpad";
    let pat = "PAT=$(python3 -c \"\nimport configparser;c=configparser.ConfigParser();c.read('/h/s.ini');print(c['g']['p'])\")";
    assert_eq!(
        clones(&format!(
            "SP={sp}; {pat}; rm -rf $SP/clonetest; time git clone -q --filter=blob:none \"https://x-access-token:$PAT@github.com/o/diagram\" $SP/clonetest 2>&1 | tail -3"
        )),
        vec![(Some(format!("{sp}/clonetest")), "elsewhere")]
    );
    // `${PAT}` is one word with the URL it stands in (451 T79; T50 read it cut at its braces, not placed): the clone lands where
    // its second operand says (the `\`-continued forms T50 read cut are T79's, in `tests/words.rs`)
    assert_eq!(
        clones(&format!(
            "SP={sp}; {pat}; rm -rf $SP/clonetest; time git clone -q --filter=blob:none \"https://x-access-token:${{PAT}}@github.com/o/diagram\" $SP/clonetest 2>&1 | tail -3"
        )),
        vec![(Some(format!("{sp}/clonetest")), "elsewhere")]
    );
    assert_eq!(
        clones(&format!(
            "SP={sp} && {pat} && git clone -q --filter=blob:none --no-checkout \"https://x:${{PAT}}@github.com/o/diagram\" $SP/repro2 && git -C $SP/repro2 checkout -q \"$SHA\" -- a"
        )),
        vec![(Some(format!("{sp}/repro2")), "elsewhere")]
    );
    // a place of these forms the walk cannot resolve is settled by the walk's one rule, as every tool's is (451 T79,
    // `tests/words.rs`; T50 left it unplaced, since D6 read tx#63's scratch clone toward the mirror - its `$(mktemp -d)` is
    // scratch since T79): a tree word nothing is known of, and one where the shell stands after a `cd` the walk cannot read,
    // land where the shell was last known (spec 204's D6; 451 T79's second round, its plan review: T79's first round read the
    // first as not the mirror's); `git worktree add --detach $W`, `$W` unassigned, names no tree, which git refuses
    assert!(walked("git worktree add --detach $W").is_empty());
    for (unknown, class) in [
        ("git worktree add --detach $(cat w)", "main"),
        ("cd $(somewhere) && git switch other", "main"),
        ("cd $(somewhere) && git init -q --bare", "main"),
    ] {
        let t = walked(unknown);
        let got: Vec<_> = t.iter().map(|t| (t.path.as_deref(), t.class)).collect();
        assert_eq!(got, [(None, class)], "{unknown}");
    }
    let into = walked(&format!("git clone -q {m} .worktrees/x"));
    assert_eq!(
        (into[0].path.clone(), into[0].class),
        (Some(format!("{m}/.worktrees/x")), "clone")
    );
}

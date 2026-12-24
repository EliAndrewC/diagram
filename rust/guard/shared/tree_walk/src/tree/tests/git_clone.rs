// Where a `git clone` lands. The cases stand apart from `tree/tests.rs` to keep that file under the file-size limit.

use super::super::walk;
use super::mirror;

// The shapes that are easy to misread: a clone into a scratch directory whose URL holds `${PAT}`, which is no clone where the
// shell stands, and a clone into the trees' directory from the mirror.
// Asserts SESSION_WRITES_IN_OWN_TREE.git_forms_read.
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
    // `${PAT}` is one word with the URL it stands in, so the clone lands where its second operand says (the `\`-continued forms
    // are in `tests/words.rs`)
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
    // a place of these forms that the walk cannot resolve is settled by the walk's one rule, as every tool's is
    // (`tests/words.rs`): a tree word nothing is known of, and a write where the shell stands after a `cd` the walk cannot read,
    // land where the shell was last known. `git worktree add --detach $W`, `$W` unassigned, names no tree, which git refuses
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

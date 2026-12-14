//! A RED REPAIR'S OWN EJECTED CHANGE SETTLES ITS DONE REF (477 T469): r488 (483 T59, 2026-12-13) was briefed `REPAIR=r488` on the
//! tree its task already held - taken at `staging`'s tip while it held the ejected 7237f27e26, so the tree held that change's work
//! and no `builds-on` line was logged - and its hand-in was refused twice: `refs/heads/task/483-T59 (7237f27e26) is done and not yet
//! carried - carry it first`. Carrying it would have applied its work twice; the repair's own hand-in supersedes that ref.

use std::io::Write as _;

use l7r_gate_core::ci::fixtures::{git, put};

use super::{done, held};
use crate::builder_tree::tests::common_of;

/// The lane's files for repair `r1` of T01, `why` `red`, ejecting `sha`, and the tree's `brief` line naming it.
fn briefed_for(root: &std::path::Path, tree: &std::path::Path, sha: &str) {
    let common = common_of(root);
    let lane = common.join("l7r-lane");
    put(&lane, "repairs.jsonl", &format!("{{\"utc\": \"2026-12-13T11:14:34Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"fix\", \"ejected\": [\"{sha}\"], \"batch\": \"check-1\", \"why\": \"red\", \"units\": [\"hooks-changed\"], \"attempt\": \"/c/.git/l7r-lane/attempts/check-1.log\"}}\n"));
    put(&lane, "lane.jsonl", &format!("{{\"utc\": \"2026-12-13T11:14:34Z\", \"event\": \"eject\", \"batch\": \"check-1\", \"change\": \"{sha}\", \"repair\": \"r1\", \"why\": \"red\"}}\n"));
    let brief = format!("{{\"utc\": \"2026-12-13T11:31:08Z\", \"event\": \"brief\", \"tree\": \"{}\", \"detail\": \"9001 T01\", \"kind\": \"fix\", \"repair\": \"r1\"}}\n", tree.display());
    let mut log = std::fs::OpenOptions::new()
        .append(true)
        .open(common.join("builder-pool.log"))
        .unwrap();
    log.write_all(brief.as_bytes()).unwrap();
}

/// An earlier hand-in of T01 standing on its done ref, off the clone's HEAD: its sha.
fn earlier(root: &std::path::Path, subject: &str) -> String {
    let head = git(root, &["rev-parse", "HEAD"]);
    let tree = format!("{head}^{{tree}}");
    let own = git(root, &["commit-tree", &tree, "-p", &head, "-m", subject]);
    git(root, &["update-ref", "refs/l7r/done/9001-T01", &own]);
    own
}

#[test]
fn a_red_repair_s_hand_in_is_not_held_by_its_own_ejected_change_s_done_ref() {
    let (_dir, root, e, b1) = held("done-ejected-own", "T01");
    let own = earlier(&root, "9001 T01: the ejected change");
    briefed_for(&root, &b1, &own);
    put(&b1, "scripts/n.py", "n = 1\n");
    // RED FIRST: refused - "refs/l7r/done/9001-T01 (<own>, \"9001 T01: the ejected change\") is done and not yet carried"
    let said = done(&b1, &e, "T01", "9001 T01 (repair r1): the fix", "");
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(
        !said.stdout.contains(&format!("COMMIT={own}")),
        "{}",
        said.stdout
    );
    // the repair's done answers the entry and supersedes the ejected ref
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(log.contains("\"repair_of\":\"r1\""), "{log}");
    assert_ne!(git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]), own);
}

#[test]
fn a_done_ref_the_repair_did_not_eject_still_waits_on_its_carry() {
    let (_dir, root, e, b1) = held("done-ejected-other", "T01");
    let own = earlier(&root, "9001 T01: a later hand-in");
    let head = git(&root, &["rev-parse", "HEAD"]);
    briefed_for(&root, &b1, &head);
    put(&b1, "scripts/n.py", "n = 1\n");
    let said = done(&b1, &e, "T01", "9001 T01 (repair r1): the fix", "");
    assert_eq!(said.code, 2, "{}{}", said.stdout, said.stderr);
    let both = format!("{}{}", said.stdout, said.stderr);
    assert!(both.contains("is done and not yet carried"), "{both}");
    assert!(both.contains(&own[..10]), "{both}");
}

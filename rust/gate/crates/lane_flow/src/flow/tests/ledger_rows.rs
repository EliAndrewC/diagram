// The review ledger through a filing and its promotion: no row lost, none twice, no part past the size bar.

use karo_gate_core::ci::fixtures::{git, put};

use super::World;

// A TREE'S LEDGER ROWS AFTER ITS OWN MERGES OF `staging`. A part of the review ledger that the merges took past twice the size bar does not
// stop the filing: its rows are rolled over on the commit `staging` takes, and the promotion takes them to `develop`, each once.
// Asserts MARKDOWN_SIZE_CAPPED.ledger_rolled_at_merge.
#[test]
fn a_ledger_part_a_tree_s_merges_took_past_twice_the_bar_is_filed_and_promoted_whole() {
    use karo_records::ledger::folder::{head, name, read, CAP, DIR};
    let w = World::new("flow-filing-ledger");
    let c = &w.coordinator;
    let wide = "w".repeat(900);
    let rows: String = (0..45)
        .map(|i| format!("| 2020-01-02 | glyph-check | r{i} {wide} | CLEAR | - | none | - | r{i} | 5 s | {i}k in (0k cached) / 1k out |\n"))
        .collect();
    let text = head("2020-01", 1) + &rows;
    assert!(text.len() > 2 * CAP);
    put(c, &format!("{DIR}/{}", name("2020-01", 1)), &text);
    git(c, &["add", "-A"]);
    git(c, &["commit", "-qm", "staging merged in twice"]);
    w.answered();
    let said = karo_gate_land_filing::file_staged::file_committed(c, None);
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    assert!(w.promote());
    git(c, &["checkout", "-q", "--detach", super::DEVELOP]);
    let parts = karo_records::ledger::folder::files(&c.join(DIR));
    let within = |p: &std::path::PathBuf| std::fs::metadata(p).unwrap().len() <= CAP as u64;
    assert!(parts.iter().all(within), "{parts:?}");
    let all = read(&c.join(DIR)).unwrap();
    assert!(rows.lines().all(|l| all.matches(l).count() == 1));
}

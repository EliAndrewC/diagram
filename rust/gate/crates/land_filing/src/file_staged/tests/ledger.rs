// Two trees' rows for one part of the review ledger never stop on the size bar: the filing whose merge takes the part past it rolls its
// rows over into the next part itself, and the next filing and check on both parts pass.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_records::ledger::folder::{head, CAP, DIR};

use super::super::super::branches::STAGING;
use super::super::file;
use super::super::pages::file_pages_at;
use super::pages::{commit_on, merged_on, pages_tree};
use super::{World, UNSET};

fn at(n: u32) -> String {
    format!("{DIR}/{}", l7r_records::ledger::folder::name("2026-12", n))
}

// `n` rows of about 1,000 bytes, each named for `tag`.
fn rows(tag: &str, n: usize) -> String {
    let wide = "w".repeat(900);
    (0..n)
        .map(|i| format!("| 2026-12-22 | glyph-check | {tag}{i} {wide} | CLEAR | - | nothing | - | {tag}{i} | 5 s | {i}k in (0k cached) / 0.{tag}k out |\n"))
        .collect()
}

// Every row of the parts at `rev`, each part within the bar, and none twice.
fn held(w: &World, rev: &str) -> Vec<String> {
    let mut out = Vec::new();
    let listed = git(&w.root, &["ls-tree", "-r", "--name-only", rev, "--", DIR]);
    for path in listed.lines() {
        let text = git(&w.root, &["show", &format!("{rev}:{path}")]);
        assert!(text.len() <= CAP, "{path}: {}", text.len());
        let own = text.lines().filter(|l| l.starts_with("| 2026"));
        out.extend(own.map(|l| l.split(' ').nth(5).unwrap_or_default().to_owned()));
    }
    out.sort();
    let every = out.len();
    out.dedup();
    assert_eq!(out.len(), every, "a row twice: {out:?}");
    out
}

// The clone and `staging` at a first part of 14 rows, about 15,000 bytes, under the real attributes and size rows.
fn world(tag: &str) -> (World, String) {
    let w = World::new(tag, UNSET);
    let first = format!("{}{}", head("2026-12", 1), rows("b", 14));
    put(
        &w.root,
        ".gitattributes",
        ".tooling/logs/review-ledger/*.md merge=union\n",
    );
    put(
        &w.root,
        "rust/gate/crates/checks/md-rolling.jsonl",
        "{\"file\": \".tooling/logs/review-ledger/*.md\", \"rolls\": true, \"task\": \"484 T04\"}\n",
    );
    put(&w.root, &at(1), &first);
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the ledger"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    (w, first)
}

fn size_check(w: &World, base: &str) {
    git(&w.root, &["checkout", "-q", "--detach", STAGING]);
    let asked = ["md-size", "--base", base].map(str::to_owned);
    let said = l7r_gate_checks::checks::cli(&asked, &w.root);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
}

// Asserts MARKDOWN_SIZE_CAPPED.ledger_rolled_at_merge.
#[test]
fn two_trees_rows_for_one_part_roll_over_and_a_third_filing_passes() {
    let (w, first) = world("file-staged-ledger-two");
    // one tree's four rows on staging, the clone's four written on the same part: 14 + 4 fit the bar, 14 + 8 do not
    w.hand_in(&[(at(1).as_str(), &format!("{first}{}", rows("t", 4)))]);
    put(&w.root, &at(1), &format!("{first}{}", rows("c", 4)));
    let said = file(&w.root, "the clone's rows", &[], None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    let why = "(the rows of 2026-12.md past the bar rolled over)";
    assert!(
        said.stdout.contains(&format!("{} {why}", at(2))),
        "{}",
        said.stdout
    );
    assert_eq!(held(&w, STAGING).len(), 22);
    let second = w.rev(STAGING);
    // the third: one more row on each part
    for n in [1, 2] {
        let text = std::fs::read_to_string(w.root.join(at(n))).unwrap();
        let tag = format!("n{n}");
        put(
            &w.root,
            &at(n),
            &(text + &rows(&tag, 1).replace(&"w".repeat(800), "")),
        );
    }
    let said = file(&w.root, "a third filing", &[], None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert_eq!(held(&w, STAGING).len(), 24);
    size_check(&w, &second);
}

// The clone started the next part itself, so the rows its replay rolls over join it: the replay's end is no change dropped.
// Asserts MARKDOWN_SIZE_CAPPED.ledger_rolled_at_merge.
#[test]
fn a_clone_that_started_the_next_part_takes_the_rolled_rows_into_it() {
    let (w, first) = world("file-staged-ledger-next");
    w.hand_in(&[(at(1).as_str(), &format!("{first}{}", rows("t", 4)))]);
    put(&w.root, &at(1), &format!("{first}{}", rows("c", 4)));
    put(
        &w.root,
        &at(2),
        &format!("{}{}", head("2026-12", 2), rows("d", 2)),
    );
    let said = file(&w.root, "the clone's rows", &[], None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert_eq!(held(&w, STAGING).len(), 24);
}

// A pull's merge in the clone, whose driver writes one path alone, left the part past the bar: the filing's one writer rolls it over.
// Asserts MARKDOWN_SIZE_CAPPED.ledger_rolled_at_merge.
#[test]
fn a_part_a_pull_left_past_the_bar_is_rolled_over_by_the_one_writer() {
    let (w, first) = world("file-staged-ledger-pull");
    put(
        &w.root,
        &at(1),
        &format!("{first}{}{}", rows("t", 4), rows("c", 4)),
    );
    git(&w.root, &["commit", "-qam", "a pull's merge"]);
    let said = file(&w.root, "the clone's rows", &[], None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(
        said.stdout.contains("after its merge (477 T588): "),
        "{}",
        said.stdout
    );
    let subject = git(&w.root, &["log", "-1", "--format=%s", STAGING]);
    assert!(
        subject.contains("the review ledger archived and rolled over"),
        "{subject}"
    );
    assert_eq!(held(&w, STAGING).len(), 22);
}

// A pages tree and `staging` that each started the same part, `staging` merged into the tree twice as it grew: the part stands past twice
// the bar at the tree's HEAD. The filing leaves `staging`'s rows where they stand and moves the tree's to its newest part and a new one
// after it, none lost and none twice, though a hand-in with rows of its own takes the first swap.
// Asserts MARKDOWN_SIZE_CAPPED.ledger_rolled_at_merge.
#[test]
fn a_pages_tree_s_rows_in_a_part_past_twice_the_bar_go_to_staging_s_newest_part() {
    let (w, _) = world("file-pages-ledger-merged");
    let pages = pages_tree(&w);
    let started = git(&pages, &["rev-parse", "HEAD"]);
    let own = rows("p", 12);
    let part = |n: u32, rows: &str| format!("{}{rows}", head("2026-12", n));
    // each side fills part 2 for itself, and `staging` part 3 after it
    let ours = commit_on(&pages, &started, &[(&at(2), &part(2, &own))], "its rows");
    w.hand_in(&[(at(2).as_str(), &part(2, &rows("s", 16)))]);
    let once = part(2, &(own.clone() + &rows("s", 16)));
    let first = merged_on(&pages, &ours, STAGING, &[(&at(2), &once)], "staging taken");
    let mine = own + &rows("q", 16);
    let theirs = part(2, &rows("s", 16));
    w.hand_in(&[(at(3).as_str(), &part(3, &rows("n", 10)))]);
    let twice = part(2, &(mine + &rows("s", 16)));
    assert!(twice.len() > 2 * CAP, "{}", twice.len());
    merged_on(
        &pages,
        &first,
        STAGING,
        &[(&at(2), &twice)],
        "staging again",
    );
    let raced = std::cell::Cell::new(false);
    let between = || {
        if !raced.replace(true) {
            w.hand_in(&[(at(3).as_str(), &part(3, &rows("n", 12)))]);
        }
    };
    let said = file_pages_at(&pages, Path::new("/proc"), None, Some(&between));
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(raced.get());
    assert_eq!(held(&w, STAGING).len(), 14 + 12 + 16 + 16 + 12);
    let filed = |n: u32| git(&w.root, &["show", &format!("{STAGING}:{}", at(n))]) + "\n";
    let stays = theirs.lines().all(|l| filed(2).contains(l));
    assert!(stays && filed(3).contains(&rows("n", 12)), "{}", filed(2));
    assert!(filed(4).starts_with(&head("2026-12", 4)));
    assert_eq!(git(&pages, &["rev-parse", "HEAD"]), w.rev(STAGING));
}

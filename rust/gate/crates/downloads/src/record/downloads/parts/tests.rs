// The list as a folder of parts: every verb reads the parts joined and writes them back within the bar.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::process::Command;

use super::super::ingest::{ingest, sync};
use super::super::{add, cli_at, Ctx};
use crate::checks::scratch;

const BLANK: &str = "- Mark: [ ] downloaded | [ ] partial (abstract or excerpt) | [ ] paywalled | [ ] not found\n- [ ] Found elsewhere (only with downloaded or partial) - where:\n- Saved as (optional, the file's name):";
const DIR: &str = "research/to-download";
const LEGACY: &str = "research/to-download.md";

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn got(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap_or_default()
}

fn git(root: &Path, args: &[&str]) {
    let mut ask = Command::new("git");
    let done = l7r_base::spawn::output(ask.arg("-C").arg(root).args(args)).unwrap();
    assert!(done.status.success(), "{args:?}");
}

fn repo(tag: &str) -> l7r_base::tempdir::TempDir {
    let root = scratch(tag);
    // held in memory, the files on disk
    l7r_base::testkit::git::run(&root.to_string_lossy(), &["init", "-q"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    put(
        &root,
        "research/source-access.json",
        r#"{"states": [{"id": "open"}], "recorded": {}}"#,
    );
    root
}

fn commit(root: &Path) {
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "c", "--allow-empty"]);
}

fn no_inbox(_: &Path, _: &[String]) -> crate::Reply {
    crate::Reply {
        stdout: String::new(),
        stderr: String::new(),
        code: 0,
    }
}

fn ctx(root: &Path, inbox: &Path) -> Ctx<'static> {
    Ctx {
        root: root.to_owned(),
        copy: inbox.join("TO-DOWNLOAD.md"),
        inbox: &no_inbox,
        timeout: 2.0,
    }
}

// Entry `id`, its body padded to about `size` bytes.
fn entry(id: &str, size: usize) -> String {
    let head = format!("### {id}. Work {id}\n\n{BLANK}\n");
    let pad = "x".repeat(size.saturating_sub(head.len() + 4));
    format!("{head}- {pad}\n\n")
}

fn draft(title: &str) -> String {
    format!("### NEW. {title}\n- **[t](https://a)**\n- Fallback: see [x](https://b)\n- **Rests on it:** research/contents.json#a-section\n- Blocked by: none\n")
}

fn no_sets() -> (HashSet<String>, HashSet<String>, HashMap<String, String>) {
    (HashSet::new(), HashSet::new(), HashMap::new())
}

// Asserts DOWNLOAD_COPY_MARKED_BY_GM.list_appended.
#[test]
fn add_appends_to_the_last_part_and_starts_the_next_past_its_fill() {
    let root = repo("parts-add");
    let one = format!("# T\n\n{}", entry("1", 15_000));
    put(&root, &format!("{DIR}/part-001.md"), &one);
    let c = ctx(&root, &scratch("parts-add-inbox"));
    // the stand-in inbox answers every call with nothing done
    assert_eq!((c.inbox)(&root, &[]).code, 0);
    assert_eq!(add::add(&c, &draft("Small")).unwrap(), ["2"]);
    assert!(got(&root, &format!("{DIR}/part-001.md")).contains("### 2. [diagram] Small"));
    // part 1 past its fill: the next entry opens part 2, and part 1 keeps its entries (the append ends its last with a blank line)
    let before = got(&root, &format!("{DIR}/part-001.md"));
    let big = format!("{}- {}\n", draft("Big"), "y".repeat(1_500));
    assert_eq!(add::add(&c, &big).unwrap(), ["3"]);
    assert_eq!(
        got(&root, &format!("{DIR}/part-001.md")),
        format!("{before}\n")
    );
    assert!(got(&root, &format!("{DIR}/part-002.md")).starts_with("### 3. [diagram] Big"));
}

#[test]
fn a_legacy_file_is_read_and_its_first_write_rolls_it_into_parts() {
    let root = repo("parts-legacy");
    let text: String = format!(
        "# T\n\n{}",
        (1..=40)
            .map(|n| entry(&n.to_string(), 1_000))
            .collect::<String>()
    );
    put(&root, LEGACY, &text);
    let c = ctx(&root, &scratch("parts-legacy-inbox"));
    assert_eq!(add::add(&c, &draft("New")).unwrap(), ["41"]);
    assert!(!root.join(LEGACY).exists());
    let names: Vec<String> = (1..=3).map(|n| format!("{DIR}/part-{n:03}.md")).collect();
    let joined: String = names.iter().map(|n| got(&root, n)).collect();
    assert!(
        joined.starts_with(text.trim_end_matches('\n')) && joined.contains("### 41. [diagram] New")
    );
    let sizes: Vec<usize> = names.iter().map(|n| got(&root, n).len()).collect();
    assert!(sizes.iter().all(|s| (1..=20_000).contains(s)));
}

// Asserts DOWNLOAD_COPY_MARKED_BY_GM.list_committed_first.
#[test]
fn sync_and_ingest_read_and_write_the_parts() {
    let root = repo("parts-sync");
    let inbox = scratch("parts-sync-inbox");
    let first = format!("# T\n\n{}", entry("1", 15_000));
    let second = entry("2", 500);
    put(&root, &format!("{DIR}/part-001.md"), &first);
    put(&root, &format!("{DIR}/part-002.md"), &second);
    commit(&root);
    let c = ctx(&root, &inbox);
    sync(&c, "2026-12-08").unwrap();
    assert_eq!(got(&inbox, "TO-DOWNLOAD.md"), format!("{first}{second}"));
    std::fs::write(
        &c.copy,
        format!("{first}{second}").replace(
            "### 2. Work 2\n\n- Mark: [ ]",
            "### 2. Work 2\n\n- Mark: [x]",
        ),
    )
    .unwrap();
    let (keep, drop, resolve) = no_sets();
    assert_eq!(
        ingest(&c, &keep, &drop, &resolve, "2026-12-09")
            .unwrap()
            .recorded,
        ["2"]
    );
    assert_eq!(got(&root, &format!("{DIR}/part-001.md")), first);
    assert!(got(&root, &format!("{DIR}/part-002.md")).contains("- Marks recorded 2026-12-09"));
    // an untracked part is a change not committed
    put(&root, &format!("{DIR}/part-003.md"), &entry("3", 300));
    assert!(sync(&c, "d").unwrap_err().contains("uncommitted changes"));
}

// Asserts DOWNLOAD_COPY_MARKED_BY_GM.list_appended.
#[test]
fn the_push_check_reads_the_parts_at_the_base() {
    let root = repo("parts-check");
    put(
        &root,
        &format!("{DIR}/part-001.md"),
        &format!("# T\n\n{}", entry("1", 300)),
    );
    put(&root, &format!("{DIR}/part-002.md"), &entry("2", 300));
    commit(&root);
    let c = ctx(&root, &scratch("parts-check-inbox"));
    assert_eq!(
        cli_at(
            &["check".to_owned(), "--base".to_owned(), "HEAD".to_owned()],
            &c
        )
        .code,
        0
    );
    std::fs::remove_file(root.join(format!("{DIR}/part-002.md"))).unwrap();
    let r = cli_at(
        &["check".to_owned(), "--base".to_owned(), "HEAD".to_owned()],
        &c,
    );
    assert!(r.stderr.contains("entries 2 are gone"), "{}", r.stderr);
}

#[test]
fn the_access_tags_read_the_parts() {
    let root = repo("parts-tags");
    put(
        &root,
        &format!("{DIR}/part-001.md"),
        &format!("# T\n\n{}", entry("1", 300)),
    );
    put(&root, &format!("{DIR}/part-002.md"), &entry("2", 300));
    assert_eq!(
        crate::record::access_tags::entry_keys_of("2", &root).unwrap(),
        Vec::<String>::new()
    );
}

#[test]
fn a_part_s_name_and_number() {
    use super::{name, number};
    assert_eq!(name(7), "part-007.md");
    assert_eq!(number("part-007.md"), Some(7));
    assert_eq!(number("part-1234.md"), Some(1234));
    for other in [
        "part-000.md",
        "part-+1.md",
        "part-1.txt",
        "CLAUDE.md",
        "part-.md",
    ] {
        assert_eq!(number(other), None, "{other}");
    }
}

#[test]
fn sections_cut_before_each_heading_and_join_to_the_text() {
    use super::{key, sections};
    let text = "# T\n\nintro\n## Part\n\n### 1. [money] A\nbody\n### H2. B\n#### not a cut\n";
    let cut = sections(text);
    assert_eq!(
        cut,
        [
            "# T\n\nintro\n",
            "## Part\n\n",
            "### 1. [money] A\nbody\n",
            "### H2. B\n#### not a cut\n"
        ]
    );
    assert_eq!(cut.concat(), text);
    assert_eq!(sections(""), [""]);
    assert_eq!(sections("### 1. A\n"), ["### 1. A\n"]);
    assert_eq!(
        cut.iter().map(|s| key(s)).collect::<Vec<_>>(),
        ["# T", "## Part", "### 1.", "### H2."]
    );
    assert_eq!(key("### no id here\n"), "### no id here");
}

#[test]
fn split_keeps_the_old_cuts_and_moves_held_text_on_only_past_the_bar() {
    use super::{split, CAP};
    let (a, b, c) = (entry("1", 9_000), entry("2", 9_000), entry("3", 3_000));
    // fresh: packed to the fill
    assert_eq!(
        split(&format!("{a}{b}{c}"), &[]),
        [a.clone(), format!("{b}{c}")]
    );
    // a cut that stands is kept, though the part before it has room
    let old = [a.clone(), b.clone(), c.clone()];
    assert_eq!(split(&format!("{a}{b}{c}"), &old), old);
    // a held entry grown past the fill stays in its part while within the bar, and moves on past it
    let grown = entry("2", 10_500);
    assert_eq!(
        split(&format!("{a}{grown}{c}"), &[format!("{a}{b}"), c.clone()]),
        [format!("{a}{grown}"), c.clone()]
    );
    let huge = entry("2", CAP);
    assert_eq!(
        split(&format!("{a}{huge}"), &[format!("{a}{b}")]),
        [a, huge]
    );
}

#[test]
fn write_leaves_an_unchanged_part_and_removes_the_parts_past_the_last() {
    let root = scratch("parts-write");
    let (a, b) = (entry("1", 15_000), entry("2", 3_000));
    super::write(&root, &format!("{a}{b}")).unwrap();
    assert_eq!(
        (
            got(&root, &format!("{DIR}/part-001.md")),
            got(&root, &format!("{DIR}/part-002.md"))
        ),
        (a.clone(), b)
    );
    put(&root, &format!("{DIR}/notes.txt"), "kept");
    super::write(&root, &a).unwrap();
    assert!(!root.join(format!("{DIR}/part-002.md")).exists());
    assert_eq!(super::files(&root.join(DIR)).len(), 1);
    assert_eq!(super::read(&root).unwrap(), a);
    // a part that cannot be read refuses before anything is written
    std::fs::write(root.join(format!("{DIR}/part-002.md")), [0xff, 0xfe]).unwrap();
    assert!(super::write(&root, "x").is_err() && super::read(&root).is_err());
}

#[test]
fn no_list_is_none_and_a_read_names_the_old_file() {
    let root = repo("parts-none");
    assert!(!super::exists(&root));
    assert!(super::read(&root)
        .unwrap_err()
        .contains("research/to-download.md"));
    commit(&root);
    assert_eq!(super::at(&root, "HEAD"), None);
    put(&root, LEGACY, "# Old\n");
    commit(&root);
    assert!(super::exists(&root));
    assert_eq!(super::at(&root, "HEAD").as_deref(), Some("# Old\n"));
    assert_eq!(super::at_prefixed(&root, "HEAD", "nowhere/"), None);
}

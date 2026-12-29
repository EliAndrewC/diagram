// The crate row index's roll by topic, on texts and on a crate directory.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use karo_records::features::archive::MD_BOUND;

use super::{claims, crates_of, key, roll, rolled, spans, Doc, INDEX};

// A further row naming `path`, about 1,000 bytes, marked `n`.
fn row(path: &str, n: usize) -> String {
    format!(
        "|  | `{path}` (row {n:03}): {} |  |\n",
        "a row's account of its module ".repeat(32)
    )
}

const HEAD: &str =
    "| crate | look here when | builds on |\n|---|---|---|\n| `demo` | the crate | core |\n";

fn files(pairs: &[(&str, String)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(r, t)| ((*r).to_owned(), t.clone()))
        .collect()
}

// How many of `texts` hold row `n`.
fn held(texts: &BTreeMap<String, String>, n: usize) -> usize {
    texts
        .values()
        .filter(|t| t.contains(&format!("(row {n:03})")))
        .count()
}

#[test]
fn an_index_or_a_part_names_its_crate_and_nothing_else_does() {
    let paths = [
        "rust/gate/crates/land/CLAUDE.md",
        "rust/gate/crates/land/guide/01-x.md",
        "rust/gate/crates/lane/guide/02-y.md",
        "rust/gate/crates/lane/src/x.rs",
        "rust/gate/crates/lane/guide/deep/z.md",
        "rust/gate/crates/lane/guide/notes.txt",
        "rust/gate/crates//CLAUDE.md",
        "rust/gate/CLAUDE.md",
    ]
    .map(str::to_owned);
    assert_eq!(
        crates_of(&paths),
        ["rust/gate/crates/land", "rust/gate/crates/lane"]
    );
}

#[test]
fn a_span_is_a_topic_only_where_it_names_a_path() {
    assert_eq!(
        key("src/hand_in/relocated.rs").as_deref(),
        Some("hand_in/relocated")
    );
    assert_eq!(key("carry/").as_deref(), Some("carry"));
    assert_eq!(key("lay.rs").as_deref(), Some("lay"));
    assert_eq!(
        key("scripts/take-tip.sh").as_deref(),
        Some("scripts/take-tip.sh")
    );
    for no in [
        "make plan-split",
        "--carry",
        "KARO_LANE_BATCH",
        "",
        "/",
        ".rs",
        "-x/",
    ] {
        assert_eq!(key(no), None, "{no}");
    }
    assert_eq!(spans("hand_in"), "`hand_in.rs`, `hand_in/`");
    assert_eq!(spans("scripts/take-tip.sh"), "`scripts/take-tip.sh`");
}

// An index with no parts table past the bar: its largest topic moves to a new part, a parts table made before its module table; a
// row naming no path and the crate's own row stay; a row of the index's own topic is taken last.
// Asserts MARKDOWN_SIZE_CAPPED.row_index_rolled_by_topic.
#[test]
fn an_index_with_no_parts_gets_a_table_and_its_largest_topic_moves() {
    let rows: String = (1..=6)
        .map(|n| row(&format!("small/{n}.rs"), n))
        .chain((7..=18).map(|n| row(&format!("big/{n}.rs"), n)))
        .chain(std::iter::once(
            "|  | `make demo` (row 019): no path |  |\n".to_owned(),
        ))
        .chain((20..=22).map(|n| row("other.rs", n)))
        .collect();
    let index = format!("# demo\n\nOne entry a line.\n\n{HEAD}{rows}");
    assert!(index.len() > MD_BOUND);
    let out = rolled("demo", &files(&[(INDEX, index)]));
    let at = &out[INDEX];
    assert!(at.len() <= MD_BOUND, "{}", at.len());
    let part = &out["guide/01-big-rows.md"];
    let opens = part.starts_with(
        "Load this file when: working on the `demo` crate's `big` modules (`big.rs`, `big/`).",
    );
    assert!(opens);
    let big = part.contains("`big/18.rs`") && !part.contains("`small/1.rs`");
    assert!(big);
    let table = "| part | its rows |\n|---|---|\n| this file | every other row |\n| [`guide/01-big-rows.md`](guide/01-big-rows.md) | the `big` rows";
    assert!(at.contains(table), "{at}");
    assert!(at.find(table) < at.find("| crate | look here when"), "{at}");
    let stays = at.contains("(row 019)") && at.contains("| `demo` | the crate | core |");
    assert!(stays);
    for n in 1..=22 {
        assert_eq!(held(&out, n), 1, "row {n}");
    }
}

// The index's own topics (`this file`'s spans) are moved last: a larger topic it claims stays while another can move.
// Asserts MARKDOWN_SIZE_CAPPED.row_index_rolled_by_topic.
#[test]
fn the_index_own_topic_is_taken_last() {
    let rows: String = (1..=14)
        .map(|n| row(&format!("land/{n}.rs"), n))
        .chain((15..=21).map(|n| row(&format!("aside/{n}.rs"), n)))
        .collect();
    let index = format!("# demo\n\n| part | its rows |\n|---|---|\n| this file | the landing (`land/`) |\n\n{HEAD}{rows}");
    let out = rolled("demo", &files(&[(INDEX, index)]));
    assert!(out.contains_key("guide/01-aside-rows.md"));
    assert!(out[INDEX].len() <= MD_BOUND, "{}", out[INDEX].len());
}

// A row of a topic a part claims moves there whatever the index's size - the longest claim winning - and a part past the bar sheds
// its largest topic one component deeper as a new part, never all its rows.
// Asserts MARKDOWN_SIZE_CAPPED.row_index_rolled_by_topic.
#[test]
fn a_claimed_row_moves_to_its_part_and_a_full_part_splits_deeper() {
    let parts = "| part | its rows |\n|---|---|\n| this file | every other row |\n| [`guide/01-run-rows.md`](guide/01-run-rows.md) | the runner (`runner/`) |\n| [`guide/02-unowned-rows.md`](guide/02-unowned-rows.md) | (`runner/run/unowned.rs`) |\n| [`guide/03-gone.md`](guide/03-gone.md) | (`gone/`) |\n";
    let index = format!(
        "# demo\n\n{parts}\n{HEAD}{}{}{}{}",
        row("runner/run/unowned.rs", 1),
        row("runner/x.rs", 2),
        row("gone/x.rs", 3),
        row("kept.rs", 4)
    );
    let small = index.len() < MD_BOUND;
    assert!(small);
    let full: String = (10..=19)
        .map(|n| row(&format!("runner/a/{n}.rs"), n))
        .chain((20..=29).map(|n| row(&format!("runner/b/{n}.rs"), n)))
        .collect();
    let first = format!("Load this file when: the runner.\n\n{HEAD}{full}");
    let out = rolled(
        "demo",
        &files(&[
            (INDEX, index),
            ("guide/01-run-rows.md", first),
            (
                "guide/02-unowned-rows.md",
                "Load this file when: unowned.\n".to_owned(),
            ),
        ]),
    );
    let moved = out["guide/02-unowned-rows.md"].contains("(row 001)");
    assert!(moved);
    assert!(out["guide/02-unowned-rows.md"].contains("| crate | look here when"));
    let kept = out[INDEX].contains("(row 003)") && out[INDEX].contains("(row 004)");
    assert!(kept);
    assert!(out["guide/01-run-rows.md"].len() <= MD_BOUND);
    let split = out
        .keys()
        .find(|k| k.starts_with("guide/04-runner-"))
        .cloned()
        .unwrap_or_default();
    let deeper = split == "guide/04-runner-a-rows.md" || split == "guide/04-runner-b-rows.md";
    assert!(deeper);
    let listed = out[INDEX].contains(&format!("| [`{split}`]({split}) |"));
    assert!(listed);
    for n in (1..=4).chain(10..=29) {
        assert_eq!(held(&out, n), 1, "row {n}");
    }
}

// A part past the bar whose rows all name one module, an index whose rows name no path, and texts with no index are left whole.
// Asserts MARKDOWN_SIZE_CAPPED.row_index_rolled_by_topic.
#[test]
fn what_no_move_can_bring_within_the_bar_is_left() {
    let one: String = (1..=24).map(|n| row("only.rs", n)).collect();
    let part = format!("Load this file when: one.\n\n{HEAD}{one}");
    let index = format!("# demo\n\n| part | its rows |\n|---|---|\n| [`guide/01-only.md`](guide/01-only.md) | (`only.rs`) |\n\n{HEAD}");
    let given = files(&[(INDEX, index), ("guide/01-only.md", part)]);
    assert_eq!(rolled("demo", &given), given);
    let bare = (1..=24).fold(String::new(), |mut s, n| {
        let _ = writeln!(s, "|  | `make it` (row {n:03}): {} |  |", "x".repeat(990));
        s
    });
    let given = files(&[(INDEX, format!("# demo\n\n{HEAD}{bare}"))]);
    assert_eq!(rolled("demo", &given), given);
    let given = files(&[("guide/01-x.md", "x\n".to_owned())]);
    assert_eq!(rolled("demo", &given), given);
}

#[test]
fn rows_put_into_a_text_with_no_table_make_one() {
    let mut doc = Doc::new("Load this file when: x.");
    doc.put(vec!["|  | `a.rs` | |".to_owned()]);
    assert_eq!(doc.text(), "Load this file when: x.\n\n| crate | look here when | builds on |\n|---|---|---|\n|  | `a.rs` | |\n");
    let mut empty = Doc::new("");
    empty.put(Vec::new());
    assert_eq!(
        empty.text(),
        "| crate | look here when | builds on |\n|---|---|---|\n"
    );
}

// On a crate directory: the files written, the index first, nothing written where nothing moves or the crate holds no index.
// Asserts MARKDOWN_SIZE_CAPPED.row_index_rolled_by_topic.
#[test]
fn a_crate_directory_rolls_in_place() {
    let dir = karo_gate_core::ci::fixtures::scratch("guide-roll");
    let krate = dir.path().join("demo");
    assert_eq!(roll(&krate), Ok(Vec::new()));
    std::fs::create_dir_all(krate.join("guide")).unwrap();
    let parts =
        "| part | its rows |\n|---|---|\n| [`guide/01-a-rows.md`](guide/01-a-rows.md) | (`a/`) |\n";
    std::fs::write(
        krate.join(INDEX),
        format!("# demo\n\n{parts}\n{HEAD}{}", row("a/x.rs", 1)),
    )
    .unwrap();
    std::fs::write(krate.join("guide/01-a-rows.md"), format!("Load.\n\n{HEAD}")).unwrap();
    std::fs::write(krate.join("guide/notes.txt"), "not a part\n").unwrap();
    assert_eq!(
        roll(&krate),
        Ok(vec![INDEX.to_owned(), "guide/01-a-rows.md".to_owned()])
    );
    assert!(std::fs::read_to_string(krate.join("guide/01-a-rows.md"))
        .unwrap()
        .contains("(row 001)"));
    assert_eq!(roll(&krate), Ok(Vec::new()));
    std::fs::create_dir_all(krate.join("guide/02-bad.md")).unwrap();
    assert!(roll(&krate).unwrap_err().contains("guide/02-bad.md"));
}

// An index with no module table moves nothing, and a parts-table line with no second cell claims nothing.
#[test]
fn an_index_with_no_module_table_or_a_parts_line_with_no_cell_is_passed_over() {
    let given = files(&[(INDEX, "# demo\n\nno table here\n".to_owned())]);
    assert_eq!(rolled("demo", &given), given);
    let odd = Doc::new(
        "| part | its rows |\n|---|---|\n|odd\n| [`guide/01-a.md`](guide/01-a.md) | (`a/`) |\n",
    );
    assert_eq!(
        claims(&odd),
        vec![("guide/01-a.md".to_owned(), "a".to_owned())]
    );
}

// A crate with no `guide/` directory rolls its index alone; one whose `guide` is a file, or whose index cannot be written, says why.
#[test]
fn a_crate_directory_with_no_guide_or_one_that_cannot_be_written_is_said() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = karo_gate_core::ci::fixtures::scratch("guide-roll-errors");
    let krate = dir.path().join("demo");
    std::fs::create_dir_all(&krate).unwrap();
    std::fs::write(
        krate.join(INDEX),
        format!("# demo\n\n{HEAD}{}", row("a/x.rs", 1)),
    )
    .unwrap();
    assert_eq!(roll(&krate), Ok(Vec::new()));
    let many: String = (1..=24)
        .map(|n| row(&format!("widget/x_{n}.rs"), n))
        .collect();
    std::fs::write(krate.join(INDEX), format!("# demo\n\n{HEAD}{many}")).unwrap();
    std::fs::write(krate.join("guide"), "a file, not a directory\n").unwrap();
    let err = roll(&krate).unwrap_err();
    let said = err.starts_with("hand-in: ") && !err.contains("writing");
    assert!(said, "{err}");
    std::fs::remove_file(krate.join("guide")).unwrap();
    std::fs::write(krate.join(INDEX), format!("# demo\n\n{HEAD}{many}")).unwrap();
    std::fs::set_permissions(krate.join(INDEX), std::fs::Permissions::from_mode(0o444)).unwrap();
    let err = roll(&krate).unwrap_err();
    std::fs::set_permissions(krate.join(INDEX), std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(err.contains("hand-in: writing CLAUDE.md"), "{err}");
}

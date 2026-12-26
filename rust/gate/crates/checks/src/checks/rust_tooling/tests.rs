// Every reader of source and every recipe that runs a Python or Rust tool has its row.

use super::super::tests::{commit, put, repo};
use super::{cli, fnmatches, keys, problems, tool_targets, unproven, INVENTORY, PROVEN};

const ROW: &str = "| check | today | rust | fate | keys |\n|---|---|---|---|---|\n";

fn say(dir: &std::path::Path) -> Vec<String> {
    problems(dir)
}

// One repository serves every kind, since a repository and two commits a kind would take most of the test's time. The check lists the
// index (`ls-files`) and reads each listed file from disk, and the inventory is never a reader, so `scripts/x.py` is staged once and each
// kind is its text written there, its row added and taken away again.
#[test]
fn a_reader_of_each_kind_with_no_row_fails_and_a_row_clears_it() {
    let dir = repo("reader");
    put(&dir, "scripts/x.py", "");
    put(&dir, INVENTORY, "");
    commit(&dir);
    for text in [
        "import ast\n",
        "from tokenize import x\n",
        "glob('*.py')\n",
        "p.endswith('.py')\n",
        "p.suffix == '.rs'\n",
        "code = compile(src, 'x', 'exec')\n",
        "find . -name '*.py'\n",
        "p.suffix == '.py'\n",
    ] {
        let _ = std::fs::remove_file(dir.join(INVENTORY));
        put(&dir, "scripts/x.py", text);
        assert_eq!(say(&dir).len(), 1, "{text}");
        put(
            &dir,
            INVENTORY,
            &format!("{ROW}| a | b | c | dropped | `scripts/x.py` |\n"),
        );
        assert_eq!(say(&dir), Vec::<String>::new(), "{text}");
    }
}

#[test]
fn a_dotted_compile_a_mention_in_specs_and_another_kind_of_file_are_not_readers() {
    let dir = repo("not");
    put(
        &dir,
        "scripts/x.py",
        "R = re.compile('x')\nthing.compile('x')\n",
    );
    put(&dir, "specs/1/y.py", "import ast\n");
    // a measurement record under docs/ is no tool
    put(
        &dir,
        "docs/process/A_RULE/measurements/d/u/k.py",
        "import ast\n",
    );
    put(&dir, "scripts/z.txt", "import ast\n");
    // nor is a frozen map's script, in either of its places
    put(&dir, "legacy-hand-authored-pool/a.py", "import ast\n");
    put(&dir, "pool/legacy/a.py", "import ast\n");
    commit(&dir);
    assert_eq!(say(&dir), Vec::<String>::new());
}

#[test]
fn a_glob_row_names_what_it_matches() {
    assert!(
        fnmatches("scripts/a/b.py", "scripts/*")
            && fnmatches("ab", "a?")
            && !fnmatches("abc", "a?")
            && !fnmatches("x.py", "scripts/*")
            && fnmatches("a.b", "a.b")
            && !fnmatches("axb", "a.b")
            && fnmatches("specs/1/plan-done.md", "specs/*/plan-*.md")
            && !fnmatches("specs/1/plan.md", "specs/*/plan-*.md")
            && fnmatches("a", "a**")
            && !fnmatches("", "?")
    );
}

#[test]
fn a_make_recipe_running_a_python_or_rust_tool_needs_its_row() {
    assert_eq!(tool_targets("a:\n\tpython3 -m ruff x\nb:\n\techo hi\nc := 1\nd: ## help\n\tcargo test\n\ne:\n\tfind . -name '*.py'\n"), ["a", "d", "e"]);
    let dir = repo("make");
    // the target stands in a file the Makefile includes (S1813)
    put(&dir, "Makefile", "include $(MAKE_PARTS)x.mk\n");
    put(&dir, "scripts/make/x.mk", "lint:\n\truff check\n");
    commit(&dir);
    assert_eq!(say(&dir), ["make lint: its recipe runs a Python-only or Rust tool, and no row of docs/guidance/engine/rust-tooling.md names it"]);
    put(
        &dir,
        INVENTORY,
        &format!("{ROW}| a | b | c | dropped | `make lint` |\n"),
    );
    assert_eq!(say(&dir), Vec::<String>::new());
}

#[test]
fn the_keys_are_the_last_cell_s_backticks() {
    assert_eq!(
        keys(&format!(
            "{ROW}| `a` | b | c | d | `x` and `make y` |\nprose `z`\n"
        )),
        ["x", "make y"]
    );
}

#[test]
fn a_rust_phase_cannot_land_while_a_row_is_unproven() {
    let inventory = format!("{ROW}| one | b | c | one for one | `k` |\n| two | b | c | dropped | `l` |\n| row | proof |\n|---|---|\n| three | yes |\n");
    assert_eq!(unproven(&inventory), ["one"]);
    assert_eq!(
        unproven(&format!("{inventory}| one | yes |\n")),
        Vec::<String>::new()
    );
    let dir = repo("phase");
    put(&dir, INVENTORY, &inventory);
    assert_eq!(say(&dir), Vec::<String>::new());
    put(&dir, "rust/a.rs", "fn f() {}\n");
    commit(&dir);
    assert!(say(&dir)[0]
        .contains("the row `one` of docs/guidance/engine/rust-tooling.md is not proven"));
}

#[test]
fn no_inventory_names_nothing_and_the_command_line_says_how_to_add_a_row() {
    let dir = repo("cli");
    assert!(cli(&[], &dir)
        .stdout
        .contains("every Python-only check has its row"));
    put(&dir, "scripts/x.py", "import ast\n");
    commit(&dir);
    let refused = cli(
        &["--root".to_owned(), dir.display().to_string()],
        std::path::Path::new("/nowhere"),
    );
    assert_eq!(refused.code, 1);
    assert!(
        refused.stderr.contains("scripts/x.py: reads")
            && refused
                .stderr
                .contains("add a row to docs/guidance/engine/rust-tooling.md")
    );
}

// The "Proven on the fixture" table stands in the inventory's part, read after it; a row proven there alone clears it, and with the part
// gone the row is unproven again.
#[test]
fn the_proven_table_is_read_from_the_inventory_s_part() {
    let dir = repo("part");
    put(
        &dir,
        INVENTORY,
        &format!("{ROW}| one | b | c | one for one | `k` |\n"),
    );
    put(&dir, PROVEN, "| row | proof |\n|---|---|\n| one | yes |\n");
    put(&dir, "rust/a.rs", "fn f() {}\n");
    commit(&dir);
    assert_eq!(say(&dir), Vec::<String>::new());
    std::fs::remove_file(dir.join(PROVEN)).unwrap();
    assert!(say(&dir)[0]
        .contains("the row `one` of docs/guidance/engine/rust-tooling.md is not proven"));
}

// Would catch a scan that was green over a detector that found nothing.
#[test]
fn the_scan_finds_the_known_reader_or_says_the_detector_lost_it() {
    let dir = repo("tooling-known-reader");
    put(
        &dir,
        super::KNOWN_READER,
        "find rust -name '*.rs' | xargs grep x\n",
    );
    commit(&dir);
    assert_eq!(super::scan(&dir), Vec::<String>::new());
    put(&dir, super::KNOWN_READER, "echo\n");
    assert!(super::scan(&dir)[0].contains("does not find"));
}

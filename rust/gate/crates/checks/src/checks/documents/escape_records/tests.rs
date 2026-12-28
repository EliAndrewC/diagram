// The scan on small trees, one fault seeded in each.

use super::*;
use crate::checks::tests::put;

const FILE: &str = "rust/guard/a/src/g.rs";
const OTHER: &str = "scripts/make/b.mk";
const RECORDED: &str = "// NOTE_OK\nfn f() {\n match used(c, \"SEED_OK\") {\n Y(w) => log(\n  \"escaped\",\n  &w,\n  \"seed-ok\",\n ),\n}\nmod tests {\n \"LATER_OK\"\n";
const SILENT: &str =
    "fn f() { if used(c, \"SEED_OK\") { return; } log(\"blocked\", c, \"SEED_OK-no-reason\"); }\n";

// The problems of a tree holding `files`, judged against `rows` and `no_escape`.
fn of(files: &[(&str, &str)], rows: &[Row], no_escape: &[(&str, &str)]) -> Vec<String> {
    let dir = crate::checks::scratch("escape-records");
    for (name, text) in files {
        put(&dir, name, text);
    }
    judged(&sources(&dir), rows, no_escape)
}

// Asserts GUARD_ESCAPE_STATES_REASON.escape_recorded.
#[test]
fn a_place_that_records_its_token_passes_and_a_silent_one_is_named() {
    assert_eq!(of(&[(FILE, RECORDED)], &[], &[]), Vec::<String>::new());
    let silent = of(&[(FILE, SILENT)], &[], &[]);
    assert_eq!(silent.len(), 1, "{silent:?}");
    assert!(silent[0].starts_with(&format!("SEED_OK is read in {FILE}, which records no")));
    // a recording elsewhere does not cover a second place
    let second = [(FILE, RECORDED), ("rust/gate/x/src/h.rs", SILENT)];
    assert_eq!(of(&second, &[], &[]).len(), 1);
    // a test's file is no place
    let test = [("rust/guard/a/src/g/tests.rs", SILENT)];
    assert_eq!(of(&test, &[], &[]), Vec::<String>::new());
}

// The recipes' and the shell's own forms.
// Asserts GUARD_ESCAPE_STATES_REASON.escape_recorded.
#[test]
fn a_recipe_and_a_script_are_read_too() {
    let kept = "t:\n\t$(if $(SEED_OK),$(LOGESCAPE) SEED_OK \"$$SEED_OK\",@:)\n";
    assert_eq!(of(&[(OTHER, kept)], &[], &[]), Vec::<String>::new());
    let bare = [
        (OTHER, "t:\n\tx $(if $(SEED_OK),--ok,)\n"),
        ("scripts/c.sh", "[ -z \"${SEED_OK:-}\" ] || exit 0\n"),
        ("Makefile", "A = $(SEED_OK)\n"),
    ];
    assert_eq!(of(&bare, &[], &[]).len(), 3);
}

// Asserts GUARD_ESCAPE_STATES_REASON.escape_recorded.
#[test]
fn a_row_names_a_record_that_stands_and_a_place_that_is() {
    let at = "rust/guard/a/src/log.rs";
    let files = [
        (FILE, SILENT),
        (at, "log(\"escaped\", w, \"other-rule\");\n"),
    ];
    let row = |kept: Kept| of(&files, &[("SEED_OK", FILE, kept)], &[]);
    assert_eq!(row(Kept::At(at, "\"other-rule\"")), Vec::<String>::new());
    assert_eq!(row(Kept::NoneOwed("a reader")), Vec::<String>::new());
    assert!(row(Kept::NoneOwed("why"))[0].contains("and not why"));
    let gone = row(Kept::At(at, "\"gone\""));
    assert!(gone.len() == 1 && gone[0].contains("no record stands there"));
    assert_eq!(row(Kept::Here("\"other-rule\"")).len(), 1);
    // a row whose file reads the token no more
    let rows = [("SEED_OK", FILE, Kept::NoneOwed("a reader"))];
    let stale = of(&[(FILE, "fn f() {}\n")], &rows, &[]);
    assert!(stale.len() == 1 && stale[0].contains("delete the row"));
}

// Asserts GUARD_ESCAPE_STATES_REASON.escape_recorded.
#[test]
fn a_token_in_a_form_the_scan_does_not_know_is_told_of() {
    let odd = [(FILE, "const HINT: &str = \"say SEED_OK here\";\n")];
    let told = of(&odd, &[], &[]);
    assert!(told.len() == 1 && told[0].contains("read nowhere this scan knows"));
    let word = [("SEED_OK", "a word")];
    assert_eq!(of(&odd, &[], &word), Vec::<String>::new());
    let unnamed = of(&[(FILE, "")], &[], &word);
    assert!(unnamed.len() == 1 && unnamed[0].contains("which nothing names"));
}

// The patterns that open with a token.
// Asserts GUARD_ESCAPE_STATES_REASON.escape_recorded.
#[test]
fn a_pattern_that_opens_with_a_token_reads_it() {
    for form in [
        r#"re(r"(?m)^[ \t]*SEED_OK[ \t]*[=:]")"#,
        r##"re(r#"SEED_OK\s*[=:]"#)"##,
        r##"re(r#"\bSEED_OK="([^"]*)""#)"##,
        r#"re("SEED_OK:")"#,
    ] {
        let (_, read) = tokens("a.rs", &[form.to_owned()]);
        assert!(read.contains("SEED_OK"), "{form}");
    }
}

// Catches a reader that writes the floor out again: each form a copy stood in, broken over lines as the formatter breaks it.
// Asserts GUARD_ESCAPE_STATES_REASON.reason_floor.
#[test]
fn a_floor_counted_out_in_place_is_named_and_the_shared_one_passes() {
    let floors = |text: &str, other: &[(&str, &str)]| {
        let dir = crate::checks::scratch("escape-records-floor");
        put(&dir, FILE, text);
        put(&dir, OTHER, "x: why.chars().count() < 8\n");
        own_floors(&sources(&dir), other)
    };
    for copy in [
        "if why.split_whitespace().count() < 2 {}\n",
        "why.split_whitespace()\n    .count()\n    >= 2\n",
        "strip(why).chars().count() >= 8\n",
        "if split(&first).len() < 2 {}\n",
    ] {
        let said = floors(copy, &[]);
        assert_eq!(said.len(), 1, "{copy}: {said:?}");
        assert!(said[0].starts_with(&format!("{FILE} counts a reason's words")));
        assert_eq!(floors(copy, &[(FILE, "a record")]), Vec::<String>::new());
    }
    let shared = "if !enough(why) || why.chars().count() < 80 {}\n";
    assert_eq!(floors(shared, &[]), Vec::<String>::new());
    let gone = floors(shared, &[(FILE, "a record")]);
    assert!(gone.len() == 1 && gone[0].contains("which counts none"));
}

// An empty tree fails for the table's own rows: the scan asks the real table.
// Asserts GUARD_ESCAPE_STATES_REASON.escape_recorded.
#[test]
fn the_scan_asks_the_table_of_the_tree() {
    let dir = crate::checks::scratch("escape-records-empty");
    let said = scan(&dir);
    assert!(said.iter().any(|p| p.contains("PLACES has a row for")));
    assert!(said.iter().any(|p| p.starts_with("NOT_ESCAPES lists")));
    assert!(said.iter().any(|p| p.starts_with("OTHER_FLOORS lists")));
}

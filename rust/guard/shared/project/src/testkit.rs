// A made-up project for the tests of the tools, so that they pass in any repository and hold no project's names: [`shop`] gives it to a
// test in place of the project whose tree the test runs in. Nothing but a test asks for it.

use std::cell::Cell;
use std::path::Path;
use std::sync::OnceLock;

use serde_json::Value;

use super::Names;

// The shop's names.
const SHOP: &str = r#"
[folders]
data = "ledgers"
data-before = "old/ledgers"
guards = "rust/shop/guards"

[files]
shared-sheet = "SHOP-CLAIMS.md"
section-words = ".tooling/logs/shop-words.jsonl"
triage-skips = ".tooling/logs/shop-skips.jsonl"
attempts-log = "notes/shop-attempts.jsonl"
claims-index = "docs/generated/shop-index.json"
claims-pages = "docs/generated/shop-pages.json"
deferred = "rust/shop/claims-deferred.json"
budget-table = "rust/shop/budgets.json"
budget-runs = ".tooling/logs/shop-runs"

[lists]
tools = ["rust/shop"]
guard-libraries = ["rust/shop/shared"]
logs = [".tooling/logs/shop-words.jsonl", ".tooling/logs/shop-skips.jsonl", ".tooling/logs/shop-runs"]
kept-as-tested = ["figures.md", "measurements.json"]
settings-moved = ["rust/shop/claims-deferred.json", "rust/shop/budgets.json"]
tree-records = ["shop-searched.json"]
"#;

thread_local! {
    static OPEN: Cell<bool> = const { Cell::new(false) };
}

// From here to the end of the test's thread, [`super::here`] answers with the shop's names. A thread or a program the test starts is given
// none of them.
pub fn shop() -> &'static Names {
    OPEN.set(true);
    names()
}

// Whether this thread works for the shop.
pub(super) fn open() -> bool {
    OPEN.get()
}

pub(super) fn names() -> &'static Names {
    static NAMES: OnceLock<Names> = OnceLock::new();
    NAMES.get_or_init(|| Names::read(SHOP).unwrap_or_else(|why| unreachable!("{why}")))
}

// The names that the tools still spell out though the thing itself stands in the project that is parted from them, by their kind.
pub const ELSEWHERE: &str = ".settings/split/elsewhere.json";

// Those of the kind `kind`, for a test that holds a list of the tools against this tree: one of them may be missing here, any other name
// not. None where the file does not read, so that the test then names each that is missing.
#[must_use]
pub fn elsewhere(kind: &str) -> Vec<String> {
    let top = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let text = std::fs::read_to_string(top.join(ELSEWHERE)).unwrap_or_default();
    let all: Value = serde_json::from_str(&text).unwrap_or_default();
    let names = all[kind].as_array().into_iter().flatten();
    names.filter_map(Value::as_str).map(str::to_owned).collect()
}

#[cfg(test)]
mod tests {
    use super::{elsewhere, shop};
    use crate::{here, Kept};

    // Catches the shop's names reaching the tests beside the one that asked for them, in a value kept for the whole process too.
    #[test]
    fn the_shop_is_one_test_s_alone() {
        static DATA: Kept<Option<&str>> = Kept::new(|| here().folder("data"));
        let own = *DATA;
        shop();
        assert_eq!(
            (*DATA, here().folder("data")),
            (Some("ledgers"), Some("ledgers"))
        );
        let beside = std::thread::spawn(|| *DATA).join().unwrap();
        assert_eq!(beside, own);
    }

    // Catches the list of names that stand elsewhere unread, or a kind the tests ask for gone from it.
    #[test]
    fn the_names_that_stand_elsewhere_are_read_by_kind() {
        for kind in ["agents", "knobs", "question lists", "targets", "verbs"] {
            assert!(!elsewhere(kind).is_empty(), "{kind}");
        }
        assert!(elsewhere("no such kind").is_empty());
    }
}

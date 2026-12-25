// Whose week a reading is.

use std::path::Path;

use l7r_base::iso;
use l7r_base::tempdir::TempDir;
use serde_json::{json, Map, Value};

use super::{owner, WEEK, WEEKS};
use crate::measure::usage_log::FILE;

// 2026-12-20T02:00:00Z; the resets of the login's week and of the other account's.
const NOW: u64 = 1_797_732_000;
const HIS: u64 = 1_798_081_200;
const HERS: u64 = 1_797_825_600;

fn eli() -> Value {
    json!({"name": "Eli", "id": "10d9fc9e"})
}

fn julie() -> Value {
    json!({"name": "Julie", "id": "aa8548da"})
}

fn put(common: &Path, rel: &str, text: &str) {
    let file = common.join(rel);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

fn weeks(common: &Path, of: &[(u64, Value)]) {
    let map: Map<String, Value> = of.iter().map(|(t, w)| (iso::utc(*t), w.clone())).collect();
    put(common, WEEKS, &Value::Object(map).to_string());
}

fn kept(common: &Path) -> Map<String, Value> {
    let text = std::fs::read_to_string(common.join(WEEKS)).unwrap();
    serde_json::from_str(&text).unwrap()
}

// Asserts TASK_USAGE_LOGGED.account_never_email.
#[test]
fn the_first_read_seeds_each_week_to_the_account_that_logged_it_most() {
    let dir = TempDir::new("usage-weeks-seed");
    let line = |resets: &str, who: Value| {
        json!({"percent": 1, "resets": resets, "account": who}).to_string()
    };
    let (his, hers) = (iso::utc(HIS), iso::utc(HERS));
    let lines = [
        line(&hers, julie()),
        line(&hers, julie()),
        line(&hers, eli()),
        line(&his, eli()),
        line(&his, julie()),
        line(&his, eli()),
        // a filled line, one of no reading and one of no reset count for none
        json!({"percent": 1, "resets": hers, "account": eli(), "filled": true}).to_string(),
        json!({"percent": 1, "resets": hers, "account": eli(), "filled": true}).to_string(),
        json!({"percent": "unknown", "resets": hers, "account": eli()}).to_string(),
        json!({"percent": "unknown", "resets": hers, "account": eli()}).to_string(),
        line("unknown", eli()),
        json!({"percent": 1, "account": eli()}).to_string(),
    ];
    put(&dir, FILE, &lines.join("\n"));
    // the login's file holds the other account's week: the other's
    assert_eq!(owner(&dir, HERS, &eli(), NOW), julie());
    assert_eq!(owner(&dir, HIS, &eli(), NOW), eli());
    assert_eq!(kept(&dir).len(), 2);
    // kept: the log is not asked again
    put(&dir, FILE, "");
    assert_eq!(owner(&dir, HERS, &eli(), NOW), julie());
}

// Asserts TASK_USAGE_LOGGED.account_never_email.
#[test]
fn a_new_week_goes_to_the_account_whose_week_ended() {
    let dir = TempDir::new("usage-weeks-new");
    // no log, no file: the login's
    assert_eq!(owner(&dir, HIS, &eli(), NOW), eli());
    // a week 7 days after one of the other account's: the other's, whoever is logged in
    weeks(&dir, &[(HERS, julie()), (HIS, eli())]);
    assert_eq!(owner(&dir, HERS + WEEK, &eli(), HERS + 10), julie());
    // a week of no such kin, the login's still running: the one other account with none running
    weeks(&dir, &[(HERS, julie()), (HIS, eli())]);
    assert_eq!(owner(&dir, HERS + 3600, &eli(), HERS + 10), julie());
    // the login's week ended: the login's
    assert_eq!(owner(&dir, HIS + 3600, &eli(), HIS + 10), eli());
    // every account's week running, or two idle: the login's
    weeks(&dir, &[(HIS, eli()), (HERS, julie())]);
    assert_eq!(owner(&dir, NOW + 5000, &julie(), NOW), julie());
    let kim = json!({"name": "Kim", "id": "k"});
    weeks(&dir, &[(HIS, eli()), (NOW - 10, julie()), (NOW - 20, kim)]);
    assert_eq!(owner(&dir, NOW + 5000, &eli(), NOW), eli());
    // a week ended 5 weeks since is dropped
    weeks(&dir, &[(NOW - 6 * WEEK, julie()), (HIS, eli())]);
    assert_eq!(owner(&dir, HIS + WEEK, &julie(), NOW), eli());
    let left: Vec<String> = kept(&dir).keys().cloned().collect();
    assert_eq!(left, [iso::utc(HIS), iso::utc(HIS + WEEK)]);
}

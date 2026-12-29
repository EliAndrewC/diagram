// A piece of work's points of the week, over logs written here.

use karo_os::iso::utc;
use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::super::tests::{put, NOW};
use super::super::super::FILE;
use super::*;

#[expect(clippy::cast_precision_loss, reason = "epoch seconds")]
fn secs(t: u64) -> f64 {
    t as f64
}

fn week(ago: u64, percent: u64) -> Value {
    json!({"utc": utc(NOW - ago), "read": utc(NOW - ago), "percent": percent, "resets": utc(NOW + 86_400), "account": {"name": "Eli"}})
}

fn task(ago: u64, feature: &str, id: &str, fresh: u64) -> Value {
    json!({"utc": utc(NOW - ago), "feature": feature, "tasks": [id], "parts": [{"model": "claude-opus-5-5", "tokens": {"fresh": fresh}}]})
}

fn spent(each: &[Value]) -> Option<Spend> {
    let dir = TempDir::new("spend");
    let text: String = each.iter().map(|r| format!("{r}\n")).collect();
    put(&dir.join(FILE), &text);
    since(&dir, (secs(NOW - 1000), secs(NOW)), &|n| {
        n.starts_with("532 ")
    })
}

// Would catch: work before the price was told counted, a repair of the work left out, another feature's counted as its own, or a week
// nobody read told as nothing spent.
// Asserts WORK_PRICED_BEFORE_START.spend_beside_share.
#[test]
fn the_points_are_the_weeks_rise_by_the_works_share_of_the_tokens() {
    assert_eq!(spent(&[task(500, "532", "T01", 10)]), None);
    let mut mend = task(300, "main", "r7", 100);
    mend["for"] = json!(["T01", "532:T02"]);
    let got = spent(&[
        week(2000, 40),
        task(1500, "532", "T01", 9000),
        week(900, 42),
        task(800, "532", "T02", 500),
        mend,
        task(200, "standalone", "S1", 200),
        week(100, 50),
    ]);
    let got = got.unwrap();
    assert_eq!((got.points, got.risen, got.share), (7.5, 10.0, 0.75));
    assert_eq!(got.finished, BTreeSet::from(["532 T02".to_owned()]));
    let none = spent(&[week(900, 42)]).unwrap();
    assert_eq!((none.points, none.share), (0.0, 0.0));
}

// A short read's tokens kept as its reply says them, the model's answers given by the test.

use std::cell::RefCell;
use std::time::Duration;

use karo_os::tempdir::TempDir;
use karo_os::testkit;
use serde_json::{json, Value};

use super::{ask, kept, Asker, FILE};

const BY: Asker = Asker {
    name: "a-test",
    model: "haiku",
    effort: None,
    limit: Duration::from_secs(1),
};

// Catches a read whose tokens are lost, a refused one's among them, a cache write counted twice, and a read that fails for its record.
// Asserts TASK_USAGE_LOGGED.week_and_hours_logged.
#[test]
fn each_reply_s_tokens_are_kept_whatever_it_says() {
    let dir = TempDir::new("short-reads");
    let (tree, common) = (dir.join("tree"), dir.join("tree/.git"));
    std::fs::create_dir_all(&common).unwrap();
    let used = json!({"claude-haiku-5-5": {"inputTokens": 2, "outputTokens": 4, "cacheReadInputTokens": 7,
        "cacheCreationInputTokens": 612, "cacheCreationEphemeral1hInputTokens": 12}});
    let replies = [
        json!({"result": "yes", "modelUsage": used}).to_string(),
        json!({"is_error": true, "modelUsage": used}).to_string(),
        json!({"result": "no figures"}).to_string(),
        "stopped at its limit".to_owned(),
        json!({"result": "no clone", "modelUsage": used}).to_string(),
    ];
    let left = RefCell::new(replies.into_iter());
    testkit::program("claude", move |_, _| {
        testkit::says(0, &left.borrow_mut().next().unwrap())
    });
    let asked = |tree| ask(tree, &BY, "system", "prompt");
    assert_eq!(asked(&tree).as_deref(), Some("yes"));
    assert_eq!(asked(&tree), None);
    assert_eq!(asked(&tree).as_deref(), Some("no figures"));
    assert_eq!(asked(&tree), None);
    // outside every clone there is no log to keep it in, and the read is answered
    assert_eq!(asked(&dir.join("bare")).as_deref(), Some("no clone"));

    let file = common.join(FILE);
    let text = std::fs::read_to_string(&file).unwrap();
    let first: Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
    assert_eq!(first["reader"], "a-test");
    std::fs::write(&file, format!("torn\n{{}}\n{{\"utc\": \"x\"}}\n{text}")).unwrap();
    let kept = kept(&common);
    let counts = json!({"turns": 1, "fresh": 2, "write_5m": 600, "write_1h": 12, "cache_read": 7, "output": 4});
    assert_eq!(kept.len(), 2);
    for (at, models) in kept {
        assert!((karo_os::iso::now() - at).abs() < 60.0);
        assert_eq!(models["claude-haiku-5-5"], counts);
    }
}

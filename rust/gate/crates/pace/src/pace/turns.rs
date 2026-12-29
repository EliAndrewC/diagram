// THE SESSION'S TURNS over the look's hours, by `make screen-turns`: how many an hour the GM did not start and that drew a line on their screen.
//
// They are counted in two (the GM, 2026-12-26): a NEEDLESS wake, with nothing for the session to judge or do, is mended in what wakes it; a RIGHT
// wake, for a real fault or decision, is mended in the fault behind it and the waking left alone. In a perfect system both are none. Both together
// are held to one limit, which goes down as the faults are mended and never up. Which of the two a wake was is the session's own word
// here, and the reader checks a sample of them.
// PROCESS: TARGET_TIME_RATCHETED.turns_counted_in_two

use std::path::Path;
use std::process::Command;

use serde_json::{json, Value};

pub const NAME: &str = "turns-an-hour";

// The turns from `since` to `until`, by `make` in `tree`: their rate, those the session called needed and not, those it said nothing of, and the
// lines. A null where `make` gave no figure, so that the page can say so.
#[must_use]
pub fn read(make: &Path, tree: &Path, (since, until): (&str, &str)) -> Value {
    let mut c = Command::new(make);
    c.args(["-s", "screen-turns"])
        .args([format!("SINCE={since}"), format!("UNTIL={until}")])
        .current_dir(tree);
    let out = karo_os::spawn::output(c.env_remove("MAKEFLAGS").env_remove("MAKELEVEL"));
    let said = out.map_or(String::new(), |o| {
        String::from_utf8_lossy(&o.stdout).into_owned()
    });
    let last: Vec<&str> = said.lines().last().unwrap_or_default().split(' ').collect();
    let rate = match last[..] {
        ["NUMBER", n, "WORK", _] => n.parse::<f64>().ok(),
        _ => None,
    };
    let Some(rate) = rate else {
        return Value::Null;
    };
    let lines: Vec<&str> = said.lines().filter(|l| l.contains(" tool calls")).collect();
    let needless = lines.iter().filter(|l| l.contains(", NOT NEEDED:")).count();
    let right = lines.iter().filter(|l| l.contains(", NEEDED:")).count();
    json!({"rate": rate, "right": right, "needless": needless, "unsaid": lines.len() - right - needless, "lines": lines})
}

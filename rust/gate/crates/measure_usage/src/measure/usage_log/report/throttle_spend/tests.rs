// The tokens in six builder-hours, over logs written here. NOW is 14:00:00Z on the hour.

use karo_os::iso::utc;
use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::super::tests::{put, NOW};
use super::super::super::FILE;
use super::*;

const HOUR_S: u64 = 3600;

// The line of the hour that began `ago` hours before NOW, `millions` of tokens to each source of `of`.
fn hour(ago: u64, of: &[(&str, u64)]) -> Value {
    let start = NOW - ago * HOUR_S;
    let mut sources = json!({});
    for (source, millions) in of {
        sources[*source]["claude-opus-5-5"] = json!({"turns": 1, "fresh": millions * 1_000_000});
    }
    json!({"hour": utc(start), "utc": utc(start + HOUR_S), "sources": sources})
}

fn task(ago_s: u64, id: &str) -> Value {
    json!({"utc": utc(NOW - ago_s), "feature": "standalone", "tasks": [id]})
}

// A builder in the tree `tree` from `from` to `to` hours before NOW.
fn stay(tree: &str, from: u64, to: u64) -> Stay {
    Stay {
        tree: tree.to_owned(),
        from: secs(NOW - from * HOUR_S),
        to: secs(NOW - to * HOUR_S),
    }
}

// `n` builders, each in a tree of its own, from `from` to `to` hours before NOW.
fn pool(n: u64, from: u64, to: u64) -> Vec<Stay> {
    (1..=n).map(|i| stay(&format!("b{i}"), from, to)).collect()
}

// The report of the last `hours` hours before NOW.
fn over(hours: u64, each: &[Value], stays: Vec<Stay>) -> (String, Option<String>) {
    let of = |r: &Value| r.as_object().unwrap().clone();
    let rows: Vec<Row> = each.iter().map(of).collect();
    let span = (secs(NOW - hours * HOUR_S), secs(NOW));
    let since = secs(NOW - 48 * HOUR_S);
    render(&rows, Read { stays, since }, span, secs(NOW + 900))
}

fn number(hours: u64, each: &[Value], stays: Vec<Stay>) -> String {
    let (out, why) = over(hours, each, stays);
    assert_eq!(why, None);
    out.lines().next_back().unwrap().to_owned()
}

// Catches a figure that rests on another model's price and does not say so.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_model_with_no_price_of_its_own_is_named() {
    let mut row = hour(1, &[("builders", 40)]);
    row["sources"]["builders"]["claude-sonnet-5-7"] = json!({"turns": 1, "fresh": 40_000_000});
    let (out, why) = over(2, &[hour(2, &[]), row, task(2000, "S1")], pool(6, 2, 0));
    assert_eq!(why, None);
    let named = "No price is known for claude-sonnet-5-7: weighed as claude-sonnet-5-6.\n";
    assert!(out.contains(named), "{out}");
    // 40 million at Opus's price and 40 at half of it, over twelve builder-hours
    assert!(out.contains("NUMBER 30.00"), "{out}");
}

// Catches a rate by the clock, or by the builder count: idle hours, or fewer builders with as much less spent and done, would move it.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn idle_hours_and_fewer_builders_at_the_same_price_move_no_figure() {
    let busy = [
        hour(2, &[("builders", 40)]),
        hour(1, &[("builders", 40)]),
        task(5000, "S1"),
        task(4000, "S2"),
        task(3000, "S3"),
        task(2000, "S4"),
    ];
    let want = "NUMBER 30.00 WORK 1.5";
    assert_eq!(number(2, &busy, pool(8, 2, 0)), want);
    // two hours before it with nobody at work and nothing spent
    let mut idle = busy.to_vec();
    idle.extend([hour(4, &[]), hour(3, &[])]);
    assert_eq!(number(4, &idle, pool(8, 2, 0)), want);
    // half the builders, half the tokens and half the tasks an hour, over twice the hours
    let halved = [1, 2, 3, 4].map(|ago| hour(ago, &[("builders", 20)]));
    let halved = [&halved[..], &busy[2..]].concat();
    assert_eq!(number(4, &halved, pool(4, 4, 0)), want);
}

// Catches a light builder's hours under the line, its tokens left out, a tree with two starts counted twice, and the tokens of hours
// with no builder told wrongly.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn light_hours_stand_apart_a_tree_counts_once_and_idle_hours_say_their_part() {
    let log = [
        hour(3, &[("coordinator", 6), ("other", 2)]),
        hour(2, &[("builders", 30), ("coordinator", 2)]),
        hour(1, &[("builders", 40)]),
    ];
    let mut stays = pool(8, 2, 0);
    stays.extend([stay("light1", 3, 0), stay("b1", 1, 0)]);
    let (out, why) = over(3, &log, stays);
    assert_eq!(why, None);
    assert!(out.ends_with("NUMBER 30.00 WORK 0.0\n"), "{out}");
    assert!(out.contains("at work 16.0 hours, light builders 3.0:"));
    let part = "1 hours had under 1 builder at work on average. What was spent in them makes 3.00 of the figure's 30.00 (10.0%), the \
                coordinating session's own 2.25 (7.5%).";
    assert!(out.contains(part), "{out}");
    let row = format!("| {} | 32.00 | 8.0 | 0 |", utc(NOW - 2 * HOUR_S));
    assert!(out.contains(&row), "{out}");
}

// Catches a number read from an unknown hour, from no whole hour, or from hardly any work.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn an_unlogged_hour_no_whole_hour_or_too_little_work_gives_no_number() {
    let log = [hour(1, &[("builders", 40)])];
    let (out, why) = over(2, &log, pool(8, 2, 0));
    let at = utc(NOW - 2 * HOUR_S);
    assert!(why.unwrap().contains(&format!("no line for {at}")) && !out.contains("NUMBER"));
    let (out, why) = over(0, &log, pool(8, 2, 0));
    assert!(why.unwrap().contains("no whole finished hour") && !out.contains("NUMBER"));
    let (out, why) = over(1, &log, pool(11, 1, 0));
    assert!(why
        .unwrap()
        .contains("at work 11.0 hours in all, under the 12"));
    assert!(!out.contains("NUMBER"));
    let (_, why) = over(1, &log, vec![]);
    assert!(why.unwrap().contains("at work 0.0 hours"));
}

// Catches a figure too high for the builders whose transcripts are deleted.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_stretch_from_before_the_transcripts_kept_gives_no_number() {
    let row = hour(1, &[("builders", 12)]).as_object().unwrap().clone();
    let (stays, since) = (pool(12, 1, 0), secs(NOW - HOUR_S + 1));
    let span = (secs(NOW - HOUR_S), secs(NOW));
    let (out, why) = render(&[row], Read { stays, since }, span, secs(NOW + 900));
    assert!(why.unwrap().contains("kept whole from") && !out.contains("NUMBER"));
    assert!(out.contains("| 12.00 | - | 0 |") && !out.contains("at work 0.0"));
}

// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_command_reads_the_usage_log_and_the_builders_transcripts() {
    let dir = TempDir::new("throttle-spend");
    let (root, home) = (dir.join("repo"), dir.join("home"));
    put(&root.join(".git/HEAD"), "ref: refs/heads/main\n");
    put(
        &root.join(".git").join(FILE),
        &hour(1, &[("builders", 24)]).to_string(),
    );
    let trees = root.join(".worktrees").display().to_string();
    let trees = trees.replace(['/', '.'], "-");
    // begun an hour before the stretch, and last written at its end
    let text = [NOW - 2 * HOUR_S, NOW]
        .map(|at| {
            format!(
                "{}\n",
                json!({"agentSetting": "builder", "timestamp": utc(at)})
            )
        })
        .concat();
    for n in 1..=12 {
        let path = home.join(format!(".claude/projects/{trees}-b{n}/s.jsonl"));
        put(&path, &text);
        let file = std::fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(NOW))
            .unwrap();
    }
    let ask = |until: u64| {
        let root = root.display().to_string();
        let (since, until) = (utc(NOW - HOUR_S), utc(until));
        let args = ["--root", &root, "--since", &since, "--until", &until].map(str::to_owned);
        cli(&args, NOW + 900, &home)
    };
    // the first of them ended at NOW, so the hour before it is not whole
    let got = ask(NOW);
    assert!(got.code == 1 && got.stderr.contains("kept whole from"));
    let ended = home.join(format!(".claude/projects/{trees}-light1/s.jsonl"));
    put(&ended, &text);
    let file = std::fs::File::options().write(true).open(&ended).unwrap();
    let at = std::time::Duration::from_secs(NOW - HOUR_S);
    file.set_modified(std::time::UNIX_EPOCH + at).unwrap();
    let got = ask(NOW);
    assert!(got.code == 0 && got.stdout.ends_with("NUMBER 12.00 WORK 0.0\n"));
}

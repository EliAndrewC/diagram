// The trailer is the session's model, from `KARO_SESSION_MODEL`, else the session transcript's last assistant turn, else the plain
// `Claude`, never a constant model.

use std::collections::BTreeMap;
use std::path::Path;

use super::{model, of};

// The trailer `of` writes under the environment `vars`.
fn under(vars: &[(&str, &str)]) -> String {
    let map: BTreeMap<String, String> = vars
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    of(&model(&|k| map.get(k).cloned().unwrap_or_default()))
}

fn trailer(name: &str) -> String {
    format!("Co-Authored-By: {name} <noreply@anthropic.com>")
}

// A transcript of session `id` under the config directory `config`, its lines `lines`.
fn transcript(config: &Path, id: &str, lines: &[serde_json::Value]) {
    let dir = config.join("projects").join("-karo");
    std::fs::create_dir_all(&dir).unwrap();
    let text: String = lines.iter().fold(String::new(), |mut text, l| {
        text.push_str(&l.to_string());
        text.push('\n');
        text
    });
    std::fs::write(dir.join(format!("{id}.jsonl")), text).unwrap();
}

#[test]
fn a_model_the_session_names_is_written_by_its_name() {
    assert_eq!(
        under(&[("KARO_SESSION_MODEL", "claude-opus-5-5")]),
        trailer("Claude Opus 5.5")
    );
    assert_eq!(
        under(&[("KARO_SESSION_MODEL", "claude-opus-5-5[1m]")]),
        trailer("Claude Opus 5.5")
    );
    assert_eq!(
        under(&[("KARO_SESSION_MODEL", "claude-sonnet-4-5-20250929")]),
        trailer("Claude Sonnet 4.5")
    );
    assert_eq!(
        under(&[("KARO_SESSION_MODEL", "claude-3-5-haiku-20241022")]),
        trailer("Claude Haiku 3.5")
    );
    assert_eq!(
        under(&[("KARO_SESSION_MODEL", "Claude Fable 5.2")]),
        trailer("Claude Fable 5.2")
    );
    assert_eq!(
        under(&[("KARO_SESSION_MODEL", "opus")]),
        trailer("Claude Opus")
    );
    // nothing read: the plain name, never a model the session may not run
    assert_eq!(under(&[]), trailer("Claude"));
    assert_eq!(under(&[("KARO_SESSION_MODEL", " ")]), trailer("Claude"));
    assert_eq!(
        under(&[("KARO_SESSION_MODEL", " claude-opus-5-5 ")]),
        trailer("Claude Opus 5.5")
    );
}

#[test]
fn the_session_transcript_s_last_assistant_turn_names_the_model() {
    let dir = karo_os::tempdir::TempDir::new("trailer-transcript");
    let config = dir.path().join("config");
    let id = "c6fd72d1-0000";
    transcript(
        &config,
        id,
        &[
            serde_json::json!({"type": "assistant", "message": {"model": "claude-fable-5-2"}}),
            serde_json::json!({"type": "assistant", "message": {"model": "claude-opus-5-5"}}),
            serde_json::json!({"type": "assistant", "message": {"model": "<synthetic>"}}),
            serde_json::json!({"type": "user", "message": {"model": "claude-sonnet-5-5"}}),
        ],
    );
    std::fs::write(config.join("projects").join("stray"), "").unwrap();
    let c = config.to_string_lossy().into_owned();
    let env = [
        ("CLAUDE_CONFIG_DIR", c.as_str()),
        ("CLAUDE_CODE_SESSION_ID", id),
    ];
    assert_eq!(under(&env), trailer("Claude Opus 5.5"));
    // the session's own name wins over its transcript
    let named = [env[0], env[1], ("KARO_SESSION_MODEL", "claude-sonnet-5-5")];
    assert_eq!(under(&named), trailer("Claude Sonnet 5.5"));
    // HOME's .claude where no config directory is set
    let home = dir.path().to_string_lossy().into_owned();
    std::fs::rename(&config, dir.path().join(".claude")).unwrap();
    assert_eq!(
        under(&[("HOME", home.as_str()), ("CLAUDE_CODE_SESSION_ID", id)]),
        trailer("Claude Opus 5.5")
    );
    // another session's id, or none: no transcript read
    assert_eq!(
        under(&[("HOME", home.as_str()), ("CLAUDE_CODE_SESSION_ID", "other")]),
        trailer("Claude")
    );
    assert_eq!(under(&[("HOME", home.as_str())]), trailer("Claude"));
}

// Catches a read that stops at the shorter of the two tails, or one that takes an earlier turn from the longer.
#[test]
fn a_turn_before_the_shorter_tail_is_found_by_the_longer() {
    let dir = karo_os::tempdir::TempDir::new("trailer-tails");
    let turn = |model: &str| serde_json::json!({"type": "assistant", "message": {"model": model}});
    let long = serde_json::json!({"type": "user", "text": "x".repeat(100 << 10)});
    let c = dir.path().to_string_lossy().into_owned();
    let env = [
        ("CLAUDE_CONFIG_DIR", c.as_str()),
        ("CLAUDE_CODE_SESSION_ID", "long"),
    ];
    let mut lines = vec![turn("claude-sonnet-5-5"), turn("claude-opus-5-5"), long];
    transcript(dir.path(), "long", &lines);
    assert_eq!(under(&env), trailer("Claude Opus 5.5"));
    lines.push(turn("claude-fable-5-2"));
    transcript(dir.path(), "long", &lines);
    assert_eq!(under(&env), trailer("Claude Fable 5.2"));
}

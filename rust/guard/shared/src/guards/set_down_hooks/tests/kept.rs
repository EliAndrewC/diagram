//! 477 T373: THE READING KEPT BY THE TRANSCRIPT'S GROWTH is read back by a new process as it was folded, by both of its askers.

use std::path::Path;

use super::super::{running, still_running};
use super::{append, notice, world, FINISHED, WAITING};
use crate::transcript::grown::forget;

/// The reading kept (477 T373) is read back by a new process as it was folded - each id's word, launched, interim or ended, with its
/// time or none - by both of its askers; a kept file holding a word it never writes is folded afresh; a transcript with no session
/// directory keeps its reading in the process alone.
#[test]
fn a_kept_reading_is_read_back_as_it_was_folded() {
    let (dir, _c, tr) = world("kept", "no");
    std::fs::create_dir_all(tr.with_extension("")).unwrap();
    let lines = [
        r#"{"timestamp":"2026-12-10T10:00:00Z","toolUseResult":{"agentId":"a1"}}"#.to_owned(),
        r#"{"toolUseResult":{"agentId":"a2"}}"#.to_owned(),
        notice("a2", WAITING),
        r#"{"timestamp":"2026-12-10T10:00:01Z","toolUseResult":{"agentId":"a3"}}"#.to_owned(),
        notice("a3", FINISHED),
    ];
    for line in &lines {
        append(&tr, line);
    }
    let asked = |tr: &Path| {
        let each = ["a1", "a2", "a3"].map(|id| still_running(tr, id).unwrap());
        (each, running(tr).unwrap())
    };
    let first = asked(&tr);
    let live = std::collections::HashSet::from(["a1".to_owned()]);
    assert_eq!(first, ([true, false, false], live));
    let kept = tr.with_extension("").join("l7r-kept-last-words");
    let text = std::fs::read_to_string(&kept).unwrap();
    for word in [
        "\na1 L 2026-12-10T10:00:00Z\n",
        "\na2 I -\n",
        "\na3 - 2026-12-10T10:00:01Z\n",
    ] {
        assert!(text.contains(word), "{word:?} in {text}");
    }
    forget();
    assert_eq!(asked(&tr), first);
    // the other asker reads the kept file itself
    forget();
    assert_eq!(running(&tr).unwrap(), first.1);
    std::fs::write(&kept, text.replace("a2 I -", "a2 X -")).unwrap();
    forget();
    assert_eq!(asked(&tr), first);
    assert_eq!(std::fs::read_to_string(&kept).unwrap(), text);
    // no session directory: the process's memory alone, asked twice
    let bare = dir.join("bare.jsonl");
    std::fs::write(&bare, lines.join("\n") + "\n").unwrap();
    assert_eq!(asked(&bare), first);
    assert_eq!(asked(&bare), first);
    assert!(!bare.with_extension("").exists());
}

// The coordinating session's transcripts, as the count of its turns (`make session-turns`, the lane's watch crate) keeps them in the lane's
// directory. The guards read the GM's own messages there, and know nothing of that crate.

use std::path::{Path, PathBuf};

use serde_json::Value;

// The count's file, in the lane's directory.
pub const FILE: &str = "turns.json";

// The transcripts, one the harness has deleted among them; none where nothing is counted yet.
#[must_use]
pub fn transcripts(common: &Path) -> Vec<PathBuf> {
    let at = karo_text::names::lane_dir(common).join(FILE);
    let text = std::fs::read_to_string(at).unwrap_or_default();
    let kept: Value = serde_json::from_str(&text).unwrap_or_default();
    let files = kept["files"].as_object().into_iter().flatten();
    files.map(|(at, _)| PathBuf::from(at)).collect()
}

#[cfg(test)]
mod tests {
    use super::{transcripts, FILE};

    // Would catch the guards looking for the GM's words in no transcript, or failing where nothing is counted yet.
    #[test]
    fn the_transcripts_are_those_of_the_count() {
        let d = karo_os::tempdir::TempDir::new("facts-turns");
        assert!(transcripts(&d).is_empty());
        let lane = karo_text::names::lane_dir(&d);
        std::fs::create_dir_all(&lane).unwrap();
        std::fs::write(lane.join(FILE), r#"{"files": {"/a.jsonl": 3}}"#).unwrap();
        assert_eq!(transcripts(&d), [std::path::PathBuf::from("/a.jsonl")]);
    }
}

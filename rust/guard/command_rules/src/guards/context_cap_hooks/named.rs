// The handoff a brief names: past the cap the exit also takes any `.md` file of the handoffs directory that the
// builder's own brief names there. A build half is told to end at `<task>-build.md` and other briefs name
// `done-pending-<task>.md`, files its successor's brief tells it to read; an exit that took only names ending
// `<agent_id>.md` would refuse to let them be written.
//
// The brief is read, not the task's id, because it is the one text that says which file this builder was told to write:
// a bundle's file names every task of it, and an id could be matched only by guessing at the forms of names. A path the
// brief gives in another directory counts by its file name alone, in this repository's handoffs directory.
//
// A conversion's source notes ([`SOURCES`]) stand in that directory and are named by its fix round's brief to be read: a handoff written
// there would take their place.

use std::path::{Path, PathBuf};

// The end of the name of a conversion's source notes, which are no handoff.
const SOURCES: &str = "-sources.md";

// The handoff files `brief` names, as paths in `dir`, in the brief's order, each once: every word holding
// `/karo-handoffs/` whose file name ends `.md`, less the punctuation around it, but the
// source notes.
// PROCESS: BUILDER_CONTEXT_CAP.handoff_exit
pub(super) fn named(brief: &str, dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for word in brief.split_whitespace() {
        let w = word
            .trim_matches(|c: char| "`\"'()<>[]{},;:".contains(c))
            .trim_end_matches(['.', ',', ';', ':', ')', '`']);
        let Some((_, name)) = w.rsplit_once("/karo-handoffs/") else {
            continue;
        };
        // A placeholder (`<task>-<agent_id>.md`, `$T.md`) is no plain name and so no file, and a `.md` alone has no
        // extension.
        let plain = name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
        let handoff = plain && !name.ends_with(SOURCES);
        if handoff && Path::new(name).extension().is_some_and(|e| e == "md") {
            let p = dir.join(name);
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::named;

    #[test]
    fn a_briefs_handoff_names_are_read_in_order_once() {
        // Asserts BUILDER_CONTEXT_CAP.handoff_exit.
        let brief = "END at a handoff, `/c/.git/karo-handoffs/T1-T2-build.md`, by 200k.\n\
            stop at /c/.git/karo-handoffs/done-pending-T1.md. Read (/x/karo-handoffs/T1-T2-build.md) first;\n\
            not /c/.git/karo-handoffs/sub/x.md, /c/.git/karo-handoffs/.md, /c/.git/karo-handoffs/x.txt or /c/notes.md";
        let d = Path::new("/h");
        assert_eq!(
            named(brief, d),
            [
                PathBuf::from("/h/T1-T2-build.md"),
                PathBuf::from("/h/done-pending-T1.md")
            ]
        );
        assert!(named("", d).is_empty());
    }

    // Would catch a file the brief gives its builder to read taken for the handoff to write: the builder stopped at the cap is told to write
    // over it, and what it held is lost, or the handoff at the next brief.
    #[test]
    fn a_file_named_to_be_read_is_no_handoff() {
        // Asserts BUILDER_CONTEXT_CAP.handoff_exit.
        let brief = "RULE: read /c/.git/karo-task-rules/standalone-S1907.md before any edit.\n\
            SHAPE: a fix round of a conversion: read its source notes, /c/.git/karo-handoffs/522-T5-sources.md, before any source;\n\
            stop with a handoff at /c/.git/karo-handoffs/522-T5-build.md";
        assert_eq!(
            named(brief, Path::new("/h")),
            [PathBuf::from("/h/522-T5-build.md")]
        );
    }

    // A brief's prose may give the form of a handoff's name; read as a file, it would have the refusal name a
    // placeholder.
    #[test]
    fn a_placeholder_name_is_no_file() {
        // Asserts BUILDER_CONTEXT_CAP.handoff_exit.
        let brief = "the one exit is a Write of `<git common dir>/karo-handoffs/<task>-<agent_id>.md`, or $D/karo-handoffs/$T.md;\n\
            stop with a handoff at /c/.git/karo-handoffs/done-pending-T417.md";
        assert_eq!(
            named(brief, Path::new("/h")),
            [PathBuf::from("/h/done-pending-T417.md")]
        );
    }
}

// AN IDENT'S GENERATED `refs.json` AT THE VERIFIED END (497 T24): no line of `docs/process/<IDENT>/refs.json` is anyone's own words, so
// the list is held where the tree holds what the pick merges with no conflict, or what its generator writes, though that is HEAD's own
// text and not the commit's. A list the pick lost is neither, and is refused as before. WHY: 494 T84's closing half (ffdaeede74,
// 2026-12-19) took the `specs/` entries out of 17 lists as its base had already (495 T45); the pick merged GUARD_MESSAGE_TERSE's to
// HEAD's own text, whose other lines had moved on, and the end refused it as the commit's change lost.

use std::path::Path;

use super::super::unfinished::{git, git_dir};
use super::{refs_ident, text_at};

// Whether `path`, a file of the commit `sha` laid onto `before` and standing in the tree as `held`, is a generated `refs.json` the
// pick did not lose: the clean merge of `before` and `sha` over the commit's parent first, the generator's scan of the tree after.
pub(super) fn kept(
    root: &Path,
    before: &str,
    sha: &str,
    path: &str,
    held: &str,
) -> Result<bool, String> {
    let Some(name) = refs_ident(path) else {
        return Ok(false);
    };
    let scratch = git_dir(root)?.join("l7r-carry-refs");
    std::fs::create_dir_all(&scratch).map_err(super::super::io)?;
    let mut files = Vec::new();
    for (side, rev) in [
        ("ours", before),
        ("base", &format!("{sha}^")),
        ("theirs", sha),
    ] {
        let file = scratch.join(side);
        std::fs::write(&file, text_at(root, rev, path)?).map_err(super::super::io)?;
        files.push(file.to_string_lossy().into_owned());
    }
    // the pick's own diff: `merge-file`'s default stops on lists the pick merges; git's exit is the count of conflicts
    let mut ask = vec!["merge-file", "-p", "--diff-algorithm", "histogram"];
    ask.extend(files.iter().map(String::as_str));
    let (conflicts, merged) = git(root, &ask)?;
    let _ = std::fs::remove_dir_all(&scratch);
    Ok((conflicts == 0 && merged == held)
        || l7r_gate_checks::checks::process_idents::refs_stand(root, name))
}

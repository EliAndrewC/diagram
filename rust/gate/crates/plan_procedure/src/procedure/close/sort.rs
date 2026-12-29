// `make procedure-sort IDENT=<ident> VERDICT=<file> NEW=<file>` sorts the findings of a run that no other follows: those on new
// ground written to NEW as a verdict of their own, which `verdict-apply` applies, the rest printed for the round arbiter. The close-out
// workflow's sort step runs it. It classes by [`new_ground`], as `make procedure-close` does, so a finding fixed as new ground here is
// never refused there as text an earlier run saw.
// PROCESS: `CLOSE_OUT_RUN_BY_SCRIPT.order_is_code`

use std::path::Path;

use super::{bundles, earlier, findings, first_seen, new_ground, Runs};

// Each BROKEN block of a process-format reply, verbatim, in the order [`findings`] returns them. A block ends at the next rule's line.
fn blocks(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        let at = line.trim();
        if at.ends_with(": BROKEN") {
            out.push(String::new());
            inside = true;
        } else if at.ends_with(": HOLDS") || at.starts_with("old rule: ") {
            inside = false;
        }
        if let Some(block) = out.last_mut().filter(|_| inside) {
            block.push_str(line);
            block.push('\n');
        }
    }
    out
}

// `karo-gate plan procedure-sort <ident> <verdict> <new>`: (code, what to print).
pub(crate) fn run(root: &Path, words: &[String]) -> (i32, String) {
    let [ident, verdict, new] = words else {
        return (2, "usage: karo-gate plan procedure-sort <ident> <verdict file> <file to write> (make procedure-sort IDENT= VERDICT= NEW=)\n".to_owned());
    };
    let home = std::env::var("HOME").unwrap_or_default();
    let projects = Path::new(&home).join(".claude/projects");
    match sorted(root, &projects, ident, verdict, new) {
        Ok(said) => (0, said),
        Err(why) => (1, format!("procedure-sort: refused - {why}\n")),
    }
}

// The sort of the verdict file `verdict` on `ident`, its new ground written to `new`: what to print, or why it cannot be sorted.
pub(super) fn sorted(
    root: &Path,
    projects: &Path,
    ident: &str,
    verdict: &str,
    new: &str,
) -> Result<String, String> {
    let text = std::fs::read_to_string(verdict).map_err(|e| format!("{verdict}: {e}"))?;
    let counted = format!("process-format: {ident} - ");
    if !text.lines().any(|l| l.trim().starts_with(&counted)) {
        return Err(format!("{verdict} is no process-format verdict on {ident}"));
    }
    let found = findings(&text);
    if found.is_empty() {
        return Err(format!("{verdict} rules no rule BROKEN"));
    }
    let common = &karo_check_rounds::checks::common_dir(root);
    let Runs { named, all } = Runs::read(common, projects, ident, &text);
    // with no run named, no run is earlier and every finding would pass as new ground
    let Some(run) = named.filter(|n| all.contains(n)) else {
        return Err(format!(
            "{verdict} names no process-format bundle of {ident} on its BUNDLE: line"
        ));
    };
    let seen = bundles(common, ident, &earlier(&all, Some(&run)));
    let judged = bundles(common, ident, &[&run]);
    let (mut fresh, mut old) = (Vec::new(), Vec::new());
    for (finding, block) in found.iter().zip(blocks(&text)) {
        if new_ground(&seen, &judged, finding) {
            fresh.push(block);
            continue;
        }
        let rule = block.lines().next().unwrap_or_default().trim();
        let rule = rule.trim_end_matches(": BROKEN");
        let (at, words) = (
            finding.0.unwrap_or("(no AT)"),
            finding.1.unwrap_or("(no WORDS)"),
        );
        let from = first_seen(&seen, &judged, finding).map_or_else(
            || "cannot be classed".to_owned(),
            |r| format!("first seen in run {r}"),
        );
        old.push(format!("{rule} at {at}: \"{words}\" ({from})\n"));
    }
    let bundle = common
        .join(super::RUNS)
        .join(&run)
        .join(format!("{ident}.md"));
    let kept = format!(
        "BUNDLE: {}\n{counted}{} finding(s)\n\n{}",
        bundle.display(),
        fresh.len(),
        fresh.join("\n")
    );
    std::fs::write(new, kept).map_err(|e| format!("{new}: {e}"))?;
    Ok(format!(
        "procedure-sort: {ident} - {} new ground, written to {new}; {} old, for the round arbiter\n{}",
        fresh.len(),
        old.len(),
        old.concat()
    ))
}

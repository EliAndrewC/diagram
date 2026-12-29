// What the hand-in's tree changed, as the asks that judge the work by its paths read it.

// The paths of `tree` changed against `base`: tracked (index and work tree) and untracked, the order git gives them, a name that
// is not ASCII as it stands and not quoted.
pub fn against(tree: &std::path::Path, base: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let asked = ["-c", "core.quotePath=false", "diff", "--name-only", base];
    if let Ok((0, text)) = super::super::unfinished::git(tree, &asked) {
        out.extend(text.lines().filter(|l| !l.is_empty()).map(str::to_owned));
    }
    for new in karo_base::untracked::under(tree, &[]) {
        if !out.contains(&new) {
            out.push(new);
        }
    }
    out
}

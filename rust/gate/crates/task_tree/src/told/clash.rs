// Two sides of one file in conflict, as git marks them in it.

// `path`'s text where the change's side `theirs` conflicts with the tree's `ours`, as git marks it with the change's name after it: the
// lines both sides open and end with stand outside the marks.
pub(super) fn marked(
    path: &str,
    base: Option<&String>,
    [ours, theirs]: [&str; 2],
    change: &str,
) -> String {
    let (ours, theirs) = (parted(ours), parted(theirs));
    let (open, end) = unlike(path, base, [&ours, &theirs]);
    let own = |side: &[&str]| side[open..side.len() - end].concat();
    format!(
        "{}<<<<<<< HEAD\n{}=======\n{}>>>>>>> {change}\n{}",
        ours[..open].concat(),
        own(&ours),
        own(&theirs),
        ours[ours.len() - end..].concat()
    )
}

// The lines of `text`, each with its end.
pub(super) fn parted(text: &str) -> Vec<&str> {
    text.split_inclusive('\n').collect()
}

// How many lines `a` and `b` open with alike, and how many of the rest they end with alike.
fn alike(a: &[&str], b: &[&str]) -> (usize, usize) {
    let open = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let rest = a[open..].iter().rev().zip(b[open..].iter().rev());
    (open, rest.take_while(|(x, y)| x == y).count())
}

// How many lines two sides of `path` in conflict open and end with alike. Refuses sides git would merge by their lines, or part into
// more conflicts than one, which is not described: each side's change of `base` must reach the other's, and between what they open
// and end with alike they may share no line.
pub(super) fn unlike(
    path: &str,
    base: Option<&String>,
    [ours, theirs]: [&[&str]; 2],
) -> (usize, usize) {
    let base = base.map_or_else(Vec::new, |b| parted(b));
    let changed = |side: &[&str]| {
        let (open, end) = alike(&base, side);
        (open, base.len() - end)
    };
    let ((a, a_end), (b, b_end)) = (changed(ours), changed(theirs));
    let (open, end) = alike(ours, theirs);
    let theirs = &theirs[open..theirs.len() - end];
    let ours = &ours[open..ours.len() - end];
    let shared = ours.iter().any(|l| theirs.contains(l));
    let one = a <= b_end && b <= a_end && !shared;
    assert!(one, "{path}: sides merged by their lines, not described");
    (open, end)
}

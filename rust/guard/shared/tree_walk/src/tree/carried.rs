// What a pipe carries (477 T549, split out of `tree.rs` at the 1,000-line bar): `fed_by`, each command the walk splits with
// every command whose output its pipe carries to it - a group's whole output among them, which `fed` pairs with nothing.
// GUARD_EDIT_OK: 477 T549 plan review - a merge in a subshell or brace group piped into a cutter must refuse

use super::split::{segments, Piece};
use super::{carry_heredocs, sanitize};

// Each of [`super::commands`] with every command whose output its pipe carries to it, by index into the list (477 T549): the one
// before for a straight pipe, and a group's every command for a subshell's `( ... )` or a brace group's `{ ...; }`, nested groups
// with them; a `$(...)`'s commands feed no pipe outside it. A group's own redirect to a file (`(...) > f | x`), a segment of its
// own after its close, is fed by the group, and the pipe carries it on (the walk drops a `2>&1`).
#[must_use]
pub fn fed_by(cmd: &str) -> Vec<(String, Vec<usize>)> {
    let mut programs = Vec::new();
    let carried = carry_heredocs(cmd, &mut programs);
    let (text, _) = sanitize(&carried, programs);
    let mut out: Vec<(String, Vec<usize>)> = Vec::new();
    // where each open group's commands start; the last finished unit's commands, kept across a `$(...)`; a group just closed
    let (mut opens, mut last, mut kept, mut closed) = (Vec::new(), Vec::new(), Vec::new(), false);
    for p in segments(&text, &mut Vec::new()) {
        let shut = matches!(p, Piece::Pop | Piece::Group(false));
        match p {
            Piece::Seg(s, piped) => {
                let carried_on = piped || (closed && redirects_only(&s));
                let from = if carried_on {
                    std::mem::take(&mut last)
                } else {
                    Vec::new()
                };
                last = vec![out.len()];
                out.push((s, from));
            }
            Piece::Push | Piece::Group(true) => opens.push(out.len()),
            Piece::Pop | Piece::Group(false) => {
                last = opens
                    .pop()
                    .map_or_else(Vec::new, |at| (at..out.len()).collect());
            }
            Piece::SubPush => kept.push(std::mem::take(&mut last)),
            Piece::SubPop => last = kept.pop().unwrap_or_default(),
            Piece::Sep(_) => {}
        }
        closed = shut;
    }
    out
}

// Whether a segment is redirects alone (`> f`, `&>f`, `<f`): a group's, written after its close (`fed_by`).
fn redirects_only(seg: &str) -> bool {
    seg.trim_start_matches(|c: char| c.is_ascii_digit() || c == '&')
        .starts_with(['>', '<'])
}

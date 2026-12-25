// A failing test that the record places on several changes (`lane_base`'s `attribute/contested.rs`), charged to one. The test's crate is
// run fresh at each of those changes in the chain's order, the last left out: the first it is red at made the red, and where it is red
// at none, the last did. The snapshot is red and `develop` is not (`red.rs` asks that first), so one of them made it, unless another
// change of the chain did: the next of these after that one, or the last where none follows, is then named here, and spared before the
// charge, the prefix just before it being red too (`red/bisect/ahead.rs`). A run costs one crate's tests, where the bisection of
// the whole chain runs every check of each prefix.

use std::path::PathBuf;

use serde_json::json;

use super::{probe, Placed, Snap, Tier};
use crate::attribute::{another_of, Contested};
use crate::tier::line;

// `placed` with each of `tests`' units left on the change it turns red at alone. A change left with no unit is not ejected.
pub(super) fn settled(
    t: &Tier,
    snap: &Snap,
    tests: &[Contested],
    mut placed: Placed,
) -> Result<Placed, String> {
    for test in tests {
        let at = turns_red(t, snap, test)?;
        for (i, units) in &mut placed {
            if *i != at {
                units.retain(|u| !test.units.contains(u));
            }
        }
    }
    Ok(placed)
}

// The change of `test`'s, by its index in the chain, that its crate turns red at; each run said on a `contested` line.
fn turns_red(t: &Tier, snap: &Snap, test: &Contested) -> Result<usize, String> {
    let read = |p: &PathBuf| std::fs::read_to_string(p).unwrap_or_default();
    let whole = read(&snap.attempt.to_path_buf());
    let mut last = 0;
    for (n, &i) in test.changes.iter().enumerate() {
        last = i;
        if n + 1 == test.changes.len() {
            break;
        }
        let change = &snap.chain[i];
        let attempt = snap
            .attempt
            .with_file_name(format!("{}-c{}.log", snap.id, i + 1));
        let from = read(&attempt).len();
        let tree = (t.tree)(change)?;
        let (code, said) = crate::snapshot::timed(t, &tree, &probe(&test.dir), &attempt);
        // red in another test of the crate alone is a later change's to cure, and not this red
        let output = read(&attempt).split_off(from);
        let red = code != 0 && !another_of(&whole, &output, &test.crate_unit);
        line(
            t.common,
            "contested",
            &json!({"id": snap.id, "snapshot": snap.s, "change": change, "k": i + 1, "crate": test.dir, "units": test.units,
                    "code": code, "red": red, "minutes": said["minutes"], "attempt": attempt.to_string_lossy()}),
        )?;
        if red {
            break;
        }
    }
    Ok(last)
}

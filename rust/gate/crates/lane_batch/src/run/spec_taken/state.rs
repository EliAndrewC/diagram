// WHAT A TAKING TAKES (feature 491 T05; plan D1, the decider's half of [`super`]): the parts the rows name, and which of them the
// candidate takes from `staging`, as pure functions over what the reader read.

// A part the rows name: whether the candidate holds it, whether `staging` does, and whether both hold it alike.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Part {
    pub name: String,
    pub here: bool,
    pub there: bool,
    pub alike: bool,
}

// THE DESCRIPTION: the batch's ref and the tree's HEAD, `staging`'s tip ("" where there is none), whether it holds the frozen tip.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct Desc {
    pub at: String,
    pub head: String,
    pub staging: String,
    pub holds: bool,
    pub parts: Vec<Part>,
}

// What is taken from `staging`: every path in the rows' order, those checked out and those removed.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Taking {
    pub staging: String,
    pub paths: Vec<String>,
    pub out: Vec<String>,
    pub gone: Vec<String>,
}

// The parts `rows` name, each once, in their order; none where a row names no spec file.
pub(super) fn parts(rows: &[String]) -> Option<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for r in rows {
        let n = super::named(r);
        if n.is_empty() {
            return None;
        }
        let fresh: Vec<String> = n.into_iter().filter(|p| !out.contains(p)).collect();
        out.extend(fresh);
    }
    Some(out)
}

// The taking over `d`, or none (one of no path: nothing differs, the tree reset all the same): the candidate alone, never a bisection's prefix (its tree stands at a cut of the chain, not at the
// batch's ref), from a `staging` holding the frozen tip - the parts the candidate holds and `staging` dropped or rewrote, never one
// `staging` added (465 T16, f89).
pub(super) fn taking(d: &Desc) -> Option<Taking> {
    let own = !d.at.is_empty() && d.at == d.head && d.holds;
    let wanted = |p: &&Part| p.here && !p.alike;
    let of = |keep: &dyn Fn(&Part) -> bool| -> Vec<String> {
        let parts = d.parts.iter().filter(wanted).filter(|p| keep(p));
        parts.map(|p| p.name.clone()).collect()
    };
    own.then(|| Taking {
        staging: d.staging.clone(),
        paths: of(&|_| true),
        out: of(&|p| p.there),
        gone: of(&|p| !p.there),
    })
}

#[cfg(test)]
mod tests;

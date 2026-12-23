// What a taking takes: the parts the rows name, and which of them the candidate takes from `staging`, as pure functions over what
// [`super`]'s reader read.

// A part the rows name: whether the candidate holds it, whether `staging` does, and whether both hold it alike.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    pub name: String,
    pub here: bool,
    pub there: bool,
    pub alike: bool,
}

// What the reader read: the commits at the batch's ref (`at`) and at the tree's HEAD, `staging`'s tip (empty where there is none),
// and whether that tip holds the frozen one.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Desc {
    pub at: String,
    pub head: String,
    pub staging: String,
    pub holds: bool,
    pub parts: Vec<Part>,
}

// What is taken from `staging`: every path in the rows' order, those checked out and those removed.
#[derive(Debug, PartialEq, Eq)]
pub struct Taking {
    pub staging: String,
    pub paths: Vec<String>,
    pub out: Vec<String>,
    pub gone: Vec<String>,
}

// The parts `rows` name, each once, in their order; none where a row names no spec file.
pub fn parts(rows: &[String]) -> Option<Vec<String>> {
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

// The taking over `d`; none where the tree does not stand at the batch's ref, as a bisection's prefix does not, or `staging` does
// not hold the frozen tip. It takes the parts that the candidate holds and `staging` dropped or rewrote, never one that `staging`
// added. A taking of no path means that nothing differs; the actor resets the tree all the same.
pub fn taking(d: &Desc) -> Option<Taking> {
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

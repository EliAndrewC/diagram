// PROCESS: `POOL_TREES_KEPT_BUSY.decision_clears`
// What `make builder-next` says of the holds past their end that the ranking took out of the pool's hold file since it last ran
// (`karo_lane::pool_hold::ended`): a line for each end, its tasks by name. Each is said once.

use std::path::Path;

pub(crate) fn lines(common: &Path) -> String {
    let mut by: Vec<(String, Vec<String>)> = Vec::new();
    for (name, end) in karo_lane::pool_hold::ended::take(common) {
        match by.iter_mut().find(|(e, _)| *e == end) {
            Some((_, names)) => names.push(name),
            None => by.push((end, vec![name])),
        }
    }
    by.iter()
        .map(|(end, names)| {
            format!(
                "builder-next: {} hold(s) lifted, past their end ({end}): {}\n",
                names.len(),
                names.join(", ")
            )
        })
        .collect()
}

#[cfg(test)]
mod tests;

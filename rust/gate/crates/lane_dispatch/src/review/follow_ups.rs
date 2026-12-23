// A CLOSED FEATURE'S FOLLOW-UPS: a carried finding whose change's feature is closed and has a follow-ups feature is filed into that
// feature, because `make task-add` refuses a filing into a closed feature (`task_add/closed.rs`), which would leave the finding with no
// task. The map is fixed here and not read from the specs: which feature takes a closed one's findings is the GM's to approve, and
// every feature not named, [`super::HOME`] included, is filed under itself.

// Each closed feature and the follow-ups feature its findings are filed into.
pub const FOLLOW_UPS: [(&str, &str); 2] = [("468", "477"), ("470", "477")];

// The feature a finding on a change of `feature` is filed into: its follow-ups feature where [`FOLLOW_UPS`] names one, else
// `feature` itself.
pub fn filed_into(feature: &str) -> &str {
    FOLLOW_UPS
        .iter()
        .find(|(closed, _)| *closed == feature)
        .map_or(feature, |(_, into)| into)
}

#[cfg(test)]
mod tests {
    use super::filed_into;

    #[test]
    fn findings_on_468_and_470_go_to_477_and_every_other_feature_keeps_its_own() {
        assert_eq!(filed_into("468"), "477");
        assert_eq!(filed_into("470"), "477");
        assert_eq!(filed_into(super::super::HOME), super::super::HOME);
        assert_eq!(filed_into("461"), "461");
        assert_eq!(filed_into(""), "");
    }
}

//! A CLOSED FEATURE'S FOLLOW-UPS (477 T02, its FR-006 and FR-007): a carried finding whose change's feature is closed and has a
//! follow-ups feature is filed into that feature. Features 468 and 470 closed on 2026-12-06 and their later findings go to 477; a
//! filing into a closed feature is kept but no walk of the scheduling policy offers it (`task_add`'s `closed`, 470 T153). The map
//! is fixed, not read from the specs: routing any other closed feature's findings was not asked for and waits on the GM's
//! approval (477's spec, Out of scope), so every other feature, 464 ([`super::HOME`]) included, is filed under itself as before.

/// Each closed feature and the follow-ups feature its findings are filed into.
pub const FOLLOW_UPS: [(&str, &str); 2] = [("468", "477"), ("470", "477")];

/// The feature a finding on a change of `feature` is filed into: its follow-ups feature where [`FOLLOW_UPS`] names one, else
/// `feature` itself.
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

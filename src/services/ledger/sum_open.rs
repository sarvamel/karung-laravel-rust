use super::prelude::*;

/// The sum of the open units in a set of claims.
pub(crate) fn sum_open(claims: &[Claim]) -> i64 {
    claims
        .iter()
        .fold(0i64, |total, claim| total.saturating_add(claim.open()))
}

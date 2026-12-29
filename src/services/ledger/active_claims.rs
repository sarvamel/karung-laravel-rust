use super::prelude::*;

/// Held claims that cover `at`.
pub(crate) async fn active_claims(item: &str, location: &str, at: Timestamp) -> laravel::Result<Vec<Claim>> {
    Claim::query()
        .filter(Claim::item.eq(item))
        .filter(Claim::location.eq(location))
        .filter(Claim::status.eq(ClaimStatus::Held))
        .filter(Claim::starts_at.le(at))
        .filter(Claim::ends_at.gt(at))
        .get()
        .await
}

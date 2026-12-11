use super::prelude::*;

/// Held claims that overlap `[start, end)`.
pub(crate) async fn overlapping_claims(
    item: &str,
    location: &str,
    start: Timestamp,
    end: Timestamp,
) -> laravel::Result<Vec<Claim>> {
    Claim::query()
        .filter(Claim::item.eq(item))
        .filter(Claim::location.eq(location))
        .filter(Claim::status.eq(ClaimStatus::Held))
        .filter(Claim::starts_at.lt(end))
        .filter(Claim::ends_at.gt(start))
        .get()
        .await
}

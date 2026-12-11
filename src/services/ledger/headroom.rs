use std::collections::BTreeMap;

use super::prelude::*;

/// The units a new claim may take on `[start, end)`.
///
/// The sweep treats intervals as half-open, so a claim that ends at `t` and one
/// that starts at `t` do not overlap. The peak concurrency, not the sum of the
/// claims, is what reduces the balance.
pub(crate) fn headroom(balance: i64, start: Timestamp, end: Timestamp, claims: &[Claim]) -> i64 {
    let mut events: BTreeMap<Timestamp, (i64, i64)> = BTreeMap::new();

    for claim in claims {
        let open = claim.open();

        if open <= 0 {
            continue;
        }

        let from = if claim.starts_at > start {
            claim.starts_at
        } else {
            start
        };
        let to = if claim.ends_at < end { claim.ends_at } else { end };

        if from >= to {
            continue;
        }

        let entry = events.entry(from).or_insert((0, 0));
        entry.0 = entry.0.saturating_add(open);

        let entry = events.entry(to).or_insert((0, 0));
        entry.1 = entry.1.saturating_add(open);
    }

    let mut active = 0i64;
    let mut peak = 0i64;

    for (_at, (add, remove)) in events {
        active = active.saturating_sub(remove).saturating_add(add);
        peak = peak.max(active);
    }

    (balance - peak).max(0)
}

use laravel::time::Timestamp;

/// Cut a timestamp to the whole second that the timestamp columns store.
///
/// The schema stores seconds, so a claim interval with a smaller unit would not
/// compare equal to the row it inserted. Truncating at the edge keeps a retry
/// with the same input idempotent.
pub(crate) fn normalize_timestamp(at: Timestamp) -> Timestamp {
    Timestamp::from_second(at.as_second()).expect("a timestamp truncated to seconds stays in range")
}

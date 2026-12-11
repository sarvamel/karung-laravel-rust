/// A `Result` whose error is [`LedgerError`].
pub type LedgerResult<T> = Result<T, LedgerError>;

/// Why a ledger operation did not succeed.
///
/// The kernel carries no HTTP status. A package that wraps the ledger maps
/// these variants to its own responses.
#[derive(Clone, Debug, thiserror::Error)]
#[non_exhaustive]
pub enum LedgerError {
    /// An item key was empty or longer than 191 bytes.
    #[error("An item key can't be empty or longer than 191 bytes.")]
    InvalidItem,

    /// A location key was empty or longer than 191 bytes.
    #[error("A location key can't be empty or longer than 191 bytes.")]
    InvalidLocation,

    /// A movement kind was empty or longer than 64 bytes.
    #[error("A movement kind can't be empty or longer than 64 bytes.")]
    InvalidKind,

    /// A claim owner was empty or longer than 255 bytes.
    #[error("A claim owner can't be empty or longer than 255 bytes.")]
    InvalidOwner,

    /// A reference was longer than 255 bytes.
    #[error("A reference can't be longer than 255 bytes.")]
    InvalidReference,

    /// An idempotency key was longer than 191 bytes.
    #[error("An idempotency key can't be longer than 191 bytes.")]
    InvalidKey,

    /// A quantity was invalid for the operation.
    ///
    /// An `apply` delta was zero, or a claim, transfer, or consume quantity was
    /// zero or negative.
    #[error("A quantity was zero or negative where the operation needs a positive number, or it was {0}.")]
    InvalidQuantity(i64),

    /// A time interval did not start before it ended.
    #[error("A time interval needs a start before its end.")]
    InvalidInterval,

    /// Two locations in a transfer were the same.
    #[error("A transfer needs two different locations, but both were `{0}`.")]
    SameLocation(String),

    /// A balance row disappeared between its lookup and its lock.
    #[error("The balance for `{0}` at `{1}` does not exist.")]
    BalanceNotFound(String, String),

    /// The balance cannot cover the operation.
    ///
    /// The fields are the item, the location, the number requested, and the
    /// number available.
    #[error("The balance for `{0}` at `{1}` is {3}, but {2} were requested.")]
    InsufficientBalance(String, String, i64, i64),

    /// No claim has this ID.
    #[error("Claim {0} does not exist.")]
    ClaimNotFound(i64),

    /// The claim was already consumed or released.
    #[error("Claim {0} is {1}, not held.")]
    ClaimClosed(i64, &'static str),

    /// A consume asked for more units than the claim still holds.
    ///
    /// The fields are the claim ID, the number requested, and the number open.
    #[error("Claim {0} has {2} open units, but {1} were requested.")]
    ClaimOverConsumed(i64, i64, i64),

    /// A release asked for more units than the claim can free.
    ///
    /// The fields are the claim ID, the requested released total, and the
    /// releasable total.
    #[error("Claim {0} can release at most {2} units, but {1} were requested.")]
    ClaimOverReleased(i64, i64, i64),

    /// A paired movement disappeared between its lookup and its use.
    #[error("Movement {0} does not exist.")]
    MovementNotFound(i64),

    /// An idempotency key already belongs to a different operation.
    #[error("The idempotency key `{0}` already belongs to a different operation.")]
    KeyConflict(String),

    /// A quantity would overflow an `i64`.
    #[error("A quantity would overflow.")]
    QuantityOverflow,

    /// A paging cursor was not a positive ID.
    #[error("A cursor must be a positive ID, but it was {0}.")]
    InvalidCursor(i64),

    /// The database rejected the operation.
    #[error("The ledger store failed: {0}")]
    Database(laravel::Error),
}

impl From<laravel::Error> for LedgerError {
    fn from(error: laravel::Error) -> Self {
        Self::Database(error)
    }
}

use uuid::Uuid;

/// How long a direct request waits for the named technician to answer
/// before it lapses (MVP-11). Long enough for someone who works all day
/// and checks messages at night; short enough that the client is not left
/// waiting on someone who is never going to answer.
pub const DIRECT_RESPONSE_HOURS: i64 = 48;

/// An active job nobody has moved in this long gets a reminder to its
/// technician...
pub const STALE_WARNING_DAYS: i64 = 5;
/// ...and in this long, it ends. Otherwise it stays "en curso" forever,
/// holds one of the client's open slots and can never be rated.
pub const STALE_EXPIRY_DAYS: i64 = 7;

/// Why the sweeper ended a job. Each has its own message for the client.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpiryReason {
    /// An auction nobody was chosen in within `OPEN_AUCTION_TTL_DAYS`.
    AuctionUnanswered,
    /// A direct request the technician never answered.
    DirectUnanswered,
    /// An active job that did not move in `STALE_EXPIRY_DAYS`.
    Stale,
}

impl ExpiryReason {
    /// Stored as the job's `cancellation_reason`, which the client reads.
    pub fn cancellation_reason(&self) -> &'static str {
        match self {
            ExpiryReason::AuctionUnanswered => "Venció sin que eligieras una oferta en 14 días",
            ExpiryReason::DirectUnanswered => "Venció: el técnico no respondió en 48 horas",
            ExpiryReason::Stale => "Venció: el trabajo no tuvo avances en 7 días",
        }
    }
}

/// What one pass of the sweeper did, so the caller can tell people.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ExpirySweep {
    pub expired: Vec<(Uuid, ExpiryReason)>,
    /// Active jobs whose technician was just reminded to update them.
    pub warned: Vec<Uuid>,
}

//! Typed contract events, defined with `#[contractevent]` rather than
//! published as untyped tuples, so they show up in the contract's
//! interface specification.
use soroban_sdk::{contractevent, Address};

/// Emitted exactly once per stream, on `create_stream`.
///
/// Consumers (e.g. the indexer) assume a single `create` event per stream and
/// nothing else from the Stream contract; the topic layout is pinned by
/// `test::create_stream_emits_exactly_one_event`.
///
/// Topics:
/// - `(0) "create"` (event name symbol)
/// - `(1) stream_id: u64`
///
/// Payload (`data_format = "vec"`):
/// - `(0) sender: Address`
/// - `(1) recipient: Address`
/// - `(2) token: Address`
/// - `(3) total_amount: i128`
/// - `(4) start_ledger: u32`
/// - `(5) end_ledger: u32`
/// - `(6) cliff_ledger: u32`
/// - `(7) cancellable: bool`
#[contractevent(data_format = "vec", topics = ["create", "stream_id"])]
pub struct Create {
    /// Used as the second topic to allow indexed lookup by stream id.
    pub stream_id: u64,
    pub sender: Address,
    pub recipient: Address,
    pub token: Address,
    pub total_amount: i128,
    pub start_ledger: u32,
    pub end_ledger: u32,
    pub cliff_ledger: u32,
    pub cancellable: bool,
}

/// Emitted when `withdraw` (or `withdraw_max` with a positive payout) succeeds.
///
/// Topics:
/// - `(0) "withdraw"` (event name symbol, derived from struct name)
/// - `(1) stream_id: u64`
///
/// Payload (`data_format = "vec"`):
/// - `(0) recipient: Address`
/// - `(1) amount: i128`
#[contractevent(data_format = "vec")]
pub struct Withdraw {
    #[topic]
    pub stream_id: u64,     // topic (1)
    pub recipient: Address, // payload (0)
    pub amount: i128,       // payload (1)
}

/// Emitted when `cancel_stream` succeeds.
///
/// Topics:
/// - `(0) "cancel"` (event name symbol, derived from struct name)
/// - `(1) stream_id: u64`
///
/// Payload (`data_format = "vec"`):
/// - `(0) sender: Address`
/// - `(1) streamed_now: i128`
/// - `(2) remainder: i128`
#[contractevent(data_format = "vec")]
pub struct Cancel {
    #[topic]
    pub stream_id: u64,     // topic (1)
    pub sender: Address,    // payload (0)
    pub streamed_now: i128, // payload (1)
    pub remainder: i128,    // payload (2)
}

/// Emitted when the admin pauses new stream creation.
///
/// Topics:
/// - `(0) "pause"` (event name symbol, derived from struct name)
///
/// Payload (`data_format = "vec"`):
/// - `(0) admin: Address`
#[contractevent(data_format = "vec")]
pub struct Pause {
    pub admin: Address, // payload (0)
}

/// Emitted when the admin resumes new stream creation.
///
/// Topics:
/// - `(0) "unpause"` (event name symbol, derived from struct name)
///
/// Payload (`data_format = "vec"`):
/// - `(0) admin: Address`
#[contractevent(data_format = "vec")]
pub struct Unpause {
    pub admin: Address, // payload (0)
}

/// Emitted when the admin role is handed to a new address.
///
/// This also fires when the admin is transferred to the current admin
/// (a no-op self-transfer), so tests can assert the event is emitted
/// even though the stored admin value does not change.
///
/// Topics:
/// - `(0) "admin_transfer"` (event name symbol, derived from struct name)
///
/// Payload (`data_format = "vec"`):
/// - `(0) previous_admin: Address`
/// - `(1) new_admin: Address`
#[contractevent(data_format = "vec")]
pub struct AdminTransfer {
    pub previous_admin: Address, // payload (0)
    pub new_admin: Address,      // payload (1)
}

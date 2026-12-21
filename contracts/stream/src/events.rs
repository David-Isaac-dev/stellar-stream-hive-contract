//! Typed contract events, defined with `#[contractevent]` rather than
//! published as untyped tuples, so they show up in the contract's
//! interface specification.
//!
//! # Event-to-Ledger & State Checkpoint Correlation
//!
//! ## Atomic transaction checkpoint
//! Every event published by this contract is emitted atomically with the
//! storage mutations of the same Soroban transaction within a single ledger
//! close (`env.ledger().sequence()`). Reading contract state at that same
//! checkpoint reflects the post-state produced alongside the emitted events:
//! - `create_stream`: `Create` is emitted with `Stream.created_at == ledger_seq`
//!   and initial `withdrawn == 0`, `cancelled_at_ledger == 0`.
//! - `withdraw` / `withdraw_max`: `Withdraw` is emitted after `Stream.withdrawn`
//!   is incremented and `Vault::release` has transferred tokens.
//! - `cancel`: `Cancel` is emitted after `Stream.status` is set to
//!   `StreamStatus::Cancelled` and `Stream.cancelled_at_ledger == ledger_seq`.
//!
//! Failed or rolled-back invocations commit neither state changes nor events.
//!
//! ## Associating events with a ledger sequence
//! Individual `ContractEvent` XDR payloads do not carry the enclosing ledger
//! sequence number in every event body. Indexers and tests correlate events
//! with their checkpoint as follows:
//! 1. **Indexers:** read the authoritative `ledger_seq` from the enclosing
//!    ledger close metadata / transaction envelope and pair events with state
//!    snapshots queried at that exact `ledger_seq`.
//! 2. **Unit/integration tests:** record `env.ledger().sequence()` around the
//!    invocation and read storage via `get_stream` (or `env.as_contract`)
//!    before advancing the simulated ledger sequence.
//! 3. **Canonical ordering & idempotency key:** order and deduplicate events
//!    by `(ledger_sequence, tx_index, operation_index, event_index)` rather
//!    than wall-clock time or topic spelling.
//!
//! ## Multi-emitter scoping
//! A single lifecycle call emits events from multiple contracts into the same
//! transaction event log (for example, `Token::transfer` -> `Vault::Release`
//! or `Vault::Refund` -> `Stream::Withdraw` or `Stream::Cancel`). Always
//! filter by the emitting contract address/ID **before** matching topic
//! symbols or decoding payloads, because topic spelling alone does not
//! attribute an event to the Stream contract.
//!
//! ## Replay & reorg caveats
//! - **Replays / backfills:** re-ingesting from an earlier checkpoint will
//!   re-deliver previously seen events. Apply updates idempotently using
//!   `(ledger_sequence, tx_index, operation_index, event_index)` and avoid
//!   joining historical events against *latest* mutable contract state (which
//!   may already reflect later withdrawals or cancellation).
//! - **Reorgs / unfinalized forks:** although Stellar's SCP consensus
//!   finalizes ledgers once closed, test harnesses, simulation runners, or
//!   non-finalized RPC caches can roll back or serve divergent checkpoints.
//!   Pin event reads and state reads to the exact same ledger checkpoint; if
//!   a checkpoint mismatch or fork is detected, discard unfinalized derived
//!   state and replay from the last finalized checkpoint.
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

#[cfg(test)]
pub(crate) mod test_helpers {
    extern crate std;

    use soroban_sdk::{contractevent, testutils::Events as _, xdr, Address, Env, Event as _};

    /// Test-only single-value probe used to convert a Soroban [`Address`]
    /// into its XDR [`xdr::ScAddress`] via the same `#[contractevent]` XDR
    /// pipeline used across the contract test suite.
    #[contractevent(data_format = "single-value")]
    struct AddrProbe {
        pub addr: Address,
    }

    /// Decoded fields of a Stream [`super::Create`] event scoped to the Stream
    /// contract ID.
    #[derive(Debug, Eq, PartialEq)]
    pub(crate) struct DecodedCreateEvent {
        pub stream_id: u64,
        pub sender: xdr::ScAddress,
        pub recipient: xdr::ScAddress,
        pub token: xdr::ScAddress,
        pub total_amount: i128,
        pub start_ledger: u32,
        pub end_ledger: u32,
        pub cliff_ledger: u32,
        pub cancellable: bool,
    }

    /// Returns all recorded events emitted strictly by `contract_id`.
    ///
    /// Multi-emitter transactions (Stream, Vault, Token) write into the same
    /// event log. Filter by contract ID here *before* inspecting topic symbols
    /// or decoding payloads so Stream and Vault events are never confused by
    /// topic spelling.
    pub(crate) fn events_for_contract(
        env: &Env,
        contract_id: &Address,
    ) -> std::vec::Vec<xdr::ContractEvent> {
        env.events()
            .all()
            .filter_by_contract(contract_id)
            .events()
            .to_vec()
    }

    /// Returns `true` if `event` was emitted by `expected_contract`.
    pub(crate) fn is_from_contract(
        env: &Env,
        expected_contract: &Address,
        event: &xdr::ContractEvent,
    ) -> bool {
        let probe = AddrProbe {
            addr: expected_contract.clone(),
        }
        .to_xdr(env, expected_contract);
        event.contract_id == probe.contract_id
    }

    /// Converts a Soroban [`Address`] into its XDR [`xdr::ScAddress`] for
    /// exact equality assertions against decoded event fields.
    pub(crate) fn address_to_sc_address(env: &Env, address: &Address) -> xdr::ScAddress {
        let event = AddrProbe {
            addr: address.clone(),
        }
        .to_xdr(env, address);
        match event.body {
            xdr::ContractEventBody::V0(v0) => match v0.data {
                xdr::ScVal::Address(sc_addr) => sc_addr,
                other => panic!("expected ScVal::Address in probe event, got {other:?}"),
            },
        }
    }

    /// Filters recorded events by `contract_id` *first*, then retains only
    /// events whose leading topic symbol matches `topic_name`.
    pub(crate) fn events_for_contract_and_topic(
        env: &Env,
        contract_id: &Address,
        topic_name: &str,
    ) -> std::vec::Vec<xdr::ContractEvent> {
        let expected = topic_name.as_bytes();
        events_for_contract(env, contract_id)
            .into_iter()
            .filter(|event| match &event.body {
                xdr::ContractEventBody::V0(v0) => match v0.topics.first() {
                    Some(xdr::ScVal::Symbol(sym)) => sym.0.as_slice() == expected,
                    _ => false,
                },
            })
            .collect()
    }

    fn expect_address(val: &xdr::ScVal, field: &str) -> xdr::ScAddress {
        match val {
            xdr::ScVal::Address(addr) => addr.clone(),
            other => panic!("expected ScVal::Address for {field}, got {other:?}"),
        }
    }

    fn expect_i128(val: &xdr::ScVal, field: &str) -> i128 {
        match val {
            xdr::ScVal::I128(parts) => ((parts.hi as i128) << 64) | (parts.lo as u128 as i128),
            other => panic!("expected ScVal::I128 for {field}, got {other:?}"),
        }
    }

    fn expect_u32(val: &xdr::ScVal, field: &str) -> u32 {
        match val {
            xdr::ScVal::U32(n) => *n,
            other => panic!("expected ScVal::U32 for {field}, got {other:?}"),
        }
    }

    fn expect_bool(val: &xdr::ScVal, field: &str) -> bool {
        match val {
            xdr::ScVal::Bool(b) => *b,
            other => panic!("expected ScVal::Bool for {field}, got {other:?}"),
        }
    }

    /// Verifies `event` was emitted by `expected_stream_contract`, verifies
    /// its topic layout is `["create", stream_id]`, and decodes the 8-field
    /// `vec` payload into a [`DecodedCreateEvent`].
    pub(crate) fn decode_create_event(
        env: &Env,
        expected_stream_contract: &Address,
        event: &xdr::ContractEvent,
    ) -> DecodedCreateEvent {
        assert!(
            is_from_contract(env, expected_stream_contract, event),
            "refusing to decode create event from unexpected emitting contract"
        );

        match &event.body {
            xdr::ContractEventBody::V0(v0) => {
                assert_eq!(
                    v0.topics.len(),
                    2,
                    "expected create event to have 2 topics [\"create\", stream_id]"
                );
                match &v0.topics[0] {
                    xdr::ScVal::Symbol(sym) => {
                        assert_eq!(sym.0.as_slice(), b"create", "unexpected create topic name");
                    }
                    other => panic!("expected ScVal::Symbol for topic[0], got {other:?}"),
                }
                let stream_id = match &v0.topics[1] {
                    xdr::ScVal::U64(id) => *id,
                    other => panic!("expected ScVal::U64 for stream_id topic, got {other:?}"),
                };

                let fields = match &v0.data {
                    xdr::ScVal::Vec(Some(vec_val)) => vec_val.0.as_slice(),
                    other => panic!("expected ScVal::Vec payload for create event, got {other:?}"),
                };
                assert_eq!(
                    fields.len(),
                    8,
                    "expected create event payload to carry 8 fields"
                );

                DecodedCreateEvent {
                    stream_id,
                    sender: expect_address(&fields[0], "sender"),
                    recipient: expect_address(&fields[1], "recipient"),
                    token: expect_address(&fields[2], "token"),
                    total_amount: expect_i128(&fields[3], "total_amount"),
                    start_ledger: expect_u32(&fields[4], "start_ledger"),
                    end_ledger: expect_u32(&fields[5], "end_ledger"),
                    cliff_ledger: expect_u32(&fields[6], "cliff_ledger"),
                    cancellable: expect_bool(&fields[7], "cancellable"),
                }
            }
        }
    }
}

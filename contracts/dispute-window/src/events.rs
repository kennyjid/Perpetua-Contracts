//! Event definitions and emission for the dispute-window contract.
//!
//! # Contract
//!
//! * Every state change emits exactly one event.
//! * Events use `#[contractevent]`, so schemas appear in the contract's
//!   interface spec.  Tooling generates typed decoders from that spec.
//! * `topic[0]` is the struct name in `snake_case` (SDK-derived).
//! * `stream_id` is always a topic so indexers can filter by stream.
//! * Addresses that an indexer routes on are marked `#[topic]`.
//!
//! # Additive versioning rule
//!
//! Appending a field at the end of a struct is a compatible change.
//! Reordering, removing, or re-topicking a field, or renaming the struct,
//! is an **incompatible breaking change** that requires a `V2` struct.
//!
//! # Namespace uniqueness
//!
//! No two structs may share the same `snake_case` derivation.  The uniqueness
//! of `EVENT_TOPIC_NAMES` is enforced by
//! `test::events::test_all_event_topic_names_are_unique`.

use soroban_sdk::{contractevent, Address, Env, String};

use crate::types::ClaimStatus;

/// Canonical inventory of every event's `topic[0]` namespace symbol.
///
/// **Invariant**: every entry is unique.  Enforced by the events test.
pub const EVENT_TOPIC_NAMES: [&str; 7] = [
    "window_opened",
    "window_closed",
    "window_finalised",
    "claim_submitted",
    "claim_decided",
    "claim_settled",
    "claim_ttl_extended",
];

// ---------------------------------------------------------------------------
// Event structs
// ---------------------------------------------------------------------------

/// The dispute window was opened and is now accepting claims.
#[contractevent]
pub struct WindowOpened {
    #[topic]
    pub admin: Address,
    /// Ledger timestamp at which the window opened.
    pub open_time: u64,
    /// Ledger timestamp after which no new claims are accepted.
    pub deadline: u64,
}

/// The dispute window was closed (by the admin or deadline passage).
#[contractevent]
pub struct WindowClosed {
    #[topic]
    pub admin: Address,
    pub closed_at: u64,
}

/// The arbiter finalised the window; no further claim decisions are possible.
#[contractevent]
pub struct WindowFinalised {
    #[topic]
    pub arbiter: Address,
    pub finalised_at: u64,
}

/// A claimant submitted a claim against a stream.
#[contractevent]
pub struct ClaimSubmitted {
    #[topic]
    pub stream_id: u64,
    #[topic]
    pub claimant: Address,
    pub claimed_amount: i128,
    pub submitted_at: u64,
}

/// The arbiter approved or denied a claim.
#[contractevent]
pub struct ClaimDecided {
    #[topic]
    pub stream_id: u64,
    #[topic]
    pub arbiter: Address,
    pub status: ClaimStatus,
    pub approved_amount: i128,
    /// Free-text note from the arbiter; `None` when no note was provided.
    pub note: Option<String>,
}

/// The claimant settled an approved claim (funds transferred).
#[contractevent]
pub struct ClaimSettled {
    #[topic]
    pub stream_id: u64,
    #[topic]
    pub claimant: Address,
    pub amount: i128,
}

/// A keeper extended a claim entry's TTL.
#[contractevent]
pub struct ClaimTtlExtended {
    #[topic]
    pub stream_id: u64,
    pub extended_to_ledgers: u32,
}

// ---------------------------------------------------------------------------
// Emission helpers
// ---------------------------------------------------------------------------

pub fn window_opened(env: &Env, admin: &Address, open_time: u64, deadline: u64) {
    WindowOpened {
        admin: admin.clone(),
        open_time,
        deadline,
    }
    .publish(env);
}

pub fn window_closed(env: &Env, admin: &Address, closed_at: u64) {
    WindowClosed {
        admin: admin.clone(),
        closed_at,
    }
    .publish(env);
}

pub fn window_finalised(env: &Env, arbiter: &Address, finalised_at: u64) {
    WindowFinalised {
        arbiter: arbiter.clone(),
        finalised_at,
    }
    .publish(env);
}

pub fn claim_submitted(
    env: &Env,
    stream_id: u64,
    claimant: &Address,
    claimed_amount: i128,
    submitted_at: u64,
) {
    ClaimSubmitted {
        stream_id,
        claimant: claimant.clone(),
        claimed_amount,
        submitted_at,
    }
    .publish(env);
}

pub fn claim_decided(
    env: &Env,
    stream_id: u64,
    arbiter: &Address,
    status: ClaimStatus,
    approved_amount: i128,
    note: Option<soroban_sdk::String>,
) {
    ClaimDecided {
        stream_id,
        arbiter: arbiter.clone(),
        status,
        approved_amount,
        note,
    }
    .publish(env);
}

pub fn claim_settled(env: &Env, stream_id: u64, claimant: &Address, amount: i128) {
    if amount == 0 {
        return;
    }
    ClaimSettled {
        stream_id,
        claimant: claimant.clone(),
        amount,
    }
    .publish(env);
}

pub fn claim_ttl_extended(env: &Env, stream_id: u64, extended_to_ledgers: u32) {
    ClaimTtlExtended {
        stream_id,
        extended_to_ledgers,
    }
    .publish(env);
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::testutils::Events as _;
    use soroban_sdk::{vec, IntoVal, Symbol};

    fn setup() -> (Env, Address) {
        let env = Env::default();
        let addr = Address::generate(&env);
        (env, addr)
    }

    #[test]
    fn test_event_topic_names_are_unique() {
        for i in 0..EVENT_TOPIC_NAMES.len() {
            for j in (i + 1)..EVENT_TOPIC_NAMES.len() {
                assert_ne!(EVENT_TOPIC_NAMES[i], EVENT_TOPIC_NAMES[j]);
            }
        }
    }

    #[test]
    fn test_window_opened_emits_event() {
        let (env, admin) = setup();
        window_opened(&env, &admin, 100, 200);
        let events = env.events().all();
        assert_eq!(events.len(), 1);
        let (_, topics, data) = events.get(0).unwrap();
        assert_eq!(
            topics,
            vec![&env, Symbol::new(&env, "window_opened").into_val(&env), admin.into_val(&env)]
        );
        assert_eq!(data, (100u64, 200u64).into_val(&env));
    }

    #[test]
    fn test_window_opened_boundary_zero_and_max() {
        let (env, admin) = setup();
        window_opened(&env, &admin, 0, u64::MAX);
        let events = env.events().all();
        assert_eq!(events.len(), 1);
        let (_, _, data) = events.get(0).unwrap();
        assert_eq!(data, (0u64, u64::MAX).into_val(&env));
    }

    #[test]
    fn test_window_closed_emits_event() {
        let (env, admin) = setup();
        window_closed(&env, &admin, 500);
        let events = env.events().all();
        assert_eq!(events.len(), 1);
        let (_, topics, data) = events.get(0).unwrap();
        assert_eq!(
            topics,
            vec![&env, Symbol::new(&env, "window_closed").into_val(&env), admin.into_val(&env)]
        );
        assert_eq!(data, 500u64.into_val(&env));
    }

    #[test]
    fn test_window_finalised_emits_event() {
        let (env, arbiter) = setup();
        window_finalised(&env, &arbiter, 900);
        let events = env.events().all();
        assert_eq!(events.len(), 1);
        let (_, topics, data) = events.get(0).unwrap();
        assert_eq!(
            topics,
            vec![&env, Symbol::new(&env, "window_finalised").into_val(&env), arbiter.into_val(&env)]
        );
        assert_eq!(data, 900u64.into_val(&env));
    }

    #[test]
    fn test_claim_submitted_emits_event() {
        let (env, claimant) = setup();
        claim_submitted(&env, 42, &claimant, 1_000, 1234);
        let events = env.events().all();
        assert_eq!(events.len(), 1);
        let (_, topics, data) = events.get(0).unwrap();
        assert_eq!(
            topics,
            vec![
                &env,
                Symbol::new(&env, "claim_submitted").into_val(&env),
                42u64.into_val(&env),
                claimant.into_val(&env),
            ]
        );
        assert_eq!(data, (1_000i128, 1234u64).into_val(&env));
    }

    #[test]
    fn test_claim_submitted_zero_amount_and_stream() {
        let (env, claimant) = setup();
        claim_submitted(&env, 0, &claimant, 0, 0);
        let events = env.events().all();
        assert_eq!(events.len(), 1);
        let (_, _, data) = events.get(0).unwrap();
        assert_eq!(data, (0i128, 0u64).into_val(&env));
    }

    #[test]
    fn test_claim_settled_zero_amount_emits_nothing() {
        let (env, claimant) = setup();
        claim_settled(&env, 1, &claimant, 0);
        assert_eq!(env.events().all().len(), 0);
    }

    #[test]
    fn test_claim_settled_nonzero_emits_event() {
        let (env, claimant) = setup();
        claim_settled(&env, 7, &claimant, 250);
        let events = env.events().all();
        assert_eq!(events.len(), 1);
        let (_, topics, data) = events.get(0).unwrap();
        assert_eq!(
            topics,
            vec![
                &env,
                Symbol::new(&env, "claim_settled").into_val(&env),
                7u64.into_val(&env),
                claimant.into_val(&env),
            ]
        );
        assert_eq!(data, 250i128.into_val(&env));
    }

    #[test]
    fn test_claim_decided_emits_event_with_note() {
        let (env, arbiter) = setup();
        let note = String::from_str(&env, "approved");
        claim_decided(&env, 3, &arbiter, ClaimStatus::Approved, 500, Some(note.clone()));
        let events = env.events().all();
        assert_eq!(events.len(), 1);
        let (_, topics, data) = events.get(0).unwrap();
        assert_eq!(
            topics,
            vec![
                &env,
                Symbol::new(&env, "claim_decided").into_val(&env),
                3u64.into_val(&env),
                arbiter.into_val(&env),
            ]
        );
        assert_eq!(data, (ClaimStatus::Approved, 500i128, Some(note)).into_val(&env));
    }

    #[test]
    fn test_claim_decided_emits_event_without_note() {
        let (env, arbiter) = setup();
        claim_decided(&env, 4, &arbiter, ClaimStatus::Denied, 0, None);
        let events = env.events().all();
        assert_eq!(events.len(), 1);
        let (_, _, data) = events.get(0).unwrap();
        assert_eq!(data, (ClaimStatus::Denied, 0i128, Option::<String>::None).into_val(&env));
    }

    #[test]
    fn test_claim_ttl_extended_emits_event() {
        let (env, _) = setup();
        claim_ttl_extended(&env, 9, 1000);
        let events = env.events().all();
        assert_eq!(events.len(), 1);
        let (_, topics, data) = events.get(0).unwrap();
        assert_eq!(
            topics,
            vec![&env, Symbol::new(&env, "claim_ttl_extended").into_val(&env), 9u64.into_val(&env)]
        );
        assert_eq!(data, 1000u32.into_val(&env));
    }
}

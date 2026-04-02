use borsh::{BorshDeserialize, BorshSerialize};
use serde::{Deserialize, Serialize};

use crate::types::{EscrowId, NativeToken, Timestamp};

/// The four escrow types supported at the protocol level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum EscrowType {
    /// Released automatically when an oracle/external condition is met.
    /// Used by prediction markets for settlement.
    Conditional(ConditionalParams),

    /// Released when N-of-M parties approve.
    /// Used for real-estate (buyer/seller/agent 2-of-3).
    MultiParty(MultiPartyParams),

    /// Released in stages as milestones are completed.
    /// Used for real-estate (deposit -> interim -> final), freelance contracts.
    Milestone(MilestoneParams),

    /// Locked until a specific time, then auto-released or auto-refunded.
    /// Used for prediction market expiry, rental deposits.
    TimeLocked(TimeLockedParams),
}

/// Parameters for conditional escrow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct ConditionalParams {
    /// Oracle address(es) that can trigger the condition.
    pub oracles: Vec<[u8; 20]>,
    /// Condition identifier (e.g., market result hash).
    pub condition_id: [u8; 32],
    /// Timeout: auto-refund if condition not met by this time.
    pub timeout: Timestamp,
}

/// Parameters for multi-party escrow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct MultiPartyParams {
    /// All parties involved.
    pub parties: Vec<[u8; 20]>,
    /// Required number of approvals to release.
    pub required_approvals: u32,
    /// Timeout for the escrow.
    pub timeout: Timestamp,
}

/// A single milestone in a milestone escrow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct MilestoneEntry {
    /// Description hash of this milestone.
    pub description_hash: [u8; 32],
    /// Amount to release at this milestone (basis points of total, e.g., 3000 = 30%).
    pub release_bps: u32,
    /// Approver who can confirm this milestone.
    pub approver: [u8; 20],
    /// Whether this milestone has been completed.
    pub completed: bool,
}

/// Parameters for milestone escrow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct MilestoneParams {
    /// Ordered list of milestones.
    pub milestones: Vec<MilestoneEntry>,
    /// Overall timeout.
    pub timeout: Timestamp,
}

/// Parameters for time-locked escrow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct TimeLockedParams {
    /// Unlock time.
    pub unlock_time: Timestamp,
    /// Who receives the funds on unlock. None = refund to depositor.
    pub beneficiary: Option<[u8; 20]>,
}

/// Current state of an escrow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum EscrowStatus {
    /// Escrow created, awaiting deposits.
    Created,
    /// Fully funded and active.
    Active,
    /// Funds partially released (milestone escrow).
    PartiallyReleased { released_bps: u32 },
    /// Under dispute.
    Disputed { dispute_id: [u8; 32] },
    /// Fully released to beneficiary.
    Released,
    /// Refunded to depositor.
    Refunded,
    /// Expired (timed out).
    Expired,
}

/// Full escrow state stored on-chain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct Escrow {
    pub id: EscrowId,
    pub escrow_type: EscrowType,
    pub depositor: [u8; 20],
    pub beneficiary: [u8; 20],
    pub token: NativeToken,
    pub total_amount: u128,
    pub released_amount: u128,
    pub status: EscrowStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    /// Approvals collected so far (for multi-party).
    pub approvals: Vec<[u8; 20]>,
}

impl Escrow {
    pub fn remaining_amount(&self) -> u128 {
        self.total_amount.saturating_sub(self.released_amount)
    }

    pub fn is_active(&self) -> bool {
        matches!(
            self.status,
            EscrowStatus::Active | EscrowStatus::PartiallyReleased { .. }
        )
    }

    pub fn is_terminal(&self) -> bool {
        matches!(
            self.status,
            EscrowStatus::Released | EscrowStatus::Refunded | EscrowStatus::Expired
        )
    }
}

/// Dispute resolution stages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum DisputeStage {
    /// Stage 1: parties negotiate directly.
    PartyNegotiation { deadline: Timestamp },
    /// Stage 2: designated arbitrator decides.
    ArbitratorReview { arbitrator: [u8; 20], deadline: Timestamp },
    /// Stage 3: DAO vote (token-weighted).
    DaoVote { vote_deadline: Timestamp, votes_for_release: u128, votes_for_refund: u128 },
}

/// A dispute record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct Dispute {
    pub id: [u8; 32],
    pub escrow_id: EscrowId,
    pub initiator: [u8; 20],
    pub reason_hash: [u8; 32],
    pub stage: DisputeStage,
    pub created_at: Timestamp,
}

//! PBFT message types and serialization.

// consensus-core/src/message.rs
use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConsensusMessage {
    // Request from client
    Request {
        client_id: String,
        timestamp: DateTime<Utc>,
        operation: Vec<u8>,
        signature: Vec<u8>,
    },
    
    // Pre-Prepare phase
    PrePrepare {
        view: u64,
        sequence: u64,
        digest: [u8; 32],
        request: Request,
        signature: Vec<u8>,
    },
    
    // Prepare phase
    Prepare {
        view: u64,
        sequence: u64,
        digest: [u8; 32],
        replica_id: u32,
        signature: Vec<u8>,
    },
    
    // Commit phase
    Commit {
        view: u64,
        sequence: u64,
        digest: [u8; 32],
        replica_id: u32,
        signature: Vec<u8>,
    },
    
    // View change
    ViewChange {
        new_view: u64,
        prepared_certificates: Vec<PreparedCertificate>,
        checkpoint_proof: Option<CheckpointProof>,
        signature: Vec<u8>,
    },
    
    // New view
    NewView {
        new_view: u64,
        view_change_messages: Vec<ViewChange>,
        pre_prepares: Vec<PrePrepare>,
        signature: Vec<u8>,
    },
    
    // Checkpoint
    Checkpoint {
        sequence: u64,
        state_hash: [u8; 32],
        signature: Vec<u8>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Request {
    pub client_id: String,
    pub timestamp: i64,
    pub operation: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrePrepare {
    pub view: u64,
    pub sequence: u64,
    pub digest: [u8; 32],
    pub request: Request,
    pub signature: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prepare {
    pub view: u64,
    pub sequence: u64,
    pub digest: [u8; 32],
    pub replica_id: u32,
    pub signature: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Commit {
    pub view: u64,
    pub sequence: u64,
    pub digest: [u8; 32],
    pub replica_id: u32,
    pub signature: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViewChange {
    pub new_view: u64,
    pub prepared_certificates: Vec<PreparedCertificate>,
    pub checkpoint_proof: Option<CheckpointProof>,
    pub signature: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Checkpoint {
    pub sequence: u64,
    pub state_hash: [u8; 32],
    pub signature: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreparedCertificate {
    pub view: u64,
    pub sequence: u64,
    pub digest: [u8; 32],
    pub prepare_messages: Vec<Prepare>,  // 2f+1 signed prepares
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckpointProof {
    pub checkpoint_sequence: u64,
    pub checkpoint_messages: Vec<Checkpoint>,  // 2f+1 signed checkpoints
}

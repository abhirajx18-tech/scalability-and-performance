pub mod state_machine;
pub mod message;
pub mod validator;
pub mod checkpoint;

/// Placeholder PBFT consensus engine.
pub struct ConsensusEngine;

impl ConsensusEngine {
    pub fn new() -> Self {
        Self
    }
}


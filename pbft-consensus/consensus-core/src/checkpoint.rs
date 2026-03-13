//! PBFT checkpointing and stability.

/// Placeholder checkpoint structure.
pub struct Checkpoint {
    pub sequence_number: u64,
}

impl Checkpoint {
    pub fn new(sequence_number: u64) -> Self {
        Self { sequence_number }
    }
}


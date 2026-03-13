//! PBFT message validation.

use crate::message::ConsensusMessage;

/// Placeholder validator for `ConsensusMessage`.
pub struct Validator;

impl Validator {
    pub fn validate(_msg: &ConsensusMessage) -> bool {
        true
    }
}


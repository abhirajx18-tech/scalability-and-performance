//! PBFT node wiring consensus, storage, and networking.

use crate::config::NodeConfig;
use consensus_core::ConsensusEngine;
use storage_engine::{block_store::BlockStore, log_store::LogStore, wal::WriteAheadLog};

pub struct Node {
    _config: NodeConfig,
    _consensus: ConsensusEngine,
    _block_store: BlockStore,
    _log_store: LogStore,
    _wal: Option<WriteAheadLog>,
}

impl Node {
    pub fn new(config: NodeConfig) -> Self {
        Self {
            _config: config,
            _consensus: ConsensusEngine::new(),
            _block_store: BlockStore::new(),
            _log_store: LogStore::new(),
            _wal: None,
        }
    }
}


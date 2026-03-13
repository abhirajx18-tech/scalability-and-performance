//! Node configuration.

#[derive(Debug, Clone)]
pub struct NodeConfig {
    pub id: u64,
}

impl Default for NodeConfig {
    fn default() -> Self {
        Self { id: 0 }
    }
}


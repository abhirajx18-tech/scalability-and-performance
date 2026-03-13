mod config;
mod node;

use crate::config::NodeConfig;
use crate::node::Node;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let cfg = NodeConfig::default();
    let _node = Node::new(cfg);

    // For now we simply start up and exit; the full runtime
    // wiring of network, consensus, and storage can be added later.
}


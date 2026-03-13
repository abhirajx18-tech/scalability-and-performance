//! Network server stub.
//!
//! This is a simplified placeholder that simulates a running
//! network server without actually opening sockets. It is
//! sufficient to make the workspace compile and can be
//! replaced later with a real gRPC implementation.

use consensus_core::message::ConsensusMessage;
use tokio::sync::mpsc;
use tokio::time::{sleep, Duration};
use tracing::info;

pub async fn start_server(
    addr: &str,
    node_id: u32,
    _message_tx: mpsc::Sender<ConsensusMessage>,
) -> Result<(), Box<dyn std::error::Error>> {
    info!("Starting mock consensus server for node {} on {}", node_id, addr);

    // In a real implementation, this would start a gRPC server
    // and forward incoming messages over `_message_tx`.
    // For now we just sleep in a loop until the task is cancelled.
    loop {
        sleep(Duration::from_secs(3600)).await;
    }

    Ok(())
}

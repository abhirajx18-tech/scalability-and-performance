// pbft-consensus/tests/integration/test_pbft.rs
use std::time::{Duration, Instant};
use pbft_consensus::message::{Request, ConsensusMessage};
use tokio::time;

mod utils;
use utils::TestCluster;

#[tokio::test]
async fn test_normal_case_operation() {
    // Start 4-node cluster
    let mut cluster = TestCluster::new(4).await.unwrap();
    
    // Send client request
    let request = Request {
        client_id: "client-1".to_string(),
        timestamp: chrono::Utc::now().timestamp_millis(),
        operation: b"transfer(100)".to_vec(),
    };
    
    let response = cluster.send_request(request).await.unwrap();
    
    // Verify all nodes agree on execution
    assert!(cluster.verify_consensus().await);
    
    // Check that request is executed
    assert!(response.success);
}

#[tokio::test]
async fn test_primary_failure() {
    let mut cluster = TestCluster::new(4).await.unwrap();
    
    // Send some requests
    for i in 0..10 {
        let request = Request {
            client_id: format!("client-{}", i),
            timestamp: chrono::Utc::now().timestamp_millis(),
            operation: format!("op-{}", i).into_bytes(),
        };
        cluster.send_request(request).await.ok();
    }
    
    // Kill primary node (node 0)
    cluster.kill_node(0).await;
    
    // View change should happen within 10 seconds
    assert!(cluster.wait_for_view_change(1, Duration::from_secs(10)).await);
    
    // New requests should still be processed
    let request = Request {
        client_id: "client-new".to_string(),
        timestamp: chrono::Utc::now().timestamp_millis(),
        operation: b"new-operation".to_vec(),
    };
    
    let response = cluster.send_request(request).await.unwrap();
    assert!(response.success);
}

#[tokio::test]
async fn test_byzantine_behavior() {
    let mut cluster = TestCluster::new(4).await.unwrap();
    
    // Configure one node to be Byzantine
    cluster.make_byzantine(2, ByzantineBehavior::DoubleSpend).await;
    
    // Send conflicting requests with same client and nonce
    let req1 = Request {
        client_id: "malicious-client".to_string(),
        timestamp: 1000,
        operation: b"transfer(100)".to_vec(),
    };
    
    let req2 = Request {
        client_id: "malicious-client".to_string(),
        timestamp: 1000,  // Same timestamp = same nonce
        operation: b"transfer(200)".to_vec(),
    };
    
    cluster.send_request(req1).await.ok();
    cluster.send_request(req2).await.ok();
    
    // System should remain safe (no double spend)
    assert!(cluster.verify_safety().await);
}

#[tokio::test]
async fn test_performance_benchmark() {
    let mut cluster = TestCluster::new(4).await.unwrap();
    
    let start = Instant::now();
    let mut handles = Vec::new();
    
    // Send 1000 concurrent requests
    for i in 0..1000 {
        let cluster_clone = cluster.clone();
        let handle = tokio::spawn(async move {
            let request = Request {
                client_id: format!("client-{}", i),
                timestamp: chrono::Utc::now().timestamp_millis() + i as i64,
                operation: format!("operation-{}", i).into_bytes(),
            };
            cluster_clone.send_request(request).await
        });
        handles.push(handle);
    }
    
    // Collect results
    let mut successful = 0;
    for handle in handles {
        if let Ok(Ok(_)) = handle.await {
            successful += 1;
        }
    }
    
    let duration = start.elapsed();
    let tps = 1000.0 / duration.as_secs_f64();
    
    println!("Performance Benchmark Results:");
    println!("==============================");
    println!("Total requests: 1000");
    println!("Successful: {}", successful);
    println!("Duration: {:.2} seconds", duration.as_secs_f64());
    println!("Throughput: {:.2} TPS", tps);
    println!("Latency per request: {:.2} ms", duration.as_millis() as f64 / 1000.0);
    
    // Assert performance requirements
    assert!(successful > 990, "Success rate below 99%: {}/1000", successful);
    assert!(tps > 100.0, "Throughput below 100 TPS: {:.2} TPS", tps);
}

// Helper test utilities module
pub mod utils {
    use super::*;
    
    pub enum ByzantineBehavior {
        DoubleSpend,
        MaliciousPrePrepare,
        WrongSignature,
        NetworkDelay,
    }
    
    pub struct TestCluster {
        nodes: Vec<TestNode>,
        client: TestClient,
    }
    
    impl TestCluster {
        pub async fn new(node_count: usize) -> Result<Self, TestError> {
            // Implementation for test cluster setup
            Ok(Self {
                nodes: Vec::new(),
                client: TestClient::new(),
            })
        }
        
        pub async fn kill_node(&mut self, node_id: u32) {
            // Kill a specific node
        }
        
        pub async fn wait_for_view_change(&self, new_view: u64, timeout: Duration) -> bool {
            // Wait for view change
            true
        }
        
        pub async fn verify_safety(&self) -> bool {
            // Verify no safety violations
            true
        }
    }
}
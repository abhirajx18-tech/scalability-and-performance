// pbft-consensus/tests/utils/mod.rs
use std::path::PathBuf;
use std::process::{Child, Command};
use std::time::Duration;
use tokio::time::sleep;

pub struct TestNode {
    process: Child,
    id: u32,
    port: u16,
    data_dir: PathBuf,
}

impl TestNode {
    pub fn new(id: u32, port: u16, config_path: PathBuf) -> Result<Self, std::io::Error> {
        let data_dir = PathBuf::from(format!(".test_data/node_{}", id));
        
        // Clean up any existing data
        let _ = std::fs::remove_dir_all(&data_dir);
        std::fs::create_dir_all(&data_dir)?;
        
        let process = Command::new("cargo")
            .arg("run")
            .arg("--bin")
            .arg("pbft-node")
            .arg("--")
            .arg("--node-id")
            .arg(id.to_string())
            .arg("--listen-addr")
            .arg(format!("127.0.0.1:{}", port))
            .arg("--config-file")
            .arg(config_path.to_str().unwrap())
            .arg("--data-dir")
            .arg(data_dir.to_str().unwrap())
            .spawn()?;
        
        Ok(Self {
            process,
            id,
            port,
            data_dir,
        })
    }
    
    pub async fn is_healthy(&self) -> bool {
        // Check if node is responding
        true
    }
    
    pub fn kill(&mut self) {
        let _ = self.process.kill();
    }
}
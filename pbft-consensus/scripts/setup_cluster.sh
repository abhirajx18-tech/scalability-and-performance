#!/bin/bash
# Setup script for PBFT cluster

set -e

# Configuration
NODE_COUNT=4
BASE_PORT=50051
DATA_DIR="./data"
LOG_DIR="./logs"

echo "Setting up PBFT cluster with $NODE_COUNT nodes..."

# Create data directories
for i in $(seq 1 $NODE_COUNT); do
    NODE_DIR="$DATA_DIR/node$i"
    mkdir -p "$NODE_DIR"
    echo "Created data directory: $NODE_DIR"
done

# Create log directory
mkdir -p "$LOG_DIR"
echo "Created log directory: $LOG_DIR"

# Generate node configurations
for i in $(seq 1 $NODE_COUNT); do
    PORT=$((BASE_PORT + i - 1))
    CONFIG_FILE="config/node$i.yaml"
    
    # Copy base config and modify
    if [ -f "config/config.yaml" ]; then
        cp config/config.yaml "$CONFIG_FILE"
        # Update node ID and port (requires yq or sed)
        echo "Generated config: $CONFIG_FILE for node $i on port $PORT"
    fi
done

echo "Cluster setup complete!"
echo ""
echo "To start nodes, run:"
for i in $(seq 1 $NODE_COUNT); do
    PORT=$((BASE_PORT + i - 1))
    echo "  cargo run --bin pbft-node -- --node-id $i --listen-addr 127.0.0.1:$PORT --config-file config/node$i.yaml &"
done

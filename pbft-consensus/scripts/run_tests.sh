#!/bin/bash

# Run PBFT consensus tests
echo "Running PBFT consensus tests..."

# Create test data directory
mkdir -p .test_data

# Run unit tests
echo "Running unit tests..."
cargo test --lib -- --nocapture

# Run integration tests
echo "Running integration tests..."
cargo test --test test_pbft -- --nocapture

# Run performance benchmarks
echo "Running performance benchmarks..."
cargo test test_performance_benchmark -- --nocapture

echo "All tests completed!"
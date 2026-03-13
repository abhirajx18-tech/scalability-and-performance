# docker/Dockerfile
# Use a Rust toolchain new enough for edition 2024
FROM rust:1.82-slim as builder

WORKDIR /usr/src/pbft
COPY . .

# Install protobuf compiler
RUN apt-get update && apt-get install -y protobuf-compiler

# Build
RUN cargo build --release --bin pbft-node

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y libssl-dev ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=builder /usr/src/pbft/target/release/pbft-node /usr/local/bin/pbft-node

# Create data directory
RUN mkdir -p /data/pbft
VOLUME /data/pbft

EXPOSE 50051 50052

ENTRYPOINT ["pbft-node"]


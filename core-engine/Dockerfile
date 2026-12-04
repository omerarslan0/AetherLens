# Build from the repository root so shared/proto is in the build context:
#   docker build -f core-engine/Dockerfile .

# Build Stage
FROM rust:1-slim-bookworm AS builder
WORKDIR /src

RUN apt-get update && apt-get install -y libpcap-dev pkg-config protobuf-compiler && rm -rf /var/lib/apt/lists/*

COPY shared ./shared
COPY core-engine ./core-engine
WORKDIR /src/core-engine

# Build with features for Linux packet capture
RUN cargo build --release --features "packet-capture libpcap"

# Runtime Stage
FROM debian:bookworm-slim
WORKDIR /app

RUN apt-get update && apt-get install -y libpcap0.8 && rm -rf /var/lib/apt/lists/*

COPY --from=builder /src/core-engine/target/release/aether_core .

ENV CORE_GRPC_HOST=0.0.0.0
ENV CORE_GRPC_PORT=50051
ENV DEMO_MODE=true

CMD ["./aether_core"]

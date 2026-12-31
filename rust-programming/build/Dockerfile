# syntax=docker/dockerfile:1
# Run from the workspace root (rust-programming/): make build

# The compiler runs on this machine's own CPU and cross-compiles for amd64.
# Running it under amd64 emulation on an ARM Mac is very slow and can hang.
FROM --platform=$BUILDPLATFORM rust:1.97-slim-bookworm AS builder
RUN apt-get update \
    && apt-get install -y --no-install-recommends gcc-x86-64-linux-gnu libc6-dev-amd64-cross \
    && rm -rf /var/lib/apt/lists/*
RUN rustup target add x86_64-unknown-linux-gnu
ENV CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=x86_64-linux-gnu-gcc \
    CC_x86_64_unknown_linux_gnu=x86_64-linux-gnu-gcc
WORKDIR /app
COPY . .
# Cache mounts keep dependencies between builds. The binary is copied out
# because cache mounts are not saved in the image.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,id=loki-target-cross,target=/app/target \
    cargo build --release --locked -p loki --target x86_64-unknown-linux-gnu \
    && cp target/x86_64-unknown-linux-gnu/release/loki /usr/local/bin/loki

FROM --platform=linux/amd64 debian:bookworm-slim
# The HTTP client needs CA certificates for https:// URLs
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
RUN useradd --system --no-create-home loki
COPY --from=builder /usr/local/bin/loki /usr/local/bin/loki
USER loki
ENTRYPOINT ["loki"]

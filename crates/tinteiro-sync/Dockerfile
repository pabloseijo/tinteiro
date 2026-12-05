FROM rust:1-bookworm AS builder
WORKDIR /work
COPY Cargo.toml Cargo.lock ./
COPY crates/ crates/
COPY src-tauri/Cargo.toml src-tauri/Cargo.toml
RUN mkdir -p src-tauri/src && echo "pub fn noop() {}" > src-tauri/src/lib.rs && \
    cargo build --release -p tinteiro-sync && \
    strip target/release/tinteiro-sync

FROM debian:bookworm-slim
RUN useradd -r -u 10001 -m syncuser
USER syncuser
WORKDIR /data
COPY --from=builder /work/target/release/tinteiro-sync /usr/local/bin/tinteiro-sync
ENV TINTEIRO_SYNC_BIND=0.0.0.0:8787
ENV TINTEIRO_SYNC_DATA=/data
EXPOSE 8787
ENTRYPOINT ["/usr/local/bin/tinteiro-sync"]

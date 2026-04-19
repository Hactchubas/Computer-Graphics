FROM rust:1.90 AS builder
WORKDIR /app
COPY backend/ ./backend/
WORKDIR /app/backend
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && \
    apt-get install -y --no-install-recommends ca-certificates && \
    rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/backend/target/release/cg_learn ./cg_learn
COPY frontend/ ./frontend/
ENV FRONTEND_DIR=./frontend
EXPOSE 3000
CMD ["./cg_learn"]

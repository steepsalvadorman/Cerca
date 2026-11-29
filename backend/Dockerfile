FROM rust:1-slim-bookworm AS builder
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations

RUN cargo build --release

FROM debian:bookworm-slim AS runtime
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/backend ./backend
# The operator's review step, runnable in production with
# `fly ssh console -C "/app/verify_technician --list"` (DATABASE_URL is
# already in the machine's environment as a secret).
COPY --from=builder /app/target/release/verify_technician ./verify_technician
# Reports, suspensions and the credit purchases Culqi left pending:
# `fly ssh console -C "/app/admin reports"`.
COPY --from=builder /app/target/release/admin ./admin
COPY --from=builder /app/migrations ./migrations

EXPOSE 8080
CMD ["./backend"]

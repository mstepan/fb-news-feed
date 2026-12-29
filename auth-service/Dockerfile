FROM rust:1-alpine AS builder
WORKDIR /app
COPY --parents Cargo.toml Cargo.lock *-service/Cargo.toml *-service/src ./
RUN cargo build --locked --release --workspace

FROM scratch
COPY --from=builder /app/target/release/auth-service /auth-service
USER 65532:65532
ENV BIND_ADDR=0.0.0.0:3002
EXPOSE 3002
ENTRYPOINT ["/auth-service"]

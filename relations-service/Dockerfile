FROM rust:1-alpine AS builder
WORKDIR /app
COPY . .
RUN cargo build --locked --release --workspace

FROM scratch
COPY --from=builder /app/target/release/relations-service /relations-service
USER 65532:65532
ENV BIND_ADDR=0.0.0.0:3001
EXPOSE 3001
ENTRYPOINT ["/relations-service"]

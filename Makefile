.PHONY: all fmt build clippy test clean run-compose stop-compose

all: fmt clippy build test

fmt:
	cargo fmt --all

build:
	cargo build --workspace

clippy:
	cargo clippy --workspace --all-targets

test:
	cargo nextest run --workspace --no-tests warn

run-compose:
	docker compose up --build -d

stop-compose:
	docker compose stop

clean:
	cargo clean
	@for dir in $(wildcard *-service/target); do \
		cargo clean --target-dir "$$dir" || exit 1; \
	done

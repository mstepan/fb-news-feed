.PHONY: build clippy clean run-compose stop-compose

build:
	cargo build --workspace
	docker compose build

clippy:
	cargo clippy --workspace --all-targets

run-compose:
	docker compose up --build -d

stop-compose:
	docker compose stop

clean:
	cargo clean
	@for dir in $(wildcard *-service/target); do \
		cargo clean --target-dir "$$dir" || exit 1; \
	done

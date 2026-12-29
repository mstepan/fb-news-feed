.PHONY: build clean

build:
	cargo build --workspace

clean:
	cargo clean
	@for dir in $(wildcard *-service/target); do \
		cargo clean --target-dir "$$dir" || exit 1; \
	done

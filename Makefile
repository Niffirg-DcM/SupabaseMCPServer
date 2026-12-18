CARGO ?= cargo

.PHONY: fmt fmt-check clippy lint test build release ci clean

fmt:
	$(CARGO) fmt --all

fmt-check:
	$(CARGO) fmt --all -- --check

clippy:
	$(CARGO) clippy --all-targets -- -D warnings

lint: clippy fmt-check

test:
	$(CARGO) test --all-targets

build:
	$(CARGO) build

release:
	$(CARGO) build --release

ci: lint test build

clean:
	$(CARGO) clean

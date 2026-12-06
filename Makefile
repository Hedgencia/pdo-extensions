.PHONY: help ui build test lint clean

# The screen's bundle, built once by `make ui`: the crate's build.rs copies it instead of
# building it again (and a `cargo install --git` has no node_modules to build it with).
export CANVAS_UI_DIST := $(CURDIR)/extensions/canvas/ui/dist

help:
	@echo "make build   Build the extension: its screen, then its executable, into dist/canvas/"
	@echo "make ui      Build the screen only (Vite, in extensions/canvas/ui)"
	@echo "make test    Build the screen, then run its tests (vitest) and the crate's"
	@echo "make lint    The screen's typecheck, rustfmt and clippy"
	@echo ""
	@echo "Install a build on a running PDO: pdo ext install --file dist/canvas"

ui:
	node scripts/pack.mjs ui

build: ui
	cargo build --release --locked
	node scripts/pack.mjs stage

test: ui
	cd extensions/canvas/ui && pnpm run test
	cargo test --locked

lint: ui
	cd extensions/canvas/ui && pnpm run typecheck
	cargo fmt --all -- --check
	cargo clippy --locked --all-targets -- -D warnings

clean:
	rm -rf target dist release extensions/*/ui/dist extensions/*/ui/node_modules

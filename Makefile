.PHONY: help ui build test lint clean

# The screen of canvas, built once by `make ui`: its build.rs copies it instead of
# building it again (and a `cargo install --git` has no node_modules to build it with).
export CANVAS_UI_DIST := $(CURDIR)/extensions/canvas/ui/dist

# The extensions whose screen has its own tests and typecheck.
UI_CHECKED := extensions/canvas/ui

help:
	@echo "make build   Build every extension: its screen, then its executable, into dist/<id>/"
	@echo "make ui      Build the screens only (pnpm, in extensions/<id>/ui)"
	@echo "make test    Build the screens, then run the publication tooling's tests, the screens' and the crates'"
	@echo "make lint    The screens' typecheck, rustfmt and clippy"
	@echo ""
	@echo "Install a build on a running PDO: pdo ext install --file dist/<id>"
	@echo "Publish an extension: raise its version, commit, push a tag <id>-v<version> (README.md)"

ui:
	node scripts/pack.mjs ui

build: ui
	cargo build --release --locked
	node scripts/pack.mjs stage

test: ui
	node --test scripts/publish.test.mjs
	for ui in $(UI_CHECKED); do (cd $$ui && pnpm run test) || exit 1; done
	cargo test --locked

lint: ui
	for ui in $(UI_CHECKED); do (cd $$ui && pnpm run typecheck) || exit 1; done
	cargo fmt --all -- --check
	cargo clippy --locked --all-targets -- -D warnings

clean:
	rm -rf target dist release extensions/*/ui/dist extensions/*/ui/node_modules

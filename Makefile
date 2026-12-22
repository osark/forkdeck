CARGO_OFFLINE := $(if $(OFFLINE),--offline)

# Offline, Trunk 0.22.3 finds wasm-bindgen only on PATH, not in its own cache.
ifneq ($(OFFLINE),)
BINDGEN_VERSION := $(shell grep -A1 '^name = "wasm-bindgen"$$' Cargo.lock | sed -n 's/^version = "\(.*\)"/\1/p')
BINDGEN_DIR := $(or $(XDG_CACHE_HOME),$(HOME)/.cache)/trunk/wasm-bindgen-$(BINDGEN_VERSION)
ui: export PATH := $(BINDGEN_DIR):$(PATH)
endif

.PHONY: ui build test appimage install lines clean

ui:
	cd crates/ui && trunk build --release $(CARGO_OFFLINE)

build: ui
	cargo build --release --locked $(CARGO_OFFLINE) -p forkdeck

test: ui
	cargo fmt --check
	cargo clippy $(CARGO_OFFLINE) --workspace --all-targets -- -D warnings
	cargo test $(CARGO_OFFLINE) --workspace

APPIMAGE := dist/Forkdeck-x86_64.AppImage
TARGET := $(or $(CARGO_TARGET_DIR),$(CURDIR)/target)

# It needs `cargo install tauri-cli`. The first run downloads the AppImage tools.
# NO_STRIP: the strip of linuxdeploy cannot read the libraries of a new system.
appimage: ui
	rm -rf $(TARGET)/release/bundle/appimage
	cd crates/forkdeck && NO_STRIP=true cargo tauri build --bundles appimage
	mkdir -p dist
	cp $(TARGET)/release/bundle/appimage/*.AppImage $(APPIMAGE)

install: appimage
	$(APPIMAGE) install

# Production lines for each part, and the total.
lines:
	@total=0; \
	count() { n=$$(cat /dev/null "$$@" | wc -l); total=$$((total + n)); printf '%6s  %s\n' $$n "$$part"; }; \
	rs() { find "$$@" -name '*.rs' ! -name '*_test.rs' ! -path '*/tests/*' 2>/dev/null; }; \
	part=core; count $$(rs crates/core); \
	part=forkdeck; count $$(rs crates/forkdeck/src | grep -v /window/); \
	part='window, app, build.rs'; count $$(rs crates/forkdeck/src/window crates/forkdeck/build.rs) $$(find crates/forkdeck/assets -name empty.html); \
	part='ui: Rust'; count $$(rs crates/ui/src); \
	part='ui: CSS and HTML'; count crates/ui/index.html crates/ui/boot.js $$(find crates/ui/styles -name '*.css'); \
	part=package; count Makefile; \
	printf '%6s  total, limit 15000\n' $$total

clean:
	cargo clean
	rm -rf crates/ui/dist dist

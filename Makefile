CARGO_OFFLINE := $(if $(OFFLINE),--offline)

# Offline, Trunk 0.22.3 finds wasm-bindgen only on PATH, not in its own cache.
ifneq ($(OFFLINE),)
BINDGEN_VERSION := $(shell grep -A1 '^name = "wasm-bindgen"$$' Cargo.lock | sed -n 's/^version = "\(.*\)"/\1/p')
BINDGEN_DIR := $(or $(XDG_CACHE_HOME),$(HOME)/.cache)/trunk/wasm-bindgen-$(BINDGEN_VERSION)
ui: export PATH := $(BINDGEN_DIR):$(PATH)
endif

.PHONY: ui build test package install lines clean

ui:
	cd crates/ui && trunk build --release $(CARGO_OFFLINE)

build: ui
	cargo build --release --locked $(CARGO_OFFLINE) -p forkdeck

test: ui
	cargo fmt --check
	cargo clippy $(CARGO_OFFLINE) --workspace --all-targets -- -D warnings
	cargo test $(CARGO_OFFLINE) --workspace

BUNDLE := dist/forkdeck
BUNDLE_ICONS := $(BUNDLE)/share/icons/hicolor/scalable/apps

# The bundle of data-model.md. It overwrites each file of an earlier bundle.
# It never writes to bin/.
package: build
	mkdir -p $(BUNDLE)/bin $(BUNDLE)/share/applications $(BUNDLE_ICONS) $(BUNDLE)/share/forkdeck/skill
	echo forkdeck > $(BUNDLE)/.forkdeck-bundle
	version=$$(sed -n '/^\[workspace.package\]/,/^$$/s/^version = "\(.*\)"/\1/p' Cargo.toml) && \
	commit=$$(git describe --always --dirty 2>/dev/null || echo unknown) && \
	echo "$$version $$commit" > $(BUNDLE)/.forkdeck-release
	install -m 755 $(or $(CARGO_TARGET_DIR),target)/release/forkdeck $(BUNDLE)/bin/forkdeck
	install -m 755 packaging/install $(BUNDLE)/install
	install -m 644 packaging/net.arkdev.Forkdeck.desktop $(BUNDLE)/share/applications/
	install -m 644 packaging/net.arkdev.Forkdeck.svg $(BUNDLE_ICONS)/
	install -m 644 packaging/SKILL.md $(BUNDLE)/share/forkdeck/skill/

install: package
	$(BUNDLE)/install

# Production lines for each part of research.md R15, and the total.
lines:
	@total=0; \
	count() { n=$$(cat /dev/null "$$@" | wc -l); total=$$((total + n)); printf '%6s  %s\n' $$n "$$part"; }; \
	rs() { find "$$@" -name '*.rs' ! -name '*_test.rs' ! -path '*/tests/*' 2>/dev/null; }; \
	part=core; count $$(rs crates/core); \
	part=forkdeck; count $$(rs crates/forkdeck/src | grep -v /window/); \
	part='window, app, build.rs'; count $$(rs crates/forkdeck/src/window crates/forkdeck/build.rs) $$(find crates/forkdeck/assets -name empty.html); \
	part='ui: Rust'; count $$(rs crates/ui/src); \
	part='ui: CSS and HTML'; count crates/ui/index.html crates/ui/boot.js $$(find crates/ui/styles -name '*.css'); \
	part=package; count Makefile packaging/install; \
	printf '%6s  total, limit 15000\n' $$total

# Do not add bin/ here: the installed decidemux links to bin/decidemux.
clean:
	cargo clean
	rm -rf crates/ui/dist dist

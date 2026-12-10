.PHONY: run web build check install clean

# Shell-agnostic helpers (GNU make on Windows runs recipes in cmd.exe).
ifeq ($(OS),Windows_NT)
TOUCH = powershell -NoProfile -Command "(Get-Item '$(1)').LastWriteTime = Get-Date"
empty :=
space := $(empty) $(empty)
comma := ,
RMRF  = powershell -NoProfile -Command "foreach ($$p in @($(subst $(space),$(comma),$(patsubst %,'%',$(1))))) { if (Test-Path $$p) { Remove-Item -Recurse -Force $$p } }"
else
TOUCH = touch $(1)
RMRF  = rm -rf $(1)
endif

node_modules: package.json src/ui/package.json
	npm install
	@$(call TOUCH,node_modules)

install: node_modules

## Run the desktop app in dev mode (Vite + Tauri, hot reload for the UI)
run: node_modules
	npm run dev

## UI only, in the browser (no Tauri build); the sim answers via `cargo run --bin dump_map`
web: node_modules
	npm run dev -w src/ui -- --open

## Build a release bundle
build: node_modules
	npm run build

## Compile Rust and typecheck the UI
check: node_modules
	cargo build
	npm run typecheck -w src/ui

clean:
	cargo clean
	$(call RMRF,node_modules src/ui/node_modules src/ui/dist)

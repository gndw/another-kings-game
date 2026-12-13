.PHONY: run build check history install clean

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

## Run the desktop app in dev mode (Vite + Tauri, hot reload for the UI).
## `make run STATE=<name>` starts the game from assets/states/<name> instead of the default state.
run: node_modules
	node node_modules/@tauri-apps/cli/tauri.js dev --additional-watch-folders ../../assets$(if $(STATE), -- -- --state "$(CURDIR)/assets/states/$(STATE)")

## Build a release bundle
build: node_modules
	npm run build

## Compile Rust and typecheck the UI
check: node_modules
	cargo build
	npm run typecheck -w src/ui

## Record what each building did in the year before the game starts (histories.ron) again, from a simulation.
## `make history STATE=<name>` records it for assets/states/<name> instead of the default state.
history:
	cargo run --release -p sim --example record_history -- assets/def assets/states/$(or $(STATE),default)

clean:
	cargo clean
	$(call RMRF,node_modules src/ui/node_modules src/ui/dist)

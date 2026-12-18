.PHONY: run build check install clean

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

run: node_modules
	node node_modules/@tauri-apps/cli/tauri.js dev --additional-watch-folders ../../assets$(if $(STATE), -- -- --state "$(CURDIR)/assets/states/$(STATE)")

build: node_modules
	npm run build

check: node_modules
	cargo build
	npm run typecheck -w src/ui

clean:
	cargo clean
	$(call RMRF,node_modules src/ui/node_modules src/ui/dist)

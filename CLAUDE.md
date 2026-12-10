# Another Kings Game

A grand-strategy simulation (Crusader Kings-like): the simulation runs in Rust on bevy_ecs, Tauri v2 is the desktop shell, and React (Vite + TS) draws the UI.

## Layout

- `src/sim`: the simulation as plain `bevy_ecs` (not the full Bevy engine). It must not depend on Tauri.
  - `components/`: one file per entity (`land.rs`, `settlement.rs`). Shared types (`Point`, `Polygon`) live in `mod.rs`, which re-exports everything.
  - `data/def.rs`: everything about the map files. It holds the `*Def` structs the RON files deserialize into and `DataDef` (all of them together), plus its `impl` that loads, validates and spawns them. It also has `DataError`, the file-name constants and the point-in-polygon helper.
  - `view/`: serializable snapshots for the UI, one file per view (`mapview.rs` → `MapView`).
- `src/tauri`: a thin bridge. It owns the `Simulation` and exposes Tauri commands.
- `src/ui`: React app (npm workspace). It renders the map as SVG.
- `assets/map`: the hand-made map as RON files (`lands.ron`, `settlements.ron`). These are embedded into the Tauri binary with `include_str!`, so rebuild after editing them.

## Conventions

- **Component naming:** every ECS component is prefixed with the entity it belongs to,
  e.g. `LandId`, `LandName`, `LandTerritory`, `LandTerrain`, `SettlementLocatedIn`.
- A land has **at most one** settlement. The link is a bevy relationship:
  `SettlementLocatedIn(land)` on the settlement, which bevy mirrors automatically to
  `LandSettlement` on the land.
- Stable string ids (`LandId`, `SettlementId`) are what the UI and the map files use. Never expose `Entity` to the UI.
- Static geometry is sent to the UI once (`get_map`). Dynamic state should go out as small per-tick updates later.
- Neighbouring lands in `lands.ron` must repeat the exact same border points.

## UI structure (`src/ui/src`)

- `parts/core/templates/X/X.tsx + X.css`: layout only. Content comes in through slot props (`map`, `top`, `right`, `children`…).
- `parts/core/components/level-1/X/`: atoms. `level-2/X/` holds composites built from level-1 pieces. Components are presentational: data comes in as props and events go out as `onX` callbacks. They never call `services/`.
- `parts/core/containers/`: they load data, own state and put templates and components together, with no CSS of their own. A screen's containers go under `containers/main/<screen>/`.
- Screens: `MainContainer` renders `GameTemplate`, with `LeftSideBarContainer` in the left sidebar and the active screen in the center. The screen list is `constants/screens.ts`. To add a screen (kingdoms, resources, guilds…), add its id and a row there, then a `case` in `MainContainer`'s `renderScreen` that renders its `containers/main/<screen>/` container. Data shared across screens, such as the map, loads once in `MainContainer`.
- Write each one as `const X = ({ ... }: XProps) => { ... }` and `export default X`.
- **UI kit is shadcn/ui** (Radix base, Tailwind v4). Build widgets from the primitives in `parts/core/components/ui/` (add more with `npx shadcn@latest add <name>` from `src/ui`; `components.json` already points there). Don't hand-edit those files beyond theming. They're vendored, and our own components wrap them.
- Style with Tailwind classes. Add an `X.css` beside a component only for what Tailwind handles badly (SVG map styling such as `MapView.css`), with kebab-case classes prefixed by the component name (`map-view-land`).
- Theme: **grayscale and monospace for now.** Colour waits until the art direction is decided, so don't add hues. Every colour lives in `index.css`: shadcn's tokens (`--card`, `--primary`…) for the UI and `--map-*` tokens for the SVG map. The one exception is the terrain fills in `constants/terrain.ts`. The font is JetBrains Mono for everything (`font-sans`, `font-heading` and `font-mono` all point to it). Change colours there, never hard-code them in components.
- Import with the `@/` alias (`@/types`, `@/parts/core/components/ui/button`). Use `utils/` for pure helpers, `constants/` for constant tables and `services/` for Tauri `invoke` calls.

## Testing

- **No test files for now.** Tests will be added once there is proper gameplay. Don't create
  `tests/` dirs or `#[cfg(test)]` modules until asked. Check work with `cargo build` and
  `npm run typecheck` instead.

## Platform

- Developed on **Windows** (moved from WSL). Rust toolchain is `stable-x86_64-pc-windows-msvc`; Tauri uses WebView2.
- `make` is GNU make (Chocolatey); recipes run in `cmd.exe`, so the Makefile switches to PowerShell for `touch`/`rm -rf` when `OS=Windows_NT`.
- Files are kept with LF line endings (`.gitattributes`); `core.autocrlf` is off for this repo.

## Commands

- `make run`: runs the app in dev mode (installs npm deps the first time, starts Vite on :5173, then runs `tauri dev`). Leave it running. UI edits hot-reload in the window, and Rust or `assets/map` edits rebuild and restart the app automatically (about 4 s).
- Dev build speed depends on `crate-type = ["rlib"]` in `src/tauri/Cargo.toml` and on `debug = false` for dependencies in the root `Cargo.toml`. Keep both.
- `make web`: the UI alone in the browser, with no Tauri build, for fast UI work. Outside Tauri, `services/sim-service.ts` fetches `/__sim/map` instead of calling `invoke`. A Vite dev middleware (`vite.config.ts`) answers it by running `cargo run -p sim --bin dump_map`, which compiles only the `sim` crate. Vite logs each run as `[sim]` in its terminal. Under WSL it calls the Windows `cargo` through `cmd.exe`, because Linux cargo would rebuild everything slowly on `/mnt/c`. Reload the page to pick up edits to `src/sim` or `assets/map`. When adding a new Tauri command, give it the same browser fallback if the UI needs it.
- `make check`: `cargo build` plus a TypeScript typecheck
- `make build`: release bundle

# Another Kings Game

A grand-strategy simulation (Crusader Kings-like): the simulation runs in Rust on bevy_ecs, Tauri v2 is the desktop shell, and React (Vite + TS) draws the UI.

This file holds only what we agreed on: conventions, decisions and workflow. Add to this file only a new convention or decision, never game content.

- **No code comments anywhere.** Write none: not in Rust (`//`, `///` or `//!`), the UI, CSS or the RON files in `assets/`. Name things so the code reads without them.

## Layout

- `src/sim`: the simulation as plain `bevy_ecs` (not the full Bevy engine). It must not depend on Tauri, and never reads the wall clock.
- `src/tauri`: a thin bridge that owns the `Simulation`, exposes the Tauri commands and runs the clock.
- `src/ui`: React app (npm workspace). It renders the map as SVG.
- `assets/def`: the definitions, which never change during a game, as RON files.
- `assets/states/<name>`: what a game starts from, one folder per state.

## Simulation conventions

- **Component naming:** every ECS component is prefixed with the entity it belongs to, e.g. `LandId`, `LandName`, `LandTerritory`, `SettlementLocatedIn`. Never name a type plain `Resource`: that is bevy's trait.
- **One file each:** one entity per file in `components/`, one system per file in `systems/` named for what it does, one view per file in `view/`.
- **Where systems go:** one that handles one kind of building in `buildings/<kind>/`, one for buildings of any kind straight in `buildings/`, one for households in `households/`, and what several systems share (`SystemParam`s) in `helper/`; only what concerns the whole simulation stays in `systems/` itself. Every `mod.rs` re-exports its files, so use them all as `crate::systems::…`, whatever their folder.
- **Daily systems** are added to `OnDay` in `Simulation::new`. What is worked out daily but needed (or shown) on day 1 also runs once there before the first tick, if it moves no goods.
- **Ids:** stable string ids (`KingdomId`, `LandId`, `SettlementId`, `GroundId`, `ResourceId`, `BuildingKindId`) are what the UI and the map files use. Never expose `Entity` to the UI.
- **Money** is never a fraction: a sum is a whole number of the smallest coin. Use `Coinage` for anything that moves it.
- **Goods** in storehouses are looked into and moved through `KingdomStores`.
- **Trade runs on stock plans:** each town has a stock plan per resource (`SettlementStock`), set on the Resources screen; a town starts from the `stock` written in its `trading_hall` entry in `settlements.ron`. A plan is an ordered list of blocks (keep X days of what the town uses, or a dedicated amount), filled from the town's goods top first; what is held beyond them is shared stock. Each block imports from towns and ports, top first, and the blocks and the shared stock export to towns and ports. Goods move between two towns only when both sides say so: the taker imports from the giver into a block, and the giver ties its export to the taker to one of its blocks or to its shared stock. Until then the link waits, shown on both towns' pages. For one resource a town never imports from a town it exports to. A giver serves the towns its stock exports to in the order it lists them: the first is filled as far as it asks before the next gets any. The town's own use is tied to the plan the same way: its households (through the market) and each kind of building that consumes the good take from one block or the shared stock (the first block unless the plan says otherwise), and may draw it down to the blocks above that one but never into them. Goods carted between two towns, or to or from another town's port, move under a trade agreement (an `Agreement` entity, one per good and link; a game starts from `agreements.ron` in its state, which must list one for every such link). Goods arrive the same day: no cart is simulated on the road. An agreement never takes a set amount by default: in `Auto` it sends the taker's daily need (its use less what it makes) plus a seventh of its stock block's gap, at most its refill speed times the need, so it refills fast, then holds the block on target, and follows the town as it grows; `Fixed` sends a set amount for players who want it. Each agreement fields its own carts, worked out by `fitting_carts` from the amount (enough for it to arrive daily, half from each town, the trading town alone for a port): added at once, retired only after two lower weeks. A town's Ox-wagon count follows its carts, so each cart is a carter's job, and unstaffed carts carry nothing. The carts are not written in a state; keep each town's Ox-wagon count in `settlements.ron` at what its carts come to on day 1. The agreement dialog on the Resources screen sets the mode and which stock blocks a link fills and draws from. `allocating_goods` turns the plans and agreements into the day's `Orders`, which the carts and ports carry out. Only a town with a working Trading Hall sends or gets goods.
- **Buildings run at their staff:** a building works at the share of its jobs that are filled (and of its supplies, if it consumes any). There is no efficiency from how its workers live. Household happiness follows how well a household lives, and drives migration.
- **Migration:** households move between towns for work. Once a week each town sends off a share of each class's willing leavers: the jobless (after some days without work) first, then workers who are unhappy. Each goes to the town that scores best on open jobs for its class, its happiness and how near it is, but only to an open job no one else is already headed for, within its kingdom or to a pact partner (less welcome), and an unhappy worker only to a clearly happier town. They take the road days, with their coins and goods. Each class sets its numbers in `migration` in `populations.ron`. `migrating_households` decides, `settling_households` brings them in, and each town keeps a year of moves (`SettlementMigration`).
- **Logging:** log anything new that happens by writing an `ActionMessage`, and add what it does to a building to its `BuildingHistory` too.

## Data conventions

- **Data, not code:** grounds, currencies, resources, population classes, lifestyles, buildings and the calendar are added or changed in their RON files, never as `match`es on an id in code. Systems pick building kinds by the components they have.
- **States hold their data as is:** nothing is made up or rolled when loading, except the households: `households.ron` says how to make them, always the same for its `seed`. Elsewhere, add random variety by writing it into the files with a throwaway script.
- **Realistic scale:** 1 crop ≈ 1 kg of grain and 1 wood ≈ 1 kg of firewood. Keep new numbers on that scale.
- **Kingdoms need each other**, on purpose: each lacks something another has.
- **No building levels or upgrades:** a settlement grows by having more of a building, so everything about a building scales with its count.
- **Building types and sub-buildings:** every building in `buildings.ron` has a `type`. A building with `sub_buildings` stands once in a town; its sub-buildings are what a town grows, and they carry the numbers (what they make, sell, carry or ship). A `Management` building (Manor, Masons' Lodge…) runs `Production` sites on the town's own land; a `Market`, `Port`, `Transport` or `Storage` building runs sub-buildings of its own type (market stalls, quays, ox-wagons, storerooms).
- **The map is hand-made:** never generate or route roads in code; edit the coordinates. Neighbouring lands in `map.ron` must repeat the exact same border points. Edit scenery marks (trees, reeds, plots) by hand too, keeping them off rivers, roads, lakes and settlements.

## UI conventions (`src/ui/src`)

- `parts/core/templates/X/X.tsx + X.css`: layout only. Content comes in through slot props (`map`, `top`, `right`, `children`…).
- `parts/core/components/level-1/X/`: atoms. `level-2/X/` holds composites built from level-1 pieces. Components are presentational: data comes in as props and events go out as `onX` callbacks. They never call `services/`.
- `parts/core/containers/`: they load data, own state and put templates and components together, with no CSS of their own. A screen's containers go under `containers/main/<screen>/`.
- To add a screen (kingdoms, resources, guilds…), add its id and a row in `constants/screens.ts`, then a `case` in `MainContainer`'s `renderScreen` that renders its `containers/main/<screen>/` container. Each screen has its own Tauri command and view, loaded with `useLoad`; only `get_map` carries geometry.
- Show building numbers as totals over the picked time range, not per day.
- The settlement UI shows only the parent buildings: the sub-buildings' details go in the building's panel, and a parent shows no count.
- The map's land panel answers one question: is this town doing well and if not, why. Put new details on the settlement's page, and in the panel only if they change that answer. What concerns the whole kingdom goes on the Kingdoms screen.
- The Resources screen picks its town from the sidebar (Resources opens into kingdoms, then towns). It shows every good, one section each, and the tabs on top filter it to one. Its page has three columns lined up by row: what comes in (the town's own production first, then imports), the storehouse bar (blocks, shared stock, other goods, free room, sized to the whole storehouse) and what goes out (the households and buildings each block or the shared stock supplies, then its exports), with the net of both at the bottom. Each trade link says how and where its goods travel, which stock it draws from or fills on the other side, and how its agreement stands (refilling, holding, its carts). The Trade screen lists every route of a kingdom with its carts. The Trading Hall panel only links to it.
- Write each template, component and container as `const X = ({ ... }: XProps) => { ... }` and `export default X`.
- **UI kit is shadcn/ui** (Radix base, Tailwind v4). Build widgets from the primitives in `parts/core/components/ui/` (add more with `npx shadcn@latest add <name>` from `src/ui`; `components.json` already points there). Don't hand-edit those files beyond theming. They're vendored, and our own components wrap them.
- Style with Tailwind classes. Add an `X.css` beside a component only for what Tailwind handles badly (SVG map styling such as `MapView.css`), with kebab-case classes prefixed by the component name (`map-view-land`).
- Theme: **grayscale and monospace for now**, except the map, which has soft, desaturated colour (pale blue sea, one pale green for all land). Keep it muted and add no other hues until the art direction is decided. Every colour lives in `index.css`: shadcn's tokens (`--card`, `--primary`…) for the UI and `--map-*` tokens for the SVG map. The map fills every land with `--map-land`. The font is JetBrains Mono for everything (`font-sans`, `font-heading` and `font-mono` all point to it). Change colours there, never hard-code them in components. The exceptions are balances, what a town gains (`--gain`, green) or loses (`--loss`, red), how full a storehouse's reserve room is (`StockpileCard`: green when full, `--warning` yellow when not), and data: the colours of lifestyles (green to red, in `populations.ron`, shown by `LifestyleBar`) and of coins (`currencies.ron`, shown by `CoinAmounts`).
- Hover notes on anything that changes with the days go through `HoverInfo` (shadcn's Tooltip), never a `title`: a `title` closes each time its text changes, so it flickers while the game runs. A `title` is fine for fixed text, such as a button's.
- Import with the `@/` alias (`@/types`, `@/parts/core/components/ui/button`). Use `utils/` for pure helpers, `hooks/` for React hooks, `constants/` for constant tables and `services/` for Tauri `invoke` calls.

## Testing

- **No test files for now.** Tests will be added once there is proper gameplay. Don't create
  `tests/` dirs or `#[cfg(test)]` modules until asked. Check work with `cargo build` and
  `npm run typecheck` instead.
- **Don't simulate to check a change.** Never run the game forward (a throwaway program that ticks days, before-and-after
  comparisons) when changing a feature, unless the user asks for it, e.g. "simulate 5 years".

## Platform

- Developed on **Windows** (moved from WSL). Rust toolchain is `stable-x86_64-pc-windows-msvc`; Tauri uses WebView2.
- `make` is GNU make (Chocolatey); recipes run in `cmd.exe`, so the Makefile switches to PowerShell for `touch`/`rm -rf` when `OS=Windows_NT`.
- Write throwaway scripts in **Node** (`node script.js`), never Python: Node is already needed for the UI, and Python isn't installed (`python` is only a Microsoft Store stub). Keep them out of the repo.
- Files are kept with LF line endings (`.gitattributes`); `core.autocrlf` is off for this repo.

## Commands

- `make run` (`make run STATE=<name>` for another starting state): runs the app in dev mode (installs npm deps the first time, starts Vite on :5173, then runs `tauri dev`). Leave it running. UI edits hot-reload in the window, and Rust or `assets` edits rebuild and restart the app automatically (about 4 s).
- `make run` and `beforeDevCommand` (`tauri.conf.json`) start Tauri and Vite with `node <script>.js`, not `npm run`: npm's `.cmd` shims are batch files, and closing the app would leave a "Terminate batch job (Y/N)?" prompt. Keep it that way.
- Dev build speed depends on `crate-type = ["rlib"]` in `src/tauri/Cargo.toml` and on `debug = false` for dependencies in the root `Cargo.toml`. Keep both. There, `opt-level = 1` for dependencies and the sim keeps a day with thousands of households fast in dev builds (about 2 ms instead of 34); keep it too.
- `make check`: `cargo build` plus a TypeScript typecheck
- `make build`: release bundle

## Branches and pull requests

- Keep it simple: work and commit straight on `feature-dev`. Don't make a feature branch or open a pull request unless asked.
- When asked for one, name it `feature/<feature-name>` (e.g. `feature/slim-land-panel`), branched off `feature-dev`, with the PR going back into it.
- Show notable UI changes as screenshots in the PR description, before and after where it helps.
- Attach them with `gh`'s own `--attach` (needs gh 2.99.0 or later: check `gh --version`, update with `winget upgrade GitHub.cli`). It uploads images and videos to GitHub; never commit screenshots or push them to a branch. It works on `gh pr create`, `gh pr edit` and `gh pr comment` (and the same for `gh issue`).
- Put each image where it belongs in the body file as plain Markdown with its local path, `![Land panel, after](shots/panel-after.png)`, and pass the same path to `--attach`, once per file: `gh pr create --base feature-dev --title "…" --body-file pr.md --attach shots/panel-before.png --attach shots/panel-after.png`. `gh` swaps each path for the uploaded URL; a file the body doesn't mention goes at the end (its alt text after a `#`: `--attach 'a.png#Alt text'`).

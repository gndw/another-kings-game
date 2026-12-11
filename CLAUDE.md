# Another Kings Game

A grand-strategy simulation (Crusader Kings-like): the simulation runs in Rust on bevy_ecs, Tauri v2 is the desktop shell, and React (Vite + TS) draws the UI.

## Layout

- `src/sim`: the simulation as plain `bevy_ecs` (not the full Bevy engine). It must not depend on Tauri.
  - `components/`: one file per entity (`building.rs`, `buildingkind.rs`, `field.rs`, `forest.rs`, `ground.rs`, `hill.rs`, `kingdom.rs`, `land.rs`, `marsh.rs`, `mountain.rs`, `resource.rs`, `river.rs`, `sea.rs`, `road.rs`, `settlement.rs`). Shared types (`Point`, `Polygon`, and the mark tuples `RiverPoint`, `ForestTree`, `MarshReed`, `FieldPlot`) live in `mod.rs`, which re-exports everything.
  - `data/def.rs`: everything about the map files. It holds the `*Def` structs the RON files deserialize into and `DataDef` (all of them together), plus its `impl` that loads, validates and spawns them. It also has `DataError`, the file-name constants and the point-in-polygon helper.
  - `view/`: serializable snapshots for the UI, one file per view (`mapview.rs` → `MapView`).
- `src/tauri`: a thin bridge. It owns the `Simulation` and exposes Tauri commands.
- `src/ui`: React app (npm workspace). It renders the map as SVG.
- `assets/map`: the hand-made map and the economy's definitions as RON files (`map.ron`, `settlements.ron`, `kingdoms.ron`, `grounds.ron`, `resources.ron`, `buildings.ron`). `map.ron` holds the lands, everything drawn on them and the roads as one struct (`MapDef`): `lands`, `rivers`, `mountains`, `hills`, `forests`, `marshes`, `fields`, `seas`, `roads`. These are embedded into the Tauri binary with `include_str!`, so rebuild after editing them.

## Conventions

- **Component naming:** every ECS component is prefixed with the entity it belongs to,
  e.g. `LandId`, `LandName`, `LandTerritory`, `SettlementLocatedIn`.
- A land has **at most one** settlement. The link is a bevy relationship:
  `SettlementLocatedIn(land)` on the settlement, which bevy mirrors automatically to
  `LandSettlement` on the land. A land with a settlement has the same name as it (checked when loading). The map draws no land names: capitals always show their name, other settlements only while hovered. (`utils/landLabel.ts` still holds the land-name fitting, unused, for when land names come back.)
- Grounds, resources and buildings are data, not code: add or change them in their RON files, never as `match`es on an id in code.
  - **Grounds** (`grounds.ron`: `id`, `name`) are what a land is made of: open land, forest, stone and iron deposits. Each land lists the acres of each ground it holds in `map.ron` (`grounds: { "open_land": 17000, … }`, absolute acres, no land total); what it doesn't list it has none of. Grounds never run out. Spawned as entities with `GroundId` and `GroundName`; a land carries `LandGrounds` (ground entity and acres, in `grounds.ron` order).
  - **Resources** (`resources.ron`: `id`, `name`) are what buildings produce. Entities with `ResourceId` and `ResourceName`. Never name a type plain `Resource`: that is bevy's trait.
  - **Buildings** (`buildings.ron`) are kinds of building: `ground` they stand on, resource they `produces`, base `acres` and monthly `output`, and `levels` from level 1 up (`name`, `acres_multiplier`, `output_multiplier`; the last is the highest). Several kinds may share a ground (farm and pasture on open land), so the player chooses. Spawned as `BuildingKind*` entities: `BuildingKindGround(ground)` mirrored to `GroundBuildingKinds`, `BuildingKindProduces(resource)` mirrored to `ResourceBuildingKinds`, `BuildingKindBase`, `BuildingKindLevels`.
  - **Settlement buildings** (`settlements.ron` → `buildings: [(kind: "farm", level: 2), …]`): what a settlement has built on its land's grounds. At most one of each kind per settlement (raise its level instead), and together they may not take more acres of a ground than the land holds (checked when loading); leave ground free. Each is an entity: `BuildingSettlement(settlement)` mirrored to `SettlementBuildings`, `BuildingOfKind(kind)` mirrored to `BuildingKindBuildings`, and `BuildingLevel` (from 1). Its acres and output come from its kind (`BuildingKindBase::acres_at` / `output_at`).
  - Land views embed `grounds: LandGroundView[]` (id, name, acres, `usedAcres` by the settlement's buildings, and the `BuildingKindRefView`s that stand on it); settlement views embed `buildings: BuildingView[]` (kind, level, acres, output). The land panel and the Lands and Settlements screens show them.
- Kingdoms (`kingdoms.ron`): a kingdom holds lands, `LandKingdom(kingdom)` on the land mirrored to `KingdomLands`, and settlements, `SettlementKingdom(kingdom)` mirrored to `KingdomSettlements`. At spawn a kingdom holds every settlement on its lands. A land is held by at most one kingdom, or none (unclaimed). Its capital is `KingdomCapital(settlement)`, mirrored to `SettlementCapitalOf`, and must sit on one of its lands. Views refer to a kingdom with `KingdomRefView` (id, name).
- Roads (`map.ron` → `roads`) are the trade routes between settlements, hand-drawn, by land or by sea: two-way links (`from`, `to`) with a `path` of map points between them, on land or at sea (routes to the islands cross the water). Never generate or route them in code; edit the coordinates. Each is an entity with `RoadId` (`"<from>~<to>"`), `RoadEnds([a, b])` (plain settlement entities, not a relationship) and `RoadPath` (both ends plus the path). A pair may be listed only once, either way round. `get_map` sends them as `RoadView.points`; the map draws a smooth curve through them (`roadPath` in `utils/geometry.ts`), faint and dashed, under the names and settlements: earthy over land (clipped to `#land`) and blue over water (clipped to `#water`, everything but the land).
- Rivers (`map.ron` → `rivers`) are hand-drawn too: `id`, `name` and a `path` from source to mouth of `(x, y, width)` points, so a river can be thin in the mountains and wide at the coast. Every point is on land except the last (the mouth), which should reach into the sea or a lake, and the first, which may sit in a lake the river flows out of; the map clips rivers to the land, so they end at the shore. Each is an entity with `RiverId`, `RiverName` and `RiverPath`; `get_map` sends them as `RiverView.points`, and the map draws them as a filled outline (`riverPath` in `utils/geometry.ts`), above the land and under borders and roads. For now they are scenery only.
- Mountains (`map.ron` → `mountains`) are hand-placed scenery: `position` (the middle of the foot, on land), `width` and `height`. Each is an entity with `MountainPosition` and `MountainSize`, with no id since nothing refers to one. `get_map` sends them sorted back to front as `MountainView`, and the map draws each as a shaded triangle (`mountainPaths` in `utils/geometry.ts`) over roads and under names. Keep them where the land is high, with one just above each river's source.
- Forests (`map.ron` → `forests`) are scenery too: patches with `id`, `name`, `kind` (`Broadleaf`, the default, or `Pine`; component `ForestKind`) and `trees`, each tree `(x, y, size)` (foot of the trunk, on land, and height). Each patch is an entity with `ForestId`, `ForestName` and `ForestTrees`; `get_map` sends them as `ForestView`, and the map draws every tree as a small round or pointed icon (`treePaths` / `pinePaths` in `utils/geometry.ts`), back to front, under the mountains. Keep trees off rivers, roads and mountains, with a clearing round each settlement.
- Hills (`map.ron` → `hills`) are like mountains but lower and rounded: `position`, `width`, `height`; entities with `HillPosition` and `HillSize`, drawn as humps (`hillPaths`) behind the trees. Use them for high ground below mountain height (Thornmark, Greyspire's foothills, the hill above each lowland stream's source).
- Flat marks, all scenery, each a patch with an `id` and a list of marks on land: `marshes` (`reeds`, `(x, y, size)`; `MarshId`, `MarshReeds`) and `fields` (`plots`, `(x, y, width, height, angle)`, centre and turn in degrees; `FieldId`, `FieldPlots`). The map draws each kind as one path (`reedPaths`, `fieldPaths`) on the land, under rivers and roads. They hint at the land: reeds on marsh, fields on farmland.
- Seas (`map.ron` → `seas`): hand-drawn areas with `id`, `depth` (`Shallow` or `Deep`; component `SeaDepth`) and an `area` outline (`SeaArea`). The map fills them over the sea gradient and under the coast halo, blurred (`#sea-depth`) so depth shades softly: shallow banks in the straits, deep water in the open ocean. Draw them loosely; the land covers any overlap.
- Scenery marks (trees, reeds, plots) were laid out once by a script and saved as plain coordinates; edit them by hand, keeping them off rivers, roads, lakes and settlements.
- `DataDef::from_ron` takes a `DataSources` struct with the text of every map file; add a field there when adding a file, or add a section to `MapDef` for more scenery.
- Stable string ids (`KingdomId`, `LandId`, `SettlementId`, `GroundId`, `ResourceId`, `BuildingKindId`) are what the UI and the map files use. Never expose `Entity` to the UI.
- Each UI screen has its own Tauri command and view (`get_map` → `MapView`, `get_lands` → `LandRowView`, `get_settlements` → `SettlementRowView`, `get_kingdoms` → `KingdomRowView`). Only `get_map` carries geometry. Dynamic state should go out as small per-tick updates later.
- Neighbouring lands in `map.ron` must repeat the exact same border points.
- Lakes are `holes` in a land's territory polygon (Gray Lake in Thornmark): the map cuts them out, so the water shows through, with a shoreline like the coast.

## UI structure (`src/ui/src`)

- `parts/core/templates/X/X.tsx + X.css`: layout only. Content comes in through slot props (`map`, `top`, `right`, `children`…).
- `parts/core/components/level-1/X/`: atoms. `level-2/X/` holds composites built from level-1 pieces. Components are presentational: data comes in as props and events go out as `onX` callbacks. They never call `services/`.
- `parts/core/containers/`: they load data, own state and put templates and components together, with no CSS of their own. A screen's containers go under `containers/main/<screen>/`.
- Screens: `MainContainer` renders `GameTemplate`, with `LeftSideBarContainer` in the left sidebar and the active screen in the center. The screen list is `constants/screens.ts`. To add a screen (kingdoms, resources, guilds…), add its id and a row there, then a `case` in `MainContainer`'s `renderScreen` that renders its `containers/main/<screen>/` container. Each screen has its own sim call and its screen container loads it with `useLoad` (`hooks/useLoad.ts`), showing `LoadStatusContainer` until it arrives. `useLoad` is stale-while-revalidate: it keeps each call's last result in memory, shows it at once when the screen reopens, and always refetches, swapping in the new data when it lands. Pass it a module-level service function (it is the cache key): the map screen calls `get_map`, Kingdoms `get_kingdoms`, Lands `get_lands`, Settlements `get_settlements`. `MainContainer` loads nothing. List screens use `PageTemplate` and a shadcn `Table`.
- Write each one as `const X = ({ ... }: XProps) => { ... }` and `export default X`.
- **UI kit is shadcn/ui** (Radix base, Tailwind v4). Build widgets from the primitives in `parts/core/components/ui/` (add more with `npx shadcn@latest add <name>` from `src/ui`; `components.json` already points there). Don't hand-edit those files beyond theming. They're vendored, and our own components wrap them.
- Style with Tailwind classes. Add an `X.css` beside a component only for what Tailwind handles badly (SVG map styling such as `MapView.css`), with kebab-case classes prefixed by the component name (`map-view-land`).
- Theme: **grayscale and monospace for now**, except the map, which has soft, desaturated colour (pale blue sea, one pale green for all land). Keep it muted and add no other hues until the art direction is decided. Every colour lives in `index.css`: shadcn's tokens (`--card`, `--primary`…) for the UI and `--map-*` tokens for the SVG map. The map fills every land with `--map-land`. The font is JetBrains Mono for everything (`font-sans`, `font-heading` and `font-mono` all point to it). Change colours there, never hard-code them in components.
- Import with the `@/` alias (`@/types`, `@/parts/core/components/ui/button`). Use `utils/` for pure helpers, `hooks/` for React hooks, `constants/` for constant tables and `services/` for Tauri `invoke` calls.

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
- `make run` and `beforeDevCommand` (`tauri.conf.json`) start Tauri and Vite with `node <script>.js`, not `npm run`: npm's `.cmd` shims are batch files, and closing the app would leave a "Terminate batch job (Y/N)?" prompt. Keep it that way.
- Dev build speed depends on `crate-type = ["rlib"]` in `src/tauri/Cargo.toml` and on `debug = false` for dependencies in the root `Cargo.toml`. Keep both.
- `make check`: `cargo build` plus a TypeScript typecheck
- `make build`: release bundle

# Architecture

How the game works today: its code, its data and its rules. It grows with the game: when a change alters how something works, update its section here. What we agreed on (conventions, decisions, workflow, commands) is in [`CLAUDE.md`](../CLAUDE.md).

## Code layout

- `src/sim`: the simulation as plain `bevy_ecs` (not the full Bevy engine).
  - `components/`: one file per entity (`building.rs`, `buildingkind.rs`, `currency.rs`, `field.rs`, `forest.rs`, `ground.rs`, `hill.rs`, `household.rs`, `kingdom.rs`, `land.rs`, `lifestyle.rs`, `marsh.rs`, `mountain.rs`, `population.rs`, `resource.rs`, `river.rs`, `road.rs`, `settlement.rs`). Shared types (`Point`, `Polygon`, and the mark tuples `RiverPoint`, `ForestTree`, `MarshReed`, `FieldPlot`) live in `mod.rs`, which re-exports everything.
  - `data/def.rs`: everything about the map files. It holds the `*Def` structs the RON files deserialize into and `DataDef` (all of them together), plus its `impl` that loads, validates and spawns them. It also has `DataError`, the file-name constants and the point-in-polygon helper.
  - `data/households.rs`: `households.ron`, and how the households are made from it.
  - `resources/`: bevy resources (world-wide state, not the game's resources from `resources.ron`, which are entities in `components/resource.rs`). For now game time: `Calendar` (months and speeds from `calendar.ron`), `GameDate` (year, month, day) and `GameClock` (speed in days per second, paused). `Coinage`, what every coin is worth (see Currencies). And `ActionLog`, the record of everything that happened: entries with the date, land, kingdom, settlement, building and `Action`, oldest first, keeping the last `ActionLog::LIMIT`.
  - `systems/`: the systems and their schedules. The tick schedule runs `advancing_date` (`advancing_date.rs`), which moves the date on a day and then runs the `OnDay` schedule (label in `systems/mod.rs`), which runs the daily systems, chained (see [The daily step](#the-daily-step)). Before the first tick, `Simulation::new` also runs `staffing_buildings`, `measuring_efficiency`, `renewing_logistics` and `assessing_demands` once, so a new game opens with staffed buildings and known reserves.
  - `messages/`: bevy messages (`Message`), written with `MessageWriter` and read in bulk later in the tick. `action.rs` → `ActionMessage` (a building and an `Action`, each with its goods: `Consumed` and `Produced` by the building, `Rotted` in a storehouse or lost because it was too full, `Paid { money }` (its workers' wages, all together) and `Retailed { goods, money }` (what the market sold to the town's households that day); build one with `ActionMessage::of`, which drops zero amounts and empty lists). Only those are logged; `recording_actions`, chained after `advancing_date` at the end of each tick, drains them into the `ActionLog`, filling in today's date and the building's settlement, land and kingdom.
  - `view/`: serializable snapshots for the UI, one file per view (`mapview.rs` → `MapView`).
- `src/tauri`: a thin bridge. It owns the `Simulation` and exposes Tauri commands, and runs the clock thread that ticks it in real time.
- `src/ui`: React app (npm workspace). It renders the map as SVG.

## Definitions and states

- `assets/def`: the definitions, which never change during a game, as RON files: the hand-made map (`map.ron`), the economy (`grounds.ron`, `currencies.ron`, `resources.ron`, `populations.ron`, `buildings.ron`) and `calendar.ron`. `map.ron` holds the lands and everything drawn on them as one struct (`MapDef`): `lands`, `rivers`, `mountains`, `hills`, `forests`, `marshes`, `fields`.
- `assets/states/<name>`: what a game starts from, one folder per state, each with its own `start.ron` (the first `date`), `settlements.ron`, `households.ron`, `kingdoms.ron` and `roads.ron` (all required). The game starts from `default`; `--state <folder>` (in dev, `make run STATE=<name>`) starts it from another, e.g. to test a situation. To add one, copy `default` and edit it. A state may leave out settlements, with the roads, households and kingdom capitals that name them. Every state is checked against the definitions when it loads.
- The definitions and the default state are embedded into the Tauri binary with `include_str!`, so rebuild after editing them; a state given by `--state` is read from disk when the game starts. `DataDef::load_dirs(def, state)` loads both from folders, for throwaway checks.
- `DataDef::from_ron` takes a `DataSources` struct with the text of every file; add a field there when adding a definition file (for a state file, to `StateFiles` too), or add a section to `MapDef` for more scenery.

## Time

One tick is one game day. `Simulation::tick()` runs the tick `Schedule` (`advancing_date`). The Tauri clock thread (`run_clock`) runs `speed` ticks a second while unpaused and then emits a `clock` event with a `ClockView`. The start date is in the state's `start.ron` (moving it changes how many `worked_days` farms may have). `calendar.ron` holds the `speeds` (days a second, slowest first) and the `months` (name and days each; no leap years). The UI gets the speeds and the month's name in `ClockView` (`speeds`, `monthName`), and `set_speed` accepts only those speeds. A new game starts on the start date at the slowest speed, paused. Commands: `get_clock`, `set_speed`, `toggle_pause`. In the UI, `TopBarContainer` (`GameTemplate`'s `top` slot, a bar across the full width above the sidebar) shows the date and controls via `useClock`; Space toggles pause and 1, 2, 3, 4 pick the speeds.

## Lands and kingdoms

### Lands and their settlements

A land has **at most one** settlement. The link is a bevy relationship:
`SettlementLocatedIn(land)` on the settlement, which bevy mirrors automatically to
`LandSettlement` on the land. A land with a settlement has the same name as it (checked when loading). The map draws no land names: capitals always show their name, other settlements only while hovered. (`utils/landLabel.ts` still holds the land-name fitting, unused, for when land names come back.)

### Grounds

**Grounds** (`grounds.ron`: `id`, `name`) are what a land is made of: open land, forest, stone and iron deposits. Each land lists the acres of each ground it holds in `map.ron` (`grounds: { "open_land": 51000, … }`, absolute acres, no land total); what it doesn't list it has none of. Grounds never run out. Spawned as entities with `GroundId` and `GroundName`; a land carries `LandGrounds` (ground entity and acres, in `grounds.ron` order).

### Kingdoms

A kingdom (`kingdoms.ron`) holds lands, `LandKingdom(kingdom)` on the land mirrored to `KingdomLands`, and settlements, `SettlementKingdom(kingdom)` mirrored to `KingdomSettlements`. At spawn a kingdom holds every settlement on its lands. A land is held by at most one kingdom, or none (unclaimed). Its capital is `KingdomCapital(settlement)`, mirrored to `SettlementCapitalOf`, and must sit on one of its lands. Views refer to a kingdom with `KingdomRefView` (id, name).

**Kingdoms need each other**, on purpose: Varrow has grain, iron and the port but too little wood, and no stone for its port; Westreach has wood and cattle but grows about half its grain; Thornmark has stone and herds but grows half its grain and cuts too little wood. For now there is no trade at all (see Trade), so they do go hungry; it is to be worked out anew.

### Roads

Roads (`roads.ron`, part of the state) are the routes between settlements, hand-drawn, by land or by sea: two-way links (`from`, `to`), each taking `days` to travel (`RoadDays`), with a `path` of map points between them, on land or at sea (routes to the islands cross the water). The path is only for drawing; how far it is, is its `days`. Nothing travels them for now. Each is an entity with `RoadId` (`"<from>~<to>"`), `RoadEnds([a, b])` (plain settlement entities, not a relationship) and `RoadPath` (both ends plus the path). A pair may be listed only once, either way round. `get_map` sends them as `RoadView.points`; the map draws a smooth curve through them (`roadPath` in `utils/geometry.ts`), faint and dashed, under the names and settlements: earthy over land (clipped to `#land`) and blue over water (clipped to `#water`, everything but the land).

## Economy

### Scale

**Realistic scale**: 1 crop ≈ 1 kg of grain and 1 wood ≈ 1 kg of firewood, a single person's daily need of each. A peasant household needs on average 2.4 crop and 1.4 wood a day. A 100-acre farm harvests 12,775 crop a year with 7 workers (≈125 kg of grain per acre), about twice what their households eat, and 100 acres of forest give 2,800 wood a week to 4 workers. Towns hold over a year of grain after harvest (about one storehouse per 65 households) and start with 240 days of it. Kingsport has 2,323 households, about 7,100 people; the other towns have fewer.

### Currencies

**Currencies** (`currencies.ron`: `id`, `name`, `color`, `value`) are the coins money comes in: gold (100), silver (10) and copper (1, the smallest). Entities with `CurrencyId`, `CurrencyName`, `CurrencyColor` (`#rrggbb`, of its icon) and `CurrencyValue`. Money is never a fraction: a sum is a whole number of the smallest coin (`u64`), and what someone holds is `Coins` (how many of each). The `Coinage` resource counts coins (`worth`), turns a sum into coins (`coins`) and pays exactly, with change (`pay`, then `put` into the receiver's purse); use it for anything that moves money. The UI gets money as `CoinsView[]`, shown with `formatCoins`, or for a treasury with `CoinAmounts` (an icon for each coin).

### Money

**Money**: not a resource; a kingdom's is the coins in its Steward's Office's `BuildingTreasury` (starts from `treasury` in `settlements.ron`, e.g. `{ "gold": 450000, "silver": 400000 }`); systems reach a town's through `KingdomTreasuries` (`systems/helper/kingdom_treasuries.rs`, a `SystemParam`). Wages are paid from it and what the Market sells is paid into it.

### Resources

**Resources** (`resources.ron`: `id`, `name`, `price` of one of it in coins, e.g. `{ "silver": 5 }`, and, if it rots, `rots_a_year`, the share of a stock lost in a year in well-kept storehouses: crop and livestock 0.1, wood 0.02) are what buildings produce, consume, cost and store. Entities with `ResourceId`, `ResourceName`, `ResourcePrice`, `ResourceOrder` (its place in the file, the order the UI lists them in) and, if it rots, `ResourceRot`. An amount of one is `ResourceAmount` (entity, amount).

### Population classes

**Population classes** (`populations.ron`: `id`, `name`, `lifestyles`) are the kinds of households that live in settlements and work their buildings. For now there is only `peasant`, of 1 to 5 people. Entities with `PopulationId`, `PopulationName` and `PopulationLifestyles` (its lifestyles, the most efficient first, and `worst()`).

### Lifestyles

**Lifestyles** (a class's `lifestyles`: `id`, `name`, `color`, `efficiency`, `households`) are how its households can live. `households` lists every size (people) one can have, the same in each lifestyle, with what one that size `needs` each day, as `(resource, amount)` in whole numbers: bigger households need less for each person. `efficiency` is how well its worker works, 1 being a full day's work (it may be higher, so never cap work at 1). From best to worst: `comfortable` (1.05), `modest` (1), `poor` (0.9, about half of modest's needs) and `wretched` (0.25, needs nothing). `color` (`#rrggbb`) is what the UI shows it in. Entities with `LifestyleId`, `LifestyleName`, `LifestyleColor`, `LifestyleEfficiency` and `LifestyleNeeds` (`of(size)`). In code, go through `PopulationLifestyles`.

### Households

**Households** are made when the game loads (`HouseholdsDef::generate` in `data/households.rs`), from the few rules in the state's `households.ron`: a `seed` (the same one always makes the same households) and, for each population class, `sizes` (how common each is), `lifestyle` and `jobless_lifestyle`, `goods` (`least_days` to `most_days` of what a `lifestyle` needs), `coins_up_to` and `jobless` (how many have no job, by settlement). Every place of work in a settlement's buildings gets one, and those without a job come on top, so a town's households follow its buildings. They are entities (`household.rs`): `HouseholdSettlement(settlement)` mirrored to `SettlementHouseholds`, `HouseholdClass`, `HouseholdLifestyle` (a lifestyle of its class), `HouseholdSize`, `HouseholdInventory` (the goods it owns; in the default state 15 to 45 days of its needs), `HouseholdCoins` (its money; up to 3 days' wages), `HouseholdFed` (how much of its needs it had today, 0 to 1), `HouseholdEfficiency` (how well its worker works today: its lifestyle's efficiency if fed in full, falling towards that of the class's worst lifestyle the less it had) and, if it has one, `HouseholdJob(building)` mirrored to `BuildingHouseholds`. One person of each works. A household lives on its own inventory, never on the storehouses: at the end of the day each working one is paid its wage in coins, and every one buys what it lacks at the town's Market, for the best lifestyle it can pay for and the storehouses hold, which is how it lives the next day. The wage is the same for every size, so big households live poorly, and single people, whose wage is a little short of a comfortable day, save on modest days for comfortable ones. One without a job gets nothing: it lives on its savings, then wretchedly until it finds one. That is expected, so it is no warning in the land panel. Towns stock up for what each can buy with its wage. In the default state every place has a household, and 90 households, mostly in the grain towns, have no job on purpose (`jobless`). The UI gets only totals for each town (`HouseholdsView`).

## Buildings

### Kinds of building

**Buildings** (`buildings.ron`) are kinds of building, with the values of one building: `is_need_ground` (if true, `ground` and `acres`; if false, neither), `capacity` and `overflow_loss_a_day` (storage only, see Overflow), `produces` (a list of `(resource, amount)`, one batch or harvest) with exactly one of `per_days` (all year round: a batch every so many days, the time to work a load and haul it into town; a town's buildings of a kind are staggered, not simulated one by one: `BuildingCycle::due` says how many finish each day) or `season` (`(sow: (month, day), harvest: (month, day), harvest_days: 31)`: one crop a year on fixed dates, brought in over `harvest_days` from `harvest`, like the farm), `consumes` (what it uses up each day; not supported together with `season` yet), `workers` (`(population, count, wage)`: how many households of a class one building needs a worker from, and what each is paid a day in coins; for now always what a household of 2 needs to live modestly, 1 gold 1 silver 5 copper, so change it with the prices), `market` (only on the Market, where households shop: the `sales_per_day` one's workers can sell; towns need about one for every 250 households), `stewards` (true only for the Steward's Office, which holds the treasury) and `description` (what it is for, sent as `description` on `BuildingView`; nothing shows it for now). There are no levels or upgrades: a settlement grows by having more of a building. Several kinds may share a ground (farm and pasture on open land), so the player chooses. Spawned as `BuildingKind*` entities whose components say what they do, so systems pick them by query: `BuildingKindGround(ground)` (mirrored to `GroundBuildingKinds`) + `BuildingKindAcres` if it needs ground, `BuildingKindProduces` + `BuildingKindPerDays` or `BuildingKindSeason`, `BuildingKindConsumes`, `BuildingKindWorkers` (`WorkerGroup`s), `BuildingKindCapacity` + `BuildingKindOverflowLoss`, `BuildingKindLogistics` (the Market's sales), `BuildingKindMarketplace` (the Market) only when it has them, and always `BuildingKindDescription`. Everything about a building scales with its count: multiply a kind's values by `BuildingCount` for a building that stands somewhere (`daily_needs` and `workers_needed` take the count). RON files are parsed with implicit `Some`, so optional fields are written plainly.

### A settlement's buildings

**Settlement buildings** (`settlements.ron` → `buildings: [(kind: "farm", count: 240), …]`): what a settlement has built, as a count of each kind (`count` defaults to 1). A seasonal building may have `worked_days`, the full days of work already done on the crop growing when the game starts (at most 93 for farms on 1 January; left out, nothing was sown). Any building may have `enabled: false` (`BuildingEnabled`, on if left out): turned off, it does none of its work (its efficiency is 0) and uses up nothing, but its workers keep their job and wage, and a steward's office still holds its kingdom's treasury. In the default state the steward's offices and the port are off; they have nothing to do yet anyway (see Trade). One entry per kind (raise its count instead), exactly one storage building with `reserve_days` (the Storehouse, which keeps its town's reserves: how many days of the town's needs; each town has its own, as `BuildingReserveDays`, meant for the player to adjust during the game, though nothing changes it yet), a Steward's Office if and only if it is a kingdom's capital, a Market (not checked, but without one its households can't buy anything and end up wretched), and those that need ground may not together take more acres of a ground than the land holds (checked when loading); leave ground free. Each entry is one entity: `BuildingSettlement(settlement)` mirrored to `SettlementBuildings` (in file order, which is also the order workers are sent: the Carters' Yard first, then farms, then fuel), `BuildingOfKind(kind)` mirrored to `BuildingKindBuildings`, `BuildingCount`, `BuildingEnabled`, `BuildingStaff` (households working there out of needed), if its kind has `per_days`, `BuildingCycle` (the day of the cycle and the work done on each of its last days; a new game starts mid-cycle) and, if it has a season, `BuildingCrop` (`Resting`, `Growing { worked }` or `Harvesting { grown, days }`); the market carries `BuildingLogistics`, and the storehouse its town's books: `BuildingReserveDays`, `BuildingNeeds`, `BuildingReserves`, `BuildingProvisions` and `BuildingDemands`.

### Construction

**Construction**: there is none. What the player could do to build more of a building (only the Market), with its materials, builders and costs, was removed, to be worked out anew from zero. A `BuildingCount` never changes during a game.

### Stockpiles

A settlement's goods are held by its storage buildings, not by the settlement. Each building whose kind has `capacity` carries a `BuildingStockpile` (amount by resource entity), starting from its `stockpile` in `settlements.ron` (`(kind: "storehouse", count: 8, stockpile: { "crop": 200000 })`, for the whole count; only storage buildings may have one). Buildings hold no goods of their own: they take what they use straight from their town's storehouses and put what they make straight into them, at once and for free (through `KingdomStores`: `withdraw` and `store`). They take all of it, see Overflow.

### The daily step

Every day `OnDay` runs, in order:

1. `sowing_fields`: seasonal buildings begin a crop on their sowing date; one that isn't there that day waits for the next.
2. `feeding_households`: each household uses up its needs from its inventory, and the smallest share it had of any need becomes its `HouseholdFed` and sets its `HouseholdEfficiency`.
3. `staffing_buildings`: households keep their job from day to day, and those without one fill the empty places in list order; the workers of a farm at rest stay, and are paid.
4. `measuring_efficiency`: each building that produces, stores or sells goods gets the average `HouseholdEfficiency` of its workers as its `BuildingEfficiency`.
5. `renewing_logistics`: how much the Market can sell today.
6. `rotting_stockpiles`: goods in storehouses rot: a day's part of `rots_a_year`, divided by the storehouses' share of workers times their efficiency, at most 5 times as fast; fractions are kept in `BuildingRot`; and what lies outside is lost, see Overflow.
7. `consuming_resources`: a building with workers uses up what it consumes, in list order, but leaves a day of what the town's households buy; the smallest share it had of any need scales its `BuildingEfficiency` for the day.
8. `producing_resources`: each building adds a day's work, its share of workers times its `BuildingEfficiency`; the buildings whose turn it is make their batch times the share of the full work done over their last `per_days`; a crop grows with the season's work and from its harvest date comes in over `harvest_days`, each day's part times that day's work (what isn't cut is lost); it goes into the storehouses: hunger and poor or missing workers shrink output, they never delay it.
9. `assessing_demands`: each storehouse sums its town's daily needs, what its working households can buy with their wages and what its buildings consume, keeps `reserve_days` of them as `BuildingReserves`, plus the days until the next harvest for a seasonal resource (during a harvest, until it is all in), and posts what it is short of that in `BuildingDemands`.
10. `paying_wages`: every building pays its own workers their wage from its kingdom's treasury, all or nothing, starting from another building and household each day.
11. `shopping_households`: each household, with or without a job, buys what it lacks for the best lifestyle it can, at the Market, from all the storehouses hold, as far as its workers get; the money goes to the kingdom's treasury. The Market's own workers shop first, so a busy market doesn't starve itself; then everyone buys enough to live poorly before anyone buys more, so too small a Market makes people poor before it makes them wretched.

Without a Market households still take up the best lifestyle their own goods allow; one that can afford none takes the worst.

### Overflow

**Overflow**: storehouses take in everything, past their capacity too. What doesn't fit lies outside, where `overflow_loss_a_day` of it (0.05: half is gone in two weeks) is lost each day in `rotting_stockpiles`, whatever the goods, also stone and ore, which never rot indoors. `overflow()` says what lies outside: the town's surplus first, the same share of each good's, as what it needs until the next harvest (`BuildingProvisions`) is kept indoors as long as that fits. Losses are logged as `Rotted`, which the UI calls "Lost"; `overflowLosses` on the building gives what is lost a day. In the default state Emberfell (wood) and Graylake (stone) make far more than they use and are over capacity all year; Brightvale is for about 15 days after the harvest. With a quarter fewer storehouses the grain towns lose 15 to 22% of their crop, rot included, and with half, people in the towns without much farmland go hungry.

### History

**History**: every building carries `BuildingHistory`, a `BuildingDay` for each of the last 365 days (made, used, rotted, sold, money, how much of its logistics it used, efficiency and change in stock). It starts empty, so a new game shows totals only for the days played. Days are added at the end of each tick by `recording_history` (after `recording_actions`, from the day's log entries). Only the UI reads it: `get_building_stats(settlementId, days)` → `BuildingStatsView[]` totals the last `days` days.

### Supply

**Supply** (`SupplyView`, `supply` on the settlement row): for each good a town uses, whether it makes enough, all a day: `uses` (`BuildingNeeds`; `householdUses` is its households' part) and `makes` (what its buildings make at today's work, a harvest spread over the year). The UI calls it "short" below 90% of what it uses.

### Logistics

**Logistics**: `BuildingLogistics` (`capacity`, `used`) is how much a building can still handle today. Anything that uses it must check `left()` and add to `used`. Only the Market has it, as goods: `sales_per_day` times its count, share of workers and efficiency, spent on what households buy. Buildings have no active or inactive status: they work as well as their staff, efficiency and supplies allow, and not at all without workers.

### Trade

**Trade**: there is none, within a kingdom, between kingdoms or overseas: what the Steward's Office, the Port and the Carters' Yard did was removed, to be worked out anew from zero. All three still stand, with their workers and wages, but the office only holds the treasury and the other two do nothing. Nothing moves goods between towns. Towns still post what they are short of (`BuildingDemands`), which nothing fills. `KingdomStores` (`systems/helper/kingdom_stores.rs`, a `SystemParam`, not a system) is how systems look into and move goods in storehouses; use it for new ones.

## Map scenery

- Rivers (`map.ron` → `rivers`) are hand-drawn too: `id`, `name` and a `path` from source to mouth of `(x, y, width)` points, so a river can be thin in the mountains and wide at the coast. Every point is on land except the last (the mouth), which should reach into the sea or a lake, and the first, which may sit in a lake the river flows out of; the map clips rivers to the land, so they end at the shore. Each is an entity with `RiverId`, `RiverName` and `RiverPath`; `get_map` sends them as `RiverView.points`, and the map draws them as a filled outline (`riverPath` in `utils/geometry.ts`), above the land and under borders and roads. For now they are scenery only.
- Mountains (`map.ron` → `mountains`) are hand-placed scenery: `position` (the middle of the foot, on land), `width` and `height`. Each is an entity with `MountainPosition` and `MountainSize`, with no id since nothing refers to one. `get_map` sends them sorted back to front as `MountainView`, and the map draws each as a shaded triangle (`mountainPaths` in `utils/geometry.ts`) over roads and under names. Keep them where the land is high, with one just above the source of each river that rises in the mountains (lowland streams rise below a hill).
- Hills (`map.ron` → `hills`) are like mountains but lower and rounded: `position`, `width`, `height`; entities with `HillPosition` and `HillSize`, drawn as humps (`hillPaths`) behind the trees. Use them for high ground below mountain height (Thornmark, Greyspire's foothills, the hill above each lowland stream's source).
- Forests (`map.ron` → `forests`) are scenery too: patches with `id`, `name`, `kind` (`Broadleaf`, the default, or `Pine`; component `ForestKind`) and `trees`, each tree `(x, y, size)` (foot of the trunk, on land, and height). Each patch is an entity with `ForestId`, `ForestName` and `ForestTrees`; `get_map` sends them as `ForestView`, and the map draws every tree as a small round or pointed icon (`treePaths` / `pinePaths` in `utils/geometry.ts`), back to front, under the mountains. Keep trees off rivers, roads and mountains, with a clearing round each settlement.
- Flat marks, all scenery, each a patch with an `id` and a list of marks on land: `marshes` (`reeds`, `(x, y, size)`; `MarshId`, `MarshReeds`) and `fields` (`plots`, `(x, y, width, height, angle)`, centre and turn in degrees; `FieldId`, `FieldPlots`). The map draws each kind as one path (`reedPaths`, `fieldPaths`) on the land, under rivers and roads. They hint at the land: reeds on marsh, fields on farmland.
- Scenery marks (trees, reeds, plots) were laid out once by a script and saved as plain coordinates.
- Lakes are `holes` in a land's territory polygon (Gray Lake in Thornmark): the map cuts them out, so the water shows through, with a shoreline like the coast.

## Views and commands

- Land views embed `grounds: LandGroundView[]` (id, name, acres, `usedAcres` by the settlement's buildings, and the `BuildingKindRefView`s that stand on it). Settlement rows (`get_settlements`) embed `buildings: BuildingView[]` (kind, `count`, `enabled`, acres, capacity, its own `stockpile` if it stores, `demands` (the storehouse's), `overflowLosses`, `retails` (the Market), `treasury` (the steward's office), `production` (`ProductionView`: the next batch, harvest or day of harvest: days left, how many are ready, the expected yield and, if seasonal, the date), `workers`, `staffAssigned`/`staffNeeded`, `description`), `households: HouseholdsView` (count by class and lifestyle, people, employed and the goods and coins they own) and `stockpile: StockpileView`, the total of its storage buildings (`StockpileView::of_settlement`). The map's `SettlementView` carries none of that: `get_map` stays static. Screens that show changing state pass `useDay()` to `useLoad` as its `refreshKey`, so they refetch as days pass (at most once per clock event); the map screen reloads only `get_settlements` that way, for the land panel.
- Each UI screen has its own Tauri command and view (`get_map` → `MapView`, `get_lands` → `LandRowView`, `get_settlements` → `SettlementRowView`, `get_kingdoms` → `KingdomRowView`). `get_action_log(landId)` → `ActionLogEntryView[]` gives one land's log, newest first (the last `ACTION_LOG_LIMIT`, in `src/tauri`); the settlement page shows it in its Log section (`ActionLogList`, grouped by date), loaded by `useActionLog`, which refetches when the land changes and as days pass. The settlement page shows what each building did (`get_building_stats`, loaded by `useBuildingStats`) over the time range picked beside the name (`TimeRangeFilter`; `constants/timeRanges.ts`: day, week (default), month, 3 months, year). Dynamic state should go out as small per-tick updates later.

## UI

### Screens

`MainContainer` renders `GameTemplate`, with `TopBarContainer` across the top, `LeftSideBarContainer` in the left sidebar below it and the active screen in the center. The screen list is `constants/screens.ts`. Each screen has its own sim call and its screen container loads it with `useLoad` (`hooks/useLoad.ts`), showing `LoadStatusContainer` until it arrives. `useLoad` is stale-while-revalidate: it keeps each call's last result in memory, shows it at once when the screen reopens, and always refetches, swapping in the new data when it lands. Pass it a module-level service function (it is the cache key): the map screen calls `get_map`, Kingdoms `get_kingdoms`, Lands `get_lands`, Settlements `get_settlements`. `MainContainer` loads nothing. List screens use `PageTemplate` and a shadcn `Table`.

### Land panel and settlement page

The map's `LandPanel` answers one question, is this town doing well and if not, why: the share of households with a job, how they live as one bar (`LifestyleBar`), the treasury in short (`CoinAmounts`), each good the town uses with what its buildings make (`SupplyList`, with a verdict from `supplyVerdict`), one line for each building that stores, makes or sells something, with what the player should notice about it (`buildingStatus` in `utils/settlement.ts`: what holds it back, such as storehouses too full and losing goods, a market short of goods or sellers, or else how it is doing; problems stand out), and last, under Notice, the warnings (`settlementWarnings` in `utils/settlement.ts`, none when all is well). A settlement with warnings also has a small yellow sign on the map (`WarningMark`), so `MapContainer` works them out for every town, from `get_all_building_stats`. The panel has no time range: it always looks at the last week. Everything else about a town, such as each good in store with its change and days left (`storeRows`), goes on its page (`SettlementContainer` → `SettlementDetails`), opened by the panel's "Full details" or a row of the Settlements table; `MainContainer` holds which one is open. What concerns the whole kingdom goes on the Kingdoms screen.

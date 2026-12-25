# Archipelago — Improvement Catalog and Release Plan

Written 2026-12-14 against v0.2.8; updated with v0.2.9. Companion to [DESIGN_BIBLE.md](DESIGN_BIBLE.md).

This file is the backlog we work down. Tick a task when it ships, add the version next to the
release heading, and add new findings to the catalog at the bottom rather than to chat.

## Release rules

1. **Every release is immediately testable.** It ships something new you can see or do within
   two minutes of launching, as an AppImage in `~/Applications/` and a GitHub release.
2. **Every release has a "Test it" block.** The same steps go into the GitHub release notes and,
   from R01, into the in-game *What's New* panel.
3. **Invisible work rides along.** Refactors, performance and framework changes only ship
   attached to a visible change in the same release.
4. **Old saves keep loading.** New save fields get defaults; a v0.2.8 fixture save is loaded in
   the test suite from R01.
5. **The standing checklist in `AGENTS.md` applies**: version bump, README and screenshots,
   `./scripts/check-readme-sync.sh`, commit, tag, push, local AppImage.
6. **From R02, the contact sheet is reviewed** against the on-model checklist in the Design
   Bible before tagging.

Sizes: **S** part of a session, **M** about one session, **L** two or more. An L release may
ship as two halves, each still testable on its own.

## Sequence at a glance

| # | Release | Track | Size | Needs | What you get to test |
| :-- | :--- | :--- | :-- | :--- | :--- |
| R00 | A Name of Its Own (v0.2.9 and v0.2.10, shipped) | Identity | S | — | The game is Archipelago; own tier and pack names; three new radio tracks |
| R01 | War Means War, with Paving and Polish (v0.2.11, shipped) | Conflict, feel | L | — | Soldiers destroy enemy buildings; enemies fight back; surrender terms; Cobbled Roads; snapped road drawing; paused badge; double-click select |
| R20a | Age of Manufactories, first half (v0.2.12, shipped; pulled forward by D8) | Era | L | — | Notables between Guildfolk and Digital Citizens; glass, print, clocks, coffee; University; Musketeers; What's New |
| R23a | Age of Steam, first half (v0.2.13, shipped; pulled forward by D8) | Era | L | R20a | Machinists; coal, engines, power looms, gas light, tins; Market Hall; Paddle Steamer |
| R18a | The Chronicle, first half (v0.2.14, shipped; pulled forward) | Goals, story | M | R23a | A calendar that moves with the ages; letters with choices; a 23-step milestone chain with rewards; the Chronicle window |
| R18b | The Charter, second half (v0.2.16, shipped) | Goals | M | R18a | A title screen; charters (ways to win) with progress and the Crown's verdict; the Great Lighthouse wonder |
| R19a | Storms and Drought (v0.2.17, shipped; pulled forward) | Stakes, story | M | R18a | Weather spells: rain, storms, drought; battered ships, havens and the lighthouse's light; bad-news letters for every age |
| R16a | Dusk, first half (v0.2.18, shipped; pulled forward) | Immersion | M | R19a | A ten-minute day and night; lit windows; the Great Lighthouse's beams at night; hold-afternoon option |
| R19b | Fire (v0.2.20, shipped; pulled forward) | Stakes, story | M | R19a | Fires that break out and spread; the Fire Watch and the Well; a fire alert that flies to each fire; four fire letters |
| R19d | Pirates off the point (v0.2.23, shipped; pulled forward) | Threat from the sea | S | R17a | A pirate sloop that takes a toll until a harbour battery, watchtower or ships drive her off |
| R17b | The Cathedral and the Guildhall (v0.2.24, shipped) | Monument, civic depth | M | R17a | A cathedral raised in four paid stages with scaffolding, a crane and bells; a guildhall that speeds its workshops |
| R17a | Gardens (v0.2.22, shipped; pulled forward) | Beauty, cosiness | S | R19c | Shade trees, hedges, flower beds, a fountain and a statue; beauty raises a street's taxes |
| R19c | Fever (v0.2.21, shipped; pulled forward) | Stakes, story | M | R19b | Households fall ill and pay no taxes; the Physician's House and the Bathhouse; yellow flags; four fever letters |
| R11a | The Ledger, first half, and feasts (v0.2.28, shipped) | Interface, cosiness | L | R19d | Saves grouped by realm with your own under a seal; a one-row top bar; Stores; a build menu that grows with the ages; a proclamation for each new age; feasts at the Marketplace; five letters for the last age |
| R11b | Good Neighbours (v0.2.30, shipped) | Interface, story | M | R11a | Neighbours who ask for help; the Neighbours window and the goods guide redrawn; villagers who talk about what is going on; notices that keep clear of open panels |
| R20b | Age of Manufactories, second half (v0.2.19, shipped) | Era, stakes | M | R20a, R19a | The Observatory with a weather forecast; the East Indiaman, which raises trade income; a comet letter and two milestones |
| R24a | The Electric Age, first half (v0.2.15, shipped; pulled forward) | Era, story | L | R23a, R18a | Engineers between Machinists and Digital Citizens; copper, electric light, wireless, trams, picture houses; the Airship; four letters and four milestones |
| R02 | Golden Hour | Look | M | — | Sky, shadows, depth; people at human scale; muted palette |
| R03 | Own Greens | Look | M | R02 | Our own trees, rocks and reeds swaying in the wind; no downloaded models left |
| R04 | Timber and Tile | Look | L | R02 | New surfaces; rebuilt houses for four tiers; yards instead of slabs |
| R05 | Kit of Parts | Look, framework | L | R04 | Every workshop rebuilt on-model; icons that match the models |
| R06 | Work Yards and Harbour | Look | M | R05 | Civic, harbour, military and later-era buildings; restyled ships |
| R07 | Living Islands | World | L | — | Varied islands, real mountains, blended terrain, seeds |
| R08 | Every Island a Ledger | Economy | L | — | Goods live on islands and must be shipped |
| R09 | Trade Routes | Economy | M | R08 | Cogs sail routes by themselves; trade happens at harbours |
| R10 | Shore and Sea | Look | M | R02 | Foam, waves, wakes, depth colour |
| R11 | The Ledger | Interface | L | R05 | Icon costs, trends, one inspector, statistics |
| R12 | Fertile Ground | World, content | L | R07, R08 | Climates, fertilities, bread and leather chains |
| R13 | Roads and Squares | Look, economy | M | R04 | Connected roads, cobble upgrade, bridges |
| R14 | Raising the Frame | Feel | M | R05 | Buildings are built in stages by builders |
| R15 | Honest Coin | Economy | M | R08 | Debt, happiness, taxes, things to spend gold on |
| R16 | Dusk | Immersion | M | R02, R04 | Day cycle, lit windows, lanterns, soft smoke |
| R17 | Guild Age Complete | Content | M | R05 | More civic buildings, ornaments, a real tech tree |
| R18 | The Charter | Goals | M | — | Title screen, milestones, chronicle, ways to win |
| R19 | Fire and Fever | Stakes | M | R15 | Fires, illness, storms, events with choices |
| R20 | Age of Manufactories | Era | L | R05, R12 | A new tier between Guildfolk and the later ages |
| R21 | Small Lives | Immersion | M | R02 | Better figures, animals, market life |
| R22 | Corsairs and Crowns | Conflict | L | R01, R09 | Pirates by sea, warships, rivals with real towns |
| R23 | Age of Steam | Era | L | R20 | Coal, steam, gas lamps, airships |
| R24 | Electric and Digital | Era | L | R23 | The Digital Age reworked to fit the same town |
| R25 | Landfall 1.0 | Polish | L | all | Tutorial island, settings, performance, platforms |

Versions: R00 was v0.2.9 and v0.2.10, R01 was v0.2.11, R20a was v0.2.12, R23a was v0.2.13, R18a was v0.2.14, R24a was v0.2.15, R18b was v0.2.16, R19a was v0.2.17, R16a was v0.2.18, R20b was v0.2.19, R19b was v0.2.20, R19c was v0.2.21, R17a was v0.2.22, R19d was v0.2.23, R17b was v0.2.24, polish fix v0.2.25 (steady 4096-texel shadow cascades & wrapped title menu buttons), v0.2.26 (animated Cathedral masons & crane + visible Fire Watch brigade, water jet & extinguished-flame fix), v0.2.27 (Windows Setup installer + zip, macOS arm64 & Intel .app DMGs, native CoreAudio/WASAPI stereo mixer & platform-aware updater), R11a was v0.2.28, polish fix v0.2.29 (example addresses in Villager minds), R11b was v0.2.30, then one patch version per release. Minor bumps mark milestones:
v0.3.0 at R06 (every visual original and on-model), v0.4.0 at R09 (islands and trade matter),
v0.5.0 at R19, v1.0.0 at R25. After R06 the tracks are independent, so the order can be
changed freely as long as the "Needs" column is respected.

---

## R00 — A Name of Its Own (v0.2.9 and v0.2.10, shipped 2026-12-14)

**Why.** The game is called Archipelago and should not borrow any other game's names.

- [x] **ID-01** The game is "Archipelago" in the window title, menus, desktop entry, README,
  release titles and documentation. No other game is named anywhere in the product, the packs,
  the code or the docs.
- [x] **ID-01b** Tier display names are Founders, Homesteaders, Townsfolk, Guildfolk and Digital
  Citizens; the dwelling is the House. Tier ids are unchanged.
- [x] **ID-01c** Packs renamed to `01_dawn` (`dawn`, "Dawn of the Archipelago") and
  `02_forge_and_academy` (`forge_academy`). Legacy pack ids in old saves are mapped
  (`registry.rs`, `canonical_pack_id`), and the base pack is found by load order, not by id.
- [x] **QA-05** Loading a save rebinds it to the installed packs (`Simulation::rebind_registry`),
  so older saves show current names, descriptions and balance. Covered by a test.
- [x] **BUG-03** Content synced by an older build no longer overrides the packs and assets
  bundled with a newer build (`updater.rs`, `sync_is_current`).
- [x] **AUD-01a** Rejoicing, Rising Moon and Lament for a Warrior's Soul join the radio playlist
  (ten tracks). Battle, Victory and Defeat are bundled and wait for R01.
- [x] **ID-01d** (v0.2.10) Tier names confirmed by Andrei. The Diplomacy panel showed a rival's
  tier by its internal id ("merchants"); it now shows the display name. A test pins the ladder.

**Test it.** Launch the new AppImage: the window is titled "Archipelago". Load a save from
v0.2.8 and hover the population figure: the tiers read Founders, Homesteaders, Townsfolk,
Guildfolk. Open Packs: "Dawn of the Archipelago" is the locked base pack. Open Audio and skip
through the radio: ten tracks, three of them new. In v0.2.10, open Diplomacy: each discovered
culture's line reads "Pop … (Guildfolk)" rather than "(merchants)".

## R01 — War Means War (v0.2.11, shipped 2026-12-14)

**Why.** In a v0.2.8 Continental save examined on 2026-12-14, the player is at war with a rival
culture and has a Contor, an Archery Range, three Watchtowers and fourteen soldiers on that
culture's island. All eleven of its buildings are at 250 of 250 health. The causes:

- There is no order to attack a building. `CommandUnitsAttack` takes a unit id only
  (`sim.rs:72`), and right-click only recognises enemy units (`input.rs:196`).
- Nothing ever reduces a building's health. The only damage sites are unit hits
  (`sim.rs:1770`, `sim.rs:3460`).
- A culture owns exactly one unit, a trade ship. In that save it had already been sunk, so
  nothing attackable was left.
- Watchtowers only treat Corsair Raiders as hostile (`sim.rs:1693`), and culture-owned buildings
  are skipped by the behaviour pass (`sim.rs:1700`), so neither side's towers fire.
- War has no other effect beyond blocking trade and lowering attitude by 40 (`sim.rs:1337`).

**Tasks**

- [x] **MIL-01** Attack-building order: `SimCommand::CommandUnitsAttackBuilding`,
  `UnitOrder::AttackBuilding`, right-click on a hostile building with a red hover outline, units
  path to an adjacent tile. Damage against buildings per profession from TOML
  (`building_damage_mult`; melee 1.0, crossbow 0.35 by default).
- [x] **MIL-02** Damage and destruction: health bar when damaged, smoke below 60%, fire below
  30%, removal at zero with tiles freed and rubble for a minute (our own mesh), gold looted from
  the culture's treasury.
- [x] **MIL-03** Hostility by faction: towers on both sides shoot units of anyone they are at
  war with; culture-owned buildings run their behaviours.
- [x] **MIL-04** Garrison: a culture at war musters militia and crossbowmen from its Contor,
  scaled by its population and treasury with a cap, defends its town and counter-attacks your
  buildings on its island. In peace it rebuilds.
- [x] **MIL-05** Outcome: destroying the Contor ends the war with a choice of tribute per minute
  or annexing the island. Unprovoked attacks lower every other culture's attitude. Peace
  reparations scale with the damage done.
- [x] **MIL-06** Diplomacy panel tells the truth: what war does, enemy buildings left, garrison
  size. Minimap marks hostile units and buildings.
- [x] **MIL-07** Raiders use the same order to damage buildings in Skirmish mode, and the two
  camp raiders no longer spawn in Peaceful mode (`sim.rs:372`).
- [x] **BUG-01** Behaviour cooldown is read from and written to the wrong building: `b_views`
  is filtered but indexed into the unfiltered list (`sim.rs:1696`, `sim.rs:1743`).
- [x] **AUD-01b** Wire the three combat cues already in `assets/sounds/`: Battle plays while
  your units are fighting; Victory and Defeat play on capitulation and on losing your last
  Contor.
- [x] **BUG-02** Content sync is ignored inside the AppImage: `AppRun` exports
  `ARCHIPELAGO_PACKS_DIR`, which `resolve_packs_dir` checks before the synced folder
  (`main.rs:38`, `scripts/build-appimage.sh`). *Shipped in v0.2.12: `AppRun` now exports
  `ARCHIPELAGO_BUNDLED_PACKS_DIR`, checked after the synced content.*
- [x] **QA-01** *What's New* panel on the first launch of a new version, showing the release's
  "Test it" steps. *Shipped in v0.2.12 (`whats_new.rs`; reopen from the Game Menu).*
- [ ] **QA-02** A real v0.2.8 fixture save under `crates/sim_core/tests/fixtures/` with a load
  and rebind test (R00 tests this with a synthesised legacy save).
- [x] Simulation tests for the attack order, destruction, garrison, surrender terms, raiders and
  loading saves from before this update.

Notes on what shipped:

- Buildings now have hit points from their definitions (`max_hp`, 500 by default; Contor 2,400)
  and units a `building_damage_mult` (crossbows 0.35). Older saves are rescaled on load.
- A culture's Contor is not removed at zero: the culture surrenders, and the Diplomacy panel
  offers tribute (it becomes a Vassal) or annexation (its buildings and treasury become yours).
  This settles decision D7 by offering both.
- The player's last Contor cannot be lost outright yet; it stays as a ruin and is repaired once
  the attackers are gone. Real defeat arrives with GOAL-05.
- Buildings left alone for 20 seconds are repaired at about one percent a second.
- Raid waves now land on the player's own island (they used island 1 regardless of the map).
- Still open from this release: QA-02 (BUG-02 and QA-01 shipped in v0.2.12).

**Test it.** Load a save in which you are at war and have soldiers on the rival's island.
Box-select them and right-click the rival's Marketplace. Expect a health bar that drops, smoke,
then flames, then rubble; their militia come out and their Watchtower shoots; battle music
starts. Bring their Contor down and choose tribute or annexation in Diplomacy.

### Paving and Polish (same release, from Andrei's notes of 2026-12-14)

- [x] **UI-10** A slate-blue pause badge floats over any building whose production is paused,
  like the warning triangle for missing roads.
- [x] **UI-11** Double-clicking a unit selects every unit of that type in view.
- [x] **UI-12** Roads are drawn by dragging: the run snaps to a straight line or one neat
  corner, forgives a one-tile wobble, and previews tiles and cost before release.
- [x] **ECO-10** Cobbled Road: 3 gold and 1 Stone a tile, laid new or over a Dirt Road, about a
  quarter faster for carts and people. Dirt Roads now look like trodden earth.
- [x] **BUG-04** Harvesters and gathering Villagers work at the edge of a deposit or tree
  instead of standing inside it.
- [x] **ART-34** Sheep wander and graze inside the Sheep Farm's fold (first of the animals
  planned in R21).

**Test it.** Pause a workshop and look for the badge. Double-click a Crossbowman. Pick Dirt
Road, press, drag and release. Pick Cobbled Road and drag it over a Dirt Road. Zoom in on an
Iron Ore Mine and on a Sheep Farm.

## R02 — Golden Hour

**Why.** The biggest look gain for the least work, with no new assets: light, camera,
proportion and colour constants (Design Bible sections 4 to 7).

- [ ] **ART-01** Lighting to the afternoon key: sky with horizon, environment light, ambient
  occlusion, tuned shadow cascades, lower ambient, bloom on emissive only, colour grading, fog
  as aerial perspective (`main.rs:153`, `main.rs:200`, `main.rs:228`).
- [ ] **ART-02** Graphics quality in the Game Menu (Low, Standard, High), saved with the UI
  settings. Low is today's pipeline, for weaker machines among the testers.
- [ ] **ART-03** Narrow field of view with a toggle back to the current view (decision D3) and
  a closer default framing.
- [ ] **ART-04** Figures to 0.42 tile and six heads tall (`entity_render.rs:153`); selection
  rings and click radius adjusted so they stay easy to pick.
- [ ] **ART-05** `palette.rs` holding the Bible palette; terrain colours
  (`world_render.rs:854`), water and house tiers moved onto it. Tier colours read from
  `tiers.toml`, whose `roof_color` and `wall_color` are ignored today (`building_art.rs:441`).
- [ ] **ART-06** Workshop walls stop using the pack `color`; it becomes the accent on awnings,
  banners and signs (`building_art.rs:455`).
- [ ] **QA-03** Contact-sheet mode in `showcase.rs`: fixed cameras and light keys plus a
  line-up of every building, written to `assets/screenshots/contact/`.

**Test it.** Load any save. People now fit through doors, shadows ground the buildings, and
the horizon has a sky. Switch Graphics between Low and High in the menu to compare.

## R03 — Own Greens

**Why.** Trees are the most-repeated object on screen and the last downloaded visuals.

- [ ] **ART-07** `nature_art.rs`: broadleaf, birch and pine with four or five shapes each,
  bushes, reeds, rocks and water lilies, all generated, with top-light vertex gradients.
- [ ] **ART-08** Wind sway for foliage, driven by the simulated wind.
- [ ] **ART-09** Felled tiles show stumps; regrowth shows saplings (`tree_regrow_timer`).
- [ ] **ART-10** Our own cart, ruin and rubble meshes. Delete `assets/kaykit/`. README licence
  section states that all visual assets are original.
- [ ] **PERF-01** Nature uses shared meshes and materials per variant instead of one glTF scene
  per tile (`world_render.rs:491`).

**Test it.** Start a new Standard map. Forests look like one family with the terrain and sway
in the wind. Place a Woodcutter and watch stumps appear, then saplings.

## R04 — Timber and Tile

- [ ] **ART-11** Surface library v2 in `textures.rs` at 512 px, painted rather than noisy:
  plaster, boards, logs, fieldstone, ashlar, brick, thatch, clay tile, slate, shingle, cobble,
  dirt, canvas. Templates in `assets/templates/` re-exported.
- [ ] **ART-12** Part meshes with world-scaled UVs replace the scaled unit cube
  (`building_art.rs:228`); roofs gain overhang and bargeboards.
- [ ] **ART-13** Timber frames as geometry: posts, rails, braces, plaster infill.
- [ ] **ART-14** No plinth slab (`building_art.rs:494`). Each building gets a yard that blends
  into the ground, and its door faces the nearest road instead of `id % 4`
  (`building_art.rs:468`).
- [ ] **ART-15** Houses rebuilt for Founders, Homesteaders, Townsfolk and Guildfolk, three variants
  each, growing in storeys as the Bible's housing ladder describes.
- [ ] **ART-16** Weathering by vertex colour: darker base, soot under chimneys, moss on north
  roofs.

**Test it.** Load a developed save and visit the home town: four house tiers side by side,
brick and tile the same size on every part, no grey slabs.

## R05 — Kit of Parts

**Why.** Today each building's look is a hand-written Rust function chosen by id
(`building_art.rs:504`), its icon is hand-painted by id (`ui_art.rs:356`), and a pack building
falls back to a box with a gable (`building_art.rs:1420`). Every later content release needs
buildings to be cheap to add.

- [ ] **FW-01** `visual` block in `buildings.toml`: body, storeys, wall and roof material,
  signature element, yard props, sign accent. Loader and validation in `registry.rs`.
- [ ] **FW-02** `building_kit.rs` assembles and bakes one mesh per building. Archetype defaults
  give any pack building an on-model look without a `visual` block.
- [ ] **FW-03** Build-card icons are rendered thumbnails of the kit model; the hard-coded icon
  list goes (`ui_art.rs:106`).
- [ ] **ART-17** Gathering, food and processing buildings ported to the Bible's function
  silhouettes.
- [ ] **FW-04** `docs/MODDING_VISUALS.md` and a README section.

**Test it.** Every workshop has its signature element and a hanging sign in its accent colour;
build cards show the same building you then place.

## R06 — Work Yards and Harbour (v0.3.0)

- [ ] **ART-18** Civic, market, harbour and military buildings on the kit; stalls show goods.
- [ ] **ART-19** Ships restyled: curved tarred hulls, sails that fill with the wind, pennants.
- [ ] **ART-20** Digital-era buildings restyled as retrofits of the same town.
- [ ] **ART-21** README screenshots replaced from the contact sheet. Milestone: every visual is
  original and on-model.

**Test it.** Sail a Cog past your harbour at the afternoon key; nothing on screen predates the
Design Bible.

## R07 — Living Islands

**Why.** Elevation is a radial falloff, so every island is a dome with mountains at its exact
centre (`world.rs:320`, `world.rs:345`), drawn as one oversized cone per tile
(`world_render.rs:614`). All biomes share one tinted texture (`world_render.rs:175`).

- [ ] **WLD-01** Elevation from layered noise and island archetypes (crescent bay, twin hills,
  ridge spine, atoll, cliff coast). Generator version stored in the save; existing saves keep
  their terrain.
- [ ] **WLD-02** Mountains become part of the terrain mesh; cone props removed; rock by slope,
  snow by height.
- [ ] **WLD-03** Terrain blend shader: grass, dry grass, forest floor, dirt, sand and rock.
- [ ] **WLD-04** Deposits drawn as geology: quarry face, ore streaks, salt flats.
- [ ] **WLD-05** Real fog of war: unexplored sea is chart parchment, not dimmed terrain.
- [ ] **PERF-02** Terrain in 32 × 32 chunks, so revealing fog or laying a road no longer
  rebuilds the whole map mesh (`world_render.rs:390`).
- [ ] **GOAL-01** New-game dialog with a seed field and a random seed, map size and number of
  rival cultures. Today the first map is always seed 1503 (`main.rs:121`) and later ones follow
  a fixed chain (`hud.rs:1540`).

**Test it.** Generate three maps from three seeds and compare island shapes. Load an older
save: same coastlines, but the mountains are now landscape.

## R08 — Every Island a Ledger

**Why.** Goods sit in one global store (`sim.rs:168`), so the second island you settled shares
stock with the first instantly and ships carry nothing but fish (`sim.rs:3314`).

- [ ] **ECO-01** Stock per island, with migration that puts an old save's goods on the home
  island.
- [ ] **ECO-02** Storage capacity from Contors plus a new Storehouse; overflow stops production.
- [ ] **ECO-03** Cogs load and unload at a Contor by hand.
- [ ] **ECO-04** Costs, upkeep and household consumption draw from the island they are on.
- [ ] **UI-01** Top bar shows the island under the camera; island list with a one-line summary.

**Test it.** In a save with a second settled island, salt made there stays there until a Cog
carries it home.

## R09 — Trade Routes (v0.4.0)

- [ ] **ECO-05** Route editor: stops, load and unload per good, ships assigned; routes run
  until changed.
- [ ] **ECO-06** Trade with cultures happens by ship at their Contor, with finite stock and
  prices that move with supply.
- [ ] **ECO-07** A visiting merchant ship replaces the instant buy and sell market
  (`sim.rs:1427`).

**Test it.** Set a two-stop route for a Cog and watch it supply your home town unattended.

## R10 — Shore and Sea

- [ ] **ART-22** Water shader: depth colour, a foam line from the land-distance field
  (`world_render.rs:828`), wind-driven waves, glints on the sun path.
- [ ] **ART-23** Wakes, bow spray, fish rings, wider beaches, timber jetties.

**Test it.** Follow a ship along a coast at dusk.

## R11 — The Ledger (v0.2.28 and v0.2.30, shipped 2026-12-25; curves and inspectors to come)

**Why.** Andrei, 2026-12-25: some menus "are not quite clear, like the load menu that lists
autosaves and regular saves with no obvious optical difference, the top bar is full of items,
yet the list isn't full either", and should buildings of ages not reached yet be hidden?

- [ ] **UI-02** Goods icons as one emblem family at 128 px, driven by the packs.
- [x] **UI-03** Costs and recipes with icons and numbers. *Shipped in v0.2.28
  (`kit::goods_row`): build cards, Stores, the house card, feasts.*
- [x] **UI-04** Top bar driven by the packs. *Shipped in v0.2.28 (`top_bar.rs`, `stores.rs`):
  one row with food as one figure, the goods the player pins and whatever runs short; Stores
  (G) lists every known good by purpose, with what makes and uses it.*
- [x] **UI-05** Build menu: clear locked reasons, chain hints. *Shipped in v0.2.28
  (`build_menu.rs`): later ages are hidden, the very next one is hinted as dim pictures, new
  buildings carry a tag until seen, and a setting shows every age. Hotkeys per building are
  still to come (UI-05b).*
- [ ] **UI-05b** Hotkeys for the build tabs and cards.
- [x] **UI-16** Saves told apart at a glance. *Shipped in v0.2.28 (`saves_ui.rs`,
  `autosave.rs`): grouped by realm; the player's saves are paper sheets with a chart and a
  seal, autosaves plain rows with a clock. Realms have names.*
- [x] **BUG-05** Leaving the game never saved, and all realms shared one set of three autosave
  slots, so a second realm wrote over the first. *Fixed in v0.2.28: it saves on leaving, and
  each realm keeps its own three.*
- [x] **UI-17** One menu with one Settings page; Esc steps back a page at a time; one side
  panel at a time; everything fits at 150% scale. *Shipped in v0.2.28.*
- [x] **UI-18** A new age is proclaimed with what it gives and asks (`new_age.rs`). *Shipped in
  v0.2.28.*
- [ ] **UI-06** One docked inspector; household needs as bars; workshop efficiency.
- [ ] **UI-07** Fonts (decision D4), state colours from the Bible, a voice pass over all text.
- [ ] **UI-08** Statistics: production against consumption per good, population and treasury
  over time. *Stores shows gain and loss per good since v0.2.28; curves are still to come.*
- [x] **UI-19** The Neighbours window and the goods guide drawn like the other panels, with
  pictures for goods, prices and attitude. *Shipped in v0.2.30 (`neighbours.rs`,
  `goods_guide.rs`). War and annexing ask twice; the guide no longer counts the workshops of
  other peoples as ours.*
- [x] **UI-20** The example addresses in the Villager minds window all point to the player's own
  computer. *Shipped in v0.2.29.*
- [x] **UI-21** The Villager minds window forgets its address, model and key when the game
  closes, and its wording is still technical. Remember the setup, and put it in plain words.
  *Shipped in v0.2.30 (`minds.rs`; kept in `villager_minds.json`, readable by its owner only).*
- [x] **BUG-06** Town notices (a feast, a fire, fever, pirates) lie over the corner of an open side
  panel. Move them aside while Stores, Trade, Research, Neighbours or Villager minds is open.
  *Fixed in v0.2.30 (`kit::clear_of_panels`): they stand beside it, or shrink to their pictures
  where there is hardly any room.*
- [x] **MIL-13** Neighbours ask for goods. *Shipped in v0.2.30 (`requests.rs`): one request at a
  time, five minutes to answer, 1.5 times the good's worth, 10 more attitude. The price stays
  between what the quay pays and what it charges, so nothing can be bought there and sent on at
  a profit. Milestone `a_good_turn`.*
- [x] **ART-36** Villagers talk about what is going on. *Shipped in v0.2.30 (`thoughts.rs`). Before,
  nearly all of them thought the same sentence.*
- [ ] **MIL-14** Requests with a story: a people whose request was answered several times writes
  again, sends a gift of its own, or asks for a ship or soldiers. *v0.2.30 has single requests
  only.*
- [ ] **FW-05** `draw_hud` split into one module per panel. *v0.2.28 moved the bar, build menu,
  stores, trade, research, saves, menu and house card out, and v0.2.30 the Neighbours window, the
  goods guide and Villager minds (`hud.rs` from 5,380 to 2,950 lines); the unit and building
  inspectors remain.*
- [ ] **PERF-05** Saves are large: a Continental realm is about 17 MB of JSON (27 MB before
  v0.2.28 dropped the indentation). Compress them, or store only changed tiles.

**Test it.** Hover any build card: costs are icons. Click a good in the top bar to see what
makes and uses it and whether you are gaining or losing.

**Test it (v0.2.28).** Load a Saved Realm: your own saves have a chart and a red seal,
autosaves a clock. Press G and pin a good to the top bar. Found a new realm with a name and
open Industry: only what the Founders can build is there. Click the Marketplace in an older
realm and hold a feast.

**Test it (v0.2.30).** Load a realm that has met its neighbours and wait about a minute: a notice
says that one of them asks for something. Click it and send the goods. Press G while a notice is
up: it steps aside. Click a good in the top bar for its steps and who wants it. Click a few
villagers during a feast.

## R12 — Fertile Ground

- [ ] **WLD-06** Climates (north, temperate, south) with their own trees, ground tones and
  light tint; each island has fertilities shown on the chart.
- [ ] **ECO-08** Grain field, windmill and bakery for bread; cattle and tannery for leather.
- [ ] **ECO-09** Fertility goods that only some islands grow: vines, herbs, honey and wax,
  spices. New stalls and needs for the middle tiers.

**Test it.** Find an island that grows vines, settle it, and ship wine home.

## R13 — Roads and Squares

- [ ] **ART-24** Roads as connected pieces chosen by their neighbours; a real dirt look for the
  Dirt Road. Today every road tile is a separate cobble slab with gaps (`world_render.rs:479`).
- [ ] **ECO-10b** Town squares, and paving that follows prosperity by itself (ECO-10 shipped in v0.2.11).
- [ ] **WLD-07** Timber bridges across one- and two-tile gaps.
- [ ] **ART-25** Ground wears to dirt around busy buildings.

## R14 — Raising the Frame

- [ ] **ART-26** Construction in stages (stake-out, frame, roof, finished) with our own
  scaffolding; builders carry materials from the Contor.
- [ ] **ART-27** Demolition rubble; scaffolding during house upgrades.
- [ ] **ECO-11** Construction takes time and uses goods as it goes.

**Test it.** Place a Chapel and watch it rise.

## R15 — Honest Coin

**Why.** The Continental save examined for R01 holds 613,000 gold with 330 people and nothing
to spend it on. A
negative treasury has no consequence and houses never decline.

- [ ] **ECO-12** Debt leads to loans, then unrest. Tax level per tier.
- [ ] **ECO-13** Graded happiness from how well needs are met (today a need is simply on or
  off, `sim.rs:2535`); it drives tax income, decline and abandonment.
- [ ] **ECO-14** Gold sinks: rising upkeep for large towns, festivals, the monument of R17.
  *Feasts shipped in v0.2.28 (`feast.rs`): three kinds, two minutes each with four minutes'
  rest, at a price that grows with people and age (about 16,700 gold for a Digital town of
  520). Upkeep that rises with the town is still to come.*
- [ ] **ECO-15** Upgrades gate on the island's population; today the whole realm counts
  (`sim.rs:2609`).

## R16 — Dusk (first half v0.2.18, shipped 2026-12-17)

**Why (R16a).** Andrei asked on 2026-12-17 for day and night, so the lighthouse shines in the
dark. That settles D5 early: the cycle runs from the start, with a "hold afternoon" option.

- [x] **ART-28** Day cycle through the four light keys, lit windows, lanterns, and a "hold
  afternoon" option (decision D5). *Shipped in v0.2.18 (`sky.rs`): a ten-minute day through
  morning, afternoon, dusk and night keys, with the sun's bearing and height moving and a moon
  by night; weather is laid over the hour as a change from the fair afternoon. Windows, lamps
  and lantern rooms glow brighter after dark; the Great Lighthouse throws two soft beams and
  lights the water with a point light. The top bar names the hour; the Game Menu holds the
  afternoon. Lanterns as separate street props are still to come.*
- [ ] **ART-29** Soft billboard particles for smoke, dust and fire with a per-view budget; the
  shaded spheres and their cap of 160 go (`entity_render.rs:914`).
- [ ] **ART-30** Flags, washing lines, mill sails and signs move with the wind.
- [ ] **AUD-02** Ambience layered by place and time; quiet pieces at night.

**Test it (v0.2.18).** Load a save and set 4x: within a minute the light turns to evening, then
dusk, and the windows light up. The top bar reads Dusk, then Night with a moon. Find the Great
Lighthouse at night and watch its beams sweep the sea. Esc, tick "Hold the afternoon light",
and the golden afternoon is back.

**Test it (v0.2.25 — shadow stability & title menu wrapping).** Open the Title Screen with a
late-age Continental save: long save summaries wrap cleanly inside the Continue and Load a
Saved Realm brass cards, expanding the card height instead of overflowing. Load a Continental
save at 1x and 4x speed: 4096-texel tuned shadow cascades hold a steady texel-locked bearing
with zero high-frequency shadow twitching while the day-and-night sky, warmth, windows and
lighthouse beams progress smoothly.

## R17 — Guild Age Complete

- [ ] **ERA-01** Civic depth: school, bathhouse, guildhall, and a church that grows into a
  cathedral in stages as the monument. *The bathhouse shipped in v0.2.21. v0.2.24 adds the
  Guildhall (`guild_aura`: workshops, buildings with inputs and outputs, within 12 tiles
  work 15% faster) and the Cathedral (`monuments.rs`): `stages` on a building, paid for one
  by one from the inspector (`SimCommand::RaiseStage`), each worked for a minute under
  scaffolding and a treadwheel crane; `unique` keeps it to one per realm. Its beauty grows
  stage by stage and it serves as a chapel once finished. Milestone goal `monument`, the
  Monument chronicle kind and a peal of four bells. The school is still to come.*

**Test it (v0.2.24).** Load a save with Guildfolk and lay out the Cathedral (Civic tab). Set
4x: the masons finish the foundations in about a quarter of a minute and the bells ring.
Select it and click Begin the nave walls; watch the walls rise in their scaffolding, then
raise the roof and the spire. Build a Guildhall beside a Toolmaker and select it: it counts
the workshops it speeds.

**Test it (v0.2.26 — live Cathedral construction & Fire Watch brigade).** Lay out the Cathedral
and zoom in on Stage 1: watch the spoked treadwheel spin, the crane jib slew and hoist stone, a
labourer haul blocks from the west stack, three masons hammer, and the foundation walls and
crypt piers rise smoothly without slab flicker. Build a Fire Watch within 11 tiles of houses or
an active fire: click the Fire Watch to read its guarded-building count, and when a fire burns
in reach watch the tower bell swing and two crimson-coated firefighters pump an arcing stream of
water onto the burning roof until the flames go out cleanly (even if the house dropped below
30% HP).
- [x] **ERA-02** Ornaments: trees, hedges, fountains, statues, with an attractiveness effect.
  *Shipped in v0.2.22: a Gardens tab (`BuildingCategory::Ornament`) with a Shade Tree, Box
  Hedge, Flower Beds, Fountain (also a `well`) and Statue of the First Governor. `beauty` on
  the building sums over the ornaments in reach into `HouseState.beauty`, capped at 1.0; a
  house at full beauty pays 15% more tax. Inspector lines for houses and ornaments; a
  milestone and two letters. Bandstands, parks and squares that pave themselves wait for
  ECO-10b.*

**Test it (v0.2.22).** Load any save and open the Gardens tab. Select a house: "A plain
street". Plant two Shade Trees and a Flower Bed beside it and select it again: "A pleasant
street", with the extra taxes it pays.
- [ ] **ERA-03** Tech tree: effects by tag instead of one building id (`registry.rs:325`),
  techs that unlock buildings and units, a tree view. Today there are seven techs.
- [ ] **FW-06** Building behaviours by tag; the forge aura hard-codes ids (`plugin.rs:94`).

## R18 — The Charter (v0.2.14 and v0.2.16, shipped 2026-12-17)

**Why.** Andrei asked on 2026-12-17 for storylines as well as the missing ages. Once the ages
were in place, the realm needed a story to carry the player from one to the next, so the
milestones and the chronicle moved ahead of the title screen and the ways to win.

- [x] **GOAL-02** Title screen: continue, new game, load. *Shipped in v0.2.16: the world turns
  slowly behind an oak panel with Continue (latest save, with its tier and date), Found a New
  Realm (size, mode, seed, charter), Load a Saved Realm and Leave the Isles; the Game Menu's
  Title Screen button reopens it with "Return to Your Realm".*
- [x] **GOAL-03** Milestone chain with rewards, replacing the static help text in the corner.
  *Shipped in v0.2.14: 23 steps across the five packs (`milestones.toml`), from "Fish for the
  Stall" to "Above the Clouds". The corner panel shows the next step, its progress and its
  reward. Steps already met when a chronicle begins close without a reward.*
- [x] **GOAL-04** Chronicle: a calendar year that advances with the ages, and a log of events.
  *Shipped in v0.2.14: one year per 45 seconds of play from 1480. The year waits at the end of
  an age and jumps to the next age's `era_year` when its first house moves in. The Chronicle
  window (C) logs milestones, new ages, letters, first contacts, wars and surrenders.*
- [x] **GOAL-03a** Letters with choices (`stories.toml`): the Charter of the Isles at the start,
  one letter for each new age, and a deck of everyday dilemmas for each era. Choices cost or
  bring goods and gold, lift taxes for a while, or change how known cultures see the realm.
  Every letter keeps a free choice, and the player can set a letter aside.
- [x] **GOAL-05** Ways to win: population and tier, monument, wealth, conquest; plus sandbox.
  *Shipped in v0.2.16 as charters chosen at the founding: The Long Road (10 houses of the last
  age), A Merchant Realm (100,000 Gold), The Great Lighthouse (a wonder on the shore, in the
  Manufactories pack), Lord of the Isles (every rival a vassal or annexed) and A Free Charter.
  Progress shows in the corner panel; the Crown's Verdict letter carries a ledger of the realm
  and the game goes on. Older saves can take up a charter from the Chronicle.*
- [ ] **PERF-03** Compact, compressed saves. A Continental save is 25 MB of JSON, written
  every 90 seconds by autosave (`autosave.rs:11`).

**Test it (v0.2.16).** Launch the game: the title screen opens over the isles; Continue loads
the latest save. Esc, Title Screen, Found a New Realm: pick Standard, Peaceful and A Merchant
Realm, then Found the Realm. The corner panel shows "Charter · A Merchant Realm" with your Gold
against 100,000; press C and open Milestones to see the charter at the head of the list. In a
save with Notables, find the Great Lighthouse in the Civic tab and put it on the shore.

**Test it (v0.2.14).** Start a new game. The Charter of the Isles is on the desk: choose "Hire extra
carpenters" and watch the Wood count rise. The corner panel names the next milestone, "Fish
for the Stall": build a Fisher's Hut and collect the reward. Press C (or click the date) to
open the Chronicle, then switch to Milestones. Load a save with Townsfolk or higher: the date
jumps to that age and letters arrive every few minutes. Set a letter aside and find it under
Letter in the top bar.

## R19 — Fire and Fever (v0.5.0; storms and drought shipped early in v0.2.17)

**Why (R19a).** Andrei asked on 2026-12-17 for storms, drought and letters that bring bad news.
Until then every random event was a windfall, and the letters only ever offered good things.

- [x] **ECO-16** Fire that spreads between timber houses; fire watch and wells. *Shipped in
  v0.2.20 (`fire.rs`): fires break out every five to nine minutes once the realm has 30
  people, weighted by `fire_risk` (on tiers for houses, on buildings for furnaces and kilns).
  A fire burns 40 seconds, stops work, wears the building down to a fifth (never destroyed)
  and may leap across a 1.6-tile gap; a building that has just burnt is safe for three
  minutes. A **Fire Watch** (`fire_watch` service) caps a fire at six seconds and stops it
  spreading; a **Well** (`well`) doubles the burn-down and halves the spread. Drought doubles
  the odds, rain puts fires out. Bell, flames, glow light, a clickable fire alert under the
  top bar and an inspector line in the client.*
- [x] **ECO-17** Illness; physician and bathhouse coverage. *Shipped in v0.2.21 (`fever.rs`):
  fevers break out every seven to twelve minutes once the realm has 60 people, weighted by
  `fever_risk` on the tiers (early timber homes and Machinists' terraces highest). A sick
  household pays no taxes for 75 seconds and may pass the fever to houses within 2.6 tiles;
  a household just recovered is safe for four minutes. Nobody dies. A **Physician's House**
  (`physician` service, Homesteaders) caps a fever at ten seconds and stops it passing on; a
  **Bathhouse** (`bathhouse`, Townsfolk) cuts the risk to 30% and halves a fever's length; a
  well in reach cuts the risk to 70%. Drought raises the odds. Yellow flags at the door, a
  soft chime, a clickable fever alert and an inspector line in the client.*
- [x] **ECO-18** An event deck with choices and trade-offs, storms that damage ships, drought.
  *v0.2.14 added the letter deck with choices (GOAL-03a). v0.2.17 adds the weather
  (`weather.rs`): fair days broken by rain (fields +25%), drought (fields half) and storms
  (fishers ashore, ships at sea battered down to a quarter, never sunk). Buildings say how
  they feel it with `exposure` (fields, sea); quays shelter and mend ships within
  `haven_radius`, and the Great Lighthouse shelters ships within its light. The sky, haze
  and sea follow the weather (`sky.rs`), with rain streaks, lightning, thunder and a rain
  hiss. Fourteen bad-news letters, triggered by weather or drawn from the deck, can take
  goods (`loss`), mend the fleet (`repair_ships`) or end a drought (`end_weather`).*
- [x] **ECO-18a** More bad news without weather: a fire in the ropewalk, a fever on the
  waterfront, pirates off the point. These wait for fire and illness (ECO-16, ECO-17).
  *v0.2.20 adds four fire letters (`StoryTrigger::Fire`, choice field `end_fires`): a
  weavers' row, the fire office, a burst gas main and a picture house's projection box.
  v0.2.21 adds four fever letters (`StoryTrigger::Fever`, choice field `end_fever`): a
  midwife's lane, ships under the yellow flag, the Broad Lane pump and a vaccine at the corner
  clinic. v0.2.23 brings the pirates (`pirates.rs`): once the realm has a harbour and 120
  people, a `pirate_sloop` (faction Raider, never fires) lies off the point, takes a toll from
  the treasury every 20 s and halves trade-pact income. The `harbour_battery` (Townsfolk,
  coast, `battery_defense` behaviour) fires on her; watchtowers and armed ships fight her
  too. Below 45% strength she runs and the harbour pays a 150-gold bounty; left alone she
  sails off after 150 s. `StoryTrigger::Pirates`, choice field `end_pirates`, four letters,
  the milestone Guns on the Point, a turning gun deck, muzzle flash and smoke, a horn and a
  clickable alert.*

**Test it (v0.2.23).** Load a save with a harbour and 120 or more people and set 4x: within
a few minutes the horn sounds. Click the alert under the top bar to go to the sloop, then
build a Harbour Battery on the shore close to her and watch it fire until she runs and the
bounty is paid.

**Test it (v0.2.21).** Load any save with 60 or more people and set 4x: within about a minute
a soft chime sounds and a yellow alert appears under the top bar. Click it to go to the sick
house and its yellow flag, then build a Physician's House beside it: the household is well
again in moments.

**Test it (v0.2.20).** Load any save with 30 or more people and set 2x: within a minute the
fire bell rings and a notice says where. Click the orange fire alert under the top bar to go to it, then
build a Fire Watch beside it: the fire is out in moments.

**Test it (v0.2.17).** Load any save: within a minute the realm's first storm comes in. The sky
darkens, rain slants in the wind and the top bar reads Storm. A letter arrives, most likely
"Driven onto the Bar"; pay the shipwrights and every ship is mended. Click a ship out at sea
during the storm and watch its strength fall; bring it to the Contor's quay and it is mended
once the storm passes.

## R20 — Age of Manufactories (v0.2.12 and v0.2.19, shipped 2026-12-17)

**Why.** Guildfolk currently advance straight to Digital Citizens. This is the first of the
missing ages (decision D6). Andrei asked on 2026-12-17 for the missing ages between Guildfolk
and the Digital Age to come first, which settles D8: the era releases move forward, and the
look releases R02 to R06 follow them.

- [x] **ERA-04** A fifth tier with three house variants and needs for glassware, books, clocks
  and a southern luxury. *Shipped in v0.2.12: **Notables** (id `notables`, order 5) need Books
  and Coffee to be reached and also want Glass, Clocks, a Coffee House and the University.
  Three houses: brick town house with a columned door case, plastered villa with a glazed bay,
  shop-front house with a working clock in the gable.*
- [x] **ERA-05** Glassworks, paper mill, printing house, clockmaker, plantation and roastery,
  lighthouse, observatory, university. *v0.2.12 ships all but the lighthouse and observatory,
  plus a Quartz Sand Pit, Coffee House and Emporium. v0.2.16 adds the Great Lighthouse as the
  age's wonder. v0.2.19 adds the Observatory: a stone drum under a turning copper dome with a
  telescope, +35% research, and a weather forecast (the next spell is decided when the last
  one ends; with an Observatory the top bar names it up to two minutes ahead, and a notice
  warns 45 seconds before).*
- [x] **ERA-06** A larger merchant ship. *Shipped in v0.2.19: the **East Indiaman** (id
  `indiaman`, Notables, Harbor Shipyard): forty loads, 460 strength, three masts, gun ports
  and a lit stern gallery. A new `trade_dividend_bonus` on professions lets each one raise
  trade-pact and alliance income by half, capped at two and a half times
  (`Simulation::fleet_trade_multiplier`); the Diplomacy window shows the income.*

**Test it (v0.2.19).** In a save with Notables, build an Observatory and set 4x: before the
next weather spell the top bar reads, say, "Storm in 1m 40s" and counts down. Build an East
Indiaman at the Harbor Shipyard, and with a trade pact open Diplomacy: trade brings half as
much again for each Indiaman.
- [x] **ERA-04a** Framework so ages can slot in between others: the tier ladder follows
  `order`; `target_tier_before` patches; `requires` in `pack.toml`; `[[building_patches]]`;
  `unlock_tier` on units; saves auto-enable new default packs on load. The Digital Age folder
  became `05_digital_age` and unlocks at Notables (since v0.2.15 it is `06_digital_age`, after
  the Electric Age).
- [x] **ERA-04b** Musketeers (tricorne and musket) at the Town Barracks once the realm has
  Notables; rivals can grow into Notables.
- [x] **UI-13** House inspector says what is missing in plain words ("To become Notables:
  Coffee House in reach, Books") and lists needs by name; new goods join the top bar from the
  tier that uses them.

**Test it.** Load a save with Guildfolk (or reach Guildfolk). The What's New panel opens first.
In the Industry tab find the Glassworks, Paper Mill and Printing House; put a Sand Pit by a
beach. Build a Coffee Plantation, a Coffee Roastery, a Coffee House and an Emporium near your
Guildfolk houses, then click one: it lists what it needs "to become Notables". Zoom in on the
Paper Mill's wheel and the Clockmaker's clock. With Notables in town, train a Musketeer at the
Town Barracks.

## R21 — Small Lives

- [ ] **ART-31** Figures v2: trade shown by clothing and tools, carried goods, sitting and
  talking idles; shared materials (one material per figure today, `entity_render.rs:165`).
- [ ] **ART-32** Animals: flocks, gulls, a market dog, deer, fish.
- [ ] **ART-33** Market life: shoppers gather at stalls, benches fill at the tavern.

## R22 — Corsairs and Crowns

**Why.** In the same Continental save each rival culture counts about 3,000 people living in eight
houses, because growth is a timer (`sim.rs:5194`). Raiders are always two men on island 1
(`sim.rs:3725`).

- [ ] **MIL-08** Corsairs arrive by ship from their stronghold, scale with your wealth, and
  plunder Contors and trade routes.
- [ ] **MIL-09** Warships, coastal batteries, naval combat, escorts.
  *v0.2.23 adds the first coastal battery (`harbour_battery`) against the pirate sloop.
  Warships, escorts and naval combat between fleets are still to come.*
- [ ] **MIL-10** Rival cultures run a light economy: buildings match population, they settle
  free islands, trade by ship and react to what you do.
- [ ] **MIL-11** Territory: a culture owns its island; settling there needs a treaty or a war.
- [ ] **MIL-12** Walls, gates and siege engines.

## R23 — Age of Steam (first half v0.2.13, shipped 2026-12-17)

- [x] **ERA-07** A sixth tier: coal, coke, engine works, textile mill, gasworks with gas lamps,
  preserved food, steamship. *Shipped in v0.2.13: **Machinists** (id `machinists`, order 6)
  need gas light, Tinned Food and Coal; Coal Mine, Engine Works, Textile Mill, Gasworks,
  Cannery, Market Hall and the Paddle Steamer. Coke left out: Coal goes straight to the works.
  Three houses: terraced pair, balconied tenement, foreman's villa with a conservatory.*
- [x] **ERA-08** Airships move here from the Digital Age. *Shipped in v0.2.15, one age later
  than planned: the Airship belongs to the Electric Age (R24a) and is built at the Airship
  Mast once the realm has Engineers. The Digital Age keeps its faster cargo airship, renamed
  the Sky-Courier.*
- [ ] **ERA-09** Tram or light rail between districts (optional). *v0.2.13 adds the Horse
  Tramways tech (carts 20% faster) as a first step.*
- [x] **UI-14** Top-bar goods wrap onto a second row instead of running off the screen.
- [x] **QA-06** Release notes with "Test it" steps live in `docs/release-notes/vX.Y.Z.md`, and
  CI publishes them as the GitHub release text.

**Test it.** Load a save with Notables (or reach Notables). Put a Coal Mine at the foot of a
mountain and watch its winding wheel turn. Build an Engine Works and a Gasworks, then a
Cannery by the water and a Market Hall near your Notables' houses. Click a Notables house: it
lists what it needs "to become Machinists". With Machinists in town, build a Paddle Steamer
at the Harbor Shipyard.

## R24 — Electric and Digital (first half v0.2.15, shipped 2026-12-17)

**Why.** The ladder jumped from the gas-lit Machinists of 1834 straight to solar-roofed Digital
Citizens in 1996: a century and a half with nothing in between.

- [x] **ERA-12** A seventh tier between Machinists and Digital Citizens. *Shipped in v0.2.15:
  **Engineers** (id `engineers`, order 7, from 1905) need electric light, a tram in reach,
  Light Bulbs and Wireless Sets, and enjoy a Picture House. Copper Mine, Power Station, Lamp
  Works, Wireless Works, Tram Depot, Picture House, Department Store and the Airship Mast.
  Three houses: semi-detached pair with bays, mansion block with a domed turret, half-timbered
  villa with a motor car. The Digital Age folder became `06_digital_age` and unlocks at
  Engineers. Techs Tungsten Filaments, Thermionic Valves and Electric Trams.*
- [x] **GOAL-03b** The Electric Age brings four letters (the first broadcast, a tram strike, the
  first picture show, a flight over the isles) and four milestones; the Digital Age opens with
  "The Network", written by the great-granddaughter of the first broadcaster.
- [ ] **ERA-10** Power as a network service from wind, water and sun. Today the Solar Power
  Station is a workshop turning steel and charcoal into composites.
- [ ] **ERA-11** Radio station (tied to the in-game radio), laboratories, drones; recipes made
  consistent; needs and thresholds rebalanced across all ages. *v0.2.15 adds the Wireless
  Works and its mast; the radio station proper is still to come.*

**Test it.** Start a new game and open the build menu: the Power Station and Tram Depot are in
Infra, the Copper Mine in Gather, the Lamp Works and Wireless Works in Industry, the Picture
House and Department Store in Civic, and the Airship Mast in Military, each saying which tier it
needs. Press C and open Milestones to find the four Electric Age steps. Open Packs: The Electric
Age sits between the Age of Steam and the Digital Age. Load a save with Machinists and click a
Machinists' house to see what it needs to become Engineers.

## R25 — Landfall 1.0

- [ ] **GOAL-06** Tutorial island that teaches the first hour.
- [ ] **UI-09** Settings: key rebinding, colour-blind-safe state colours, text size.
- [ ] **PERF-04** Performance pass on Continental maps; frame budget on Low graphics.
- [ ] **QA-04** Windows and macOS builds tested; modding guide complete. *Windows x86_64 Setup
  installer + portable zip and macOS arm64 + x86_64 `Archipelago.app` DMGs (with native
  CoreAudio/WASAPI `cpal` stereo mixer, OS data dirs and platform-aware updater links) shipped in
  v0.2.27; standalone modding guide remains for R25.*

**Test it (v0.2.27).** Open the v0.2.27 GitHub Release to verify all six prebuilt downloads
(`Archipelago-1503-windows-x86_64-setup.exe`, `archipelago-1503-windows-x86_64.zip`,
`Archipelago-1503-macos-arm64.dmg`, `Archipelago-1503-macos-x86_64.dmg`,
`Archipelago-1503-x86_64.AppImage`, `archipelago-1503-linux-x86_64.tar.gz`), click **Updates** in
the top bar to check platform release detection and pack sync, and open **Audio** to verify
stereo playback and Old Forge Radio.
- [ ] **ID-02** Localisation groundwork (German first).
- [ ] **ID-03** Technical slug migration, if decided (D9): repository, AppImage file name and
  data folder from `archipelago-1503` to `archipelago`, shipping the download under both names
  for one release and moving saves on first launch.

---

## Catalog index

| Area | Ids | Releases |
| :--- | :--- | :--- |
| Conflict and rivals | MIL-01 to MIL-14 | R01, R11, R22 |
| Art and immersion | ART-01 to ART-36 | R01–R06, R10, R11, R13, R14, R16, R21 |
| World | WLD-01 to WLD-07 | R07, R12, R13 |
| Economy | ECO-01 to ECO-18 | R08, R09, R12–R15, R19 |
| Eras and content | ERA-01 to ERA-12 | R17, R20, R23, R24 |
| Interface | UI-01 to UI-21 | R01, R08, R11, R25 |
| Goals | GOAL-01 to GOAL-06 | R07, R18, R25 |
| Audio | AUD-01a, AUD-01b, AUD-02 | R00, R01, R16 |
| Framework | FW-01 to FW-06 | R05, R11, R17 |
| Performance | PERF-01 to PERF-05 | R03, R07, R11, R18, R25 |
| Identity | ID-01 to ID-03 | R00, R25 |
| Quality | QA-01 to QA-05, BUG-01 to BUG-06 | R00, R01, R02, R25 |

## Unscheduled ideas

- **ART-35** Trial a local generation pipeline on the in-house GPU box (12 GB): seamless
  painted textures from an open image model with a tiling workflow, and image-to-3D meshes for
  props, animals and figurines, cleaned up and decimated before use. Only models whose licences
  allow commercial use in the UK. Needs decision D10 first.

Seasons and snow on northern islands, weather beyond storms, a photo mode, a scenario editor,
co-operative multiplayer, controller support, expeditions to an off-map region.

## Decisions waiting on Andrei

D2 to D6 in section 20 of the Design Bible (D1 is decided), plus:

- ~~**D8** Whether to keep this order or pull the era releases (R20, R23, R24) forward.~~
  Decided 2026-12-17: pull them forward (Andrei: fill "the missing civs between settlers and
  scifi").
- **D9** Whether to also rename the repository, the AppImage file and the data folder
  (ID-03), or leave the technical slug as it is.
- **D10** Whether textures and models generated on our own hardware with open models count as
  "our own" assets for the Design Bible's ownership rule (ART-35).

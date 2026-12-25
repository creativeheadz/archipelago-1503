# Archipelago (`v0.2.30`)

A Linux-first, cross-platform **island city-builder & real-time strategy framework + playable 3D prototype**, in the tradition of classic late-medieval trading and settlement games, built in **Rust** with **Bevy 0.19** and **egui**. Archipelago is an independent project and is not affiliated with any other game or publisher.

It pairs a pure, deterministic simulation core (`sim_core`) with a **layered TOML + Rust Behavior Plug-and-Play system**, so new resources, professions, buildings, technologies, ships, flying craft, and civilization epochs can be slotted in without rewriting engine code.

---

## Screenshots (In-Game v0.2.30)

### Our Neighbours: a Request at the Top, and What Each People Thinks, Sells and Wants
![Our Neighbours](assets/screenshots/our_neighbours.png)

### A Feast at the Marketplace: Garlands, Lanterns and Dancers round the Maypole
![A Feast at the Marketplace](assets/screenshots/a_feast_at_the_marketplace.png)

### Saved Realms: Your Own Saves under a Red Seal, Autosaves by the Clock
![Saved Realms](assets/screenshots/saved_realms.png)

### The Stores: Every Good the Realm Knows, and What It Is For
![The Stores](assets/screenshots/the_stores.png)

### A New Age Proclaimed: What It Gives, and What It Asks
![A New Age](assets/screenshots/a_new_age.png)

### The Cathedral Rising: the Spire Going Up in Scaffolding, with Its Four Stages in the Inspector
![The Cathedral Rising](assets/screenshots/the_cathedral_rising.png)

### Pirates Off the Point: a Black-Flagged Sloop Under the Guns of the Harbour Battery
![Pirates Off the Point](assets/screenshots/pirates_off_the_point.png)

### A Fountain in the Square: Lime Trees, Flower Beds, Clipped Box and the First Governor in Bronze
![A Fountain in the Square](assets/screenshots/a_fountain_in_the_square.png)

### Fever on a Crowded Street: Yellow Flags at the Doors and the Physician on the Way
![Fever and the Physician](assets/screenshots/fever_and_the_physician.png)

### Fire in the Town at Dusk: the Fire Watch's Brigade Turns Its Pump on a Burning House
![Fire in the Town](assets/screenshots/fire_in_the_town.png)

### The Observatory at Dusk, with a Storm Forecast in the Top Bar and an East Indiaman Offshore
![Observatory Forecast](assets/screenshots/observatory_forecast.png)

### Night over the Harbour: Lit Windows and the Great Lighthouse's Beams
![Night Harbour](assets/screenshots/night_harbour.png)

### Weather: a Storm Off the Sea, with Ships in the Great Lighthouse's Light
![Storm at Sea](assets/screenshots/storm_at_sea.png)

### The Title Screen: Found a New Realm under the Crown's Charter
![Title Screen](assets/screenshots/title_screen.png)

### Coastal Settlement, Harbor Shipyard & Living Logistics
![Settlement Overview](assets/screenshots/settlement_overview.png)

### Distinct Workshops, Farms, Mines & Multi-Variant Housing
![Industries and Harbor](assets/screenshots/industries_and_harbor.png)

### Guildfolk Townhouses, Royal Academy & Digital Age Epoch with Flying Craft
![Guildfolk and Digital Age](assets/screenshots/guildfolk_and_digital_age.png)

### The Age of Manufactories: Notables' Town Houses, a University, a Glass Cone and the Great Lighthouse
![Age of Manufactories](assets/screenshots/age_of_manufactories.png)

### The Age of Steam: Machinists' Terraces, an Iron-and-Glass Market Hall and the Gasworks
![Age of Steam](assets/screenshots/age_of_steam.png)

### The Electric Age: Engineers' Streets, a Lamp Works, Wireless Masts and an Airship at its Mooring Mast
![Electric Age](assets/screenshots/electric_age.png)

### War: A Rival Town Under Siege, with Health Bars, Smoke and Rubble
![Siege at War](assets/screenshots/siege_at_war.png)

### The Chronicle: a Letter on the Desk, the Calendar and the Next Milestone
![Chronicle Letter](assets/screenshots/chronicle_letter.png)

---

## Quick Play — Prebuilt Downloads (Linux, Windows & macOS)

Every release on the [GitHub Releases](https://github.com/creativeheadz/archipelago-1503/releases) page ships ready-to-play packages with no Rust toolchain or compiling required:

### Linux (`x86_64` AppImage & Portable Tarball)
Download `Archipelago-1503-x86_64.AppImage` (or `archipelago-1503-linux-x86_64.tar.gz`) and run:

```bash
chmod +x Archipelago-1503-x86_64.AppImage
./Archipelago-1503-x86_64.AppImage
```

*(Built on Ubuntu 22.04 for broad Linux compatibility; saves live in `~/.local/share/archipelago-1503/saves/`. To load custom packs with the AppImage, run `ARCHIPELAGO_PACKS_DIR=/path/to/packs ./Archipelago-1503-x86_64.AppImage`.)*

### Windows (`x86_64` Installer & Portable Zip)
- **Installer (Recommended):** Download and run `Archipelago-1503-windows-x86_64-setup.exe` (per-user install into `%LOCALAPPDATA%\Programs\Archipelago` with a Start Menu shortcut—no Administrator / UAC prompt required; wired for Microsoft Artifact Signing under `Old Forge Technologies`).
- **Portable Zip:** Download `archipelago-1503-windows-x86_64.zip`, extract the folder anywhere, and double-click `archipelago-1503.exe`.
- Saves and settings are stored in `%LOCALAPPDATA%\archipelago-1503\saves\`.

### macOS (Apple Silicon `arm64` & Intel `x86_64` Disk Images)
- **Apple Silicon (M1 / M2 / M3 / M4):** Download `Archipelago-1503-macos-arm64.dmg`.
- **Intel Mac (`x86_64`):** Download `Archipelago-1503-macos-x86_64.dmg`.
- Open the `.dmg`, drag **Archipelago.app** into **Applications**, and on the very first launch clear macOS Gatekeeper's browser-quarantine flag once (since open-source builds are ad-hoc signed rather than Apple Developer ID notarized):
  ```bash
  xattr -cr /Applications/Archipelago.app
  ```
  *(Or open **System Settings → Privacy & Security** and click **Open Anyway**.)*
- Saves and settings are stored in `~/Library/Application Support/archipelago-1503/saves/` (macOS 11.0 Big Sur or newer).

*(The downloads, the repository and the data folder keep the project's original `archipelago-1503` technical slug.)*

### Self-Updating
- Open the menu, then **Settings > More > Updates** (or leave **Check GitHub on startup** enabled):
  - **Content & Packs (`main` commit hash):** Checks the latest commit on `creativeheadz/archipelago-1503` and syncs updated `data/packs/` & `assets/` into your local Archipelago data folder on Linux, Windows, and macOS.
  - **Engine Binary (`releases/latest`):** When running as a Linux AppImage, downloads and replaces `$APPIMAGE` in place with a 1-click relaunch; on Windows and macOS, links directly to the matching Setup `.exe` or `.dmg` for your OS and CPU architecture.

You can also package locally from source anytime:
```bash
./scripts/build-appimage.sh      # Linux: outputs dist/Archipelago-1503-x86_64.AppImage
./scripts/package-macos-dmg.sh   # macOS: outputs dist/Archipelago-1503-macos-<arm64|x86_64>.dmg
```

---

## Highlights

- **Cohesive, Self-Explanatory Visual Language (`building_art.rs` + `ui_art.rs`):**
  - Every building has a distinct, readable 3D silhouette and matching 2D UI card icon—tell an **Iron Ore Mine** (timber headframe, pulley, ore cart) from a **Salt Mine** (crystalline salt dome, brine rocker pump, aqua trough) or **Salt Works** (evaporation pans & salt pyramids), a **Sheep Farm** (sheep that wander and graze in their fold) from a **Hop Plantation** (oast house & green trellises), and a **Coastal Contor** from a **Harbor Shipyard** (sloped slipway & ship hull ribs) at a glance.
  - **Authentic Multi-Variant Housing:** Houses across all 8 tiers render with **3 distinct architectural variants per tier** (log cabins, plaster cottages, overhanging *Fachwerk* townhouses, Hanseatic stepped-gable & Renaissance **Guildfolk houses**—never castles—slate-roofed brick, bay-windowed and shop-front **Notables' town houses**, soot-brick terraces, balconied tenements and conservatory villas for the **Machinists**, bay-windowed semi-detached pairs, domed mansion blocks and half-timbered villas with a motor car for the **Engineers**, and solar-roofed **Digital Citizen** eco-homes).
  - **Moving Parts:** The Paper Mill's water wheel, the Coffee Roastery's drum, the Coal Mine's winding wheel, the Engine Works' flywheel, the Paddle Steamer's wheels and the Airship's propellers turn, and clock faces on the Clockmaker, the University and the Notables' shop-front houses keep moving hands.
  - **256×256 Procedural PBR Surfaces:** Tileable normal-mapped *Fachwerk*, timber planks, clay/slate shingles, kiln brick, straw thatch, ashlar stone, photovoltaic solar cells, cleanroom panels, and cobblestone roads (all user-overridable via `assets/templates/`).
- **The Chronicle (story, calendar & milestones):**
  - The realm keeps a **calendar** from the spring of 1480. It waits at the end of an age and jumps ahead when your first houses reach the next: 1494 Homesteaders, 1512 Townsfolk, 1545 Guildfolk, 1688 Notables, 1834 Machinists, 1905 Engineers, 1996 Digital Citizens.
  - **Letters with choices** arrive as the realm grows: the Charter of the Isles, a shipwright's widow, a hard winter, a merchantman on the reef, a guild charter, a free press, a comet over the isles, a bursting boiler, the first broadcast, a tram strike, the first picture show, the network. Choices trade goods and gold, lift taxes for a while, sway your neighbours, mend the fleet or end a drought; each letter has a choice that costs nothing.
  - **Day and night:** a ten-minute day runs from a misty morning through the golden afternoon to a peach dusk and a deep blue night, with crisp, steady 4096-texel cascaded shadows across every map size; after dark the windows glow, and the **Great Lighthouse** sweeps two beams over the sea. The weather picture in the top bar names the hour. **Hold the afternoon light** in Settings keeps the golden afternoon.
  - **Weather and bad news:** fair days are broken by **rain** (fields and pastures work faster), **drought** (they bring in half) and **storms** (dark skies, slanting rain, lightning and thunder; fishers stay ashore and ships out at sea are battered, though never sunk). Ships at a Contor's or Shipyard's quay ride a storm out and are mended there; the **Great Lighthouse's** light keeps ships safe far out. Storms and droughts bring letters with bad news for every age, from a boat on the bar to power lines down in the gale. The weather sits in the top bar beside the wind, and an **Observatory** forecasts what comes next.
  - **Fire:** now and then a spark catches in a timber house or a hot workshop (charcoal, smelting, brewing, glass, gas). The bell rings, the building burns with flames and smoke and does no work, and with nobody to fight it the fire leaps to its neighbours. Buildings lose strength but never burn down. A **Fire Watch** (bell tower with a swinging alarm bell, red pump cart, ladders, stationed watchman) dispatches a two-man brigade with a hand-pump to throw an arcing water stream onto any fire within 11 tiles, putting it out in moments and stopping spread; selecting a Fire Watch counts the flammable buildings in its reach. A **Well** halves a fire's time and reach. Drought makes fires likelier, rain puts them out, and an orange alert under the top bar takes you to each fire.
  - **Fever:** now and then a household falls ill. A yellow flag goes up by its door, it pays no taxes until it is well, and the fever can pass along a crowded street. Nobody dies of it. Early timber homes and the factory terraces of the Machinists catch it most. A **Physician's House** (green door, herb beds, a mortar and pestle sign) has a household in its reach well in moments and stops the fever passing on; a **Bathhouse** (dome, columned porch, plunge pool) keeps most fevers away; clean water from a **Well** helps a little. Drought makes fever likelier, and a yellow alert under the top bar takes you to each sick house.
  - **Gardens:** a new build tab of ornaments: **Shade Trees**, **Box Hedges**, **Flower Beds**, a **Fountain** and a **Statue of the First Governor**. Each makes the houses in its reach pleasanter, and a pleasant street pays up to 15% more in taxes. The inspector says how pleasant a street is. The fountain's clean water also serves as a well against fire and fever.
  - **Pirates off the point:** once the realm has a harbour and 120 people, a pirate sloop under a black flag now and then comes to lie a few tiles off the harbour. She never fires on the town, but while she is there she takes a toll of the coasting trade from the treasury every 20 seconds, and trade pacts pay half. A **Harbour Battery** (two cannon on a turning gun deck behind a stone breastwork) fires on her when she is in its reach, with a flash and a cloud of smoke at the guns. Watchtowers and armed ships fight her too. Once she has lost enough strength she runs for the open sea and the harbour pays a 150-gold bounty; left alone, she sails off with her plunder after a few minutes. A horn sounds when she comes, and an alert under the top bar takes you to her.
  - **The Cathedral and the Guildhall:** once the realm has Guildfolk, the **Cathedral** can be laid out: a great church raised in four stages, from the foundations and the crypt to the nave walls, the roof and rose window, and the spire with its bells. Each stage is paid for in turn from the Cathedral's inspector; while the masons are at work, scaffolding goes up, a spoked treadwheel crane slews and hoists cut blocks, stonemasons hammer in the trenches and on the scaffold walks, a labourer hauls ashlar from the stone yard, the masonry rises course by course, and the bells ring when each stage finishes. Each stage makes the streets around it pleasanter, and the finished Cathedral serves every house within eighteen tiles as a chapel. Only one may stand in the realm. The **Guildhall** (a brick hall with a stepped gable over a stone arcade) makes every workshop within twelve tiles work 15% faster.
  - **Feasts:** once the realm has Homesteaders, the town can hold a feast at its Marketplace for gold, food and ale. The **Harvest Home** fills houses four times as fast, the **Craftsmen's Fair** makes every trade work a quarter faster, and the **Regatta** warms every people you have met. Garlands and lanterns go up round each square, the town dances round a maypole, paper streamers fly by day and fireworks by night, and small boats race round a buoy for the Regatta. A feast lasts two minutes and the town then rests for four.
  - **A new age** is proclaimed on a card: what its people can build, and what they will ask for in return.
  - A **milestone chain** of 37 steps, from the first Fisher's Hut to a gyrocopter over the isles, pays a reward at each step; the next one sits in the corner panel with its progress.
  - The **Chronicle** window (`C`, or the date in the top bar) records milestones, new ages, letters, first contacts and wars, season by season.
  - **A title screen** over the slowly turning isles: **Continue** the latest realm, **Found a New Realm** (map size, mode, seed and charter), **Load a Saved Realm**, or leave. Every realm has a name of its own. The menu's **Title Screen** button brings it back while your realm waits.
  - **Charters, the ways to win:** *The Long Road* (house 10 families of the last age), *A Merchant Realm* (100,000 Gold in the treasury), *The Great Lighthouse* (raise the wonder on the shore), *Lord of the Isles* (every rival yields), or *A Free Charter* with no terms. Progress sits in the corner panel; when the terms are met the **Crown's Verdict** arrives with a ledger of the realm, and you can build on. Older saves can take up a charter from the Chronicle's Milestones tab.
- **Island Economy & Naval Shipyard:**
  - Start at a **Coastal Contor** with a **Marketplace**, **Dirt Roads**, **Houses**, **Woodcutter's Hut**, **Stonemason**, **Fisher's Hut**, and **Hunting Lodge**.
  - **Harbor Shipyard & Coastal Contor Fleet:** Construct **Fishing Boats** (sail out to offshore fish shoals and haul fresh Fish back to harbor), **Trade Cogs** (goods transport & island exploration), and **Troop Transports** (embark up to 4 land units and disembark them onto distant islands).
  - **Market Stall Economy & Strict Dirt Roads:** Residents buy Food, Cloth, Ale, Salt, Manuscripts, Books, Coffee, Glass, Clocks, Tinned Food, Coal, Light Bulbs, Wireless Sets, and Electronics from stalls in range; Market Carts follow your road network; floating 3D warning signs flag disconnected homes or workshops. A slate-blue pause badge marks any building whose production you have paused.
  - **Cobbled Roads:** Pave new roads, or existing Dirt Roads, with cobbles for 1 Stone a tile; carts and townsfolk move about a quarter faster on them. Roads are drawn by dragging: the run snaps to a straight line or a neat corner and shows its length and cost before you let go.
- **Large Archipelagos, Autonomous Cultures & Diplomacy:**
  - Generate worlds across **5 map sizes**: `Standard (72×56 · 3 Islands)`, `Large (128×96 · 8 Islands)`, `Huge (192×144 · 14 Islands)`, `Grand (256×192 · 22 Islands)`, and `Continental (320×240 · 30 Islands)`, populated with hidden secrets & shipwrecks.
  - **Parallel AI Island Cultures:** Rival settlements grow across distant islands through Founders → Homesteaders → Townsfolk → Guildfolk → Notables → Machinists → Engineers in their own faction colors. Discover them via ships or aircraft, then open **Neighbours** to send gifts, sign **Trade Pacts**, form **Alliances**, trade specialty goods, or wage war. Each people has its pennant, a bar for what they think of you with marks for a pact and an alliance, and the prices they ask and pay.
  - **Neighbours who ask for help:** every few minutes a people you have met runs short of something your realm makes and writes to ask for it. Send it within five minutes and they pay half as much again as its worth and think better of you; let it pass and nobody minds. A note under the top bar says when a request is waiting.
  - **War That Matters:** Declare war and your soldiers can besiege a rival's buildings: health bars, smoke, flames and finally rubble. The rival's Watchtowers fire back and its Contor musters defenders while its treasury lasts. Take the Contor to force a **surrender**, then **demand tribute** (the culture becomes your vassal) or **annex the island** with its buildings and treasury. In Skirmish mode Corsair Raiders now damage your buildings too; undisturbed buildings are repaired over time. Battle, victory and defeat music accompany the fighting.
- **The Age of Manufactories (`03_manufactories`):**
  - A new age between Guildfolk and Digital Citizens: the **Notables**, who read printed **Books**, drink **Coffee**, keep time by **Clocks**, glaze their windows and study at the **University**.
  - The **Great Lighthouse**, a wonder on the shore once the realm has Notables: a banded white-and-red tower with a keeper's cottage, a gallery and a glass lantern room whose lens turns.
  - The **Observatory**: a stone tower under a turning copper dome, with a brass telescope looking out of its slit and the astronomer's house beside it. It speeds research by a third, and its astronomers **forecast the weather**: the top bar names the coming storm, rain or drought up to two minutes ahead, and a notice warns of it shortly before it breaks.
  - The **East Indiaman**, built at the Harbor Shipyard once the realm has Notables: a great three-masted merchantman with gun ports and a lit stern gallery. She carries forty loads and has two and a half times a cog's strength, and every Indiaman in the fleet raises the income from trade pacts by half, up to two and a half times. The Neighbours window shows what trade brings each minute.
  - New chains: **Quartz Sand Pit** → **Glassworks** (a tall brick glass cone); **Paper Mill** (water wheel) → **Printing House**; Steel + Glass → **Clockmaker**; **Coffee Plantation** → **Coffee Roastery** → **Coffee House**; and the **Emporium** stall for books, glass and clocks.
  - **Musketeers** drill at the Town Barracks once the realm has Notables; techs *Movable Type*, *Double-Entry Bookkeeping* and *Pendulum Regulators* speed the new trades.
  - The house inspector says what a home still needs in plain words ("To become Notables: Coffee House in reach, Books").
- **The Age of Steam (`04_age_of_steam`):**
  - Notables' towns grow into the soot-brick streets of the **Machinists**, who want **Tinned Food**, **Coal** for the hearth and **gas light** in reach.
  - New chains: **Coal Mine** (at the foot of a mountain) → **Engine Works** (Steel + Coal + Tools → **Steam Engines**); **Textile Mill** (Wool + Coal → three bolts of Cloth); **Cannery** (Fish + Steel + Coal → Tinned Food); the **Gasworks** lights the streets; the iron-and-glass **Market Hall** sells Tinned Food, Coal and Cloth and counts as a market.
  - The **Paddle Steamer** is built at the Harbor Shipyard once the realm has Machinists: faster than sail, more cargo, heavier guns. Techs *Compound Engines*, *Power Looms* and *Horse Tramways*.
- **The Electric Age (`05_electric_age`):**
  - Machinists' streets grow into the bay-windowed villas of the **Engineers** (from 1905), who want **Light Bulbs**, **Wireless Sets**, a **Power Station** and a **Tram Depot** in reach, and an evening at the **Picture House**.
  - New chains: **Copper Mine** (by a mountain) → **Lamp Works** (Glass + Copper → Light Bulbs) and **Wireless Works** (Copper + Glass + Steel → Wireless Sets); the **Power Station** (a turbine hall with a pylon) brings electric light, and the **Department Store** sells bulbs, wireless sets, clocks and cloth.
  - The **Airship** (a silver envelope with a gondola and two propellers) is built at the **Airship Mast** once the realm has Engineers. Techs *Tungsten Filaments*, *Thermionic Valves* and *Electric Trams*.
- **Civilization Epochs & Flying Craft (`06_digital_age`):**
  - Progress from **Founders → Homesteaders → Townsfolk → Guildfolk → Notables → Machinists → Engineers → Digital Citizens**!
  - Slot in **Solar Power Station**, **Silicon Foundry**, **Microchip Fab**, **Electronics Studio**, **Tech Exchange Hub**, **Broadcast & Data Tower**, and the **Skyport Aerodrome** to build **Recon Gyrocopters** and **Sky-Courier Airships** that fly smoothly over oceans, mountains, and islands.
- **Directable Units, Formations & Living NPCs:**
  - Box-select and command **Villagers**, **Island Scouts**, **Militiamen**, **Crossbowmen**, **Musketeers**, **Naval Vessels** (including **Paddle Steamers**), and **Flying Craft** in neat **Box / Line / Wedge / Loose** formations; toggle **Peaceful** vs **Skirmish** mode with **Watchtowers** and **Corsair Raiders**.
  - **Training Backlogs & Meeting Points (Rally Points):** Queue up to 20 units per Barracks, Archery Range, Harbor Shipyard, Airship Mast, or Skyport Aerodrome (`Shift+Click` queues 5; click any backlog chip to cancel with 100% refund), set a **3D Meeting Point flag** (button or Right-Click ground/water while selected), and watch newly trained units march straight into non-overlapping ranks.
  - **Villagers with minds of their own:** click one to see their mood, how much company they have and what they are thinking. They talk about what is going on (a feast, a fire, a sail off the point, the scaffold on the Cathedral), about their trade and about small matters at home, and they go to the Tavern, the Chapel or the shore when they please. **Villager minds** (**Settings > More**) lists them all. If you run a language model on your own computer, it can write their thoughts; the setup is remembered.
- **The Ledger (menus & panels):**
  - **One-row top bar:** gold, people, weather, date, food, the goods you pin and whatever is running short. Click the pin beside a good in **Stores** to keep it in the bar.
  - **Stores** (`G`) lists every good your people know, grouped by what it is for; click one for the **goods guide**: each step of its making in pictures, what is waiting and why, and who wants it. **Trade** (`T`) shows each good at its price, with the ones you are short of on top.
  - **A build menu that grows with the realm:** only what your people know how to build is shown, with a row of dim pictures for the next age and a *New* tag on fresh buildings. **Show the buildings of every age** in Settings turns the hiding off.
  - **One menu:** `Esc` opens Save, Save and Load, Settings and the Title Screen, and always steps back one page at a time.
- **Camera, Readable Scaled UI, Soundscape & Named Saves:**
  - Smooth damped camera (`WASD`/Middle-drag/`Space+Drag` pan, `Q`/`E` yaw, `R`/`F` pitch, wheel zoom), live wind physics affecting ships & smoke, built-in maritime soundscape + **Old Forge Radio** mixer (the speaker in the top bar mutes; **Settings > Sound** holds the sliders).
  - **4K-Ready Readable UI & UI Scale:** Crisp high-legibility inspector & build cards with persisted **Auto / 100%–200% UI Scale** in Settings and via `Ctrl +` / `Ctrl -` / `Ctrl 0`.
  - **What's New:** The first launch of a new version opens a short panel with its highlights and a "Test it" list; reopen it any time from the menu.
  - **Saved realms:** saves are grouped by realm. Your own are sheets of paper with a chart of the isles and a red wax seal; autosaves are plain rows with a clock. Name, load, rename or delete a save, or **Keep** an autosave under a name. Each realm keeps its own 3 autosaves, one every 90 seconds and one on leaving, in your OS data folder (`~/.local/share/archipelago-1503/saves/` on Linux, `%LOCALAPPDATA%\archipelago-1503\saves\` on Windows, `~/Library/Application Support/archipelago-1503/saves/` on macOS).

---

## Installation

### 1. Install Rust
Install the Rust toolchain (Rust **1.95+** required; tested with `rustc 1.97.0`):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

### 2. System Dependencies

#### Linux (Ubuntu / Debian / Linux Mint)
Bevy uses Vulkan/OpenGL and X11/Wayland windowing (audio uses a standalone rodio/ALSA backend or falls back cleanly):

```bash
sudo apt update
sudo apt install -y build-essential pkg-config libx11-dev libxcursor-dev libxrandr-dev libxi-dev libxkbcommon-dev libwayland-dev libvulkan-dev
```

*(Ensure you have working Vulkan or OpenGL GPU drivers installed.)*

#### Linux (Fedora)
```bash
sudo dnf install -y gcc pkgconf-pkg-config libX11-devel libXcursor-devel libXrandr-devel libXi-devel libxkbcommon-devel wayland-devel vulkan-loader-devel
```

#### Linux (Arch)
```bash
sudo pacman -S --needed base-devel pkgconf libx11 libxcursor libxrandr libxi libxkbcommon wayland vulkan-icd-loader
```

#### Windows & macOS
- **Windows:** Install the [Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) ("Desktop development with C++") alongside `rustup`.
- **macOS:** Install Xcode Command Line Tools (`xcode-select --install`) alongside `rustup`.

### 3. Clone the Repository
```bash
git clone https://github.com/creativeheadz/archipelago-1503.git
cd archipelago-1503
```

---

## Running & Testing

### Launch the Game (Recommended: Release Build)
```bash
cargo run --release -p game_client
```

For faster incremental compilation during development:
```bash
cargo run -p game_client
```

### Run Simulation Tests & README Sync Check
```bash
cargo test --workspace
./scripts/check-readme-sync.sh
```

---

## Controls & Quick-Start Guide

### Controls
| Input | Action |
| :--- | :--- |
| `W` `A` `S` `D` or Arrow Keys | Pan camera across the archipelago |
| Middle-Drag or `Space + Left-Drag` | Smooth mouse drag-pan |
| `Q` / `E` | Rotate camera yaw |
| `R` / `F` | Tilt camera pitch |
| Mouse Wheel | Zoom in / out |
| Click / Drag Minimap | Jump camera directly to any island |
| Left-Click (Build Mode) | Place building (`Shift+Click` to keep placing) |
| Left-Drag (Road selected) | Press, drag and release to lay a **Dirt Road** or **Cobbled Road**: the run snaps to a straight line or one neat corner, and the preview shows tiles and cost |
| Right-Click / `Esc` | Cancel Build/Demolish mode |
| Left-Click / Drag Box (Select Mode) | Select building, NPC, or box-select units, ships & aircraft |
| Double-Click a Unit | Select **every unit of that type in view** (for example all Crossbowmen on screen) |
| Right-Click (Units Selected) | **Move in formation** (land/water/air), **Gather** (Villagers), **Fish** (Fishing Boats on water), **Board** (land units onto Troop Transport), **Disembark** (loaded Transport onto shore), **Attack** enemy units, or **Besiege** a building of a culture you are at war with |
| Right-Click (Training Building Selected) | Set the **Meeting Point (Rally Point)** flag where newly trained units march & form up (`Shift+Click` train buttons to queue 5) |
| `Ctrl +` / `Ctrl -` / `Ctrl 0` | Adjust **UI Scale** (100%–200% / Auto for 1440p & 4K displays; persisted) |
| `X` | Toggle Demolish mode (50% Gold & goods refund) |
| `C` | Open the **Chronicle**: the realm's story, season by season, and every milestone |
| `G` | Open the **Stores**: every good, what makes it and what uses it |
| `T` | Open **Trade** |
| `P`, `1` / `2` / `3` | Pause; run at 1×, 2× or 4× |
| `F5` | Save under the current name |
| `Esc` | Step back one page or put the tool down; otherwise open the menu (Save, Save and Load, Settings, Title Screen) |

### Suggested Progression Path
Choose a charter when you found the realm: it says how this game is won. The corner panel always shows the next milestone, and each one pays a reward; the steps below follow the same road.

1. **Founding Hamlet:** Place a **Marketplace** inland near your starting **Coastal Contor**, connect them with **Dirt Roads**, and build **Houses** + **Woodcutter's Hut** + **Fisher's Hut** + **Food Market Stall**.
2. **Homesteaders & Townsfolk:** At 8+ pop, sink a **Well** or two among the houses, and once the hamlet has 20 people put up a **Fire Watch** before the first fire comes. Once the first Homesteaders move in, open a **Physician's House** among the homes, and add a **Bathhouse** when the Townsfolk come. Hold a **feast** at the Marketplace when there is gold, food and ale to spare. Plant **Shade Trees**, **Box Hedges** and **Flower Beds** along the streets, and give the Townsfolk a **Fountain** on a square (Gardens tab): pleasant streets pay more. Before the town reaches 120 people, put a **Harbour Battery** on the shore by the harbour to see off pirates. Build a **Chapel**, **Sheep Farm**, **Weaver's Hut**, and **Cloth Market Stall**; then add **Hop Plantation**, **Brewery**, **Tavern**, **Stonemason**, **Brickworks**, **Charcoal Burner**, **Iron Ore Mine**, **Ore Smelter**, **Toolmaker**, and **Salt** chain.
3. **Naval Expansion & Diplomacy:** Build a **Harbor Shipyard** on the coast to launch **Fishing Boats**, **Trade Cogs**, and **Troop Transports**. Sail across distant islands to discover **AI Cultures**, open **Neighbours**, answer their requests, sign **Trade Pacts**, or ferry troops ashore!
4. **Guildfolk & Notables:** Build the **Metal Forge**, **Royal Academy**, and **Archery Range** to advance to **Guildfolk**. Put a **Guildhall** among your workshops, and lay out the **Cathedral**, raising it stage by stage from its inspector. Then dig **Quartz Sand** on a beach for the **Glassworks**, set a **Paper Mill** by the water to feed a **Printing House**, plant **Coffee** for a **Roastery** and **Coffee House**, and open an **Emporium**: Guildfolk with books, coffee and a coffee house in reach become **Notables**, who also want **Glass**, **Clocks** and a **University**. Raise an **Observatory** to read the weather ahead, and launch **East Indiamen** to raise your trade income.
5. **Machinists:** Sink a **Coal Mine** by a mountain, build an **Engine Works** and a **Gasworks**, and feed your Notables **Tinned Food** from a **Cannery** through a **Market Hall**: they become **Machinists**, and the Harbor Shipyard can build **Paddle Steamers**.
6. **Engineers:** Sink a **Copper Mine**, light the streets from a **Power Station**, open a **Tram Depot**, and sell **Light Bulbs** from a **Lamp Works** through a **Department Store**: Machinists become **Engineers**, and the **Airship Mast** can build **Airships**.
7. **Digital Citizens:** With Engineers in town, unlock the **Digital Age** (**Solar Power Station**, **Silicon Foundry**, **Microchip Fab**, **Electronics Studio**, **Broadcast & Data Tower**, and **Skyport Aerodrome** for **Recon Gyrocopters** & **Sky-Courier Airships**)!

---

## Plug-and-Play Framework Guide

All content is loaded from `data/packs/` in ascending `load_order`:

- `data/packs/01_dawn/` — *Dawn of the Archipelago*: starter buildings, production chains, market stalls, the `fire_watch`, `well` and `physician`, the garden ornaments (`shade_tree`, `box_hedge`, `flower_bed`, `fountain`), the first three population tiers (Founders, Homesteaders, Townsfolk), Harbor Shipyard fleet (`fishing_boat`, `trade_ship`, `troop_transport`), the `pirate_sloop` that comes to lie off the point, and directable land units.
- `data/packs/02_forge_and_academy/` — Expansion pack adding `steel`, `manuscripts`, `master_smith`, `scholar`, `crossbowman`, `metal_forge`, `academy`, `bathhouse`, `guildhall`, `cathedral`, `statue`, `harbour_battery`, `archery_range`, Tier 4 `merchants` (**Guildfolk**), and `[[tier_patches]]`.
- `data/packs/03_manufactories/` — *The Age of Manufactories*: `quartz_sand`, `glass`, `paper`, `books`, `clocks`, `coffee_beans`, `coffee`; `sand_pit`, `glassworks`, `paper_mill`, `printing_house`, `clockmaker`, `coffee_plantation`, `coffee_roastery`, `coffeehouse`, `emporium`, `university`, `observatory`, the `great_lighthouse` wonder; the `musketeer` and the `indiaman` (East Indiaman); and Tier 5 `notables` (**Notables**). Needs `forge_academy`.
- `data/packs/04_age_of_steam/` — *The Age of Steam*: `coal`, `steam_engines`, `canned_food`; `coal_mine`, `engine_works`, `textile_mill`, `gasworks`, `cannery`, `market_hall`; the `steamship` (Paddle Steamer); and Tier 6 `machinists` (**Machinists**). Needs `manufactories`.
- `data/packs/05_electric_age/` — *The Electric Age*: `copper`, `light_bulbs`, `wireless_sets`; `copper_mine`, `power_station`, `lamp_works`, `wireless_works`, `tram_depot`, `picture_house`, `department_store`, `airship_mast`; the `airship`; and Tier 7 `engineers` (**Engineers**). Needs `steam`.
- `data/packs/06_digital_age/` — Modern & Aerospace epoch adding `silicon`, `microchips`, `electronics`, `composite`, `solar_plant`, `silicon_foundry`, `chip_fab`, `electronics_works`, `tech_stall`, `data_tower`, `aerodrome`, the crowning tier `innovators` (**Digital Citizens**), and flying craft (`scout_gyro`, `cargo_airship`). Needs `electric`.

*Tier ids stay `pioneers`, `settlers`, `citizens`, `merchants`, `notables`, `machinists`, `engineers` and `innovators` inside the pack files, so existing saves and custom packs keep working; players see the display names Founders, Homesteaders, Townsfolk, Guildfolk, Notables, Machinists, Engineers and Digital Citizens. The ladder follows each tier's `order`, so a new age can slot in between two others without editing them. Older saves switch new ages on when loaded.*

### Adding Your Own Pack
1. Create a directory such as `data/packs/04_my_pack/` with a `pack.toml`:
   ```toml
   id = "my_pack"
   name = "My Custom Pack"
   version = "0.1.0"
   load_order = 40
   enabled_by_default = true
   ```
2. Add any combination of `resources.toml`, `professions.toml`, `buildings.toml`, `tiers.toml`, `techs.toml`, `milestones.toml` (milestone steps with a `goal` and `reward`) and `stories.toml` (letters with `choices`, opened at the start, when a tier is reached, or drawn at random). A tier's `era_year` and `age_name` set the chronicle's calendar. Buildings accept `max_hp` (default 500) and units `building_damage_mult` (default 1.0; how much of their attack reaches a building).
3. **Automatic 3D Rendering & Custom `.glb` Drop-Ins:** Any building defining an `archetype` renders immediately with cohesive procedural PBR materials, or place a custom `.glb` under `assets/models/` and set `model`, `model_scale`, `model_yaw_deg`, and `model_offset` in `buildings.toml` or `professions.toml` (see [assets/models/README.md](assets/models/README.md)).
4. **Patching Township Progression:** Use `[[tier_patches]]` in `tiers.toml` to inject new required buildings, service tags, or goods into existing tiers (`target_tier_id`, or `target_tier_before = "..."` for whichever tier sits directly below another). `[[building_patches]]` in `buildings.toml` add trainable units or stall goods to buildings from other packs, a profession's `unlock_tier` gates training, and `requires = ["pack_id"]` in `pack.toml` skips a pack whose foundation is switched off.
5. **Custom Rust Logic:** Implement `sim_core::BuildingBehavior` in `crates/sim_core/src/plugin.rs`, register it in `BehaviorRegistry`, and reference its ID via `behavior_id = "..."` in `buildings.toml`.

---

## Project Layout

```text
archipelago-1503/
├── Cargo.toml                         # Workspace root (sim_core + game_client)
├── AGENTS.md / CLAUDE.md              # Mandatory README-sync & visual standards
├── LICENSE                            # MIT License
├── README.md
├── docs/
│   ├── DESIGN_BIBLE.md                # Source of truth for look, feel, sound & wording
│   ├── ROADMAP.md                     # Improvement catalog & release-by-release task list
│   └── release-notes/                 # Per-release notes & "Test it" steps (used by CI)
├── packaging/
│   ├── archipelago-1503.png / .svg / .ico  # Application icons (Linux, macOS .icns source & Windows .ico)
│   ├── archipelago-1503.desktop       # Linux desktop entry
│   ├── macos/Info.plist               # macOS Archipelago.app bundle metadata
│   └── windows/archipelago-1503.iss   # Windows Inno Setup per-user installer script
├── scripts/
│   ├── build-appimage.sh              # Local Linux AppImage builder
│   ├── package-macos-dmg.sh           # Local & CI macOS .app + .dmg packager (arm64 & x86_64)
│   ├── check-readme-sync.sh           # Enforces README <-> repo & screenshot sync
│   └── capture-screenshots.sh         # Renders the README screenshots on a hidden virtual display
├── assets/
│   ├── screenshots/                   # In-game screenshots for README
│   ├── sounds/                        # Maritime ambience & 13 CC0 music tracks (10 on the radio, 3 combat cues)
│   ├── templates/                     # 2D paintable PNG texture/skin templates
│   └── models/                        # Custom .glb model drop-in slot
├── data/packs/
│   ├── 01_dawn/                       # Base game: founding economy, shipyard & land units
│   ├── 02_forge_and_academy/          # Forge, Royal Academy & Tier 4 Guildfolk
│   ├── 03_manufactories/              # Notables: glass, print, clocks, coffee & the University
│   ├── 04_age_of_steam/               # Machinists: coal, engines, gas light, tins & steamers
│   ├── 05_electric_age/               # Engineers: copper, electric light, wireless, trams & airships
│   └── 06_digital_age/                # Digital Citizens, Solar/Chips & Flying Craft
└── crates/
    ├── sim_core/                      # Headless deterministic simulation & pack registry
    │   └── src/
    │       ├── registry.rs            # TOML PackLoader, ContentRegistry & tier patches
    │       ├── chronicle.rs           # Calendar, milestones, letters with choices & charters (ways to win)
    │       ├── diplomacy.rs           # Autonomous AI island cultures & diplomacy
    │       ├── plugin.rs              # Trait-based BuildingBehavior plugin registry
    │       ├── world.rs               # Standard..Continental archipelago & secret generator
    │       ├── logistics.rs           # Road-preferring land & water A* pathfinding
    │       ├── economy.rs             # Stockpile, house needs, stalls, research state
    │       ├── units.rs               # Land units, naval vessels, transports & aircraft
    │       ├── weather.rs             # Rain, storms & drought: work speed, battered ships, havens
    │       ├── fire.rs                # Fires: breaking out, spreading, the Fire Watch and wells
    │       ├── fever.rs               # Fever: households falling ill, the physician and the bathhouse
    │       ├── pirates.rs             # Pirates off the point: the toll, the battery and the bounty
    │       ├── feast.rs               # Feasts at the Marketplace: cost, effects and the rest after
    │       ├── requests.rs            # Neighbours who run short and ask the realm for help
    │       ├── thoughts.rs            # What the villagers think about: news, trades, small matters
    │       ├── monuments.rs           # Monuments raised in stages, such as the Cathedral
    │       ├── sim.rs                 # Fixed-tick Simulation engine & save/load JSON
    │       └── tests.rs               # Integration tests
    └── game_client/                   # Bevy 0.19 + egui cross-platform 3D client
        └── src/
            ├── main.rs                # App wiring, lighting & camera setup
            ├── building_art.rs        # Cohesive multi-variant 3D building architecture
            ├── ui_art.rs              # Painterly UI card & resource icons + oak theme
            ├── textures.rs            # 256x256 procedural PBR albedo & normal maps
            ├── world_render.rs        # Smooth terrain mesh, ocean waves, mountains & props
            ├── entity_render.rs       # Ships, aircraft, articulated NPCs & smoke FX
            ├── input.rs               # Camera, placement, box-select & contextual orders
            ├── hud.rs                 # Minimap, inspector, notices; puts the panels together
            ├── kit.rs                 # Shared colours, glyphs, buttons & menu frames
            ├── top_bar.rs             # The one-row bar: gold, people, date, pinned & short goods, panels
            ├── stores.rs              # The Stores: every good, what makes it, what uses it
            ├── build_menu.rs          # The build menu, which grows with the realm's ages
            ├── trade.rs / research.rs # Buying & selling; the scholars' subjects
            ├── goods_guide.rs         # How a good is made, step by step, and who wants it
            ├── neighbours.rs          # The peoples we have met: requests, attitude, trade & war
            ├── minds.rs               # Villager minds: everyone's mood and thoughts, and the model's setup
            ├── house_card.rs          # A household's wants as pictures
            ├── game_menu.rs           # The menu and its Settings page
            ├── saves_ui.rs            # Saved realms: sealed sheets for your own, a clock for autosaves
            ├── new_age.rs             # The proclamation of a new age
            ├── feast_menu.rs / feast_render.rs # Choosing a feast; garlands, dancers, fireworks & the race
            ├── menu_shots.rs          # Photographs every menu on the hidden display before a release
            ├── chronicle_ui.rs        # The letter on the desk, Chronicle window & milestone tracker
            ├── showcase.rs            # Optional env-triggered showcase screenshot capture
            ├── sky.rs                 # Day & night, weather light, haze & sea; rain, lightning, night lights
            ├── title.rs               # Title screen: continue, found a realm under a charter, load
            ├── whats_new.rs           # What's New panel & per-release "Test it" notes
            ├── sound.rs               # Cross-platform stereo mixer (PipeWire/Pulse/ALSA, CoreAudio & WASAPI) + Old Forge Radio
            ├── npc_mind.rs            # Asks an optional language model for thoughts, and keeps its setup
            ├── autosave.rs            # Autosaves per realm, saving on leaving, save sheets & charts
            └── updater.rs             # GitHub Release updater (1-click AppImage + Windows/macOS downloads & pack sync)
```

## License & Assets

- Code & framework released under the [MIT License](LICENSE).
- Bundled 3D nature & prop decoration assets in `assets/kaykit/` are from **KayKit: Medieval Hexagon Pack (1.0)** by Kay Lousberg, licensed under **CC0 1.0 Universal (Public Domain)**.
- Bundled CC0 folk/medieval music tracks in `assets/sounds/` are credited in [assets/sounds/CREDITS.txt](assets/sounds/CREDITS.txt).

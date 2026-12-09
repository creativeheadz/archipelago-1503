# Archipelago 1503

A Linux-first, cross-platform **city-builder & RTS framework + playable 3D prototype** inspired by **Anno 1503** and **Age of Empires II**, built in **Rust** with **Bevy 0.19** and **egui**.

It pairs a pure, deterministic simulation core (`sim_core`) with a **layered TOML + Rust Behavior Plug-and-Play system**, so new resources, professions, buildings, technologies, and township progression gates can be slotted in without rewriting engine code.

---

## Quick Play on Linux (Prebuilt AppImage — No Compiling)

Download `Archipelago-1503-x86_64.AppImage` from the [GitHub Releases](https://github.com/creativeheadz/archipelago-1503/releases) page, then run:

```bash
chmod +x Archipelago-1503-x86_64.AppImage
./Archipelago-1503-x86_64.AppImage
```

*(Built on Ubuntu 22.04 for broad Linux compatibility; savegames are stored in `~/.local/share/archipelago-1503/savegame.json`. To load custom packs with the AppImage, run `ARCHIPELAGO_PACKS_DIR=/path/to/packs ./Archipelago-1503-x86_64.AppImage`.)*

### Self-Updating
- Click **Updates** in the top bar (or leave **Check GitHub on startup** enabled):
  - **Content & Packs (`main` commit hash):** Checks the latest commit on `creativeheadz/archipelago-1503` and syncs updated `data/packs/` & `assets/` into `~/.local/share/archipelago-1503/content/`.
  - **Engine Binary (`releases/latest`):** When running as an AppImage, downloads and replaces `$APPIMAGE` in place with a 1-click relaunch when a newer release tag is published.

You can also build the AppImage locally from source anytime:
```bash
./scripts/build-appimage.sh
# Outputs dist/Archipelago-1503-x86_64.AppImage
```

---

## Highlights

- **Faithful Anno 1503 Early Economy:**
  - Start at a **Coastal Contor** with a **Marketplace**, **Dirt Roads**, **Pioneer Houses**, **Woodcutter's Hut**, **Stonemason (Rock Chipper)**, **Fisher's Hut**, and **Hunting Lodge**.
  - **Market Stall Economy:** Citizens buy Food, Cloth, Ale, Salt, and Manuscripts from stalls in range to generate Gold coins—over-building high-upkeep industries before your population can support them drains your treasury.
  - **Tiered Township Progression:** Automatically advance houses from **Pioneers → Settlers → Citizens** (and **Merchants** with the expansion pack) as population thresholds, goods, and public service buildings (**Marketplace**, **Chapel**, **Tavern**, **Royal Academy**) are satisfied.
  - **Living Logistics (*Wuselfaktor*):**
  - Articulated harvesters, villagers, soldiers, and shoppers turn toward their destination, swing arms and legs while walking, chop/mine while working, and rest when standing idle.
  - **Market Carts** pathfind along your A* road network (preferring **Dirt Roads** over open grass) to haul finished output into your Warehouse stockpile.
  - **Autosaves & Game Menu:** Press `Esc` for the Game Menu (Continue Latest Autosave, Manual Save/Load, Peaceful/Skirmish toggle, New Archipelago) with 3 rotating background autosave slots every 90 seconds in `~/.local/share/archipelago-1503/saves/`.
- **Age of Empires II Hybrid Layer:**
  - Box-select and command **Villagers** (directly chop trees or mine deposits), **Island Scouts**, **Militiamen**, **Crossbowmen**, and **Trade Ships** across water.
  - Toggle between **Peaceful** builder mode and **Skirmish** mode with **Watchtowers** and **Corsair Raiders**.
- **Camera & Soundpack:** Smooth damped camera (`WASD`/Middle-drag pan, `Q`/`E` rotate, `R`/`F` pitch tilt, wheel zoom) plus a built-in synthesized maritime soundpack (ocean surf, distant seagulls, acoustic lute phrases, build/coin/fanfare SFX, toggleable via `SFX:On` or the `Esc` Game Menu; or drop custom `.wav`s into `assets/sounds/`).
- **Plug-and-Play Content Packs & Rust Hooks:**
  - Layer modular packs from `data/packs/` via TOML (`resources.toml`, `professions.toml`, `buildings.toml`, `tiers.toml`, `techs.toml`).
  - Includes an example expansion pack (`02_aoe_expansion_example`) that slots in **Metal Forge**, **Royal Academy**, **Archery Range**, **Steel**, **Manuscripts**, **Crossbowmen**, **Tier 4 Merchants**, and `[[tier_patches]]` that gate progression on new buildings.
  - Toggle packs live from the in-game **Plug-and-Play Packs** window.
- **Procedural 3D Isometric Client:**
  - Smooth height-and-color-blended 3-island archipelago terrain, animated scrolling ocean wave normals, procedural PBR textures (half-timbered *Fachwerk* walls, timber planks, roof shingles, stone masonry, cobblestone pavers), and optional `.glb` model loading via `BuildingDef.model`.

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
Bevy uses Vulkan/OpenGL and X11/Wayland windowing (audio is intentionally omitted from `game_client` features so `libasound2-dev` is not required):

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

### Run the Simulation Tests
```bash
cargo test --workspace
```

---

## Controls & Quick-Start Guide

### Controls
| Input | Action |
| :--- | :--- |
| `W` `A` `S` `D` or Arrow Keys | Pan camera across the archipelago |
| `Q` / `E` | Rotate camera yaw |
| Mouse Wheel | Zoom in / out |
| Click / Drag Minimap | Jump camera directly to any island |
| Left-Click (Build Mode) | Place building (`Shift+Click` to keep placing; drag for Dirt Roads) |
| Right-Click / `Esc` | Cancel Build/Demolish mode |
| Left-Click / Drag Box (Select Mode) | Select building or box-select AoE2 units |
| Right-Click (Units Selected) | **Move** to land/water, **Gather** resource tile (Villagers), or **Attack** Raiders |
| `X` | Toggle Demolish mode |

### Suggested First 5 Minutes
1. Open the **Infra** tab (bottom-right) and place a **Marketplace** inland near your starting **Coastal Contor**, then connect them with **Dirt Roads**.
2. Open **Houses** and build 3–4 **Citizen Houses** inside the Marketplace circle.
3. Open **Gather** & **Food** to build a **Woodcutter's Hut** (near trees), a **Stonemason** (near grey stone outcrops), a **Fisher's Hut** (on the shore), and a **Food Market Stall** near your houses.
4. Watch your Woodcutter & Fisher supply goods while **Market Carts** haul crates down your roads and residents buy food for Gold.
5. Once population hits 8+, unlock and build a **Chapel**, **Sheep Farm**, **Weaver's Hut**, and **Cloth Market Stall** to evolve Pioneers into **Settlers**!
6. Click **Plug-and-Play Packs** in the top bar to inspect all loaded modules or toggle the **Metal Forge & Royal Academy** expansion pack.

---

## Plug-and-Play Framework Guide

All content is loaded from `data/packs/` in ascending `load_order`:

- `data/packs/01_anno1503_pilot/` — Core Anno 1503 starter buildings, production chains, market stalls, citizen tiers, and AoE2 units.
- `data/packs/02_aoe_expansion_example/` — Example expansion pack adding `steel`, `manuscripts`, `master_smith`, `scholar`, `crossbowman`, `metal_forge`, `academy`, `archery_range`, Tier 4 `merchants`, and `[[tier_patches]]` requiring a Metal Forge & Royal Academy for township progression.

### Adding Your Own Pack
1. Create a directory such as `data/packs/03_my_pack/` with a `pack.toml`:
   ```toml
   id = "my_pack"
   name = "My Custom Pack"
   version = "0.1.0"
   load_order = 30
   enabled_by_default = true
   ```
2. Add any combination of `resources.toml`, `professions.toml`, `buildings.toml`, `tiers.toml`, and `techs.toml`.
3. **Automatic 3D Rendering & Custom `.glb` Drop-Ins:** Any building defining an `archetype` (`house`, `cabin`, `quarry`, `dock_hut`, `farm`, `workshop`, `forge`, `kiln`, `mine`, `stall`, `chapel`, `tavern`, `academy`, `barracks`, `harbor`, `tower`, `warehouse`, `marketplace`) renders immediately with procedural PBR materials. To use a custom `.glb` mesh instead, place it under `assets/models/` and set `model`, `model_scale`, `model_yaw_deg`, and `model_offset` in `buildings.toml` or `professions.toml` (see [assets/models/README.md](assets/models/README.md)). Dropping `assets/models/castle_ruins.glb` also automatically upgrades the outlying island ruins landmark.
4. **Patching Township Progression:** Use `[[tier_patches]]` in `tiers.toml` to inject new required buildings, service tags, or goods into existing tiers:
   ```toml
   [[tier_patches]]
   target_tier_id = "settlers"
   add_required_buildings = ["metal_forge", "academy"]
   add_service_needs = [{ service_tag = "academy", required_for_upgrade = true }]
   ```
5. **Custom Rust Logic:** For bespoke mechanics beyond recipes/services, implement `sim_core::BuildingBehavior` in `crates/sim_core/src/plugin.rs`, register it in `BehaviorRegistry`, and reference its ID via `behavior_id = "..."` in `buildings.toml`.

---

## Project Layout

```text
archipelago-1503/
├── Cargo.toml                         # Workspace root (sim_core + game_client)
├── LICENSE                            # MIT License
├── README.md
├── data/packs/
│   ├── 01_anno1503_pilot/             # Base Anno 1503 + AoE2 hybrid pack
│   └── 02_aoe_expansion_example/      # Plug-and-play Forge & Academy expansion
└── crates/
    ├── sim_core/                      # Headless deterministic simulation & pack registry
    │   └── src/
    │       ├── registry.rs            # TOML PackLoader, ContentRegistry & tier patches
    │       ├── plugin.rs              # Trait-based BuildingBehavior plugin registry
    │       ├── world.rs               # 3-island archipelago map & deposit generator
    │       ├── logistics.rs           # Road-preferring land & water A* pathfinding
    │       ├── economy.rs             # Stockpile, house needs, stalls, research state
    │       ├── units.rs               # Controllable AoE2 units, ships & raiders
    │       ├── sim.rs                 # Fixed-tick Simulation engine & save/load JSON
    │       └── tests.rs               # Integration tests
    └── game_client/                   # Bevy 0.19 + egui cross-platform 3D client
        └── src/
            ├── main.rs                # App wiring, lighting & camera setup
            ├── textures.rs            # Procedural PBR albedo & normal map generator
            ├── world_render.rs        # Smooth terrain mesh, ocean waves & props
            ├── entity_render.rs       # Archetype/.glb 3D buildings, actors & gizmos
            ├── input.rs               # Camera, placement, box-select & right-click orders
            └── hud.rs                 # Resource bar, minimap, inspector & pack modal
```

## License & Assets

- Code & framework released under the [MIT License](LICENSE).
- Bundled 3D medieval buildings, props, trees, and rocks in `assets/kaykit/` are from **KayKit: Medieval Hexagon Pack (1.0)** by Kay Lousberg, licensed under **CC0 1.0 Universal (Public Domain)**.

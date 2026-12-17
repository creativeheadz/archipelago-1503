# Archipelago — Project Engineering Instructions

## Mandatory Rule: Always Bump, Tag & Publish Releases for Testers
- **Always bump the workspace version (`Cargo.toml` + `Cargo.lock`), sync `README.md` (and `assets/screenshots/` when UI/visuals change), commit, tag (`vX.Y.Z`), and push (`main` + tag) after completing gameplay/UI changes** so GitHub Actions builds and publishes the release automatically for external testers (and the in-game self-updater picks it up).
- When `/home/andrei/Applications/Archipelago-1503-x86_64.AppImage` exists locally, also rebuild `./scripts/build-appimage.sh` and copy `dist/Archipelago-1503-x86_64.AppImage` into `~/Applications/`.

## Mandatory Rule: README & Release Synchronization (Zero Drift)
- **`README.md` MUST ALWAYS stay 100% in sync with the repository and every release.**
- Whenever any version bump (`Cargo.toml`), new content pack (`data/packs/*`), new map size, building, ship/unit, civilization tier, control/hotkey, or gameplay system is added or changed, **update `README.md` in the same change/release** before committing or tagging.
- `README.md` must display the current workspace version from `Cargo.toml` (e.g. `vX.Y.Z`), document all active packs under `data/packs/`, list accurate controls/features/layout, and include up-to-date in-game screenshots under `assets/screenshots/`.
- Run `./scripts/check-readme-sync.sh` before any release tag (`v*`); CI (`.github/workflows/release.yml`) also runs this check automatically.
- Refresh screenshots with `./scripts/capture-screenshots.sh`. It renders on a hidden virtual display; never open the game window on the desktop to capture. Look at every captured image before committing it.

## Mandatory Rule: Every Release Is Immediately Testable
- Each release ships something new that can be seen or played within two minutes of launching. Refactors, performance and framework work only ship attached to a visible change.
- Each release has a short "Test it" block (in `docs/ROADMAP.md`, the GitHub release notes and the in-game What's New panel once it exists) telling the tester exactly what to try.
- Old saves keep loading: new save fields get defaults.

## Design Bible & Roadmap
- [`docs/DESIGN_BIBLE.md`](docs/DESIGN_BIBLE.md) is the source of truth for look, motion, sound, interface and wording. Check every new or changed asset against its on-model checklist before tagging.
- **All visual assets are authored in this repository** (generated geometry, procedural textures, our own shaders and icons). Do not download model, texture or icon packs, whatever their licence. Fonts under the SIL Open Font Licence and CC0 music are the only third-party media allowed, and each is logged in a credits file.
- [`docs/ROADMAP.md`](docs/ROADMAP.md) is the improvement catalog and release plan. Work from it, tick tasks as they ship, and add new findings to it.

## Visual Language Standard
- Every building, house tier, workshop, mine, ship, flying craft, and character must have a **distinct, self-explanatory, modern stylized 3D silhouette and UI card icon** so players can recognize its function at a glance without clicking.
- Residential tiers must look like authentic houses (never castles for Guildfolk houses) and provide multiple visual variants per tier to avoid monotonous repetition.

## Naming
- The game is called **Archipelago**. Player-facing text, pack names, code comments and documentation never name other games.
- Population tiers are displayed as **Founders, Homesteaders, Townsfolk, Guildfolk, Notables, Machinists, Engineers, Digital Citizens**; their ids stay `pioneers`, `settlers`, `citizens`, `merchants`, `notables`, `machinists`, `engineers`, `innovators` so saves and custom packs keep working. The dwelling is the **House**.
- Each release adds its entry at the top of `RELEASE_NOTES` in `crates/game_client/src/whats_new.rs` (a test fails if the current version has none) and writes `docs/release-notes/vX.Y.Z.md` (highlights and "Test it" steps), which CI publishes as the GitHub release text.
- A new age brings its own story: give its tier an `era_year` (later than the tier below) and an `age_name`, add milestone steps in the pack's `milestones.toml`, and add a letter for its arrival (`trigger = { kind = "tier_reached", ... }`) plus a few deck letters in `stories.toml`. Every letter keeps a choice that costs nothing. `test_every_milestone_and_letter_names_loaded_content` checks the ids, the free choice and the rising years.
- The repository, AppImage file name and data folder keep the technical slug `archipelago-1503` until a dedicated migration release (roadmap ID-03); do not rename them piecemeal.

## Git
- Never add attribution trailers (`Co-Authored-By`, session trailers, etc.) to commit messages or PR descriptions.

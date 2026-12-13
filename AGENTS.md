# Archipelago 1503 — Project Engineering Instructions

## Mandatory Rule: Always Bump, Tag & Publish Releases for Testers
- **Always bump the workspace version (`Cargo.toml` + `Cargo.lock`), sync `README.md` (and `assets/screenshots/` when UI/visuals change), commit, tag (`vX.Y.Z`), and push (`main` + tag) after completing gameplay/UI changes** so GitHub Actions builds and publishes the release automatically for external testers (and the in-game self-updater picks it up).
- When `/home/andrei/Applications/Archipelago-1503-x86_64.AppImage` exists locally, also rebuild `./scripts/build-appimage.sh` and copy `dist/Archipelago-1503-x86_64.AppImage` into `~/Applications/`.

## Mandatory Rule: README & Release Synchronization (Zero Drift)
- **`README.md` MUST ALWAYS stay 100% in sync with the repository and every release.**
- Whenever any version bump (`Cargo.toml`), new content pack (`data/packs/*`), new map size, building, ship/unit, civilization tier, control/hotkey, or gameplay system is added or changed, **update `README.md` in the same change/release** before committing or tagging.
- `README.md` must display the current workspace version from `Cargo.toml` (e.g. `vX.Y.Z`), document all active packs under `data/packs/`, list accurate controls/features/layout, and include up-to-date in-game screenshots under `assets/screenshots/`.
- Run `./scripts/check-readme-sync.sh` before any release tag (`v*`); CI (`.github/workflows/release.yml`) also runs this check automatically.

## Visual Language Standard
- Every building, house tier, workshop, mine, ship, flying craft, and character must have a **distinct, self-explanatory, modern stylized 3D silhouette and UI card icon** so players can recognize its function at a glance without clicking.
- Residential tiers must look like authentic houses (never castles for merchant houses) and provide multiple visual variants per tier to avoid monotonous repetition.

## Git
- Never add attribution trailers (`Co-Authored-By`, session trailers, etc.) to commit messages or PR descriptions.

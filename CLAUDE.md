# Archipelago 1503 — Claude & Agent Instructions

See [AGENTS.md](AGENTS.md) for all project rules. In particular:

1. **Always Release for Testers:** Always bump `Cargo.toml` version (`vX.Y.Z`), update `README.md` + `Cargo.lock`, commit, tag, and push (`main` + tag) after feature/bugfix work so GitHub Releases publishes updated binaries for testers (and update `~/Applications/Archipelago-1503-x86_64.AppImage` locally).
2. **Zero README Drift:** `README.md` MUST be kept in sync with `Cargo.toml` version, `data/packs/*`, controls, features, project layout, and in-game screenshots (`assets/screenshots/`) on every feature update and release. Always run `./scripts/check-readme-sync.sh` before tagging a release.
3. **Visual Language:** All buildings, houses (multi-variant per tier, authentic domestic architecture), workshops, ships, flying craft, and NPCs must have high-spec, immediately readable 3D silhouettes and matching UI icons.
4. **Git:** No attribution trailers in commits or PRs.

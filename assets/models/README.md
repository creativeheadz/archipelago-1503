# Custom 3D `.glb` Models

Drop any CC0 / custom `.glb` models here and reference them from `data/packs/*/buildings.toml` or `professions.toml`.

## Automatic Landmark Slot
- `castle_ruins.glb` — If present, automatically replaces the procedural stone ruins at the outlying Corsair Raider camp (`raider_camp_tile`).

## Building & Profession TOML Example
In `buildings.toml`:
```toml
model = "models/tavern.glb#Scene0"
model_scale = 0.85
model_yaw_deg = 90.0
model_offset = [0.0, 0.0, 0.0]
```

In `professions.toml`:
```toml
model = "models/wagon.glb#Scene0"
model_scale = 0.45
model_yaw_deg = 0.0
```

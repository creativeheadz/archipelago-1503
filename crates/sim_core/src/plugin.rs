use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

/// Pluggable visual / combat / aura events emitted by behaviors or combat for the client renderer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SimEvent {
    FloatingText {
        x: f32,
        y: f32,
        text: String,
        color: [f32; 3],
    },
    Projectile {
        from_x: f32,
        from_y: f32,
        to_x: f32,
        to_y: f32,
        color: [f32; 3],
    },
    BannerNotice {
        text: String,
    },
    /// A building collapsed under attack; the client leaves rubble on its footprint.
    BuildingDestroyed {
        x: f32,
        y: f32,
        width: u8,
        height: u8,
        def_id: String,
        player_owned: bool,
    },
    /// A war was decided: a rival surrendered (`victory`) or the player's last Contor fell.
    WarOutcome {
        culture_id: u32,
        victory: bool,
    },
    /// The first household of a new tier has moved in; the client proclaims the age.
    NewAge {
        tier_id: String,
    },
    /// A fire broke out here; the client rings the fire bell.
    FireBell {
        x: f32,
        y: f32,
    },
    /// The masons finished a stage of a monument; the client rings its bells.
    StageRaised {
        x: f32,
        y: f32,
        /// The last stage: the monument is whole.
        finished: bool,
    },
    /// A fever broke out here; the client sounds a soft chime.
    FeverNotice {
        x: f32,
        y: f32,
    },
    /// A feast begins at the Marketplace.
    FeastBegins {
        kind: crate::feast::FeastKind,
    },
    /// A neighbour is short of something and asks the realm for it.
    NeighbourAsks {
        culture_id: u32,
    },
    /// A pirate ship has come to lie off the point here; the client sounds the horn.
    PirateNotice {
        x: f32,
        y: f32,
    },
}

/// Snapshot passed to custom BuildingBehavior plugins so they can read surroundings and apply modifiers.
pub struct BuildingBehaviorView<'a> {
    pub building_id: u32,
    pub def_id: &'a str,
    pub center_x: f32,
    pub center_y: f32,
    pub island_id: u16,
    pub influence_radius: f32,
    pub active: bool,
    /// `None` for the player's buildings, otherwise the owning culture.
    pub owner_culture_id: Option<u32>,
    /// A workshop: it turns goods into other goods.
    pub is_workshop: bool,
}

#[derive(Debug, Default)]
pub struct BehaviorOutput {
    /// Building entity IDs -> speed multiplier bonus (e.g. 0.20 = +20%)
    pub building_speed_bonuses: HashMap<u32, f32>,
    /// Global research speed bonus added this tick
    pub research_speed_bonus: f32,
    /// Optional attack target (raider unit ID, damage) for defensive structures
    pub tower_shots: Vec<(u32, i32)>,
}

/// Minimal context visible to custom Rust building plugins.
pub struct WorldSnapshotForBehavior<'a> {
    pub dt: f32,
    pub buildings: &'a [BuildingBehaviorView<'a>],
    /// (unit_id, x, y, is_hostile) — hostility is judged from the evaluated building's owner.
    pub units: &'a [(u32, f32, f32, bool)],
}

/// Trait for code-level plug-and-play building behaviors referenced via `behavior_id` in TOML.
pub trait BuildingBehavior: Send + Sync {
    fn id(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn evaluate(
        &self,
        self_building: &BuildingBehaviorView<'_>,
        world: &WorldSnapshotForBehavior<'_>,
        cooldown_timer: &mut f32,
    ) -> BehaviorOutput;
}

/// Built-in plug-in: Metal Forge grants +20% speed aura to nearby smithies/toolmakers/smelters.
pub struct ForgeAuraBehavior;

impl BuildingBehavior for ForgeAuraBehavior {
    fn id(&self) -> &'static str {
        "forge_aura"
    }
    fn description(&self) -> &'static str {
        "Grants +20% production speed to nearby smelters, toolmakers, and workshops within influence radius."
    }
    fn evaluate(
        &self,
        me: &BuildingBehaviorView<'_>,
        world: &WorldSnapshotForBehavior<'_>,
        _cooldown: &mut f32,
    ) -> BehaviorOutput {
        let mut out = BehaviorOutput::default();
        if !me.active {
            return out;
        }
        let r2 = me.influence_radius * me.influence_radius;
        for other in world.buildings {
            if other.building_id == me.building_id || other.owner_culture_id != me.owner_culture_id
            {
                continue;
            }
            if matches!(
                other.def_id,
                "toolmaker" | "ore_smelter" | "charcoal_burner" | "metal_forge" | "brickworks"
            ) {
                let dx = other.center_x - me.center_x;
                let dy = other.center_y - me.center_y;
                if dx * dx + dy * dy <= r2 {
                    out.building_speed_bonuses.insert(other.building_id, 0.20);
                }
            }
        }
        out
    }
}

/// How much faster a guildhall makes the workshops in its reach work.
pub const GUILD_SPEED_BONUS: f32 = 0.15;

/// Built-in plug-in: a Guildhall sets the masters over the workshops in its reach, which work
/// faster for it.
pub struct GuildAuraBehavior;

impl BuildingBehavior for GuildAuraBehavior {
    fn id(&self) -> &'static str {
        "guild_aura"
    }
    fn description(&self) -> &'static str {
        "Workshops within its reach work 15% faster."
    }
    fn evaluate(
        &self,
        me: &BuildingBehaviorView<'_>,
        world: &WorldSnapshotForBehavior<'_>,
        _cooldown: &mut f32,
    ) -> BehaviorOutput {
        let mut out = BehaviorOutput::default();
        if !me.active {
            return out;
        }
        let r2 = me.influence_radius * me.influence_radius;
        for other in world.buildings {
            if !other.is_workshop
                || other.owner_culture_id != me.owner_culture_id
                || other.island_id != me.island_id
            {
                continue;
            }
            let dx = other.center_x - me.center_x;
            let dy = other.center_y - me.center_y;
            if dx * dx + dy * dy <= r2 {
                // Two guildhalls over one workshop do no more than one.
                out.building_speed_bonuses.insert(other.building_id, GUILD_SPEED_BONUS);
            }
        }
        out
    }
}

/// Built-in plug-in: Royal Academy accelerates tech research by +35%.
pub struct AcademyResearchBehavior;

impl BuildingBehavior for AcademyResearchBehavior {
    fn id(&self) -> &'static str {
        "academy_research"
    }
    fn description(&self) -> &'static str {
        "Each active Royal Academy accelerates technology research by +35%."
    }
    fn evaluate(
        &self,
        me: &BuildingBehaviorView<'_>,
        _world: &WorldSnapshotForBehavior<'_>,
        _cooldown: &mut f32,
    ) -> BehaviorOutput {
        let mut out = BehaviorOutput::default();
        if me.active {
            out.research_speed_bonus = 0.35;
        }
        out
    }
}

/// Built-in plug-in: Watchtower auto-targets nearby hostile raiders.
pub struct WatchtowerDefenseBehavior;

impl BuildingBehavior for WatchtowerDefenseBehavior {
    fn id(&self) -> &'static str {
        "watchtower_defense"
    }
    fn description(&self) -> &'static str {
        "Automatically fires defensive bolts at raiders and wartime enemies within 7.5 tiles."
    }
    fn evaluate(
        &self,
        me: &BuildingBehaviorView<'_>,
        world: &WorldSnapshotForBehavior<'_>,
        cooldown: &mut f32,
    ) -> BehaviorOutput {
        let mut out = BehaviorOutput::default();
        if !me.active {
            return out;
        }
        *cooldown = (*cooldown - world.dt).max(0.0);
        if *cooldown > 0.0 {
            return out;
        }
        let range = 7.5_f32;
        let mut best: Option<(u32, f32)> = None;
        for &(uid, ux, uy, hostile) in world.units {
            if !hostile {
                continue;
            }
            let d2 = (ux - me.center_x).powi(2) + (uy - me.center_y).powi(2);
            if d2 <= range * range && best.map_or(true, |(_, bd2)| d2 < bd2) {
                best = Some((uid, d2));
            }
        }
        if let Some((uid, _)) = best {
            out.tower_shots.push((uid, 16));
            *cooldown = 1.4;
        }
        out
    }
}

/// Built-in plug-in: a harbour battery fires its guns at pirate ships and raiders in its reach.
pub struct BatteryDefenseBehavior;

impl BuildingBehavior for BatteryDefenseBehavior {
    fn id(&self) -> &'static str {
        "battery_defense"
    }
    fn description(&self) -> &'static str {
        "Fires its cannon at pirate ships, raiders and wartime enemies within its reach."
    }
    fn evaluate(
        &self,
        me: &BuildingBehaviorView<'_>,
        world: &WorldSnapshotForBehavior<'_>,
        cooldown: &mut f32,
    ) -> BehaviorOutput {
        let mut out = BehaviorOutput::default();
        if !me.active {
            return out;
        }
        *cooldown = (*cooldown - world.dt).max(0.0);
        if *cooldown > 0.0 {
            return out;
        }
        let range = me.influence_radius.max(6.0);
        let mut best: Option<(u32, f32)> = None;
        for &(uid, ux, uy, hostile) in world.units {
            if !hostile {
                continue;
            }
            let d2 = (ux - me.center_x).powi(2) + (uy - me.center_y).powi(2);
            if d2 <= range * range && best.map_or(true, |(_, bd2)| d2 < bd2) {
                best = Some((uid, d2));
            }
        }
        if let Some((uid, _)) = best {
            out.tower_shots.push((uid, 34));
            *cooldown = 2.6;
        }
        out
    }
}

/// Registry where custom Rust behaviors can be plugged in alongside TOML definitions.
#[derive(Clone, Default)]
pub struct BehaviorRegistry {
    behaviors: HashMap<String, Arc<dyn BuildingBehavior>>,
}

impl std::fmt::Debug for BehaviorRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let keys: Vec<&String> = self.behaviors.keys().collect();
        f.debug_struct("BehaviorRegistry")
            .field("behaviors", &keys)
            .finish()
    }
}

impl BehaviorRegistry {
    pub fn with_defaults() -> Self {
        let mut reg = Self::default();
        reg.register(Arc::new(ForgeAuraBehavior));
        reg.register(Arc::new(AcademyResearchBehavior));
        reg.register(Arc::new(WatchtowerDefenseBehavior));
        reg.register(Arc::new(BatteryDefenseBehavior));
        reg.register(Arc::new(GuildAuraBehavior));
        reg
    }

    pub fn register(&mut self, behavior: Arc<dyn BuildingBehavior>) {
        self.behaviors.insert(behavior.id().to_string(), behavior);
    }

    pub fn get(&self, id: &str) -> Option<&Arc<dyn BuildingBehavior>> {
        self.behaviors.get(id)
    }

    pub fn list(&self) -> Vec<(&str, &str)> {
        let mut items: Vec<_> = self
            .behaviors
            .values()
            .map(|b| (b.id(), b.description()))
            .collect();
        items.sort_by_key(|(id, _)| *id);
        items
    }
}

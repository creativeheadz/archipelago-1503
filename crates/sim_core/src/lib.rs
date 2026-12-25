pub mod chronicle;
pub mod diplomacy;
pub mod economy;
pub mod logistics;
pub mod npc;
pub mod plugin;
pub mod registry;
pub mod sim;
pub mod units;
pub mod weather;
pub mod feast;
pub mod requests;
mod thoughts;
pub mod fever;
pub mod pirates;
pub mod monuments;
pub mod fire;
pub mod world;

#[cfg(test)]
mod tests;

pub use diplomacy::{ALLIANCE_ATTITUDE, AiCulture, DiplomaticRelation, PACT_ATTITUDE};
pub use requests::{NeighbourRequest, REQUEST_ATTITUDE, REQUEST_SECS};
pub use feast::{FEAST_SECS, FEASTS, FeastCost, FeastKind};
pub use economy::{ActiveResearch, BuildingEntity, ConnectivityWarning, EconomyStats, HouseState};
pub use logistics::{ActorKind, ActorTask, WuselActor};
pub use npc::{FreewillIntent, HairStyle, HatStyle, NpcAccessory, NpcAppearance, NpcProfile};
pub use plugin::{BehaviorRegistry, BuildingBehavior, SimEvent};
pub use registry::{
    BuildingCategory, BuildingDef, Exposure, CitizenTierDef, ContentRegistry, PackManifest, PlacementRule,
    ProductionChainStep, ProfessionDef, ProfessionRole, RegistryError, ResourceCategory,
    MilestoneDef, MilestoneGoal, ResourceDef, StoryChoiceDef, StoryDef, StoryTrigger, TechDef,
    TechEffect,
};
pub use chronicle::{CHARTER_KINDS, CharterKind, Chronicle, ChronicleEntry, ChronicleKind, group_thousands};
pub use sim::{MAX_TRAIN_QUEUE, PlacementResult, SimCommand, Simulation};
pub use units::{FormationKind, UnitEntity, UnitFaction, UnitOrder};
pub use weather::{Weather, WeatherKind};
pub use world::{MapSecret, MapSizePreset, SecretKind, TerrainKind, Tile, WorldMap};

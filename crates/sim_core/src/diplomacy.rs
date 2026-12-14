use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiplomaticRelation {
    Neutral,
    TradePact,
    Alliance,
    War,
    /// A culture that surrendered and now pays tribute.
    Vassal,
}

impl DiplomaticRelation {
    pub fn label(self) -> &'static str {
        match self {
            Self::Neutral => "Neutral",
            Self::TradePact => "Trade Pact",
            Self::Alliance => "Allied",
            Self::War => "At War",
            Self::Vassal => "Vassal",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiCulture {
    pub id: u32,
    pub name: String,
    pub leader_name: String,
    pub motto: String,
    pub island_id: u16,
    pub hub_tile: (u16, u16),
    pub color: [f32; 3],
    pub relation: DiplomaticRelation,
    pub attitude: i32,
    pub discovered: bool,
    pub population: i32,
    pub tier_id: String,
    pub treasury: f32,
    pub specialty_export: String,
    pub desired_import: String,
    pub development_timer: f32,
    pub trade_income_timer: f32,
    /// Countdown to the next defender mustered at the Contor while at war.
    #[serde(default)]
    pub garrison_timer: f32,
    /// The Contor has fallen and the culture awaits the victor's terms.
    #[serde(default)]
    pub capitulated: bool,
    /// The island was annexed; the culture no longer acts.
    #[serde(default)]
    pub defeated: bool,
    /// Gold per minute paid to the player while a Vassal.
    #[serde(default)]
    pub tribute_per_min: f32,
    /// Damage the player dealt to this culture's buildings in the current war (sets reparations).
    #[serde(default)]
    pub war_damage_taken: i32,
}

impl AiCulture {
    pub fn attitude_label(&self) -> &'static str {
        match self.attitude {
            80..=100 => "Devoted",
            60..=79 => "Friendly",
            40..=59 => "Cordial",
            20..=39 => "Wary",
            _ => "Hostile",
        }
    }
}

pub struct CultureTemplate {
    pub name: &'static str,
    pub leader: &'static str,
    pub motto: &'static str,
    pub color: [f32; 3],
    pub export: &'static str,
    pub import: &'static str,
}

pub const CULTURE_TEMPLATES: &[CultureTemplate] = &[
    CultureTemplate {
        name: "Hanseatic Guild of Bergedorf",
        leader: "Alderman Henrik Voss",
        motto: "Fair Winds & Honest Coin",
        color: [0.22, 0.56, 0.78],
        export: "cloth",
        import: "fish",
    },
    CultureTemplate {
        name: "Sovereign Duchy of Valen",
        leader: "Duchess Elena de Valen",
        motto: "Iron, Salt, and Crown",
        color: [0.76, 0.56, 0.20],
        export: "salt",
        import: "alcohol",
    },
    CultureTemplate {
        name: "Maritima Free Republic",
        leader: "Consul Matteo Conti",
        motto: "Every Harbor a Horizon",
        color: [0.28, 0.66, 0.44],
        export: "tools",
        import: "salt",
    },
    CultureTemplate {
        name: "Aurelian Scholars' League",
        leader: "Magister Clara Lindqvist",
        motto: "Light Beyond the Sea",
        color: [0.58, 0.36, 0.74],
        export: "manuscripts",
        import: "cloth",
    },
    CultureTemplate {
        name: "Solis Ironworks Syndicate",
        leader: "Director Bram Kael",
        motto: "Forged for Tomorrow",
        color: [0.80, 0.36, 0.28],
        export: "steel",
        import: "wood",
    },
];

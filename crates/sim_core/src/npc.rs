use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HairStyle {
    ShortCrop,
    ShoulderLocks,
    TopBun,
    Bearded,
    Braided,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HatStyle {
    None,
    StrawBrim,
    WoolCap,
    WoodsmanHood,
    WorkCap,
    FeatheredCap,
    KettleHelm,
    CorsairBandana,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NpcAccessory {
    None,
    Apron,
    Cloak,
    Satchel,
    Axe,
    Pickaxe,
    Hammer,
    Bow,
    FishingRod,
    SwordAndShield,
    Cutlass,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FreewillIntent {
    DutyFirst,
    BrowseMarket,
    VisitTavern,
    VisitChapel,
    StrollCoast,
    Socialize,
}

impl FreewillIntent {
    pub fn from_str_loose(s: &str) -> Self {
        let lower = s.trim().to_ascii_lowercase();
        if lower.contains("tavern") || lower.contains("ale") || lower.contains("drink") {
            Self::VisitTavern
        } else if lower.contains("chapel") || lower.contains("pray") || lower.contains("academy") {
            Self::VisitChapel
        } else if lower.contains("market") || lower.contains("browse") || lower.contains("stall") {
            Self::BrowseMarket
        } else if lower.contains("coast") || lower.contains("shore") || lower.contains("sea") {
            Self::StrollCoast
        } else if lower.contains("social") || lower.contains("chat") || lower.contains("talk") {
            Self::Socialize
        } else {
            Self::DutyFirst
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::DutyFirst => "Focused on Duty",
            Self::BrowseMarket => "Browsing Market",
            Self::VisitTavern => "Visiting Tavern",
            Self::VisitChapel => "Visiting Chapel",
            Self::StrollCoast => "Coastal Stroll",
            Self::Socialize => "Chatting Nearby",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NpcAppearance {
    pub skin_tone: [f32; 3],
    pub hair_color: [f32; 3],
    pub hair_style: HairStyle,
    pub tunic_tint: [f32; 3],
    pub hat_style: HatStyle,
    pub accessory: NpcAccessory,
}

/// Micro character JSON object attached to each townsfolk/worker/unit for partial freewill & optional Mini-LLM mind.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NpcProfile {
    pub name: String,
    pub role_title: String,
    pub traits: Vec<String>,
    pub mood: String,
    pub energy: f32,
    pub intent: FreewillIntent,
    pub thought: String,
    pub memories: Vec<String>,
    pub appearance: NpcAppearance,
    #[serde(default)]
    pub llm_driven: bool,
    #[serde(default)]
    pub last_thought_sim_time: f32,
}

impl NpcProfile {
    pub fn generate(
        entity_id: u32,
        profession_id: &str,
        role_title: &str,
        base_color: [f32; 3],
        is_shopper: bool,
    ) -> Self {
        let h = hash_u32(entity_id.wrapping_mul(2654435761) ^ str_hash(profession_id));

        const FIRST_NAMES: &[&str] = &[
            "Hans", "Greta", "Willem", "Klara", "Lukas", "Anja", "Matteo", "Freya", "Bram",
            "Elsa", "Tobias", "Maren", "Hendrik", "Nora", "Caspar", "Ida", "Soren", "Lotte",
        ];
        const LAST_NAMES: &[&str] = &[
            "Weber", "Van Dijk", "Hoffmann", "Kramer", "Lindqvist", "Bauer", "Voss", "Fischer",
            "Meijer", "Richter", "Bakker", "Schubert", "De Vries", "Brandt", "Kruger", "Lorenz",
        ];
        const TRAITS: &[&str] = &[
            "industrious",
            "curious",
            "jovial",
            "thrifty",
            "pious",
            "sea-loving",
            "observant",
            "chatty",
            "cautious",
            "spirited",
        ];
        const SKINS: &[[f32; 3]] = &[
            [0.95, 0.81, 0.68],
            [0.90, 0.74, 0.59],
            [0.84, 0.66, 0.49],
            [0.74, 0.54, 0.39],
            [0.96, 0.85, 0.75],
        ];
        const HAIRS: &[[f32; 3]] = &[
            [0.20, 0.14, 0.10],
            [0.36, 0.22, 0.13],
            [0.54, 0.26, 0.14],
            [0.76, 0.62, 0.32],
            [0.58, 0.58, 0.60],
            [0.12, 0.11, 0.13],
        ];
        const HAIR_STYLES: &[HairStyle] = &[
            HairStyle::ShortCrop,
            HairStyle::ShoulderLocks,
            HairStyle::TopBun,
            HairStyle::Bearded,
            HairStyle::Braided,
        ];

        let first = FIRST_NAMES[(h as usize) % FIRST_NAMES.len()];
        let last = LAST_NAMES[((h >> 6) as usize) % LAST_NAMES.len()];
        let name = if profession_id == "raider" {
            format!("Corsair {}", first)
        } else {
            format!("{} {}", first, last)
        };

        let t1 = TRAITS[((h >> 11) as usize) % TRAITS.len()].to_string();
        let mut t2_idx = ((h >> 16) as usize) % TRAITS.len();
        if TRAITS[t2_idx] == t1 {
            t2_idx = (t2_idx + 1) % TRAITS.len();
        }
        let t2 = TRAITS[t2_idx].to_string();

        let skin_tone = SKINS[((h >> 3) as usize) % SKINS.len()];
        let hair_color = HAIRS[((h >> 8) as usize) % HAIRS.len()];
        let hair_style = HAIR_STYLES[((h >> 13) as usize) % HAIR_STYLES.len()];

        // Individualize tunic color slightly so neighbors don't look identical
        let tint_shift = (((h >> 20) & 0x1F) as f32 / 31.0 - 0.5) * 0.16;
        let tunic_tint = if is_shopper {
            const SHOPPER_PALETTES: &[[f32; 3]] = &[
                [0.72, 0.48, 0.28],
                [0.34, 0.52, 0.68],
                [0.68, 0.32, 0.36],
                [0.44, 0.58, 0.36],
                [0.64, 0.52, 0.68],
                [0.78, 0.64, 0.34],
            ];
            SHOPPER_PALETTES[(h as usize) % SHOPPER_PALETTES.len()]
        } else {
            [
                (base_color[0] + tint_shift).clamp(0.12, 0.95),
                (base_color[1] + tint_shift * 0.7).clamp(0.12, 0.95),
                (base_color[2] - tint_shift * 0.5).clamp(0.12, 0.95),
            ]
        };

        let (hat_style, accessory) = match profession_id {
            "woodcutter" => (HatStyle::WoodsmanHood, NpcAccessory::Axe),
            "hunter" => (HatStyle::WoodsmanHood, NpcAccessory::Bow),
            "stonecutter" | "ore_miner" | "salt_miner" => {
                (HatStyle::WorkCap, NpcAccessory::Pickaxe)
            }
            "smelter" | "toolsmith" | "master_smith" | "brickmaker" => {
                (HatStyle::WorkCap, NpcAccessory::Hammer)
            }
            "fisher" => (HatStyle::StrawBrim, NpcAccessory::FishingRod),
            "villager" => (
                if h % 2 == 0 {
                    HatStyle::StrawBrim
                } else {
                    HatStyle::WoolCap
                },
                NpcAccessory::Axe,
            ),
            "scout" => (HatStyle::FeatheredCap, NpcAccessory::Cloak),
            "militiaman" => (HatStyle::KettleHelm, NpcAccessory::SwordAndShield),
            "crossbowman" => (HatStyle::KettleHelm, NpcAccessory::Bow),
            "raider" => (HatStyle::CorsairBandana, NpcAccessory::Cutlass),
            _ if is_shopper => (
                match h % 4 {
                    0 => HatStyle::WoolCap,
                    1 => HatStyle::StrawBrim,
                    _ => HatStyle::None,
                },
                if (h >> 2) % 2 == 0 {
                    NpcAccessory::Satchel
                } else {
                    NpcAccessory::Apron
                },
            ),
            _ => (HatStyle::WoolCap, NpcAccessory::Apron),
        };

        let starter_thought = match profession_id {
            "woodcutter" => "Good timber along the ridge today.",
            "ore_miner" => "Deep veins hold strong iron.",
            "fisher" => "Tide looks promising along the bay.",
            "villager" => "Ready to build or gather wherever needed.",
            "scout" => "Scanning the horizon for uncharted coves.",
            "militiaman" => "Keeping watch over the settlement roads.",
            "raider" => "Waiting for a poorly guarded shore...",
            _ => "Checking the market stalls for fresh wares.",
        };

        let resolved_role = if is_shopper {
            "Town Resident".to_string()
        } else {
            role_title.to_string()
        };

        Self {
            name,
            role_title: resolved_role,
            traits: vec![t1, t2],
            mood: "content".to_string(),
            energy: 0.85,
            intent: FreewillIntent::DutyFirst,
            thought: starter_thought.to_string(),
            memories: vec![format!("Settled on the island as {}", if is_shopper { "a resident" } else { role_title })],
            appearance: NpcAppearance {
                skin_tone,
                hair_color,
                hair_style,
                tunic_tint,
                hat_style,
                accessory,
            },
            llm_driven: false,
            last_thought_sim_time: 0.0,
        }
    }

    pub fn push_memory(&mut self, note: String) {
        if self.memories.last().is_some_and(|last| last == &note) {
            return;
        }
        self.memories.push(note);
        if self.memories.len() > 3 {
            self.memories.remove(0);
        }
    }
}

fn hash_u32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^ (x >> 16)
}

fn str_hash(s: &str) -> u32 {
    let mut h = 2166136261_u32;
    for b in s.as_bytes() {
        h ^= *b as u32;
        h = h.wrapping_mul(16777619);
    }
    h
}

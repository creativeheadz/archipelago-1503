//! What the villagers think when nothing is wrong: what is going on in the realm, their trade,
//! where they are off to, and small matters at home. Every line has to be true of the town it is said in.

use crate::diplomacy::DiplomaticRelation;
use crate::feast::FeastKind;
use crate::sim::Simulation;
use crate::weather::WeatherKind;

type Lines = &'static [&'static str];

const FIRE: Lines = &["There is smoke over the roofs. Somebody ring the bell.", "I have filled every bucket we own."];
const FEVER: Lines = &["The house down the street has its shutters closed.", "I wash my hands twice now. The physician says so."];
const PIRATES: Lines = &["There is a black sail off the point. The harbour holds its breath.", "My cousin's boat stays in until that sloop is gone."];
const STORM: Lines = &["The shutters have been banging since noon.", "Nobody should be out at sea in this."];
const RAIN: Lines = &["The gutters are singing. At least the wells will be full.", "I left the washing out again."];
const DROUGHT: Lines = &["The stream is down to its stones.", "The fields are thirsty, and so am I."];
const WAR: Lines = &["My brother went with the soldiers. I listen for every ship.", "I never liked war. It eats the bread and gives nothing back.", "The smith makes swords this month. I miss the sound of ploughs."];
const REQUEST: Lines = &["A neighbour has written to ask for help. I would send it.", "They say a letter came over the water this morning.", "What would we do without neighbours? Argue less, my mother says."];
const GREAT_WORK: Lines = &[
    "I count the stones on the great work every morning.",
    "My children will see it finished. Perhaps I will too.",
    "There is a small carved mouse up there. The mason told me where.",
    "You can see the scaffold from the sea, the fishers say.",
];
const HARVEST_HOME: Lines = &["I ate for two at the long tables, and nobody counted.", "Keep me a seat by the fiddler.", "There are new faces at the tables. I hope they stay."];
const CRAFTSMENS_FAIR: Lines = &["The smith let me try the hammer. My arm still hums.", "Every bench in the square has a crowd round it.", "I have never seen the trades work so hard to be looked at."];
const REGATTA: Lines = &["My money is on the blue sail.", "Half the town is on the quay, and the other half is on a roof.", "They say the winning crew drinks for nothing."];

/// Small matters, true in any age. (Nothing on the seasons: they pass faster than a thought.)
const LIFE: Lines = &[
    "There is a loaf in the oven, and nobody is watching it.",
    "Next door's cat has adopted us.",
    "I mean to paint the door this year. I meant to last year.",
    "The third stair creaks. I would miss it if it stopped.",
    "Somebody hums on our street every morning. Nobody admits to it.",
    "The youngest asked me where the road ends. I said, here.",
    "I had the strangest dream about a goose.",
];

const MARKET: Lines = &[
    "It is always lively round the stalls at this hour.",
    "I came out for one thing and forgot which.",
    "The best fish goes early. I know that, and still I sleep.",
    "I only stopped to look. That is what I tell myself.",
    "Whoever stacks those crates has a very steady hand.",
];
const TAVERN: Lines = &[
    "One tankard, and then home. Perhaps two.",
    "There is a corner table with my name scratched into it.",
    "Somebody will be telling the one about the eel again.",
    "It is warm in there, and nobody asks what you did today.",
];
const CHAPEL: Lines = &[
    "I like the chapel best when it is empty.",
    "I will light a candle for those out on the water.",
    "The bell carries all the way to the far shore, they say.",
];
const COAST: Lines = &[
    "The salt air clears the head.",
    "I counted four sails before breakfast.",
    "Someone ought to paint this. Not me, but someone.",
    "The tide brings a new shore every morning.",
];
const ANY_TRADE: Lines = &[
    "There is always one more thing to finish before dark.",
    "I know this work by the sound of it.",
    "Good hands and a dry floor, that is all I ask.",
];

fn trade(profession: &str) -> Lines {
    match profession {
        "woodcutter" => &["Good timber along the ridge today.", "Listen first, then swing. The tree tells you.", "I leave the old ones. They were here before us."],
        "stonecutter" => &["Every stone has a line it wants to break along.", "There is a house in this rock. There are ten."],
        "hunter" => &["You walk softly or you eat turnips.", "The deer know my step by now. I must change it."],
        "fisher" => &["The tide looks promising along the bay.", "The nets came up heavy. I sang all the way in.", "The sea gives what it likes, and I say thank you."],
        "ore_miner" | "copper_miner" | "collier" | "salt_miner" => &["You learn to love daylight down there.", "The seam runs on, and so do we.", "I tap the wall twice for luck. It has worked so far."],
        "sand_digger" => &["There is sand in my boots, my bread and my bed."],
        "smelter" | "charcoal_burner" | "glassblower" | "brickmaker" => &["The fire is never the same colour twice.", "You feed it, you watch it, and you never turn your back.", "The furnace is hot enough to sing today."],
        "toolsmith" | "master_smith" => &["A good hammer outlives the one who made it.", "Hot, fast and true. The rest is polish."],
        "brewer" | "hop_farmer" => &["It needs another week. It always needs another week.", "Somebody has to taste it."],
        "shepherd" | "weaver" | "mill_hand" => &["Half the town is wearing my work, and never knew it.", "Wool remembers the weather it grew in."],
        "papermaker" | "printer" | "scholar" => &["The ink is still wet on tomorrow.", "A page is a small thing, until it is read."],
        "clocksmith" => &["Every clock in town is two minutes wrong. All but mine."],
        "planter" | "roaster" => &["You can smell the roast from the quay.", "Too light is grass, too dark is ash."],
        "canner" => &["Sealed today, and somebody's supper in a year."],
        "engine_fitter" | "gas_stoker" => &["She runs true now. Listen to her."],
        "lamp_maker" => &["Every bulb I seal lights a window somewhere."],
        "wireless_fitter" | "electronics_artisan" => &["Tune it slowly. There, do you hear the music?", "It is all patience and very small screws."],
        "silicon_engineer" | "chip_technician" | "composite_smith" => &["A speck of dust in there is a boulder.", "I make a thing nobody can see, and everybody needs it."],
        _ => ANY_TRADE,
    }
}

/// Moods and lines about what is going on, most pressing first.
pub(crate) type News = Vec<(&'static str, Lines)>;

fn pick(lines: Lines, dice: u32) -> &'static str {
    lines[(dice >> 9) as usize % lines.len()]
}

pub(crate) fn dice(id: u32, turn: u32) -> u32 {
    let h = (id ^ turn.wrapping_mul(0x9E37_79B9)).wrapping_mul(0x7FEB_352D);
    let h = (h ^ (h >> 15)).wrapping_mul(0x846C_A68B);
    h ^ (h >> 16)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Bound {
    Work,
    Market,
    Tavern,
    Chapel,
    Coast,
}

/// A mood and a thought for someone with nothing to complain of.
pub(crate) fn easy_thought(news: &News, profession: &str, bound: Bound, dice: u32) -> (&'static str, &'static str) {
    // The more there is to talk about, the more of them do; the rest have their own affairs.
    let gossips = (15 + 10 * news.len() as u32).min(50);
    let roll = dice % 100;
    if !news.is_empty() && roll < gossips {
        let (mood, lines) = news[(dice >> 12) as usize % news.len()];
        return (mood, pick(lines, dice));
    }
    if roll >= 85 {
        return ("content", pick(LIFE, dice));
    }
    match bound {
        Bound::Work => ("content", pick(trade(profession), dice)),
        Bound::Market => ("content", pick(MARKET, dice)),
        Bound::Tavern => ("cheerful", pick(TAVERN, dice)),
        Bound::Chapel => ("peaceful", pick(CHAPEL, dice)),
        Bound::Coast => ("content", pick(COAST, dice)),
    }
}

/// What someone thinks on the day they arrive.
pub(crate) fn first_thought(profession: &str, is_shopper: bool, dice: u32) -> &'static str {
    pick(if is_shopper { MARKET } else { trade(profession) }, dice)
}

impl Simulation {
    /// What the whole town is talking about now.
    pub(crate) fn town_news(&self) -> News {
        let ours = || self.buildings.iter().filter(|b| b.owner_culture_id.is_none());
        let mut news: News = Vec::new();
        if ours().any(|b| b.burning > 0.0) {
            news.push(("alarmed", FIRE));
        }
        if self.pirates_lurking() {
            news.push(("uneasy", PIRATES));
        }
        if ours().any(|b| b.fever > 0.0) {
            news.push(("worried", FEVER));
        }
        if self.cultures.iter().any(|c| c.relation == DiplomaticRelation::War && !c.capitulated && !c.defeated) {
            news.push(("uneasy", WAR));
        }
        match self.feast_on() {
            Some(FeastKind::HarvestHome) => news.push(("merry", HARVEST_HOME)),
            Some(FeastKind::CraftsmensFair) => news.push(("merry", CRAFTSMENS_FAIR)),
            Some(FeastKind::Regatta) => news.push(("merry", REGATTA)),
            None => {}
        }
        match self.weather.kind {
            WeatherKind::Storm => news.push(("uneasy", STORM)),
            WeatherKind::Rain => news.push(("content", RAIN)),
            WeatherKind::Drought => news.push(("weary", DROUGHT)),
            WeatherKind::Fair => {}
        }
        if self.open_request().is_some() {
            news.push(("curious", REQUEST));
        }
        let rising = |b: &crate::economy::BuildingEntity| {
            self.registry.buildings.get(&b.def_id).is_some_and(|d| !crate::monuments::is_finished(b, d))
        };
        if ours().any(rising) {
            news.push(("proud", GREAT_WORK));
        }
        news
    }
}

//! The What's New panel: shown on the first launch of a new version with that release's
//! highlights and its "Test it" steps, and reachable again from the Game Menu.

use crate::ui_art::{BRASS, BRASS_BRIGHT, PARCHMENT, PARCHMENT_DIM};
use bevy_egui::egui;

pub struct ReleaseNote {
    pub version: &'static str,
    pub title: &'static str,
    pub highlights: &'static [&'static str],
    pub test_it: &'static [&'static str],
}

/// Newest first. The first entry is the release this build ships.
pub const RELEASE_NOTES: &[ReleaseNote] = &[
    ReleaseNote {
        version: "0.2.30",
        title: "Good Neighbours",
        highlights: &[
            "Neighbours now ask for help. Every few minutes a people you have met runs short of something you make. Send it and they pay well and think better of you; let it pass and nobody minds.",
            "The Neighbours window is redrawn: each people has its pennant, a bar for what they think of you with marks for a pact and an alliance, and the prices they ask and pay. War asks twice before it begins.",
            "The goods guide shows each step in pictures, what is waiting and why, and who wants the good: households, workshops, builders and neighbours.",
            "Villagers have a great deal more to say. They talk about the feast, the race, the black sail off the point, their trade and the neighbour's cat.",
            "Villager minds is in plain words and remembers its setup. Notices about fires, fevers and feasts now stand beside an open panel instead of over it.",
        ],
        test_it: &[
            "Load a realm that has met its neighbours and wait a minute. A notice says that a neighbour asks for something: click it, and send the goods.",
            "Press G for Stores while a notice is up: it steps aside.",
            "Click a good in the top bar to see its steps and who wants it.",
            "Click a few villagers, or open Settings, then More, then Villager minds, and read what is on their minds.",
        ],
    },
    ReleaseNote {
        version: "0.2.29",
        title: "Villager Minds on Your Own Computer",
        highlights: &[
            "Every example in the Villager minds window now points to a language model on your own computer. The llama.cpp button uses that program's usual address.",
        ],
        test_it: &[
            "Open the menu, choose Settings, then More, then Villager minds. Press llama.cpp on this computer: the address reads 127.0.0.1:8080.",
        ],
    },
    ReleaseNote {
        version: "0.2.28",
        title: "The Ledger, and Feasts at the Marketplace",
        highlights: &[
            "Saves are grouped by realm. Your own are sheets of paper with a chart and a red seal; autosaves are plain rows with a clock. Each realm keeps its own three, and the game now saves when you leave it.",
            "The top bar is one row: gold, people, weather, date, food, the goods you pin and whatever runs short. Every other good is in Stores (G), with what makes it and what uses it.",
            "The build menu shows only what your people know how to build, with a hint of what the next age brings. A new age is proclaimed on a card that shows what it gives and what it asks.",
            "From the Homesteaders on, the town can hold a feast at its Marketplace: the Harvest Home fills houses, the Craftsmen's Fair speeds the trades, and the Regatta warms the neighbours.",
            "Five new letters for the Digital Citizens, and a new milestone, A Reason to Dance.",
        ],
        test_it: &[
            "Click your Marketplace, then Hold a feast, and choose the Harvest Home. Garlands go up, the town dances round a maypole, and after dark there are fireworks.",
            "Press G for Stores, and click the pin beside a good to keep it in the top bar.",
            "Open the menu and choose Save and Load: your own saves have a seal, autosaves have a clock.",
            "Found a new realm, give it a name, and open the Industry tab: only what the Founders can build is there.",
        ],
    },
    ReleaseNote {
        version: "0.2.27",
        title: "Windows Installer, macOS Disk Images and Native Cross-Platform Sound",
        highlights: &[
            "Every GitHub Release now ships prebuilt downloads for Windows, macOS and Linux: a per-user Windows x86_64 installer (Setup .exe, no admin prompt required) plus portable .zip, macOS .dmg disk images containing Archipelago.app for both Apple Silicon (M1–M4) and Intel Macs, and the Linux AppImage + tarball.",
            "Windows and macOS now run the full real-time stereo audio mixer directly through CoreAudio and WASAPI (cpal): all 10 built-in medieval tracks, ocean waves, rain hiss, thunder, battle music crossfades, Old Forge Radio live streaming, custom music folders and category volume sliders work natively without helper subprocesses.",
            "Windows release builds now carry the Archipelago icon, launch cleanly without a background console window, store saves in %LOCALAPPDATA%\\archipelago-1503, and support in-game pack & asset syncing without path-separator mismatches.",
            "macOS Archipelago.app bundles load their embedded packs & assets straight from Contents/Resources, store saves in ~/Library/Application Support/archipelago-1503, and the in-game Updates window links directly to the matching installer, DMG or AppImage for your OS and CPU.",
        ],
        test_it: &[
            "Open the GitHub Releases page for v0.2.27 and verify all six prebuilt assets are published: Windows Setup .exe + .zip, macOS arm64 .dmg + x86_64 .dmg, and Linux AppImage + .tar.gz.",
            "Click Updates in the top bar (or open Game Menu -> What's New) to inspect the platform-aware release check and verify live pack syncing and audio playback.",
        ],
    },
    ReleaseNote {
        version: "0.2.26",
        title: "Masons at the Cathedral and the Fire Brigade in Action",
        highlights: &[
            "The Cathedral worksite is now alive throughout every stage: three stonemasons in leather aprons hammer with mallets and chisels at a banker bench, in the trenches and up on the scaffolding walks, while a carrier hauls dressed stone blocks from the yard to the crane.",
            "The treadwheel crane now has a six-spoked wooden wheel that turns in time with the hoist as its mast and jib slew over the church, lifting and lowering a slung ashlar block while each stage's stonework rises smoothly from start to finish (with zero foundation Z-fighting).",
            "Fire Watches now visibly fight fires in their 11-tile reach: the tower bell swings, the yard pump works, and a two-man brigade in crimson coats and brass helmets rolls a hand-pump up to the burning building, throwing an arcing stream of water onto the roof until the fire is out.",
            "Selecting a Fire Watch now counts how many flammable buildings it guards and how many fires its brigade is dousing, and town buildings stop throwing up flames and dark smoke the moment their fire is extinguished.",
        ],
        test_it: &[
            "Load a save with Guildfolk, lay out the Cathedral (Civic tab) and zoom in: watch the spoked treadwheel turn, the crane slew and hoist stone, a carrier haul blocks, three masons hammer, and the foundation courses & crypt piers rise smoothly without slab twitching.",
            "Wait for a town fire (or build a Fire Watch within 11 tiles of a burning building): watch the Fire Watch bell swing, two firefighters pump a hand-engine outside the burning house and arc a stream of water onto the roof until the flames go out cleanly, and click the Fire Watch to read its coverage count.",
        ],
    },
    ReleaseNote {
        version: "0.2.25",
        title: "Steady Shadows and Wrapped Menu Cards",
        highlights: &[
            "Title screen and load-realm buttons now word-wrap long save lines and realm names cleanly inside their brass borders, expanding in height instead of spilling out across the map.",
            "Shadows stay rock-steady across every map size and game speed: the directional sun light holds a steady south-west bearing during live play while the sky, sunlight warmth, dusk glow, moonlight, windows and Great Lighthouse beams run through the ten-minute day and night.",
            "Shadow cascades are upgraded to 4096-texel resolution and tuned for the orbital city-builder camera, keeping the whole town inside a crisp near cascade without a cascade seam running through default zoom.",
            "Flat ground roads, coastal shoals and the breathing sea plane no longer cast self-shadowing depth noise across the shore.",
        ],
        test_it: &[
            "Open the Title Screen with a late-age Continental save in the list: verify the Continue and Load a Saved Realm subtitles wrap neatly inside their brass button boxes.",
            "Load a Continental or Large save and watch building, tree and townsfolk shadows at 1x and 4x speed while still, panning and rotating the camera: shadows stay crisp and completely free of high-frequency twitching.",
        ],
    },
    ReleaseNote {
        version: "0.2.24",
        title: "The Cathedral and the Guildhall",
        highlights: &[
            "The Cathedral, once the realm has Guildfolk: a great church raised in four stages. First the foundations and the crypt, then the nave walls, the roof and the rose window, and last the spire and its bells.",
            "Lay it out like any building and the masons begin at once. When a stage is finished, select the Cathedral and pay for the next one in its inspector. Scaffolding and a treadwheel crane go up over the work, and the bells ring when each stage is done.",
            "Each stage makes the streets around it pleasanter. The finished Cathedral serves every house within eighteen tiles as a chapel. Only one may stand in the realm.",
            "The Guildhall, also for the Guildfolk: a brick hall with a stepped gable over a stone arcade, the guild's arms over the door. Every workshop within twelve tiles works 15% faster.",
            "Two milestones, Masters of the Craft and The Spire Is Raised, and two letters: a master mason's plans, and a bellfounder who would cast a ring of bells.",
        ],
        test_it: &[
            "Load a save with Guildfolk, and open the Civic tab: lay out the Cathedral on open ground.",
            "Set 4x speed. In about a quarter of a minute the masons finish the foundations and the bells ring.",
            "Select the Cathedral and click Begin the nave walls. Watch the walls rise inside the scaffolding, then go on to the roof and the spire.",
            "Build a Guildhall beside a Toolmaker or a Brickworks and select it: it counts the workshops it speeds.",
        ],
    },
    ReleaseNote {
        version: "0.2.23",
        title: "Pirates off the point, and the Harbour Battery",
        highlights: &[
            "Once the realm has a harbour and 120 people, a pirate sloop under a black flag now and then comes to lie off the point. A horn sounds, and an alert under the top bar takes you to her.",
            "She never fires on the town. While she is there she takes a toll of the coasting trade from the treasury every 20 seconds, and trade pacts pay half.",
            "The Harbour Battery, for the Townsfolk: two cannon on a gun deck that turns to follow her, behind a stone breastwork on the shore. Each shot flashes at the muzzle and leaves a cloud of smoke.",
            "Watchtowers and armed ships fight her too. Once she has lost enough strength she runs for the open sea and the harbour pays a bounty of 150 gold. Left alone, she sails off with her plunder after a few minutes.",
            "A new milestone, Guns on the Point, and four letters across the ages: a harbour master, a privateer, the revenue cutter and a mayday on the wireless.",
        ],
        test_it: &[
            "Load a save with a harbour and 120 or more people, and set 4x speed.",
            "Within a few minutes the horn sounds: click the alert under the top bar to go to the sloop.",
            "Build a Harbour Battery on the shore close to her (Military tab) and watch it fire until she runs, and the bounty is paid.",
        ],
    },
    ReleaseNote {
        version: "0.2.22",
        title: "Gardens: trees, flowers, a fountain and a statue",
        highlights: &[
            "A new Gardens tab in the build menu, with five ornaments of our own: a Shade Tree in a ring of stones, a clipped Box Hedge with a topiary ball, raised Flower Beds, a Fountain with water spilling from two bowls, and a Statue of the First Governor in green bronze.",
            "Each ornament makes the houses in its reach pleasanter. A pleasant street pays up to 15% more in taxes. Trees and hedges come early and cost little; the fountain comes with the Townsfolk and the statue with the Guildfolk.",
            "Select any house: the inspector says how pleasant its street is, and what that adds to its taxes. Select an ornament to see how far its charm reaches.",
            "The fountain's clean water also serves as a well: fires near it burn shorter and fevers come less often.",
            "A new milestone, A Fountain in the Square, and two new letters: coins in the fountain, and a sculptor who would carve lions for the statue's plinth.",
        ],
        test_it: &[
            "Load any save and open the new Gardens tab in the build menu.",
            "Select a house and note its line: A plain street. Plant two Shade Trees and a Flower Bed beside it.",
            "Select the house again: it now reads A pleasant street, with the extra taxes it pays.",
        ],
    },
    ReleaseNote {
        version: "0.2.21",
        title: "Fever, the Physician and the Bathhouse",
        highlights: &[
            "Fever comes to the town. Now and then a household falls ill: a yellow flag goes up by its door, a soft chime sounds and a notice says where. Nobody dies of it.",
            "A sick household pays no taxes until it is well, and the fever can pass to the houses close by. The crowded timber homes of the early ages and the Machinists' factory terraces catch it most.",
            "Build a Physician's House (Civic, with the Homesteaders): a tall plaster house with a green door, herb beds and a mortar and pestle over the step. A household in its reach is well again in moments, and the fever goes no further.",
            "Build a Bathhouse (Civic, with the Townsfolk): a domed stone hall with a columned porch and a plunge pool. Households in its reach seldom fall ill, and recover twice as fast when they do. Clean water from a well helps a little too.",
            "Drought makes fever likelier. A yellow alert under the top bar counts the sick houses; click it to go to each in turn. The inspector says whether a house has a physician or a bathhouse in reach.",
            "A new milestone, The Physician's Door, and four letters about fever: a midwife's lane, ships under the yellow flag, a doctor's map of the Broad Lane pump, and a vaccine at the corner clinic.",
        ],
        test_it: &[
            "Load any save with 60 or more people and set the speed to 4x. Within about a minute a soft chime sounds and a yellow alert appears under the top bar.",
            "Click the yellow alert to go to the sick house. A yellow flag flies by its door, and the inspector says it pays no taxes.",
            "Build a Physician's House (Civic) beside it. The household is well again in moments and the flag comes down.",
        ],
    },
    ReleaseNote {
        version: "0.2.20",
        title: "Fire and the Fire Watch",
        highlights: &[
            "Fire comes to the town. Now and then a spark catches in a timber house or a hot workshop: a charcoal pile, a smelter, a brewery, a glass cone, a gasworks. The bell rings and a notice says where.",
            "A burning building throws up flames and smoke, glows orange at night, and does no work until the fire is out. It loses strength, but never burns down.",
            "Fire spreads. With nobody to fight it, it can leap to the houses next door. Founders' and Homesteaders' timber and thatch catch easily; the brick and slate of later ages far less.",
            "Build a Fire Watch: a timber watch house with a bell tower, a red pump cart, ladders and buckets. A fire within its reach is out in moments and does not spread. A Well is cheap and early: fires in its reach burn half as long and spread half as often.",
            "Drought makes fires likelier and fiercer. Rain puts them out.",
            "While anything burns, an orange alert under the top bar says how many fires there are. Click it to go to each in turn. The building inspector says whether a building is covered.",
            "A new milestone, A Bell on the Green, and four letters about fires, from a weavers' row to a picture house's projection box.",
        ],
        test_it: &[
            "Load any save with 30 or more people and set the speed to 2x. Within a minute the fire bell rings, and a notice says where the fire is.",
            "Click the orange fire alert under the top bar to go to it. Watch the flames and the smoke, and see whether it spreads.",
            "Build a Fire Watch (Civic) next to it. The fire is out in moments.",
            "Select any house: the inspector says whether a Fire Watch covers it.",
        ],
    },
    ReleaseNote {
        version: "0.2.19",
        title: "The Observatory and the East Indiaman",
        highlights: &[
            "Notables can raise an Observatory: a stone tower under a turning copper dome, with a brass telescope looking out of its slit and the astronomer's house beside it. It speeds research by a third.",
            "Its astronomers read the weather. With an Observatory the top bar names the coming storm, rain or drought up to two minutes before it comes, and a notice warns of it shortly before it breaks, time enough to bring the ships in.",
            "The Harbor Shipyard builds the East Indiaman once the realm has Notables: a great three-masted merchantman with a gilded strake, gun ports and a stern gallery that lights up at dusk.",
            "She carries forty loads, more than twice a cog, and has two and a half times its strength. Every Indiaman in the fleet raises the income from trade pacts and alliances by half, up to two and a half times.",
            "The Diplomacy window now says what each trade pact brings in a minute.",
            "Two new milestones, Charting the Heavens and The India Trade, and a letter from the astronomer about a comet.",
        ],
        test_it: &[
            "In a save with Notables, build an Observatory (Civic) and set the speed to 4x.",
            "Watch the top bar beside the weather: before the next spell it reads, say, 'Storm in 1m 40s', counting down.",
            "Select the Harbor Shipyard and build an East Indiaman. Look for her three masts and her lit stern gallery at dusk.",
            "Open Diplomacy with a trade pact signed: trade now brings half as much again for each Indiaman.",
        ],
    },
    ReleaseNote {
        version: "0.2.18",
        title: "Day and Night",
        highlights: &[
            "The isles have a day now. Over ten minutes of play the light moves from a pale morning through the golden afternoon to a peach dusk and a deep blue night, then back to dawn.",
            "The sun crosses the sky, so shadows swing round the town and grow long at evening. At night a pale moon lights the roofs; the town stays readable, never black.",
            "After dark the windows glow warm, and so do lamps, marquees and the lantern rooms.",
            "The Great Lighthouse turns two beams of light out over the sea at night, and its lamp lights the tower top and the water round it.",
            "The top bar names the hour beside the weather, with a moon at night. The weather lays over the hour: a storm at night is darker still, lit by its lightning.",
            "Prefer the old light? The Game Menu's 'Hold the afternoon light' keeps the golden afternoon all the time.",
        ],
        test_it: &[
            "Load a save and set the speed to 4x. Within a minute the light turns to evening, and dusk follows.",
            "Watch the windows light up as it gets dark. The top bar reads Dusk, then Night, with a moon.",
            "In a save with the Great Lighthouse, find it at night: two beams sweep the sea.",
            "Press Esc and tick 'Hold the afternoon light': the golden afternoon comes straight back.",
        ],
    },
    ReleaseNote {
        version: "0.2.17",
        title: "Storms and Drought",
        highlights: &[
            "Weather comes to the isles. Fair days are broken by spells of soft rain, storms off the sea and dry seasons, and the top bar shows the weather beside the wind. Hover over it to see what it does.",
            "Rain greys the sky and helps the fields and pastures work a quarter faster. A drought warms and hazes the light and halves what they bring in.",
            "A storm darkens the sea and sky, with rain slanting in the wind, lightning and thunder. Fishers stay ashore, and ships out at sea are battered down to a quarter of their strength, though never sunk.",
            "Shelter from a storm: a ship at the Coastal Contor's or the Harbor Shipyard's quay rides it out and is mended there in calm weather. Within the Great Lighthouse's light, ships are safe far out from the shore.",
            "Bad news comes in letters: a boat driven onto the bar, the market's awnings torn away, wells running low, hop gardens wilting, rats in the stores, a cargo lost, coal barges stove in, power lines down. Every age has its own, and one choice in each costs nothing.",
            "Soft rain and thunder join the sea in the ambience, at the ambience volume.",
        ],
        test_it: &[
            "Load any save, or start a new game and play for five minutes. The realm's first spell of weather is a storm, and in an older save it comes within a minute.",
            "Watch the sky darken and the rain set in. The top bar reads Storm; hover over it to see what a storm does.",
            "A letter arrives with bad news, most likely 'Driven onto the Bar'. Pay the shipwrights and every ship is mended.",
            "Click a ship out at sea during the storm: its strength falls. Sail it back to the Coastal Contor and it is mended there once the storm passes.",
        ],
    },
    ReleaseNote {
        version: "0.2.16",
        title: "The Charter",
        highlights: &[
            "A title screen over the slowly turning isles: Continue your latest realm, Found a New Realm, Load a Saved Realm, or leave. The Game Menu's Title Screen button brings it back while your realm waits.",
            "Found a realm under a charter, the Crown's terms for winning: The Long Road (house 10 families of the last age), A Merchant Realm (100,000 Gold), The Great Lighthouse, Lord of the Isles (every rival yields), or a free charter with no terms.",
            "The charter's progress sits in the corner panel and heads the Chronicle's Milestones tab. When the terms are met, the Crown's Verdict arrives with a ledger of the realm. Build on, or return to the title.",
            "The Great Lighthouse: a wonder on the shore once the realm has Notables, banded white and red, with a keeper's cottage and a turning lens in its glass lantern room.",
            "Saves now remember their tier and date, so the title screen can say where each realm stands. Older saves keep a free charter and can take up terms from the Chronicle.",
        ],
        test_it: &[
            "Launch the game: the title screen opens over the isles. Click Continue to load your latest save.",
            "Esc, then Title Screen, then Found a New Realm. Pick Standard, Peaceful and A Merchant Realm, then Found the Realm.",
            "Look at the corner panel: under the next milestone it reads 'Charter · A Merchant Realm', with your Gold against 100,000.",
            "Press C and open Milestones: the charter heads the list.",
            "In a save with Notables, open the Civic tab and find the Great Lighthouse. It must stand on the shore.",
        ],
    },
    ReleaseNote {
        version: "0.2.15",
        title: "The Electric Age",
        highlights: &[
            "A new age between the Machinists and the Digital Citizens: the Engineers, from 1905. They want electric light, a tram in reach, a wireless set in the parlour and an evening at the pictures.",
            "Eight new buildings: Copper Mine with a lattice headframe, Power Station with its turbine hall and pylon, Lamp Works crowned with a great bulb, Wireless Works with a radio mast, Tram Depot with a green tram, Picture House with a lit marquee, Department Store with a domed corner, and the Airship Mast.",
            "Three Engineers' houses: bay-windowed semi-detached pairs, a mansion block with a domed turret, and a half-timbered villa with a motor car at the door.",
            "The Airship: a silver envelope with a gondola and two turning propellers, built at the Airship Mast once the realm has Engineers.",
            "Four new letters (the first broadcast, a tram strike, the first picture show, a flight over the isles) and four new milestones. Copper miners wear flat caps; lamp makers and wireless fitters wear bowlers.",
            "Saves from earlier versions pick up the Electric Age when loaded. The Digital Age now follows the Engineers.",
        ],
        test_it: &[
            "Start a new game and open the build menu. Infra has the Power Station and Tram Depot, Gather the Copper Mine, Industry the Lamp Works and Wireless Works, Civic the Picture House and Department Store, Military the Airship Mast. Each says which tier it needs.",
            "Press C and open Milestones: four new steps lead through the Electric Age, from 'Copper from the Hills' to 'Above the Clouds'.",
            "Open Packs: The Electric Age sits between the Age of Steam and the Digital Age.",
            "Load a save with Machinists: the Electric Age switches on. Click a Machinists' house to see what it needs to become Engineers.",
        ],
    },
    ReleaseNote {
        version: "0.2.14",
        title: "The Chronicle",
        highlights: &[
            "The realm keeps a calendar. It starts in the spring of 1480 and moves with the ages: it waits at the end of an age, then jumps ahead when your first houses reach the next one.",
            "Letters arrive with choices: the harbour clerk, the market mistress, the guilds, a printer, the mill hands. Hold a fair or keep the coin, save the crew or the cargo. Every letter has a choice that costs nothing.",
            "A milestone chain from the first Fisher's Hut to the first airship, with a reward for each step. The next one sits in the corner panel with its progress.",
            "The Chronicle (C, or the date in the top bar) records milestones, new ages, letters, first contacts and wars, season by season.",
            "Older saves start their chronicle in their current age, without the opening letter and without paying for milestones already met.",
        ],
        test_it: &[
            "Start a new game. The Charter of the Isles is on the desk: choose 'Hire extra carpenters' and watch the Wood count rise.",
            "Look at the corner panel: the next milestone is 'Fish for the Stall'. Build a Fisher's Hut on the shore and collect the reward.",
            "Press C (or click the date in the top bar) to open the Chronicle. Switch to Milestones to see the whole chain.",
            "Load a save with Townsfolk or higher: the date jumps to that age, and new letters arrive every few minutes.",
            "On a letter, click 'Set it aside for now'. It waits under Letter in the top bar.",
        ],
    },
    ReleaseNote {
        version: "0.2.13",
        title: "The Age of Steam",
        highlights: &[
            "Notables' towns grow into the soot-brick streets of the Machinists, lit by gas, fed from tins and warmed by coal.",
            "Six new buildings: Coal Mine with a turning winding wheel, Engine Works with roof lights and a flywheel, a four-storey Textile Mill, Gasworks with its gasholder, Cannery and an iron-and-glass Market Hall.",
            "Three Machinists' houses: terraced pairs with shared chimney stacks, tenements with iron balconies, and a foreman's villa with a conservatory.",
            "The Paddle Steamer: built at the Harbor Shipyard once the realm has Machinists; faster than sail, carries more and hits harder.",
            "The Digital Age now follows the Machinists. Saves from earlier versions pick up the Age of Steam automatically.",
        ],
        test_it: &[
            "Load a save with Notables (or reach Notables).",
            "Put a Coal Mine at the foot of a mountain and watch its winding wheel turn.",
            "Build an Engine Works and a Gasworks, then a Cannery by the water and a Market Hall near your Notables' houses.",
            "Click a Notables house: it lists what it needs 'to become Machinists'.",
            "With Machinists in town, select the Harbor Shipyard and build a Paddle Steamer.",
        ],
    },
    ReleaseNote {
        version: "0.2.12",
        title: "The Age of Manufactories",
        highlights: &[
            "A new age between Guildfolk and Digital Citizens: the Notables, who read printed books, drink coffee, keep time by the clock and study at the University.",
            "Nine new buildings: Quartz Sand Pit, Glassworks (a tall brick glass cone), Paper Mill with a turning water wheel, Printing House, Clockmaker with a working clock tower, Coffee Plantation, Coffee Roastery, Coffee House and Emporium, plus the University.",
            "Three new Notables' houses: a brick town house with a columned door, a villa with a glazed bay, and a shop-front house with a clock in its gable.",
            "Musketeers drill at the Town Barracks once the realm has Notables.",
            "House upgrade hints now say what is missing in plain words, such as 'Coffee House in reach' or 'Books'.",
            "Saves from earlier versions pick up the new age automatically; Guildfolk carry on towards Notables.",
        ],
        test_it: &[
            "Load a save with Guildfolk (or reach Guildfolk) and open the Industry tab: Glassworks, Paper Mill and Printing House are there. Gather Quartz Sand with a Sand Pit by a beach.",
            "Build a Coffee Plantation, a Coffee Roastery and a Coffee House, then an Emporium near your Guildfolk houses.",
            "Click a Guildfolk house: the inspector lists what it needs 'to become Notables'. Meet it and watch the house rebuild itself in slate and brick.",
            "Zoom in on the Paper Mill's water wheel and the Clockmaker's tower: both move.",
            "With Notables in town, select the Town Barracks and train a Musketeer.",
        ],
    },
    ReleaseNote {
        version: "0.2.11",
        title: "War Means War",
        highlights: &[
            "Soldiers besiege enemy buildings; rivals muster garrisons and their towers fire back.",
            "Take a rival's Contor to force a surrender: demand tribute or annex the island.",
            "Cobbled Roads, roads drawn by dragging, a pause badge and double-click to select a unit type.",
        ],
        test_it: &[
            "Declare war in Diplomacy, ship soldiers to the rival's island and right-click a building.",
        ],
    },
];

/// The release note for `version`, if this build carries one.
pub fn note_for(version: &str) -> Option<&'static ReleaseNote> {
    RELEASE_NOTES.iter().find(|n| n.version == version)
}

/// Draws the panel; returns false once the player closes it.
pub fn draw_whats_new(ctx: &egui::Context, version: &str) -> bool {
    let Some(note) = note_for(version).or_else(|| RELEASE_NOTES.first()) else {
        return false;
    };
    let mut dismissed = false;
    let max_h = (ctx.content_rect().height() - 210.0).max(240.0);
    let open = crate::kit::menu(ctx, "whats_new", &format!("What's New in Archipelago v{}", note.version), 580.0, |ui| {
        ui.label(egui::RichText::new(note.title).size(18.0).color(PARCHMENT));
        ui.add_space(4.0);
        // The marker keeps its column, so a long line wraps beside it and not under it.
        let point = |ui: &mut egui::Ui, mark: String, text: &str| {
            ui.horizontal_top(|ui| {
                ui.add_sized([18.0, 18.0], egui::Label::new(egui::RichText::new(mark).color(BRASS)));
                ui.vertical(|ui| {
                    ui.set_width(540.0);
                    ui.label(egui::RichText::new(text).color(PARCHMENT));
                });
            });
        };
        egui::ScrollArea::vertical().max_height(max_h).show(ui, |ui| {
            ui.set_width(580.0);
            for h in note.highlights {
                point(ui, "•".into(), h);
            }
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Test it").size(16.0).strong().color(BRASS_BRIGHT));
            for (i, step) in note.test_it.iter().enumerate() {
                point(ui, format!("{}.", i + 1), step);
            }
        });
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new("You can open this again from the Game Menu (Esc).")
                .small()
                .color(PARCHMENT_DIM),
        );
        ui.vertical_centered(|ui| {
            if ui
                .button(egui::RichText::new("To the islands").strong().color(BRASS_BRIGHT))
                .clicked()
            {
                dismissed = true;
            }
        });
    });
    open && !dismissed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_build_ships_a_release_note_with_test_steps() {
        let note = note_for(env!("CARGO_PKG_VERSION")).expect("a release note for this version");
        assert!(!note.test_it.is_empty());
        assert_eq!(RELEASE_NOTES[0].version, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn this_version_has_release_notes_for_github() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/release-notes")
            .join(format!("v{}.md", env!("CARGO_PKG_VERSION")));
        let text = std::fs::read_to_string(&path).expect("docs/release-notes/vX.Y.Z.md for this version");
        assert!(text.contains("### Test it"), "{} needs a Test it section", path.display());
    }
}

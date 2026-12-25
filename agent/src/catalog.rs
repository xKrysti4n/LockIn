use crate::state::{
    CatalogData, ChampionInfo, RuneInfo, RuneTreeInfo, ShardInfo, SkinInfo, SpellInfo,
};
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tracing::{info, warn};

const FALLBACK_VERSION: &str = "16.24.1";

#[derive(Deserialize)]
struct DDragonChampionResponse {
    data: HashMap<String, DDragonChampionRaw>,
}

#[derive(Deserialize)]
struct DDragonChampionRaw {
    id: String,
    key: String,
    name: String,
    title: String,
    #[serde(default)]
    tags: Vec<String>,
}

#[derive(Deserialize)]
struct DDragonSummonerResponse {
    data: HashMap<String, DDragonSummonerRaw>,
}

#[derive(Deserialize)]
struct DDragonSummonerRaw {
    id: String,
    key: String,
    name: String,
    description: String,
    #[serde(default)]
    modes: Vec<String>,
}

#[derive(Deserialize)]
struct DDragonRuneTreeRaw {
    id: i64,
    key: String,
    name: String,
    icon: String,
    slots: Vec<DDragonRuneSlotRaw>,
}

#[derive(Deserialize)]
struct DDragonRuneSlotRaw {
    runes: Vec<DDragonRuneRaw>,
}

#[derive(Deserialize)]
struct DDragonRuneRaw {
    id: i64,
    key: String,
    name: String,
    icon: String,
}

#[derive(Clone)]
pub struct SkinCatalogCache {
    version: String,
    champ_keys: HashMap<i64, String>,
    cache: Arc<RwLock<HashMap<i64, Vec<SkinInfo>>>>,
    http: reqwest::Client,
}

impl SkinCatalogCache {
    pub fn new(catalog: &CatalogData) -> Self {
        let champ_keys = catalog
            .champions
            .iter()
            .map(|c| (c.id, c.key.clone()))
            .collect();
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(6))
            .build()
            .unwrap_or_default();
        Self {
            version: catalog.version.clone(),
            champ_keys,
            cache: Arc::new(RwLock::new(HashMap::new())),
            http,
        }
    }

    pub fn champion_key(&self, champion_id: i64) -> Option<&str> {
        self.champ_keys.get(&champion_id).map(String::as_str)
    }

    pub async fn get_skins_for_champion(&self, champion_id: i64) -> Vec<SkinInfo> {
        if champion_id <= 0 {
            return Vec::new();
        }
        {
            let guard = self.cache.read().await;
            if let Some(cached) = guard.get(&champion_id) {
                return cached.clone();
            }
        }

        let Some(champ_key) = self.champ_keys.get(&champion_id).cloned() else {
            return Vec::new();
        };

        let skins = match self.fetch_ddragon_skins(champion_id, &champ_key).await {
            Ok(list) if !list.is_empty() => list,
            _ => fallback_skins(champion_id, &champ_key),
        };

        let mut guard = self.cache.write().await;
        guard.insert(champion_id, skins.clone());
        skins
    }

    async fn fetch_ddragon_skins(
        &self,
        champion_id: i64,
        champ_key: &str,
    ) -> Result<Vec<SkinInfo>, String> {
        let url = format!(
            "https://ddragon.leagueoflegends.com/cdn/{}/data/en_US/champion/{champ_key}.json",
            self.version
        );
        let val: Value = self
            .http
            .get(&url)
            .send()
            .await
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?
            .json()
            .await
            .map_err(|e| e.to_string())?;

        let skins_arr = val
            .get("data")
            .and_then(|d| d.get(champ_key))
            .and_then(|c| c.get("skins"))
            .and_then(Value::as_array)
            .ok_or_else(|| "missing skins array".to_string())?;

        let mut result = Vec::with_capacity(skins_arr.len());
        for s in skins_arr {
            let num = s.get("num").and_then(Value::as_i64).unwrap_or(0);
            let id = s
                .get("id")
                .and_then(Value::as_str)
                .and_then(|raw| raw.parse::<i64>().ok())
                .unwrap_or_else(|| champion_id * 1000 + num);
            let raw_name = s
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("Classic");
            let name = if raw_name.eq_ignore_ascii_case("default") {
                "Classic".to_string()
            } else {
                raw_name.to_string()
            };

            result.push(SkinInfo {
                id,
                num,
                name,
                owned: true,
                splash_url: format!(
                    "https://ddragon.leagueoflegends.com/cdn/img/champion/splash/{champ_key}_{num}.jpg"
                ),
                loading_url: format!(
                    "https://ddragon.leagueoflegends.com/cdn/img/champion/loading/{champ_key}_{num}.jpg"
                ),
                is_chroma: false,
            });
        }
        Ok(result)
    }
}

pub fn splash_url_for(champ_key: &str, num: i64) -> String {
    format!("https://ddragon.leagueoflegends.com/cdn/img/champion/splash/{champ_key}_{num}.jpg")
}

pub fn loading_url_for(champ_key: &str, num: i64) -> String {
    format!("https://ddragon.leagueoflegends.com/cdn/img/champion/loading/{champ_key}_{num}.jpg")
}

pub async fn load_catalog() -> CatalogData {
    match fetch_from_ddragon().await {
        Ok(catalog) => {
            info!(
                version = %catalog.version,
                champions = catalog.champions.len(),
                spells = catalog.spells.len(),
                rune_trees = catalog.rune_trees.len(),
                "Loaded Data Dragon catalog"
            );
            catalog
        }
        Err(err) => {
            warn!("Could not fetch Data Dragon catalog ({err}); using built-in offline catalog");
            fallback_catalog()
        }
    }
}

async fn fetch_from_ddragon() -> Result<CatalogData, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(6))
        .build()
        .map_err(|e| e.to_string())?;

    let versions: Vec<String> = client
        .get("https://ddragon.leagueoflegends.com/api/versions.json")
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let version = versions
        .into_iter()
        .next()
        .ok_or_else(|| "empty versions list".to_string())?;

    let champs_url = format!(
        "https://ddragon.leagueoflegends.com/cdn/{version}/data/en_US/champion.json"
    );
    let spells_url = format!(
        "https://ddragon.leagueoflegends.com/cdn/{version}/data/en_US/summoner.json"
    );
    let runes_url = format!(
        "https://ddragon.leagueoflegends.com/cdn/{version}/data/en_US/runesReforged.json"
    );

    let (champs_res, spells_res, runes_res) = tokio::join!(
        client.get(&champs_url).send(),
        client.get(&spells_url).send(),
        client.get(&runes_url).send(),
    );

    let champs_raw: DDragonChampionResponse = champs_res
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let spells_raw: DDragonSummonerResponse = spells_res
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let rune_trees = match runes_res {
        Ok(resp) => match resp.error_for_status() {
            Ok(ok_resp) => match ok_resp.json::<Vec<DDragonRuneTreeRaw>>().await {
                Ok(raw_trees) => raw_trees
                    .into_iter()
                    .map(|t| {
                        let mut runes = Vec::new();
                        for (slot_idx, slot) in t.slots.into_iter().enumerate() {
                            for r in slot.runes {
                                runes.push(RuneInfo {
                                    id: r.id,
                                    key: r.key,
                                    name: r.name,
                                    icon: r.icon,
                                    is_keystone: slot_idx == 0,
                                });
                            }
                        }
                        RuneTreeInfo {
                            id: t.id,
                            key: t.key,
                            name: t.name,
                            icon: t.icon,
                            runes,
                        }
                    })
                    .collect(),
                Err(_) => fallback_rune_trees(),
            },
            Err(_) => fallback_rune_trees(),
        },
        Err(_) => fallback_rune_trees(),
    };

    let mut champions: Vec<ChampionInfo> = champs_raw
        .data
        .into_values()
        .filter_map(|c| {
            let id = c.key.parse::<i64>().ok()?;
            Some(ChampionInfo {
                id,
                key: c.id,
                name: c.name,
                title: c.title,
                tags: c.tags,
            })
        })
        .collect();
    champions.sort_by(|a, b| a.name.cmp(&b.name));

    let allowed_spell_ids: [i64; 11] = [4, 14, 12, 11, 7, 3, 21, 6, 1, 13, 32];
    let mut spells: Vec<SpellInfo> = spells_raw
        .data
        .into_values()
        .filter_map(|s| {
            let id = s.key.parse::<i64>().ok()?;
            if !allowed_spell_ids.contains(&id)
                && !s.modes.iter().any(|m| m == "CLASSIC" || m == "ARAM")
            {
                return None;
            }
            if !allowed_spell_ids.contains(&id) {
                return None;
            }
            Some(SpellInfo {
                id,
                key: s.id,
                name: s.name,
                description: s.description,
            })
        })
        .collect();

    spells.sort_by_key(|s| {
        allowed_spell_ids
            .iter()
            .position(|&x| x == s.id)
            .unwrap_or(99)
    });

    if spells.is_empty() {
        spells = fallback_spells();
    }

    Ok(CatalogData {
        version,
        champions,
        spells,
        rune_trees,
        shards: standard_shards(),
    })
}

pub fn fallback_catalog() -> CatalogData {
    let entries: &[(i64, &str, &str, &str, &[&str])] = &[
        (266, "Aatrox", "Aatrox", "the Darkin Blade", &["Fighter"]),
        (103, "Ahri", "Ahri", "the Nine-Tailed Fox", &["Mage", "Assassin"]),
        (84, "Akali", "Akali", "the Rogue Assassin", &["Assassin"]),
        (12, "Alistar", "Alistar", "the Minotaur", &["Tank", "Support"]),
        (53, "Blitzcrank", "Blitzcrank", "the Great Steam Golem", &["Tank", "Support"]),
        (51, "Caitlyn", "Caitlyn", "the Sheriff of Piltover", &["Marksman"]),
        (164, "Camille", "Camille", "the Steel Shadow", &["Fighter", "Assassin"]),
        (122, "Darius", "Darius", "the Hand of Noxus", &["Fighter", "Tank"]),
        (119, "Draven", "Draven", "the Glorious Executioner", &["Marksman"]),
        (245, "Ekko", "Ekko", "the Boy Who Shattered Time", &["Assassin", "Mage"]),
        (81, "Ezreal", "Ezreal", "the Prodigal Explorer", &["Marksman", "Mage"]),
        (114, "Fiora", "Fiora", "the Grand Duelist", &["Fighter", "Assassin"]),
        (86, "Garen", "Garen", "The Might of Demacia", &["Fighter", "Tank"]),
        (104, "Graves", "Graves", "the Outlaw", &["Marksman"]),
        (39, "Irelia", "Irelia", "the Blade Dancer", &["Fighter", "Assassin"]),
        (59, "JarvanIV", "Jarvan IV", "the Exemplar of Demacia", &["Fighter", "Tank"]),
        (24, "Jax", "Jax", "Grandmaster at Arms", &["Fighter"]),
        (202, "Jhin", "Jhin", "the Virtuoso", &["Marksman"]),
        (222, "Jinx", "Jinx", "the Loose Cannon", &["Marksman"]),
        (145, "Kaisa", "Kai'Sa", "Daughter of the Void", &["Marksman"]),
        (55, "Katarina", "Katarina", "the Sinister Blade", &["Assassin", "Mage"]),
        (141, "Kayn", "Kayn", "the Shadow Reaper", &["Fighter", "Assassin"]),
        (121, "Khazix", "Kha'Zix", "the Voidreaver", &["Assassin"]),
        (7, "Leblanc", "LeBlanc", "the Deceiver", &["Assassin", "Mage"]),
        (64, "LeeSin", "Lee Sin", "the Blind Monk", &["Fighter", "Assassin"]),
        (89, "Leona", "Leona", "the Radiant Dawn", &["Tank", "Support"]),
        (117, "Lulu", "Lulu", "the Fae Sorceress", &["Support", "Mage"]),
        (99, "Lux", "Lux", "the Lady of Luminosity", &["Mage", "Support"]),
        (54, "Malphite", "Malphite", "Shard of the Monolith", &["Tank", "Mage"]),
        (21, "MissFortune", "Miss Fortune", "the Bounty Hunter", &["Marksman"]),
        (25, "Morgana", "Morgana", "the Fallen", &["Support", "Mage"]),
        (267, "Nami", "Nami", "the Tidecaller", &["Support", "Mage"]),
        (111, "Nautilus", "Nautilus", "the Titan of the Depths", &["Tank", "Support"]),
        (61, "Orianna", "Orianna", "the Lady of Clockwork", &["Mage", "Support"]),
        (516, "Ornn", "Ornn", "The Fire below the Mountain", &["Tank"]),
        (555, "Pyke", "Pyke", "the Bloodharbor Ripper", &["Support", "Assassin"]),
        (58, "Renekton", "Renekton", "the Butcher of the Sands", &["Fighter", "Tank"]),
        (92, "Riven", "Riven", "the Exile", &["Fighter", "Assassin"]),
        (235, "Senna", "Senna", "the Redeemer", &["Support", "Marksman"]),
        (875, "Sett", "Sett", "the Boss", &["Fighter", "Tank"]),
        (517, "Sylas", "Sylas", "the Unshackled", &["Mage", "Assassin"]),
        (134, "Syndra", "Syndra", "the Dark Sovereign", &["Mage"]),
        (412, "Thresh", "Thresh", "the Chain Warden", &["Support", "Tank"]),
        (67, "Vayne", "Vayne", "the Night Hunter", &["Marksman", "Assassin"]),
        (254, "Vi", "Vi", "the Piltover Enforcer", &["Fighter", "Assassin"]),
        (234, "Viego", "Viego", "The Ruined King", &["Fighter", "Assassin"]),
        (112, "Viktor", "Viktor", "the Machine Herald", &["Mage"]),
        (157, "Yasuo", "Yasuo", "the Unforgiven", &["Fighter", "Assassin"]),
        (777, "Yone", "Yone", "the Unforgotten", &["Fighter", "Assassin"]),
        (238, "Zed", "Zed", "the Master of Shadows", &["Assassin"]),
    ];

    let mut champions: Vec<ChampionInfo> = entries
        .iter()
        .map(|&(id, key, name, title, tags)| ChampionInfo {
            id,
            key: key.to_string(),
            name: name.to_string(),
            title: title.to_string(),
            tags: tags.iter().map(|t| (*t).to_string()).collect(),
        })
        .collect();
    champions.sort_by(|a, b| a.name.cmp(&b.name));

    CatalogData {
        version: FALLBACK_VERSION.to_string(),
        champions,
        spells: fallback_spells(),
        rune_trees: fallback_rune_trees(),
        shards: standard_shards(),
    }
}

pub fn standard_shards() -> Vec<ShardInfo> {
    vec![
        ShardInfo {
            id: 5008,
            name: "Adaptive Force (+9)".into(),
            short_label: "Adaptive".into(),
            icon: "perk-images/StatMods/StatModsAdaptiveForceIcon.png".into(),
        },
        ShardInfo {
            id: 5005,
            name: "Attack Speed (+10%)".into(),
            short_label: "Atk Spd".into(),
            icon: "perk-images/StatMods/StatModsAttackSpeedIcon.png".into(),
        },
        ShardInfo {
            id: 5007,
            name: "Ability Haste (+8)".into(),
            short_label: "Haste".into(),
            icon: "perk-images/StatMods/StatModsCDRScalingIcon.png".into(),
        },
        ShardInfo {
            id: 5010,
            name: "Move Speed (+2%)".into(),
            short_label: "Move Spd".into(),
            icon: "perk-images/StatMods/StatModsMovementSpeedIcon.png".into(),
        },
        ShardInfo {
            id: 5001,
            name: "Health Scaling (+10-180)".into(),
            short_label: "HP Scale".into(),
            icon: "perk-images/StatMods/StatModsHealthPlusIcon.png".into(),
        },
        ShardInfo {
            id: 5011,
            name: "Health (+65)".into(),
            short_label: "Flat HP".into(),
            icon: "perk-images/StatMods/StatModsHealthScalingIcon.png".into(),
        },
        ShardInfo {
            id: 5013,
            name: "Tenacity & Slow Resist (+10%)".into(),
            short_label: "Tenacity".into(),
            icon: "perk-images/StatMods/StatModsTenacityIcon.png".into(),
        },
    ]
}

fn fallback_rune_trees() -> Vec<RuneTreeInfo> {
    let r = |id: i64, key: &str, name: &str, icon: &str, is_keystone: bool| RuneInfo {
        id,
        key: key.into(),
        name: name.into(),
        icon: icon.into(),
        is_keystone,
    };

    vec![
        RuneTreeInfo {
            id: 8000,
            key: "Precision".into(),
            name: "Precision".into(),
            icon: "perk-images/Styles/7201_Precision.png".into(),
            runes: vec![
                r(8005, "PressTheAttack", "Press the Attack", "perk-images/Styles/Precision/PressTheAttack/PressTheAttack.png", true),
                r(8008, "LethalTempo", "Lethal Tempo", "perk-images/Styles/Precision/LethalTempo/LethalTempoTemp.png", true),
                r(8021, "FleetFootwork", "Fleet Footwork", "perk-images/Styles/Precision/FleetFootwork/FleetFootwork.png", true),
                r(8010, "Conqueror", "Conqueror", "perk-images/Styles/Precision/Conqueror/Conqueror.png", true),
                r(9101, "AbsorbLife", "Absorb Life", "perk-images/Styles/Precision/AbsorbLife/AbsorbLife.png", false),
                r(9111, "Triumph", "Triumph", "perk-images/Styles/Precision/Triumph.png", false),
                r(8009, "PresenceOfMind", "Presence of Mind", "perk-images/Styles/Precision/PresenceOfMind/PresenceOfMind.png", false),
                r(9104, "LegendAlacrity", "Legend: Alacrity", "perk-images/Styles/Precision/LegendAlacrity/LegendAlacrity.png", false),
                r(9105, "LegendHaste", "Legend: Haste", "perk-images/Styles/Precision/LegendHaste/LegendHaste.png", false),
                r(9103, "LegendBloodline", "Legend: Bloodline", "perk-images/Styles/Precision/LegendBloodline/LegendBloodline.png", false),
                r(8014, "CoupDeGrace", "Coup de Grace", "perk-images/Styles/Precision/CoupDeGrace/CoupDeGrace.png", false),
                r(8017, "CutDown", "Cut Down", "perk-images/Styles/Precision/CutDown/CutDown.png", false),
                r(8299, "LastStand", "Last Stand", "perk-images/Styles/Sorcery/LastStand/LastStand.png", false),
            ],
        },
        RuneTreeInfo {
            id: 8100,
            key: "Domination".into(),
            name: "Domination".into(),
            icon: "perk-images/Styles/7200_Domination.png".into(),
            runes: vec![
                r(8112, "Electrocute", "Electrocute", "perk-images/Styles/Domination/Electrocute/Electrocute.png", true),
                r(8128, "DarkHarvest", "Dark Harvest", "perk-images/Styles/Domination/DarkHarvest/DarkHarvest.png", true),
                r(9923, "HailOfBlades", "Hail of Blades", "perk-images/Styles/Domination/HailOfBlades/HailOfBlades.png", true),
                r(8126, "CheapShot", "Cheap Shot", "perk-images/Styles/Domination/CheapShot/CheapShot.png", false),
                r(8139, "TasteOfBlood", "Taste of Blood", "perk-images/Styles/Domination/TasteOfBlood/GreenTerror_TasteOfBlood.png", false),
                r(8143, "SuddenImpact", "Sudden Impact", "perk-images/Styles/Domination/SuddenImpact/SuddenImpact.png", false),
                r(8137, "SixthSense", "Sixth Sense", "perk-images/Styles/Domination/SixthSense/SixthSense.png", false),
                r(8140, "GrislyMementos", "Grisly Mementos", "perk-images/Styles/Domination/GrislyMementos/GrislyMementos.png", false),
                r(8141, "DeepWard", "Deep Ward", "perk-images/Styles/Domination/DeepWard/DeepWard.png", false),
                r(8135, "TreasureHunter", "Treasure Hunter", "perk-images/Styles/Domination/TreasureHunter/TreasureHunter.png", false),
                r(8105, "RelentlessHunter", "Relentless Hunter", "perk-images/Styles/Domination/RelentlessHunter/RelentlessHunter.png", false),
                r(8106, "UltimateHunter", "Ultimate Hunter", "perk-images/Styles/Domination/UltimateHunter/UltimateHunter.png", false),
            ],
        },
        RuneTreeInfo {
            id: 8200,
            key: "Sorcery".into(),
            name: "Sorcery".into(),
            icon: "perk-images/Styles/7202_Sorcery.png".into(),
            runes: vec![
                r(8214, "SummonAery", "Summon Aery", "perk-images/Styles/Sorcery/SummonAery/SummonAery.png", true),
                r(8229, "ArcaneComet", "Arcane Comet", "perk-images/Styles/Sorcery/ArcaneComet/ArcaneComet.png", true),
                r(8230, "PhaseRush", "Phase Rush", "perk-images/Styles/Sorcery/PhaseRush/PhaseRush.png", true),
                r(8224, "AxiomArcanist", "Axiom Arcanist", "perk-images/Styles/Sorcery/NullifyingOrb/Pokeshield.png", false),
                r(8226, "ManaflowBand", "Manaflow Band", "perk-images/Styles/Sorcery/ManaflowBand/ManaflowBand.png", false),
                r(8275, "NimbusCloak", "Nimbus Cloak", "perk-images/Styles/Sorcery/NimbusCloak/6361.png", false),
                r(8210, "Transcendence", "Transcendence", "perk-images/Styles/Sorcery/Transcendence/Transcendence.png", false),
                r(8234, "Celerity", "Celerity", "perk-images/Styles/Sorcery/Celerity/CelerityTemp.png", false),
                r(8233, "AbsoluteFocus", "Absolute Focus", "perk-images/Styles/Sorcery/AbsoluteFocus/AbsoluteFocus.png", false),
                r(8237, "Scorch", "Scorch", "perk-images/Styles/Sorcery/Scorch/Scorch.png", false),
                r(8232, "Waterwalking", "Waterwalking", "perk-images/Styles/Sorcery/Waterwalking/Waterwalking.png", false),
                r(8236, "GatheringStorm", "Gathering Storm", "perk-images/Styles/Sorcery/GatheringStorm/GatheringStorm.png", false),
            ],
        },
        RuneTreeInfo {
            id: 8300,
            key: "Inspiration".into(),
            name: "Inspiration".into(),
            icon: "perk-images/Styles/7203_Whimsy.png".into(),
            runes: vec![
                r(8351, "GlacialAugment", "Glacial Augment", "perk-images/Styles/Inspiration/GlacialAugment/GlacialAugment.png", true),
                r(8360, "UnsealedSpellbook", "Unsealed Spellbook", "perk-images/Styles/Inspiration/UnsealedSpellbook/UnsealedSpellbook.png", true),
                r(8369, "FirstStrike", "First Strike", "perk-images/Styles/Inspiration/FirstStrike/FirstStrike.png", true),
                r(8306, "HextechFlashtraption", "Hextech Flashtraption", "perk-images/Styles/Inspiration/HextechFlashtraption/HextechFlashtraption.png", false),
                r(8304, "MagicalFootwear", "Magical Footwear", "perk-images/Styles/Inspiration/MagicalFootwear/MagicalFootwear.png", false),
                r(8321, "CashBack", "Cash Back", "perk-images/Styles/Inspiration/CashBack/CashBack2.png", false),
                r(8313, "TripleTonic", "Triple Tonic", "perk-images/Styles/Inspiration/PerfectTiming/AlchemistCabinet.png", false),
                r(8352, "TimeWarpTonic", "Time Warp Tonic", "perk-images/Styles/Inspiration/TimeWarpTonic/TimeWarpTonic.png", false),
                r(8345, "BiscuitDelivery", "Biscuit Delivery", "perk-images/Styles/Inspiration/BiscuitDelivery/BiscuitDelivery.png", false),
                r(8347, "CosmicInsight", "Cosmic Insight", "perk-images/Styles/Inspiration/CosmicInsight/CosmicInsight.png", false),
                r(8410, "ApproachVelocity", "Approach Velocity", "perk-images/Styles/Resolve/ApproachVelocity/ApproachVelocity.png", false),
                r(8316, "JackOfAllTrades", "Jack of All Trades", "perk-images/Styles/Inspiration/JackOfAllTrades/JackofAllTrades2.png", false),
            ],
        },
        RuneTreeInfo {
            id: 8400,
            key: "Resolve".into(),
            name: "Resolve".into(),
            icon: "perk-images/Styles/7204_Resolve.png".into(),
            runes: vec![
                r(8437, "GraspOfTheUndying", "Grasp of the Undying", "perk-images/Styles/Resolve/GraspOfTheUndying/GraspOfTheUndying.png", true),
                r(8439, "Aftershock", "Aftershock", "perk-images/Styles/Resolve/VeteranAftershock/VeteranAftershock.png", true),
                r(8465, "Guardian", "Guardian", "perk-images/Styles/Resolve/Guardian/Guardian.png", true),
                r(8446, "Demolish", "Demolish", "perk-images/Styles/Resolve/Demolish/Demolish.png", false),
                r(8463, "FontOfLife", "Font of Life", "perk-images/Styles/Resolve/FontOfLife/FontOfLife.png", false),
                r(8401, "ShieldBash", "Shield Bash", "perk-images/Styles/Resolve/MirrorShell/MirrorShell.png", false),
                r(8429, "Conditioning", "Conditioning", "perk-images/Styles/Resolve/Conditioning/Conditioning.png", false),
                r(8444, "SecondWind", "Second Wind", "perk-images/Styles/Resolve/SecondWind/SecondWind.png", false),
                r(8473, "BonePlating", "Bone Plating", "perk-images/Styles/Resolve/BonePlating/BonePlating.png", false),
                r(8451, "Overgrowth", "Overgrowth", "perk-images/Styles/Resolve/Overgrowth/Overgrowth.png", false),
                r(8453, "Revitalize", "Revitalize", "perk-images/Styles/Resolve/Revitalize/Revitalize.png", false),
                r(8242, "Unflinching", "Unflinching", "perk-images/Styles/Sorcery/Unflinching/Unflinching.png", false),
            ],
        },
    ]
}

fn fallback_skins(champion_id: i64, champ_key: &str) -> Vec<SkinInfo> {
    let presets: &[(i64, &str)] = match champion_id {
        103 => &[
            (0, "Classic"),
            (7, "Popstar Ahri"),
            (15, "K/DA Ahri"),
            (27, "Spirit Blossom Ahri"),
            (66, "Arcana Ahri"),
            (85, "Risen Legend Ahri"),
        ],
        157 => &[
            (0, "Classic"),
            (1, "High Noon Yasuo"),
            (2, "PROJECT: Yasuo"),
            (9, "Nightbringer Yasuo"),
            (36, "Spirit Blossom Yasuo"),
            (54, "Truth Dragon Yasuo"),
        ],
        238 => &[
            (0, "Classic"),
            (1, "Shockblade Zed"),
            (13, "Galaxy Slayer Zed"),
            (38, "Debonair Zed"),
        ],
        134 => &[
            (0, "Classic"),
            (2, "Atlantean Syndra"),
            (6, "Star Guardian Syndra"),
            (34, "Spirit Blossom Syndra"),
        ],
        61 => &[
            (0, "Classic"),
            (7, "Dark Star Orianna"),
            (11, "Pool Party Orianna"),
            (20, "Orbeeanna"),
        ],
        _ => &[(0, "Classic")],
    };

    presets
        .iter()
        .enumerate()
        .map(|(idx, &(num, name))| SkinInfo {
            id: champion_id * 1000 + num,
            num,
            name: name.to_string(),
            owned: idx < 4, // First 4 owned in mock fallback for realism
            splash_url: splash_url_for(champ_key, num),
            loading_url: loading_url_for(champ_key, num),
            is_chroma: false,
        })
        .collect()
}

fn fallback_spells() -> Vec<SpellInfo> {
    vec![
        SpellInfo {
            id: 4,
            key: "SummonerFlash".into(),
            name: "Flash".into(),
            description: "Teleports your champion a short distance toward your cursor.".into(),
        },
        SpellInfo {
            id: 14,
            key: "SummonerDot".into(),
            name: "Ignite".into(),
            description: "Ignites target enemy champion, dealing true damage and applying Grievous Wounds.".into(),
        },
        SpellInfo {
            id: 12,
            key: "SummonerTeleport".into(),
            name: "Teleport".into(),
            description: "Channel to teleport to an allied structure, minion, or ward.".into(),
        },
        SpellInfo {
            id: 11,
            key: "SummonerSmite".into(),
            name: "Smite".into(),
            description: "Deals true damage to target monster or minion.".into(),
        },
        SpellInfo {
            id: 7,
            key: "SummonerHeal".into(),
            name: "Heal".into(),
            description: "Restores Health and grants Movement Speed to you and a nearby ally.".into(),
        },
        SpellInfo {
            id: 3,
            key: "SummonerExhaust".into(),
            name: "Exhaust".into(),
            description: "Exhausts target enemy champion, reducing their Move Speed and damage dealt.".into(),
        },
        SpellInfo {
            id: 21,
            key: "SummonerBarrier".into(),
            name: "Barrier".into(),
            description: "Shields your champion from damage for 2.5 seconds.".into(),
        },
        SpellInfo {
            id: 6,
            key: "SummonerHaste".into(),
            name: "Ghost".into(),
            description: "Your champion gains increased Movement Speed and ignores unit collision.".into(),
        },
        SpellInfo {
            id: 1,
            key: "SummonerBoost".into(),
            name: "Cleanse".into(),
            description: "Removes all disables and summoner spell debuffs affecting your champion.".into(),
        },
        SpellInfo {
            id: 32,
            key: "SummonerSnowball".into(),
            name: "Mark".into(),
            description: "Throw a snowball in a straight line (ARAM).".into(),
        },
    ]
}
